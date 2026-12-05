"""Đơn tham khảo (参考): đọc / tách tấm của đơn đã hoàn thành, đổi Q, ghép -番号 (spec 2026-11-30-don-tham-khao).

  python tham_khao.py --doc <thư mục đơn>                      → JSON các tấm (không ghi gì)
  python tham_khao.py --tach <thư mục đơn> <moi-truong-ve.dxf> → ghi data\\<tấm>.dxf + .py (Q trống), không đè tệp đã có
  python tham_khao.py --q <thư mục đơn> <tấm> <Q> <ra.dxf>     → bản vẽ tấm với Q mới (không sửa thư mục nguồn)
  python tham_khao.py --bango <viec.json>                      → ghép -番号.PDF
Dòng cuối là JSON; lỗi {"loi": "..."} và mã thoát 1.
"""
import csv
import glob
import io
import json
import os
import re
import sys

import ezdxf
from ezdxf import bbox

from ve import _fitz, in_json

sys.dont_write_bytecode = True

LOP_KHUNG, LOP_FNAME, LOP_CAT, LOP_XY = "Khung_IN", "2-F-NAME", "0-KAKOU", "1-XY"
RX_TAM = re.compile(r"-\d|^[A-Z]?\d{5,}$")
assert [bool(RX_TAM.search(s)) for s in ("121703-1", "X1016097", "49636", "エクスポート用", "noと客名")] == [True, True, True, False, False]


class LoiDon(Exception):
    pass


def ma_cua(tm):
    return os.path.basename(os.path.normpath(tm))


def tep_cua(tm, duoi):
    """Tệp <mã><đuôi> của đơn, không phân biệt hoa thường; không có → None."""
    can = (ma_cua(tm) + duoi).lower()
    return next((os.path.join(tm, n) for n in os.listdir(tm) if n.lower() == can), None)


def doc_csv(f):
    with io.open(f, encoding="utf-8-sig", newline="") as o:
        return [r for r in csv.reader(o) if r and r[0].strip()]


def ma_trong_csv(tm):
    f = tep_cua(tm, ".csv")
    if not f:
        raise LoiDon("Không thấy %s.csv" % ma_cua(tm))
    return [r[0].strip() for r in doc_csv(f) if RX_TAM.search(r[0].strip())]


def dong_chu(e):
    s = e.plain_text() if e.dxftype() == "MTEXT" else e.dxf.text
    return [d.strip() for d in s.replace("\r", "").split("\n") if d.strip()]


def hop(e):
    b = bbox.extents([e], fast=True)
    return (b.extmin.x, b.extmin.y, b.extmax.x, b.extmax.y) if b.has_data else None


def tam_x(e, b):
    # Chữ: lấy điểm chèn, hộp bao của MTEXT đổi theo bản CAD đã lưu (đơn 123889: tâm lệch ra ngoài khung).
    return e.dxf.insert.x if e.dxftype() in ("TEXT", "MTEXT") else (b[0] + b[2]) / 2


def tam_y(e, b):
    return e.dxf.insert.y if e.dxftype() in ("TEXT", "MTEXT") else (b[1] + b[3]) / 2


def cac_khung(msp):
    """[(hộp khung, [đối tượng có tâm nằm trong khung, gồm cả khung])]"""
    hop_e = [(e, hop(e)) for e in msp]
    ra = []
    for k, kb in hop_e:
        if k.dxf.layer.lower() != LOP_KHUNG.lower() or k.dxftype() not in ("LWPOLYLINE", "POLYLINE") or not kb:
            continue
        trong = []
        for e, b in hop_e:
            # Chữ không đo được hộp bao (vd "V=…(90°)" mã CP932, đơn 131540) vẫn xét theo điểm chèn.
            if (b or e.dxftype() in ("TEXT", "MTEXT")) and kb[0] <= tam_x(e, b) <= kb[2] and kb[1] <= tam_y(e, b) <= kb[3] and (e is k or e.dxf.layer.lower() != LOP_KHUNG.lower()):
                trong.append(e)
        ra.append((kb, trong))
    return ra


def fname(trong):
    dong = [d for e in trong if e.dxf.layer == LOP_FNAME and e.dxftype() in ("TEXT", "MTEXT") for d in dong_chu(e)]
    return dong, [d[2:].strip() for d in dong if d.startswith("N=") and len(d) > 2]


def khung_theo_ma(tm):
    """({mã: [(hộp, đối tượng)]}, [lỗi], doc). Chỉ nhận đúng một Khung_IN, một tấm trong khung cho mỗi mã."""
    f = tep_cua(tm, "-S.dxf")
    if not f:
        raise LoiDon("Không thấy %s-S.dxf" % ma_cua(tm))
    doc = ezdxf.readfile(f)
    ma, theo, loi = ma_trong_csv(tm), {}, []
    for k in cac_khung(doc.modelspace()):
        _, ten = fname(k[1])
        if len(ten) > 1:
            loi.append("Một Khung_IN chứa %d tấm (%s) — tách khung rồi làm lại" % (len(ten), ", ".join(ten)))
            for t in ten:
                theo.setdefault(t, []).append(None)
        elif ten:
            theo.setdefault(ten[0], []).append(k)
    for m in ma:
        n = len(theo.get(m, []))
        if n == 0:
            loi.append("%s có trong CSV nhưng không thấy trong Khung_IN nào của bản vẽ S" % m)
        elif n > 1:
            loi.append("%s nằm ở %d Khung_IN — không biết lấy bản nào" % (m, n))
    loi += ["%s có trong bản vẽ S nhưng không có trong CSV" % m for m in theo if m not in ma]
    return {m: theo[m][0] for m in ma if len(theo.get(m, [])) == 1 and theo[m][0]}, loi, doc


def thong_tin(ten, trong):
    dong, _ = fname(trong)
    o = {"ten": ten, "M": "", "T": "", "Q": "", "Z": "", "V": ""}
    them = []
    for d in dong:
        if len(d) > 1 and d[1] == "=" and d[0] in o:
            o[d[0]] = d[2:].strip()
        elif not d.startswith("N="):
            them.append(d)
    cat = [e for e in trong if e.dxf.layer == LOP_CAT and e.dxftype() in ("LINE", "ARC", "CIRCLE", "LWPOLYLINE", "POLYLINE", "SPLINE", "ELLIPSE", "INSERT")]
    b = bbox.extents(cat, fast=False)
    x, y = (b.size.x, b.size.y) if b.has_data else (0.0, 0.0)
    for e in trong:
        if e.dxftype() == "DIMENSION" and e.dxf.layer == LOP_XY:
            try:
                v = float(e.get_measurement())
            except Exception:
                continue
            a = float(e.dxf.get("angle", 0) or 0) % 180
            if a < 1 or a > 179:
                x = v
            elif abs(a - 90) < 1:
                y = v
    lo = sorted(round(e.dxf.radius * 2, 2) for e in cat if e.dxftype() == "CIRCLE")
    net_be = [e for e in cat if e.dxftype() == "LINE" and "DASH" in (e.dxf.get("linetype", "") or "").upper()]
    con = [e for e in cat if e not in net_be]
    o.update(x=round(x, 2), y=round(y, 2), lo=lo, be=bool(net_be or o["V"]), chu_nhat=la_chu_nhat(con), them=them,
             khac_lop=sorted({e.dxf.layer for e in trong if e.dxf.layer in ("3-KEGAKI", "4-SHT")}))
    return o


def la_chu_nhat(con):
    """Viền cắt chỉ là một hình chữ nhật thẳng trục (1 polyline 4 đỉnh, hoặc đúng 4 LINE)."""
    if len(con) == 1 and con[0].dxftype() == "LWPOLYLINE":
        p = list(con[0].get_points("xyb"))
        if len(p) == 5 and abs(p[0][0] - p[4][0]) < 1e-6 and abs(p[0][1] - p[4][1]) < 1e-6:
            p = p[:4]
        if len(p) != 4 or any(abs(q[2]) > 1e-9 for q in p):
            return False
        canh = [(p[i], p[(i + 1) % 4]) for i in range(4)]
    elif len(con) == 4 and all(e.dxftype() == "LINE" for e in con):
        canh = [(e.dxf.start, e.dxf.end) for e in con]
    else:
        return False
    thang = all(abs(a[0] - b[0]) < 1e-4 or abs(a[1] - b[1]) < 1e-4 for a, b in canh)
    dinh = {(round(q[0], 3), round(q[1], 3)) for c in canh for q in c}
    return thang and len(dinh) == 4


def doc(tm):
    """Tấm của đơn; tấm đã tách (data\\<tấm>.dxf) đọc ở đó. Đơn repeat: dòng của -rp.csv."""
    f_rp = tep_cua(tm, "-rp.csv")
    rp = [{"ten": r[0].strip(), "q": r[1].strip() if len(r) > 1 else ""} for r in doc_csv(f_rp)] if f_rp else []
    cong_ty = ""
    for f in (os.path.join(tm, "data", ma_cua(tm) + "-gia.json"), os.path.join(tm, "data", ma_cua(tm) + "-rp.json")):
        if os.path.exists(f):
            with io.open(f, encoding="utf-8-sig") as o:
                j = json.load(o)
            cong_ty = j.get("CongTy") or j.get("cong_ty") or cong_ty
    tam, loi = [], []
    if tep_cua(tm, "-S.dxf"):
        theo, loi, _ = khung_theo_ma(tm)
        tam = [thong_tin(m, k[1]) for m, k in theo.items()]
        bt = bang_ten(tm)
        for t in tam:
            t["kich_csv"] = bt.get(t["ten"])
            for o in ("M", "T"):
                c = (bt.get(t["ten"]) or {}).get(o, "")
                if c and t[o] and not bang_nhau(c, t[o]):
                    loi.append("%s: %s ở F-name (%s) khác CSV (%s)" % (t["ten"], o, t[o], c))
    elif not rp:
        loi.append("Đơn không có -S.dxf lẫn -rp.csv")
    return {"ma": ma_cua(tm), "cong_ty": cong_ty, "rp": rp, "tam": tam, "loi": loi}


def bang_nhau(a, b):
    try:
        return abs(float(a) - float(b)) < 1e-6
    except ValueError:
        return a.strip().lower() == b.strip().lower()


def bang_ten(tm):
    f = tep_cua(tm, ".csv")
    return {r[0].strip(): {"M": r[2].strip(), "T": r[3].strip()} for r in doc_csv(f) if len(r) > 3 and RX_TAM.search(r[0].strip())} if f else {}


def dat_q(msp, q):
    """Thay giá trị Q= trong F-name; phải thay đúng một chỗ."""
    n = 0
    for e in msp:
        if e.dxf.layer != LOP_FNAME or e.dxftype() not in ("TEXT", "MTEXT"):
            continue
        if e.dxftype() == "TEXT":
            if re.match(r"\s*Q=", e.dxf.text):
                e.dxf.text = "Q=" + q
                n += 1
        else:
            moi, k = re.subn(r"(^|\\P|\^J|[{};\n])(Q=)(?:(?!\^J)[^\\{}\n])*", lambda m: m.group(1) + m.group(2) + q, e.text)
            if k:
                e.text = moi
                n += k
    if n != 1:
        raise LoiDon("Bản vẽ tấm có %d dòng Q= (cần đúng 1)" % n)


def tach_mot(tm, ten):
    """doc chỉ còn tấm `ten` (đọc riêng mỗi lần: xoá đối tượng ngoài khung)."""
    theo, loi, d = khung_theo_ma(tm)
    if ten not in theo:
        raise LoiDon(next((x for x in loi if ten in x), "%s không có trong đơn %s" % (ten, ma_cua(tm))))
    giu = {e.dxf.handle for e in theo[ten][1]}
    msp = d.modelspace()
    for e in list(msp):
        if e.dxf.handle not in giu:
            msp.delete_entity(e)
    for e in msp:
        # Đơn cũ để dim ở lớp "<số>-XY" theo tấm (vd 5-XY); công cụ chỉ nhận 1-XY.
        if re.fullmatch(r"\d+-XY", e.dxf.layer) and e.dxf.layer != LOP_XY:
            if LOP_XY not in d.layers:
                d.layers.add(LOP_XY)
            e.dxf.layer = LOP_XY
    d.audit()
    return d


def tam_dxf(tm, ten):
    f = os.path.join(tm, "data", ten + ".dxf")
    return ezdxf.readfile(f) if os.path.exists(f) else tach_mot(tm, ten)


def lam_q(tm, ten, q, ra):
    if not re.fullmatch(r"[1-9]\d*", q):
        raise LoiDon("Số lượng không hợp lệ: %r" % q)
    d = tam_dxf(tm, ten)
    dat_q(d.modelspace(), q)
    dong, n = fname([e for e in d.modelspace()])
    if n != [ten] or "Q=" + q not in dong:
        raise LoiDon("F-name sau khi đổi Q không đúng: %s" % dong)
    k = cac_khung(d.modelspace())
    if len(k) != 1:
        raise LoiDon("%s có %d Khung_IN (cần 1)" % (ten, len(k)))
    d.saveas(ra)
    return {"ra": ra, "khung": list(k[0][0])}


def sinh_py(d, ten, moi_truong, ra):
    """Python vẽ lại tấm (ma_tam.xuat_ma_tam) — chạy thử rồi so hộp bao, số nét cắt; khác thì báo lỗi, không giữ tệp."""
    import ma_tam
    import moi_truong as mt
    nen = mt.NenVe(moi_truong)
    cat = [e for e in d.modelspace() if e.dxf.layer == LOP_CAT]
    b0 = bbox.extents(cat, fast=False)
    for e in list(d.modelspace()):
        if e.dxf.layer not in nen.doc.layers:
            nen.doc.layers.add(e.dxf.layer)
        if e.dxftype() == "MTEXT":
            cao = float(e.dxf.char_height)
            b = hop(e)
            x, y = (b[0], b[3] - cao) if b else (e.dxf.insert.x, e.dxf.insert.y - cao)
            for i, s in enumerate(dong_chu(e)):
                nen.chu(x - b0.extmin.x, y - i * cao * 5 / 3 - b0.extmin.y, s, cao=cao, lop=e.dxf.layer)
            continue
        c = e.copy()
        c.dxf.discard("handle")
        for thuoc in ("linetype", "style", "dimstyle"):
            bang = {"linetype": nen.doc.linetypes, "style": nen.doc.styles, "dimstyle": nen.doc.dimstyles}[thuoc]
            if c.dxf.hasattr(thuoc) and c.dxf.get(thuoc) not in bang:
                if thuoc == "linetype":
                    c.dxf.set(thuoc, nen.net_be if "DASH" in c.dxf.get(thuoc).upper() else "Continuous")
                else:
                    c.dxf.set(thuoc, nen.kieu_chu if thuoc == "style" else nen.kieu_dim)
        if c.dxftype() == "DIMENSION":
            c.dxf.discard("geometry")
            t = c.dxf.get("text", "") or ""
            c.dxf.text = re.sub(r"\{\\H[^;]*;([^{}]*)\}", r"\1", t)
        c.translate(-b0.extmin.x, -b0.extmin.y, 0)
        nen.msp.add_entity(c)
    tam = os.path.splitext(ra)[0] + "_tam.py"
    ma_tam.xuat_ma_tam(nen, {"bango": ten, "x": b0.size.x, "y": b0.size.y}, tam)
    thu = mt.NenVe(moi_truong)
    try:
        ma_tam.chay_ma_tam(thu, tam)
        x0, y0, x1, y1 = mt.khung_bao(thu)
        if abs((x1 - x0) - b0.size.x) > 0.01 or abs((y1 - y0) - b0.size.y) > 0.01:
            raise LoiDon("%s.py vẽ ra %.2f × %.2f, bản gốc %.2f × %.2f" % (ten, x1 - x0, y1 - y0, b0.size.x, b0.size.y))
        a, c = dai_cat(cat), dai_cat([e for e in thu.msp if e.dxf.layer == LOP_CAT])
        if abs(a - c) > 0.05:
            raise LoiDon("%s.py thiếu / thừa nét cắt: dài %.2f, bản gốc %.2f" % (ten, c, a))
        goc_dong, _ = fname(list(d.modelspace()))
        moi_dong, _ = fname(list(thu.msp))
        if sorted(goc_dong) != sorted(moi_dong):
            raise LoiDon("%s.py mất chữ F-name: %s ≠ %s" % (ten, moi_dong, goc_dong))
        with io.open(tam, encoding="utf-8") as o:
            ma = o.read()
    except Exception:
        os.remove(tam)
        raise
    os.replace(tam, ra)
    return ma


def dai_cat(ds):
    from ezdxf.path import make_path
    t = 0.0
    for e in ds:
        if e.dxftype() in ("LINE", "ARC", "CIRCLE", "LWPOLYLINE", "POLYLINE", "SPLINE", "ELLIPSE"):
            p = list(make_path(e).flattening(0.001))
            t += sum(a.distance(b) for a, b in zip(p, p[1:]))
    return t


def tach(tm, moi_truong):
    theo, loi, _ = khung_theo_ma(tm)
    dm = os.path.join(tm, "data")
    os.makedirs(dm, exist_ok=True)
    ghi = []
    for ten in theo:
        f_dxf, f_py = (os.path.join(dm, ten + x) for x in (".dxf", ".py"))
        try:
            d = tach_mot(tm, ten)
            dat_q(d.modelspace(), "")
            if not os.path.exists(f_py):
                sinh_py(d, ten, moi_truong, f_py)
                ghi.append(f_py)
            if not os.path.exists(f_dxf):
                d.saveas(f_dxf)
                ghi.append(f_dxf)
        except Exception as ex:
            loi.append("%s: %s" % (ten, ex))
    return {"ghi": ghi, "loi": loi}



XANH = (0.0, 0.55, 0.9)
DO = (1.0, 0.0, 0.0)
RX_MA = re.compile(r"^(?:参考)?\s*([A-Z]?\d{5,6}(?:-\d+)?)(?:[\s\-‐‑–—―−－ーｰ]*参考)?$")


def chu_giai(p):
    return [(a.rect, (a.info.get("content") or "").strip()) for a in p.annots() or [] if a.type[1] == "FreeText"]


def fitz_rect(p, b):
    return type(p.rect)(b[:4])


def so_trang_rieng(d, ma):
    """Số trang đầu thuộc chính đơn này: dừng ở trang có chữ mã đơn KHÁC ghi ở đầu trang (trang phiếu của đơn tham khảo đời trước)."""
    for i, p in enumerate(d):
        for r, s in chu_giai(p):
            m = RX_MA.match(s)
            r = r * p.rotation_matrix if p.rotation else r
            if i and m and m.group(1) != ma and r.y0 < p.rect.height * 0.15:
                return i
        for b in p.get_text("blocks") if i else []:
            m = RX_MA.match(b[4].strip())
            if m and "参考" in b[4] and m.group(1) != ma and (fitz_rect(p, b) * p.rotation_matrix).y0 < p.rect.height * 0.15:
                return i
    return d.page_count


def nhan_trang(fitz, p, s, co):
    """Nhãn "<mã> 参考" giữa đầu trang, chữ của trang với font nhúng: FreeText font Nhật không nhúng thì tuỳ phần mềm xem mới hiện chữ."""
    font = fitz.Font("japan")
    w, h = font.text_length(s, co), co * 1.5
    y = p.rect.height * 0.035
    r = fitz.Rect(p.rect.width / 2 - w / 2 - co / 2, y, p.rect.width / 2 + w / 2 + co / 2, y + h)
    p.wrap_contents()
    p.draw_rect((r * p.derotation_matrix).normalize(), color=DO, fill=(1, 1, 1), width=1.2)
    p.insert_font(fontname="OHTAJP", fontbuffer=font.buffer)
    p.insert_text(fitz.Point(r.x0 + co / 2, r.y1 - co * 0.35) * p.derotation_matrix, s, fontname="OHTAJP", fontsize=co, color=DO, rotate=p.rotation)


def o_chu(fitz, p, r, s, co):
    """Ô FreeText xanh; toạ độ r theo trang đang nhìn (đã xoay) → đổi về hệ chưa xoay."""
    a = p.add_freetext_annot((r * p.derotation_matrix).normalize(), s, fontsize=co, fontname="helv",
                             text_color=XANH, fill_color=(1, 1, 1), align=fitz.TEXT_ALIGN_CENTER, rotate=p.rotation)
    a.set_border(width=1.2)
    a.update()
    return a


def bango(tep_viec):
    """{"ra", "trang_chinh": [pdf], "nhan": [{"ten", "tep", "trang", "vung", "phieu": {"tep", "trang", "x0".."y1"}}], "tham_khao": [{"ma", "pdf"}]}"""
    fitz = _fitz()
    with io.open(tep_viec, encoding="utf-8-sig") as o:
        v = json.load(o)
    ra, dau, bao = fitz.open(), {}, []
    for f in v["trang_chinh"]:
        dau[os.path.basename(f).lower()] = ra.page_count
        with fitz.open(f) as d:
            ra.insert_pdf(d, annots=True)
    if not ra.page_count:
        raise LoiDon("Không có trang PDF nào của đơn mới (ai\\goc)")
    so_chinh, le = ra.page_count, 0

    def trang(tep, so):
        goc = dau.get((tep or "").lower())
        so = re.match(r"\d+", str(so or "1"))
        return goc, min((goc or 0) + (int(so.group()) if so else 1) - 1, so_chinh - 1)

    for n in v["nhan"]:
        ph = n.get("phieu") or {}
        goc, i = trang(ph.get("tep"), ph.get("trang"))
        if goc is not None and all(k in ph for k in ("x0", "y0", "x1", "y1")):
            p = ra[i]
            W, H = p.rect.width, p.rect.height
            x0, y0, x1, y1 = (float(ph[k]) * t for k, t in (("x0", W), ("y0", H), ("x1", W), ("y1", H)))
            co = max(5.0, min(max(9.0, min(W, H) / 45), (y1 - y0) / 1.7, (x1 - x0) / (fitz.get_text_length(n["ten"], "helv", 1) + 1)))
            w, h = fitz.get_text_length(n["ten"], "helv", co) + co, co * 1.7
            o_chu(fitz, p, fitz.Rect((x0 + x1 - w) / 2, (y0 + y1 - h) / 2, (x0 + x1 + w) / 2, (y0 + y1 + h) / 2), n["ten"], co)
        else:
            bao.append("%s: chưa có vung_phieu — tờ đặt hàng chưa đặt ô mã, đặt tay vào dòng tấm" % n["ten"])
        goc, i = trang(n.get("tep"), n.get("trang"))
        p = ra[i]
        W, H = p.rect.width, p.rect.height
        co = max(9.0, min(W, H) / 45)
        w, h = fitz.get_text_length(n["ten"], "helv", co) + co, co * 1.7
        vg = n.get("vung") or {}
        if goc is not None and all(k in vg for k in ("x0", "y0", "x1", "y1")):
            x0, y0, x1, y1 = (float(vg[k]) * t for k, t in (("x0", W), ("y0", H), ("x1", W), ("y1", H)))
            cx, cy = (x0 + x1) / 2, y1
            y = y1 + h * 1.2
            if y + h > H - 5:
                y, cy = max(5, y0 - h * 2.2), y0
            x = min(max(5, cx - w / 2), W - w - 5)
            r = fitz.Rect(x, y, x + w, y + h)
            a = p.add_line_annot(fitz.Point(x + w / 2, r.y0 if y > cy else r.y1) * p.derotation_matrix, fitz.Point(cx, cy) * p.derotation_matrix)
            a.set_colors(stroke=XANH)
            a.set_border(width=1.2)
            a.set_line_ends(fitz.PDF_ANNOT_LE_NONE, fitz.PDF_ANNOT_LE_OPEN_ARROW)
            a.update()
        else:
            r = fitz.Rect(W - w - 8, 8 + le * h * 1.3, W - 8, 8 + le * h * 1.3 + h)
            le += 1
            bao.append("%s: không biết vị trí trên phiếu, ô mã đặt ở lề phải trang %d — kéo về đúng dòng" % (n["ten"], i + 1))
        o_chu(fitz, p, r, n["ten"], co)
    for t in v["tham_khao"]:
        with fitz.open(t["pdf"]) as d:
            n, dau_t = so_trang_rieng(d, t["ma"]), ra.page_count
            ra.insert_pdf(d, to_page=n - 1, annots=True)
        for i in range(dau_t, ra.page_count):
            p = ra[i]
            co = max(12.0, min(p.rect.width, p.rect.height) / 30)
            s = t["ma"] + " 参考"
            nhan_trang(fitz, p, s, co)
    ra.subset_fonts()
    ra.save(v["ra"], garbage=3, deflate=True)
    return {"ra": v["ra"], "trang": ra.page_count, "trang_chinh": so_chinh, "canh_bao": bao}


def main(a):
    try:
        lenh = {"--doc": (doc, 1), "--tach": (tach, 2), "--q": (lam_q, 4), "--bango": (bango, 1)}.get(a[0] if a else "")
        if not lenh or len(a) != lenh[1] + 1:
            print(__doc__)
            return 2
        in_json(lenh[0](*a[1:]))
        return 0
    except Exception as ex:
        in_json({"loi": str(ex) if isinstance(ex, LoiDon) else "%s: %s" % (type(ex).__name__, ex)})
        return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
