import csv
import io
import logging
import re
import sys
from collections import Counter
from pathlib import Path

import ezdxf
import numpy as np
from ezdxf import path

DUNG_SAI = 0.1
BUOC = 0.02
O_LUOI = 0.05
LAYER_HOP_LE = {"0-KAKOU", "3-KEGAKI", "4-SHT", "2-F-NAME"}
LOAI_CAM = {"DIMENSION", "MTEXT", "INSERT", "HATCH", "LEADER", "MLEADER", "XLINE", "RAY", "WIPEOUT"}
LOAI_NET = {"LINE", "ARC", "ELLIPSE", "SPLINE", "LWPOLYLINE", "POLYLINE"}
BACKSLASH = chr(92)


def tim_tep(thu_muc):
    goc = Path(thu_muc)
    a = [p for p in goc.rglob("*") if re.search(r"-a\.dxf$", p.name, re.I) and "dvl" not in p.name.lower() and "(2)" not in p.name]
    c = [p for p in goc.rglob("*.csv") if not re.search(r"data|truoc|-rp", p.name, re.I)]
    if not a:
        raise SystemExit("Không thấy file A (<mã>-A.dxf) trong " + str(goc))
    if not c:
        raise SystemExit("Không thấy CSV trong " + str(goc))
    s = sorted((p for p in goc.rglob("*.dxf") if re.search(r"-s\.dxf$", p.name, re.I)), key=lambda p: p.parent != a[0].parent)
    return a[0], c[0], (s[0] if s else None)


def doc_csv(path):
    raw = path.read_bytes()
    try:
        text = raw.decode("utf-8-sig")
    except UnicodeDecodeError:
        text = raw.decode("cp932")
    rows = [r for r in csv.reader(io.StringIO(text)) if r and r[0]]
    if rows and rows[0][0].startswith("エクスポ"):
        rows = rows[1:]
    return {r[0]: r for r in rows}


def dong_van_ban(e):
    s = e.dxf.text if e.dxftype() == "TEXT" else e.text
    s = re.sub(re.escape(BACKSLASH) + "f[^;]*;|[{}]", "", s)
    s = s.replace(BACKSLASH + "P", "\n").replace("^J", "\n")
    return [x.strip() for x in s.split("\n")]


def gom_fname(msp):
    muc = []
    for e in msp:
        if e.dxftype() in ("TEXT", "MTEXT") and e.dxf.layer == "2-F-NAME":
            for d in dong_van_ban(e):
                m = re.match(r"^([NMTQVZ])=(.*)$", d)
                if m:
                    muc.append((m.group(1), m.group(2).strip(), e.dxf.insert))
    ten = [(v, p) for k, v, p in muc if k == "N"]
    kq = {}
    for v, p in ten:
        kq[v] = {"N": v, "_p": p}
    for k, v, p in muc:
        if k in "MTQVZ" and ten:
            gan = min(ten, key=lambda t: abs(p.x - t[1].x) + abs(p.y - t[1].y))[0]
            kq[gan].setdefault(k, v)
    return kq


def diem_ho(msp):
    cac_dau = Counter()
    doan = []
    for so, e in enumerate(msp):
        if e.dxf.layer != "0-KAKOU" or e.dxftype() not in LOAI_NET or e.dxf.linetype.upper().startswith("DASHED"):
            continue
        diem = [(round(v.x, 2), round(v.y, 2)) for v in path.make_path(e).flattening(0.01)]
        if len(diem) < 2:
            continue
        cac_dau[diem[0]] += 1
        cac_dau[diem[-1]] += 1
        doan += [(a, b, so, (diem[0], diem[-1])) for a, b in zip(diem, diem[1:])]
    ho = []
    for p, n in cac_dau.items():
        if n % 2 == 0:
            continue
        if any(q != p and abs(q[0] - p[0]) < 0.05 and abs(q[1] - p[1]) < 0.05 for q in cac_dau):
            continue
        cua_no = {so for _, _, so, dau in doan if p in dau}
        if tren_doan(p, [(a, b) for a, b, so, _ in doan if so not in cua_no]):
            continue
        ho.append(p)
    return ho


def tren_doan(p, doan):
    for a, b in doan:
        if a == p or b == p:
            continue
        dx, dy = b[0] - a[0], b[1] - a[1]
        l2 = dx * dx + dy * dy
        if l2 == 0:
            continue
        t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2
        if 0 <= t <= 1 and abs(a[0] + t * dx - p[0]) < 0.05 and abs(a[1] + t * dy - p[1]) < 0.05:
            return True
    return False


MOI_TARO = {3: 2.6, 4: 3.4, 5: 4.3, 6: 5.1, 8: 6.9, 10: 8.6, 12: 10.5, 14: 12.2, 16: 14.3, 20: 17.7}


def dxf_khach(thu_muc):
    kq = {}
    for p in Path(thu_muc).rglob("*.dxf"):
        if re.search(r"-[as]( \d+)?\.dxf$|\(2\)", p.name, re.I) or "ban_ve" in p.parts:
            continue
        kq.setdefault(p.name.lower(), p)
    return list(kq.values())


def co_ren_khach(msp_cac_khoi):
    co = set()
    for khoi in msp_cac_khoi:
        for e in khoi:
            if e.dxftype() not in ("TEXT", "MTEXT", "ATTRIB"):
                continue
            t = e.plain_text() if e.dxftype() == "MTEXT" else e.dxf.text
            if re.search("タップ|ﾀｯﾌﾟ|TAP", t, re.I):
                co.update(float(x) for x in re.findall(r"M(\d+(?:\.\d+)?)", t))
    return co


def lo_bang_co_ren(msp, fname, co_ren):
    loi = []
    for e in msp.query("CIRCLE"):
        if e.dxf.layer != "0-KAKOU":
            continue
        d = round(2 * e.dxf.radius, 2)
        m = next((m for m in co_ren if abs(d - m) < 0.05), None)
        if m is None:
            continue
        c = e.dxf.center
        tam = min(fname, key=lambda k: abs(fname[k]["_p"].x - c.x) + abs(fname[k]["_p"].y - c.y)) if fname else "?"
        moi = MOI_TARO.get(int(m)) if m == int(m) else None
        loi.append("%s: lỗ Ø%g bằng đúng cỡ ren M%g mà khách ghi タップ → nghi phải là lỗ mồi Ø%s (下穴, bảng TMT)" % (tam, d, m, moi or "theo bảng TMT"))
    return loi


def kiem_lo_taro(thu_muc, msp, fname):
    khach = dxf_khach(thu_muc)
    if not khach:
        return [], "chưa so lỗ taro: không có DXF khách, đọc chú thích タップ / 下穴 trên PDF ở ≥200 dpi"
    co = set()
    for p in khach:
        try:
            d = ezdxf.readfile(p)
        except Exception as ex:
            return [], "chưa so lỗ taro: không đọc được %s (%s)" % (p.name, ex)
        co |= co_ren_khach([d.modelspace()] + list(d.blocks))
    return lo_bang_co_ren(msp, fname, co), None


def bung_khoi(e):
    if e.dxftype() != "INSERT":
        return [e]
    return [y for x in e.virtual_entities() if x.dxf.layer in ("0", "0-KAKOU") for y in bung_khoi(x)]


def net_cat(msp):
    ds = []
    for e in (y for x in msp if x.dxf.layer == "0-KAKOU" for y in bung_khoi(x)):
        if e.dxftype() not in LOAI_NET | {"CIRCLE"}:
            continue
        try:
            d = np.array([(v.x, v.y) for v in path.make_path(e).flattening(0.01)])
        except Exception:
            continue
        if len(d) >= 2:
            ds.append((d, e.dxftype() == "CIRCLE"))
    return ds


def gom_tam(msp):
    ds = net_cat(msp)
    cha = list(range(len(ds)))

    def goc(i):
        while cha[i] != i:
            cha[i] = cha[cha[i]]
            i = cha[i]
        return i

    if not ds:
        return None
    o = {}
    for i, (d, _) in enumerate(ds):
        p = mau([d], 0.5)
        for lech in (0.0, 0.5):
            k = np.floor(p + lech).astype(np.int64)
            for c in np.unique((k[:, 0] + 10_000_000) * 100_000_000 + k[:, 1] + 10_000_000):
                j = o.setdefault(int(c) * 2 + (lech > 0), i)
                if j != i:
                    cha[goc(j)] = goc(i)
    nhom = {}
    for i in range(len(ds)):
        nhom.setdefault(goc(i), []).append(i)
    nhom = list(nhom.values())
    if not nhom:
        return None
    hop = np.array([np.r_[np.vstack([ds[i][0] for i in g]).min(0), np.vstack([ds[i][0] for i in g]).max(0)] for g in nhom])
    dt = (hop[:, 2] - hop[:, 0]) * (hop[:, 3] - hop[:, 1])
    tron = np.array([len(g) == 1 and ds[g[0]][1] for g in nhom])
    nam_trong = [((hop[:, 0] <= h[0]) & (hop[:, 1] <= h[1]) & (hop[:, 2] >= h[2]) & (hop[:, 3] >= h[3]) & (dt > dt[i])).any() if tron[i] else False for i, h in enumerate(hop)]
    vo = np.where((dt > 0) & ~np.array(nam_trong))[0]
    return ds, nhom, hop, dt, vo


def lay_tam(cum, i):
    ds, nhom, hop, _, _ = cum
    h = hop[i]
    # shortcut: lay moi cum nam trong khung bao vien, tam khac lot vao khung bao (chu L) se bi gop; tach theo duong vien kin khi gap
    con = np.where((hop[:, 0] >= h[0] - 0.01) & (hop[:, 1] >= h[1] - 0.01) & (hop[:, 2] <= h[2] + 0.01) & (hop[:, 3] <= h[3] + 0.01))[0]
    return h, [ds[j][0] for k in con for j in nhom[k]]


def ten_tam(msp):
    kq = []
    for e in msp:
        if e.dxftype() in ("TEXT", "MTEXT") and e.dxf.layer == "2-F-NAME":
            for d in dong_van_ban(e):
                m = re.match(r"^N=(.+)$", d)
                if m:
                    kq.append((m.group(1).strip(), e.dxf.insert))
    return kq


def gan_ten(msp):
    cum = gom_tam(msp)
    kq = {}
    if cum is None or not len(cum[4]):
        return kq
    _, _, hop, dt, vo = cum
    ten = ten_tam(msp)
    if not ten:
        return kq
    hv, dv = hop[vo], dt[vo]
    xy = np.array([(p.x, p.y) for _, p in ten])
    # shortcut: dem F-name theo khung bao, tam chu L co khung bao trum F-name tam ben canh se bi coi la nhieu F-name; doi sang diem-trong-da-giac khi gap
    so_ten = np.array([((xy[:, 0] >= h[0]) & (xy[:, 0] <= h[2]) & (xy[:, 1] >= h[1]) & (xy[:, 1] <= h[3])).sum() for h in hv])
    for ten, p in ten:
        kc = np.hypot(np.maximum(0, np.maximum(hv[:, 0] - p.x, p.x - hv[:, 2])), np.maximum(0, np.maximum(hv[:, 1] - p.y, p.y - hv[:, 3])))
        trong = np.where(kc == 0)[0]
        mot = trong[so_ten[trong] == 1]
        if len(mot):
            j, tt = int(mot[np.argmax(dv[mot])]), ""
        elif len(trong):
            j, tt = int(trong[np.argmin(dv[trong])]), "nhieu"
        else:
            rong = np.where(so_ten == 0)[0]
            j, tt = (int(rong[np.argmin(kc[rong])]) if len(rong) else int(np.argmin(kc))), "ngoai"
        kq.setdefault(ten, []).append((p, lay_tam(cum, int(vo[j])), tt))
    return kq


def loi_fname_a(tam_a):
    loi = []
    for ma, ban in sorted(tam_a.items()):
        if len(ban) > 1:
            loi.append("%s: file A có %d F-name trùng tên" % (ma, len(ban)))
        for p, _, tt in ban:
            if tt == "ngoai":
                loi.append("%s: F-name trong file A nằm ngoài hình (%.0f, %.0f)" % (ma, p.x, p.y))
            elif tt == "nhieu":
                loi.append("%s: hình trong file A chứa nhiều F-name (%.0f, %.0f)" % (ma, p.x, p.y))
    return loi


def khung_in(msp):
    kq = []
    for e in msp:
        if e.dxf.layer.lower() == "khung_in" and e.dxftype() in ("LWPOLYLINE", "POLYLINE", "LINE"):
            try:
                d = np.array([(v.x, v.y) for v in path.make_path(e).flattening(0.1)])
                kq.append((*d.min(0), *d.max(0)))
            except Exception:
                pass
    return kq


def mau(ds, buoc=BUOC):
    a = np.vstack([d[:-1] for d in ds])
    b = np.vstack([d[1:] for d in ds])
    n = np.maximum(1, np.ceil(np.hypot(*(b - a).T) / buoc)).astype(int)
    idx = np.repeat(np.arange(len(a)), n)
    t = (np.arange(n.sum()) - np.repeat(np.cumsum(n) - n, n)) / np.repeat(n, n)
    return np.vstack([a[idx] + (b - a)[idx] * t[:, None], b])


QUAY = (lambda p: p, lambda p: np.c_[-p[:, 1], p[:, 0]], lambda p: -p, lambda p: np.c_[p[:, 1], -p[:, 0]])
LAN_CAN = [(dx, dy) for dx in range(-2, 3) for dy in range(-2, 3) if dx * dx + dy * dy <= 4]


def ma_o(p):
    k = np.round(p / O_LUOI).astype(np.int64) + 10
    return k[:, 0] * 10_000_000 + k[:, 1]


def no_rong(p):
    k = ma_o(p)
    return np.unique(np.concatenate([k + dx * 10_000_000 + dy for dx, dy in LAN_CAN]))


def cho_lech(p, q, rong_q):
    sai = p[~np.isin(ma_o(p), rong_q)]
    if not len(sai):
        return []
    o = Counter(map(tuple, np.round(sai / 5).astype(int)))
    kq = []
    for k, _ in o.most_common(3):
        x = sai[np.all(np.round(sai / 5).astype(int) == k, axis=1)][0]
        kq.append((x, float(np.min(np.hypot(*(q - x).T)))))
    return kq


def so_hinh(ds_a, ds_s, na="file A", ns="S"):
    pa = mau(ds_a)
    pa -= pa.min(0)
    kt_a = pa.max(0)
    ps0 = mau(ds_s)
    rong_a = no_rong(pa)
    tot = None
    for quay in QUAY:
        ps = quay(ps0)
        ps -= ps.min(0)
        if np.abs(ps.max(0) - kt_a).max() > 1.0:
            continue
        ngoai_s = cho_lech(ps, pa, rong_a)
        ngoai_a = cho_lech(pa, ps, no_rong(ps))
        diem = len(ngoai_s) + len(ngoai_a)
        if tot is None or diem < tot[0]:
            tot = (diem, ngoai_a, ngoai_s)
        if diem == 0:
            break
    if tot is None:
        return "kích thước %s %.2f x %.2f khác %s %.2f x %.2f" % (ns, *np.sort(ps0.max(0) - ps0.min(0))[::-1], na, *np.sort(kt_a)[::-1])
    _, ngoai_a, ngoai_s = tot
    phan = ["%s có nét %s không có ở (%.1f, %.1f) lệch %.2f" % (na, ns, x[0], x[1], d) for x, d in ngoai_a]
    phan += ["%s có nét %s không có ở (%.1f, %.1f) lệch %.2f" % (ns, na, x[0], x[1], d) for x, d in ngoai_s]
    return "; ".join(phan)


def kich_thuoc_csv(csv_hang, tam_a):
    loi = []
    for ma, r in csv_hang.items():
        if ma not in tam_a or len(r) < 8:
            continue
        try:
            xy = sorted([float(r[6]), float(r[7])])
        except ValueError:
            continue
        h = tam_a[ma][0][1][0]
        kt = sorted([h[2] - h[0], h[3] - h[1]])
        if max(abs(xy[0] - kt[0]), abs(xy[1] - kt[1])) > DUNG_SAI:
            loi.append("%s: CSV X×Y %g×%g lệch file A %.2f×%.2f" % (ma, float(r[6]), float(r[7]), kt[1], kt[0]))
    return loi


def tam_theo_khung(msp, khung, loi):
    cum = gom_tam(msp)
    kq = {}
    if cum is None:
        return kq
    _, _, hop, dt, vo = cum
    hv, dv = hop[vo], dt[vo]
    ten = ten_tam(msp)
    for k in khung:
        trong = [(t, p) for t, p in ten if k[0] <= p.x <= k[2] and k[1] <= p.y <= k[3]]
        if len(trong) > 1:
            loi.append("File S: Khung_IN tại (%.0f, %.0f) có %d F-name: %s" % (k[0], k[1], len(trong), ", ".join(t for t, _ in trong)))
            continue
        if not trong:
            continue
        t, p = trong[0]
        o = np.where((hv[:, 0] >= k[0]) & (hv[:, 1] >= k[1]) & (hv[:, 2] <= k[2]) & (hv[:, 3] <= k[3]))[0]
        if not len(o):
            loi.append("%s: Khung_IN trong file S tại (%.0f, %.0f) không có hình 0-KAKOU" % (t, k[0], k[1]))
            continue
        chua = o[(hv[o, 0] <= p.x) & (hv[o, 2] >= p.x) & (hv[o, 1] <= p.y) & (hv[o, 3] >= p.y)]
        j = int(chua[np.argmax(dv[chua])]) if len(chua) else int(o[np.argmax(dv[o])])
        kq.setdefault(t, []).append((p, lay_tam(cum, int(vo[j])), ""))
    return kq


def gom_vung(khung):
    if not khung:
        return []
    ke = 2.5 * float(np.median([max(k[2] - k[0], k[3] - k[1]) for k in khung]))
    cha = list(range(len(khung)))

    def goc(i):
        while cha[i] != i:
            i = cha[i]
        return i

    for i, a in enumerate(khung):
        for j in range(i):
            b = khung[j]
            if a[0] - ke <= b[2] and b[0] <= a[2] + ke and a[1] - ke <= b[3] and b[1] <= a[3] + ke:
                cha[goc(i)] = goc(j)
    nhom = {}
    for i in range(len(khung)):
        nhom.setdefault(goc(i), []).append(khung[i])
    return list(nhom.values())


def vung_chinh(khung, ten, can):
    loi, luu_y = [], []
    info = []
    for ks in gom_vung(khung):
        dem = Counter(t for t, p in ten if any(k[0] <= p.x <= k[2] and k[1] <= p.y <= k[3] for k in ks))
        hop = (min(k[0] for k in ks), min(k[1] for k in ks), max(k[2] for k in ks), max(k[3] for k in ks))
        info.append((ks, dem, hop))
    du = [x for x in info if all(x[1][t] == 1 for t in can)]
    ta = lambda h: "(%.0f, %.0f)-(%.0f, %.0f)" % h
    so_cum = 1
    co = [x for x in info if can & set(x[1])]
    if not du and len(co) > 1 and all(sum((x[1] for x in co), Counter())[t] == 1 for t in can):
        hop = tuple(f(x[2][i] for x in co) for i, f in enumerate((min, min, max, max)))
        du, so_cum = [([k for x in co for k in x[0]], None, hop)], len(co)
    if len(du) == 1:
        ks, _, hop = du[0]
        if len(info) > 1:
            nhap = len(info) - so_cum
            luu_y.append("File S: vùng chính %s (%d Khung_IN%s)%s" % (
                ta(hop), len(ks), ", ghép %d cụm cách xa" % so_cum if so_cum > 1 else "", "; bỏ qua %d vùng nháp ngoài vùng chính" % nhap if nhap else ""))
        return ks, hop, loi, luu_y
    if not du:
        gan = max(info, key=lambda x: (len(can & set(x[1])), -sum(x[1].values())), default=None)
        if gan:
            thieu = sorted(can - set(gan[1]))
            trung = sorted(t for t in can if gan[1][t] > 1)
            loi.append("File S: không vùng Khung_IN nào đủ mỗi tấm đúng 1 lần; vùng gần đủ nhất %s thiếu %s, trùng %s — đang so mọi Khung_IN" % (ta(gan[2]), thieu or "-", trung or "-"))
    else:
        luu_y.append("File S: có %d vùng đủ bộ tấm %s — người check chọn vùng chính, đang so mọi Khung_IN" % (len(du), ", ".join(ta(x[2]) for x in du)))
    return khung, None, loi, luu_y


def so_a_s(tam_a, msp_s, can=None):
    khung = khung_in(msp_s)
    loi, luu_y = [], []
    if khung:
        khung, _, loi, luu_y = vung_chinh(khung, ten_tam(msp_s), set(can or tam_a))
    tam_s = tam_theo_khung(msp_s, khung, loi) if khung else gan_ten(msp_s)
    for ma, ban_a in sorted(tam_a.items()):
        ban = tam_s.get(ma, [])
        if not ban:
            loi.append("%s: file S không có tấm này (trong Khung_IN)" % ma)
            continue
        khop, lech = [], []
        for p, (_, ds_s), tt in ban:
            kq = so_hinh(ban_a[0][1][1], ds_s)
            ghi = {"ngoai": "; F-name nằm ngoài hình", "nhieu": "; hình chứa nhiều F-name"}.get(tt, "")
            (lech if kq else khop).append("(%.0f, %.0f%s)%s" % (p.x, p.y, ghi, ": " + kq if kq else ""))
        if not khop:
            loi.append("%s: nét cắt file A khác mọi bản trong file S (%d bản; toạ độ tính từ góc dưới trái tấm): %s" % (ma, len(ban), " | ".join(lech)))
        elif lech:
            luu_y.append("%s: file S có %d bản cùng F-name (có thể là bản nháp): %d khớp A tại %s; %d lệch A tại %s" % (
                ma, len(ban), len(khop), ", ".join(khop), len(lech), ", ".join(x.split(")")[0] + ")" for x in lech)))
    return loi, luu_y


def tach_vung(thu_muc, thu_muc_ra):
    fa, fc, fs = tim_tep(thu_muc)
    if not fs:
        raise SystemExit("Không thấy <mã>-s.dxf trong " + str(thu_muc))
    doc = ezdxf.readfile(fs)
    msp = doc.modelspace()
    _, hop, loi, luu_y = vung_chinh(khung_in(msp), ten_tam(msp), set(doc_csv(fc)))
    for x in loi + luu_y:
        print("  " + x)
    if hop is None:
        raise SystemExit("Không xác định được vùng chính, không tách")
    from ezdxf import bbox
    xoa = []
    for e in msp:
        b = bbox.extents([e])
        if not b.has_data or not (hop[0] <= b.center.x <= hop[2] and hop[1] <= b.center.y <= hop[3]):
            xoa.append(e)
    for e in xoa:
        msp.delete_entity(e)
    ra = Path(thu_muc_ra)
    ra.mkdir(parents=True, exist_ok=True)
    dich = ra / fs.name
    if dich.exists():
        raise SystemExit("Đã có %s, không ghi đè" % dich)
    doc.saveas(dich)
    print("Đã tách vùng chính %s ra %s (xoá %d đối tượng ngoài vùng)" % (hop, dich, len(xoa)))


def so_hai_a(f1, f2):
    m1, m2 = ezdxf.readfile(f1).modelspace(), ezdxf.readfile(f2).modelspace()
    t1, t2 = gan_ten(m1), gan_ten(m2)
    loi = []
    for ma in sorted(set(t1) | set(t2)):
        if ma not in t1 or ma not in t2:
            loi.append("%s: chỉ có trong %s" % (ma, "A1" if ma in t1 else "A2"))
            continue
        kq = so_hinh(t1[ma][0][1][1], t2[ma][0][1][1], "A1", "A2")
        if kq:
            loi.append("%s: nét cắt khác (toạ độ tính từ góc dưới trái tấm): %s" % (ma, kq))
    g1, g2 = gom_fname(m1), gom_fname(m2)
    for ma in sorted(set(g1) & set(g2)):
        for k in "MTQVZ":
            if g1[ma].get(k) != g2[ma].get(k):
                loi.append("%s: F-name %s= khác (A1 %s / A2 %s)" % (ma, k, g1[ma].get(k), g2[ma].get(k)))
    print("A1 = %s\nA2 = %s\n%d / %d tấm" % (f1, f2, len(t1), len(t2)))
    for x in loi:
        print("  ! " + x)
    if not loi:
        print("  Khớp, không có khác biệt")
    return loi


def tu_kiem():
    from ezdxf.math import Vec3
    doc = ezdxf.new()
    m = doc.modelspace()
    m.add_mtext("2-M12タップ 深さ15")
    doc.blocks.new("SYM").add_mtext("M16タップ")
    m.add_mtext("M16×70 押しB")
    assert co_ren_khach([m] + list(doc.blocks)) == {12.0, 16.0}
    a = ezdxf.new().modelspace()
    a.add_circle((0, 0), 8, dxfattribs={"layer": "0-KAKOU"})
    a.add_circle((0, 0), 7.15, dxfattribs={"layer": "0-KAKOU"})
    a.add_circle((0, 0), 5, dxfattribs={"layer": "0-KAKOU"})
    fn = {"X-9": {"_p": Vec3(0, 0, 0)}}
    kq = lo_bang_co_ren(a, fn, {16.0, 12.0})
    assert len(kq) == 1 and "Ø16" in kq[0] and "14.3" in kq[0], kq
    h = ezdxf.new().modelspace()
    net = {"layer": "0-KAKOU"}
    for a, b in (((0, 0), (10, 0)), ((10, 0), (10, 10)), ((0, 10), (0, 0))):
        h.add_line(a, b, dxfattribs=net)
    h.add_spline([(10, 10), (5, 12), (0, 10)], dxfattribs=net)
    h.add_line((2, 5), (8, 5), dxfattribs={**net, "linetype": "DASHED"})
    assert diem_ho(h) == [], diem_ho(h)
    h.add_arc((50, 0), 5, 0, 180, dxfattribs=net)
    assert len(diem_ho(h)) == 2, diem_ho(h)

    def ve_tam(m, x0, y0, d_lo, quay=False, khung=True):
        w, hh = (50, 100) if quay else (100, 50)
        for a, b in (((0, 0), (w, 0)), ((w, 0), (w, hh)), ((w, hh), (0, hh)), ((0, hh), (0, 0))):
            m.add_line((x0 + a[0], y0 + a[1]), (x0 + b[0], y0 + b[1]), dxfattribs=net)
        c = (x0 + 50 - 20, y0 + 20) if quay else (x0 + 20, y0 + 20)
        m.add_circle(c, d_lo / 2, dxfattribs=net)
        m.add_text("N=T-1", dxfattribs={"layer": "2-F-NAME", "insert": (x0 + 25, y0 + 25)})
        if khung:
            m.add_lwpolyline([(x0 - 10, y0 - 10), (x0 + 200, y0 - 10), (x0 + 200, y0 + 200), (x0 - 10, y0 + 200)], close=True, dxfattribs={"layer": "Khung_IN"})

    fa = ezdxf.new().modelspace()
    ve_tam(fa, 0, 0, 5.5, khung=False)
    tam_a = gan_ten(fa)
    assert loi_fname_a(tam_a) == []
    fa2 = ezdxf.new().modelspace()
    ve_tam(fa2, 0, 0, 5.5, khung=False)
    fa2.add_text("N=T-2", dxfattribs={"layer": "2-F-NAME", "insert": (150, 25)})
    fa2.add_text("N=T-3", dxfattribs={"layer": "2-F-NAME", "insert": (60, 30)})
    kq = loi_fname_a(gan_ten(fa2))
    assert len(kq) == 3 and "T-2: F-name trong file A nằm ngoài" in kq[1] and "T-3: hình" in kq[2], kq
    assert kich_thuoc_csv({"T-1": ["T-1", "1", "SS", "1.6", "", "", "100", "50"]}, tam_a) == []
    assert len(kich_thuoc_csv({"T-1": ["T-1", "1", "SS", "1.6", "", "", "100.2", "50"]}, tam_a)) == 1
    def ve_vanh(m, x0, khung=False):
        m.add_circle((x0, 0), 55, dxfattribs=net)
        m.add_circle((x0, 0), 25, dxfattribs=net)
        m.add_text("N=R-1", dxfattribs={"layer": "2-F-NAME", "insert": (x0 + 30, 0)})
        if khung:
            m.add_lwpolyline([(x0 - 60, -60), (x0 + 60, -60), (x0 + 60, 60), (x0 - 60, 60)], close=True, dxfattribs={"layer": "Khung_IN"})

    va = ezdxf.new().modelspace()
    ve_tam(va, 0, 0, 5.5, khung=False)
    ve_vanh(va, 500)
    tam_v = gan_ten(va)
    assert loi_fname_a(tam_v) == [] and kich_thuoc_csv({"R-1": ["R-1", "1", "SS", "3.2", "", "", "110", "110"]}, tam_v) == [], tam_v
    vd = ezdxf.new()
    vs = vd.modelspace()
    ve_tam(vs, 0, 0, 5.5)
    ve_vanh(vs, 400, khung=True)
    assert so_a_s(tam_v, vs) == ([], []), so_a_s(tam_v, vs)
    lo = [e for e in vs.query("CIRCLE") if abs(e.dxf.radius - 25) < 0.01][0]
    vd.blocks.new("LO").add_circle((0, 0), 25)
    vs.delete_entity(lo)
    vs.add_blockref("LO", (400, 0), dxfattribs=net)
    assert so_a_s(tam_v, vs) == ([], []), so_a_s(tam_v, vs)
    fs = ezdxf.new().modelspace()
    ve_tam(fs, 1000, 500, 5.5, quay=True)
    assert so_a_s(tam_a, fs) == ([], []), so_a_s(tam_a, fs)
    ve_tam(fs, 5000, 500, 5.0)
    loi, ly = so_a_s(tam_a, fs)
    assert loi == [] and len(ly) == 2 and "2 vùng đủ" in ly[0] and "1 khớp A tại (1025" in ly[1] and "1 lệch A tại (5025" in ly[1], ly
    ve_tam(fs, 9000, 500, 5.0)
    fs.query("TEXT")[0].dxf.insert = (99999, 99999)
    loi, ly = so_a_s(tam_a, fs)
    assert len(loi) == 1 and "mọi bản" in loi[0] and "(5025, 525)" in loi[0] and "(9025, 525)" in loi[0], loi
    fs5 = ezdxf.new().modelspace()
    ve_tam(fs5, 0, 0, 5.0)
    ve_tam(fs5, 250, 0, 5.0)
    ve_tam(fs5, 9000, 0, 5.5)
    loi, ly = so_a_s(tam_a, fs5)
    assert loi == [] and len(ly) == 1 and "vùng chính (8990, -10)" in ly[0] and "bỏ qua 1 vùng nháp" in ly[0], (loi, ly)
    fs6 = ezdxf.new().modelspace()
    ve_tam(fs6, 0, 0, 5.5)
    ve_tam(fs6, 250, 0, 5.5)
    loi, ly = so_a_s(tam_a, fs6)
    assert "không vùng Khung_IN nào đủ" in loi[0] and "trùng ['T-1']" in loi[0], loi
    kv = [(0, 0, 100, 100), (5000, 0, 5100, 100), (90000, 0, 90100, 100)]
    tv = [("T-1", Vec3(50, 50, 0)), ("T-2", Vec3(5050, 50, 0)), ("X-9", Vec3(90050, 50, 0))]
    ks, hop, loi, ly = vung_chinh(kv, tv, {"T-1", "T-2"})
    assert len(ks) == 2 and hop == (0, 0, 5100, 100) and loi == [] and "ghép 2 cụm" in ly[0] and "bỏ qua 1 vùng nháp" in ly[0], (ks, hop, loi, ly)
    _, hop, loi, _ = vung_chinh(kv, tv[:2] + [("T-1", Vec3(90050, 50, 0))], {"T-1", "T-2"})
    assert hop is None and "không vùng Khung_IN nào đủ" in loi[0], loi
    fs2 = ezdxf.new().modelspace()
    ve_tam(fs2, 0, 0, 5.5, khung=False)
    fs2.add_line((60, 0), (60, 50), dxfattribs=net)
    loi, _ = so_a_s(tam_a, fs2)
    assert len(loi) == 1 and "S có nét" in loi[0], loi
    fs3 = ezdxf.new().modelspace()
    fs3.add_lwpolyline([(-9000, -9000), (9000, -9000), (9000, 9000), (-9000, 9000)], close=True, dxfattribs=net)
    for a, b in (((0, 0), (103, 0)), ((103, 0), (103, 50)), ((103, 50), (0, 50)), ((0, 50), (0, 0))):
        fs3.add_line(a, b, dxfattribs=net)
    fs3.add_circle((20, 20), 2.75, dxfattribs=net)
    fs3.add_text("N=T-1", dxfattribs={"layer": "2-F-NAME", "insert": (25, 25)})
    ve_tam(fs3, 200, 0, 5.5, khung=False)
    loi, ly = so_a_s(tam_a, fs3)
    assert loi == [] and "1 khớp A tại (225" in ly[0] and "1 lệch A tại (25" in ly[0], (loi, ly)
    fs4 = ezdxf.new().modelspace()
    ve_tam(fs4, 0, 0, 5.5)
    for e in fs4.query("TEXT"):
        e.dxf.insert = (150, 150)
    fs4.add_line((20, 120), (60, 120), dxfattribs=net)
    assert so_a_s(tam_a, fs4) == ([], []), so_a_s(tam_a, fs4)
    fs4.add_text("N=T-9", dxfattribs={"layer": "2-F-NAME", "insert": (160, 160)})
    kq, _ = so_a_s(tam_a, fs4)
    assert "có 2 F-name" in kq[0] and "không có tấm" in kq[1], kq
    import tempfile
    with tempfile.TemporaryDirectory() as tm:
        tep = []
        for i, d_lo in enumerate((5.5, 5.0)):
            dd = ezdxf.new()
            ve_tam(dd.modelspace(), 0, 0, d_lo, khung=False)
            tep.append(Path(tm) / ("a%d.dxf" % i))
            dd.saveas(tep[-1])
        kq = so_hai_a(tep[0], tep[0])
        assert kq == [], kq
        kq = so_hai_a(tep[0], tep[1])
        assert len(kq) == 1 and "A1 có nét A2 không có" in kq[0], kq
    print("tự kiểm OK")


def kiem(thu_muc):
    fa, fc, fs = tim_tep(thu_muc)
    doc = ezdxf.readfile(fa)
    msp = doc.modelspace()
    csv_hang = doc_csv(fc)
    fname = gom_fname(msp)
    tam_a = gan_ten(msp)
    loi = loi_fname_a(tam_a) + kich_thuoc_csv(csv_hang, tam_a)
    luu_y = []
    if fs:
        loi_s, luu_y = so_a_s(tam_a, ezdxf.readfile(fs).modelspace(), set(csv_hang))
        loi += loi_s

    for ma, r in csv_hang.items():
        g = fname.get(ma)
        if not g:
            loi.append("CSV có %s nhưng file A không có F-name" % ma)
            continue
        try:
            if float(g.get("Q", "nan")) != float(r[1]):
                loi.append("%s: Q lệch (CSV %s, file A %s)" % (ma, r[1], g.get("Q")))
            if g.get("M") and g["M"].split()[0] != r[2].split()[0]:
                loi.append("%s: vật liệu lệch (CSV %s, file A %s)" % (ma, r[2], g["M"]))
            if g.get("T") and abs(float(g["T"]) - float(r[3])) > 0.01:
                loi.append("%s: độ dày lệch (CSV %s, file A %s)" % (ma, r[3], g["T"]))
        except ValueError:
            loi.append("%s: không đọc được số lượng hoặc độ dày" % ma)
    for ma in fname:
        if ma not in csv_hang:
            loi.append("File A có F-name %s nhưng CSV không có" % ma)

    ngoai = Counter()
    for e in msp:
        if e.dxf.layer not in LAYER_HOP_LE:
            ngoai["layer " + e.dxf.layer] += 1
        if e.dxftype() in LOAI_CAM:
            ngoai[e.dxftype()] += 1
        if e.dxftype() in ("TEXT", "MTEXT") and e.dxf.layer in ("3-KEGAKI", "4-SHT"):
            ngoai["chữ chưa TXTEXP trên " + e.dxf.layer] += 1
    if ngoai:
        loi.append("Đối tượng ngoài quy chuẩn: " + ", ".join("%s ×%d" % kv for kv in ngoai.items()))

    ho = diem_ho(msp)
    if ho:
        loi.append("%d đầu mút nét 0-KAKOU không đóng (hở hoặc chồng), ví dụ %s" % (len(ho), ho[:3]))

    loi_taro, chua_so = kiem_lo_taro(thu_muc, msp, fname)
    loi += loi_taro

    tong_a = sum(float(g.get("Q", 0) or 0) for g in fname.values())
    tong_c = sum(float(r[1]) for r in csv_hang.values() if r[1].replace(".", "").isdigit())
    print("%s | CSV %d dòng, file A %d tấm | tổng Q CSV %g, file A %g" % (fa.name, len(csv_hang), len(fname), tong_c, tong_a))
    for x in loi:
        print("  ! " + x)
    for x in luu_y:
        print("  ~ " + x)
    if chua_so:
        print("  ? " + chua_so)
    if not fs:
        print("  ? chưa so nét cắt A với S: không thấy <mã>-s.dxf")
    if not loi:
        print("  Khớp, không có vấn đề")
    return len(loi)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    logging.getLogger("ezdxf").setLevel(logging.ERROR)
    if len(sys.argv) < 2:
        raise SystemExit("python -I kiem_file_a.py <thư mục chứa <mã>-A.dxf và <mã>.csv> [thư mục khác ...] | --tach-s <thư mục đơn> <thư mục ra> | --so-a <A1.dxf> <A2.dxf> | --test")
    if sys.argv[1] == "--test":
        tu_kiem()
        raise SystemExit
    if sys.argv[1] == "--tach-s":
        tach_vung(sys.argv[2], sys.argv[3])
        raise SystemExit
    if sys.argv[1] == "--so-a":
        raise SystemExit(1 if so_hai_a(Path(sys.argv[2]), Path(sys.argv[3])) else 0)
    for t in sys.argv[1:]:
        kiem(t)
