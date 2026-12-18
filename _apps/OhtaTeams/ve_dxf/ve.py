"""Vẽ bản trải phẳng phòng 4 (OhtaTeams) bằng ezdxf trên môi trường moi-truong-ve.dxf.

    python ve.py --kiem                 → {"python", "ezdxf", "matplotlib"}  (ezdxf thiếu → "ezdxf": null)
    python ve.py --thu-vien DIR [DIR…]  → [{"ten", "nhom", "mo_ta", "tep", "tham_so": [[tên, ý nghĩa, mặc định]], "vi_du", "anh"}]
                                          mẫu biên dạng (thư mục sau đè thư mục trước); anh = <ten>.png hướng dẫn nếu có
    python ve.py --huong-dan MOI_TRUONG DIR → [{"ten", "anh", "loi"}]  vẽ ảnh hướng dẫn <ten>.png cho mọi mẫu trong DIR
    python ve.py --so-do VIEC.json      → [{"bango", "anh", "so_dinh", "loi"}]  ảnh sơ đồ đỉnh (viền + khoét, số đỉnh) mỗi tấm
    python ve.py --cat-anh ANH.json     → [{"ra", "loi"}]  cắt ảnh tấm từ bản vẽ khách (PDF: PyMuPDF; DXF: ezdxf)
    python ve.py VIEC.json              → {"ket_qua": [{"bango", "tep", "anh", "loi", "thieu_dim", "canh_bao"}]}

VIEC.json (OhtaTeams ghi): {"moi_truong": dxf, "thu_muc_ra": dir, "thu_vien": [dir…], "chi_hinh": bỏ F-name + Khung_IN (tuỳ chọn),
  "tam": [{"bango", "bien_dang", "x", "y", "tham_so": {tên: số}, "be_x", "be_y", "doan_x", "doan_y", "ke_gaki": [[x, y] | [x, y, cạnh đáy, hướng mũi °, cao]…], "slit": [[x1, y1, x2, y2]…] (nét 4-SHT), "duong_tam": [[x1, y1, x2, y2]…] (đường tâm khách dim từ đó), "dim_khach": [{"loai", "gia_tri", "tu", "den"}], "fname": [dòng], "ghi_chu": [dòng],
  "goc": [{"dinh", "kieu" C/R, "gia_tri"}], "khoet": [{"kieu", "rong", "cao", "goc_xoay", "r", "dinh", "vi_tri"}], "t_day": số}]}  (xem goc_khoet.py)
Mẫu biên dạng (thu_vien/<nhóm>/<ten>.py — nhóm: tam_don, tam_be, tam_cuon…): MO_TA + ve(nen, t) vẽ viền / đường bẻ / dim riêng của hình; ケガキ, chuỗi dim dưới / phải,
dim tổng (1-XY), F-name, Khung_IN thêm ở đây (them_chung) theo bản chuẩn xưởng.
Tệp đã sửa tay trên CAD (mã băm khác lần ghi trước, nhớ trong .ve_dxf.json) không bị ghi đè: ghi "<bango> (2).dxf".
"""
import hashlib
import importlib.util
import json
import math
import os
import sys
import traceback

DAY = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, DAY)
os.environ.setdefault("OPENBLAS_NUM_THREADS", "1")


def in_json(o):
    sys.stdout.buffer.write(json.dumps(o, ensure_ascii=False).encode("utf-8"))
    sys.stdout.buffer.write(b"\n")


def _fitz():
    try:
        import pymupdf
        return pymupdf
    except ImportError:
        import fitz
        return fitz


def kiem():
    kq = {"python": sys.executable, "ezdxf": None, "matplotlib": False, "pymupdf": False}
    try:
        _fitz()
        kq["pymupdf"] = True
    except ImportError:
        pass
    try:
        import ezdxf
        kq["ezdxf"] = ezdxf.__version__
    except ImportError:
        pass
    try:
        import matplotlib
        kq["matplotlib"] = True
    except ImportError:
        pass
    return kq


def cac_mau(thu_muc):
    """ten → tệp .py, tìm cả thư mục nhóm con (thu_vien/tam_be/be.py…); thư mục sau đè thư mục trước
    (mẫu vẽ thử của đơn đè mẫu chung cùng tên). Tên mẫu là duy nhất trong thư viện — trùng giữa 2 nhóm thì nhóm xếp trước thắng."""
    mau = {}
    for d in thu_muc:
        if d and os.path.isdir(d):
            rieng = {}
            for goc, con, tep in os.walk(d):
                con[:] = sorted(x for x in con if not x.startswith(("_", ".")))
                for f in sorted(tep):
                    if f.endswith(".py") and not f.startswith("_"):
                        rieng.setdefault(f[:-3], os.path.join(goc, f))
            mau.update(rieng)
    return mau


def nhom_mau(tep, thu_muc):
    """Nhóm = tên thư mục con chứa mẫu (tam_don / tam_be / tam_cuon…); mẫu nằm ngay thư mục gốc → ""."""
    cha = os.path.normcase(os.path.abspath(os.path.dirname(tep)))
    return "" if cha in {os.path.normcase(os.path.abspath(d)) for d in thu_muc if d} else os.path.basename(cha)


def nap(tep):
    spec = importlib.util.spec_from_file_location("mau_" + os.path.splitext(os.path.basename(tep))[0], tep)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def ma_bam(tep):
    with open(tep, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def ten_ra(thu_muc, bango, so_tay):
    """<bango>.dxf; đã bị sửa tay (mã băm khác lần ghi trước) → <bango> (2).dxf, (3)…"""
    tep = os.path.join(thu_muc, bango + ".dxf")
    if not os.path.exists(tep) or so_tay.get(bango + ".dxf") == ma_bam(tep):
        return tep
    i = 2
    while True:
        tep = os.path.join(thu_muc, "%s (%d).dxf" % (bango, i))
        if not os.path.exists(tep) or so_tay.get(os.path.basename(tep)) == ma_bam(tep):
            return tep
        i += 1


def tham_so_mau(mod):
    """THAM_SO của mẫu: [(tên, ý nghĩa, mặc định)] — mặc định None = bắt buộc, "tự tính" = chương trình tính (x, y…)."""
    kq = []
    for ts in getattr(mod, "THAM_SO", []) or []:
        ts = list(ts) + [None] * 3
        kq.append((str(ts[0]), str(ts[1] or ""), None if ts[2] is None else str(ts[2])))
    return kq


def anh_huong_dan(moi_truong, thu_muc):
    """Ảnh hướng dẫn mỗi mẫu trong thu_muc → <ten>.png cạnh mẫu: vẽ VI_DU, dim nào bằng số của x / y / tham số thì ghi tên
    (x, y, r1…) thay cho số. Số trong VI_DU phải khác nhau để nhận ra. Trả [{"ten", "anh", "loi"}]."""
    import moi_truong as mt
    from ezdxf.addons.drawing import matplotlib as dm
    kq = []
    for ten, tep in sorted(cac_mau([thu_muc]).items()):
        try:
            mod = nap(tep)
            vd = dict(getattr(mod, "VI_DU", None) or {})
            if not vd:
                raise ValueError("mẫu chưa có VI_DU (số ví dụ)")
            t = {"x": float(vd.get("x", 300)), "y": float(vd.get("y", 100)), "tham_so": dict(vd.get("tham_so") or {})}
            for k in ("be_x", "be_y", "doan_x", "doan_y", "dinh"):
                t[k] = list(vd.get(k, []))
            nen = mt.NenVe(moi_truong)
            nen.dat_ti_le(t["x"], t["y"])
            mod.ve(nen, t)
            x0, y0, x1, y1 = mt.khung_bao(nen)
            them_chung(nen, t, x0, y0, x1, y1, chi_dim=True, tu_dim=bool(getattr(mod, "TU_DIM", False)))
            if hasattr(mod, "ve_sau") and not getattr(mod, "TU_DIM", False):
                mod.ve_sau(nen, t)
            nhan =[(t["x"], "x"), (t["y"], "y")] + [(float(v), k) for k, v in t["tham_so"].items()]
            for e in list(nen.msp.query("DIMENSION")):
                so = float(e.get_measurement())
                chu = next((k for v, k in nhan if abs(v - so) <= 0.01), None)
                if chu:
                    e.dxf.text = chu
                    e.override().render()
            for e in nen.msp.query("MTEXT TEXT"):
                chu_nhan = e.text if e.dxftype() == "MTEXT" else e.dxf.text
                if chu_nhan[:1] == "C":
                    try:
                        so = float(chu_nhan[1:])
                    except ValueError:
                        continue
                    ten_ts = next((k for v, k in nhan if abs(v - so) <= 0.01), None)
                    if ten_ts:
                        if e.dxftype() == "MTEXT":
                            e.text = ten_ts
                        else:
                            e.dxf.text = ten_ts
            anh = os.path.splitext(tep)[0] + ".png"
            dm.qsave(nen.msp, anh, bg="#FFFFFF", size_inches=(6, 4), dpi=110)
            kq.append({"ten": ten, "anh": anh, "loi": None})
        except Exception as ex:
            kq.append({"ten": ten, "anh": None, "loi": "%s: %s" % (type(ex).__name__, ex)})
    return kq


def chuoi(moc, a, b):
    """Mốc trong [a, b] (gồm 2 đầu), sắp xếp, bỏ trùng (< 0.01 mm)."""
    kq = []
    for v in sorted([a, b] + [float(m) for m in moc if a - 0.01 <= float(m) <= b + 0.01]):
        if not kq or v - kq[-1] > 0.01:
            kq.append(v)
    return kq


def doan_gop(moc):
    """Mốc chuỗi dim → [(a, b, chữ)]: từ 3 đoạn bằng nhau liền nhau gộp một dim "100P×5=500" như bản vẽ khách."""
    doan = list(zip(moc, moc[1:]))
    kq, i = [], 0
    while i < len(doan):
        b = doan[i][1] - doan[i][0]
        j = i
        while j + 1 < len(doan) and abs(doan[j + 1][1] - doan[j + 1][0] - b) <= 0.01:
            j += 1
        if j - i >= 2:
            kq.append((doan[i][0], doan[j][1], "%gP×%d=%g" % (b, j - i + 1, round(b * (j - i + 1), 2))))
            i = j + 1
        else:
            kq.append((doan[i][0], doan[i][1], "<>"))
            i += 1
    return kq


assert [c for _, _, c in doan_gop([0, 50, 150, 250, 350, 450, 550, 600])] == ["<>", "100P×5=500", "<>"]
assert [c for _, _, c in doan_gop([0, 100, 140])] == ["<>", "<>"]


def dim_da_ve(nen):
    """(loai, số đo) các dim đã vẽ: ngang / doc / r / phi / goc."""
    kq = []
    for e in nen.msp.query("DIMENSION"):
        kieu = e.dimtype & 7
        try:
            so = float(e.get_measurement())
        except Exception:
            continue
        if kieu == 4:
            kq.append(("r", so))
        elif kieu == 3:
            kq.append(("phi", so))
        elif kieu in (2, 5):
            kq.append(("goc", so))
        else:
            g = float(e.dxf.get("angle", 0)) % 180
            kq.append(("doc" if abs(g - 90) < 1 else "ngang" if g < 1 or g > 179 else "xien", so))
    return kq


TARO_MOI = {"M3": 2.6, "M4": 3.4, "M5": 4.3, "M6": 5.1, "M8": 6.9, "M10": 8.6, "M12": 10.5, "M14": 12.2, "M16": 14.3, "M20": 17.7}


def hai_tam_khoa(px, py, k, goc, tam_nho):
    """Lỗ khoá: điểm (px, py) là tâm khách dim tới (tam_nho: tâm Ø nhỏ, không thì tâm Ø lớn); tâm kia cách k theo hướng goc (độ).
    Trả (tâm lớn, tâm nhỏ)."""
    import math
    q = (px + k * math.cos(math.radians(goc)), py + k * math.sin(math.radians(goc)))
    return (q, (px, py)) if tam_nho else ((px, py), q)


def cung_khoa(them_cung, lon, nho, R, r):
    """Viền hợp 2 vòng tròn (Ø lớn tâm lon bán kính R, Ø nhỏ tâm nho bán kính r) bằng 2 cung; them_cung(tâm, r, đầu, cuối).
    Hai vòng không giao nhau → False (người gọi vẽ 2 vòng riêng)."""
    import math
    k = math.hypot(nho[0] - lon[0], nho[1] - lon[1])
    if not (abs(R - r) < k < R + r):
        return False
    h = math.degrees(math.atan2(nho[1] - lon[1], nho[0] - lon[0]))
    a = math.degrees(math.acos((R * R + k * k - r * r) / (2 * R * k)))
    b = math.degrees(math.acos((r * r + k * k - R * R) / (2 * r * k)))
    them_cung(lon, R, (h + a) % 360, (h - a) % 360)
    them_cung(nho, r, (h + 180 + b) % 360, (h + 180 - b) % 360)
    return True


def ve_lo_khoa(nen, px, py, D, dn, k, goc, tam_nho):
    """Lỗ khoá / 変形孔 (18/11): Ø lớn D + Ø nhỏ dn, hai tâm cách k; (px, py) = tâm khách dim tới — viền cắt = hợp 2 vòng (cung thật 0-KAKOU)."""
    import math
    lon, nho = hai_tam_khoa(px, py, k, goc, tam_nho)
    if not cung_khoa(nen.cung, lon, nho, D / 2.0, dn / 2.0):
        nen.lo_tron(lon[0], lon[1], D)
        nen.lo_tron(nho[0], nho[1], dn)
    R, r = D / 2.0, dn / 2.0
    h = math.atan2(nho[1] - lon[1], nho[0] - lon[0])
    ux, uy, vx, vy = math.cos(h), math.sin(h), -math.sin(h), math.cos(h)
    nen.msp.add_line((lon[0] - ux * (R + 1.6), lon[1] - uy * (R + 1.6)), (nho[0] + ux * (r + 1.6), nho[1] + uy * (r + 1.6)), dxfattribs={"layer": "1-SUNPOU"})
    for c, rr in ((lon, R), (nho, r)):
        nen.msp.add_line((c[0] - vx * (rr + 1.6), c[1] - vy * (rr + 1.6)), (c[0] + vx * (rr + 1.6), c[1] + vy * (rr + 1.6)), dxfattribs={"layer": "1-SUNPOU"})


def ve_chi_tiet_khoa(nen, ten, D, dn, k, goc, tam_nho, tam, ref, khung):
    """Hình chi tiết lỗ khoá như hình A của khách (18/11): phóng TL lần tại `tam` (ngoài tấm, 1-SUNPOU nét liền — không cắt): viền lỗ,
    đường tâm, nét mép tấm gần nhất + dim "mép tấm → tâm khách dim tới" và "tâm → tâm kia" (khách: 10 | 6), nhãn Ø lớn / Ø nhỏ, chữ "A (5:1)".
    Trên tấm: khoanh lỗ tham chiếu `ref` + chữ ten. khung = (x0, y0, x1, y1) của tấm."""
    import math
    import moi_truong as mt
    s = nen.ti_le
    TL = max(1, int(round(60.0 * s / D)))
    R, r = D / 2.0, dn / 2.0
    lien = {"layer": mt.LOP_DIM, "linetype": "Continuous"}
    lon0, nho0 = hai_tam_khoa(ref[0], ref[1], k, goc, tam_nho)
    goc_x, goc_y = ref

    def P(p):
        return (tam[0] + (p[0] - goc_x) * TL, tam[1] + (p[1] - goc_y) * TL)
    lon, nho = P(lon0), P(nho0)
    if not cung_khoa(lambda c, rr, a0, a1: nen.msp.add_arc(c, rr, a0, a1, dxfattribs=lien), lon, nho, R * TL, r * TL):
        nen.msp.add_circle(lon, R * TL, dxfattribs=lien)
        nen.msp.add_circle(nho, r * TL, dxfattribs=lien)
    h = math.atan2(nho[1] - lon[1], nho[0] - lon[0])
    ux, uy = math.cos(h), math.sin(h)
    vx, vy = -uy, ux
    nen.duong_tam((lon[0] - ux * (R * TL + 8), lon[1] - uy * (R * TL + 8)), (nho[0] + ux * (r * TL + 8), nho[1] + uy * (r * TL + 8)))
    for c, rr in ((lon, R * TL), (nho, r * TL)):
        nen.duong_tam((c[0] - vx * (rr + 8), c[1] - vy * (rr + 8)), (c[0] + vx * (rr + 8), c[1] + vy * (rr + 8)))
    top = max(lon[1] + R * TL, nho[1] + r * TL)
    nen.chu(tam[0] - 20 * s, top + 45 * s, "%s (%d:1)" % (ten, TL))
    nen.leader([(lon[0] + R * TL * 0.7, lon[1] + R * TL * 0.7), (lon[0] + R * TL + 20 * s, top + 15 * s), (lon[0] + R * TL + 21 * s, top + 15 * s)], "Ø%g" % D)
    nen.leader([(nho[0] - r * TL * 0.7, nho[1] + r * TL * 0.7), (nho[0] - r * TL - 25 * s, top + 15 * s), (nho[0] - r * TL - 45 * s, top + 15 * s)], "Ø%g" % dn)
    x0, y0, x1, y1 = khung
    g = round(math.degrees(h)) % 360
    if g in (0, 180):
        mep = x0 if abs(ref[0] - x0) <= abs(x1 - ref[0]) else x1
        mepP = P((mep, ref[1]))[0]
        yd = min(lon[1] - R * TL, nho[1] - r * TL) - 25 * s
        nen.msp.add_line((mepP, tam[1] - R * TL - 15 * s), (mepP, tam[1] + R * TL + 15 * s), dxfattribs=lien)
        moc = sorted([(mepP, None), (tam[0], None), (P(lon0 if tam_nho else nho0)[0], None)])
        for (a_, _), (b_, _) in zip(moc, moc[1:]):
            if b_ - a_ > 0.01:
                nen.dim_ngang(a_, b_, tam[1], yd, chu="%g" % round((b_ - a_) / TL, 2))
    elif g in (90, 270):
        mep = y0 if abs(ref[1] - y0) <= abs(y1 - ref[1]) else y1
        mepP = P((ref[0], mep))[1]
        xd = max(lon[0] + R * TL, nho[0] + r * TL) + 25 * s
        nen.msp.add_line((tam[0] - R * TL - 15 * s, mepP), (tam[0] + R * TL + 15 * s, mepP), dxfattribs=lien)
        moc = sorted([mepP, tam[1], P(lon0 if tam_nho else nho0)[1]])
        for a_, b_ in zip(moc, moc[1:]):
            if b_ - a_ > 0.01:
                nen.dim_doc(a_, b_, tam[0], xd, chu="%g" % round((b_ - a_) / TL, 2))
    nen.msp.add_circle(ref, D * 1.6, dxfattribs=lien)
    nen.chu(ref[0] - D * 1.6 - 18 * s, ref[1] + 4 * s, ten)


assert hai_tam_khoa(10, 230, 6, 0, True) == ((16.0, 230.0), (10, 230))


def huong_khoa(g):
    """Hướng từ tâm khách dim tới sang tâm kia (độ); thiếu → Ø nhỏ bên trái Ø lớn (0 khi điểm là tâm nhỏ, 180 khi là tâm lớn)."""
    if g.get("goc") not in (None, ""):
        return float(g["goc"])
    return 180.0 if g.get("tam") == "lon" else 0.0


def ve_lo(nen, t, y1, nhan_dau, le=None, y_nhan_duoi=None):
    """Lỗ (12/11, phần chung mọi mẫu): mỗi nhóm lỗ của bảng tấm {d, so_luong, taro, sara, d_sara, loai tron / dai, rong, dai, goc,
    vi_tri: [{x, y}]} — tâm trên hình trải phẳng, gốc trái dưới. Lỗ tròn: CIRCLE 0-KAKOU (taro: Ø mồi theo bảng TMT); lỗ dài:
    2 cạnh + 2 cung thật. Mỗi nhóm một leader nhãn "n-Ø10" / "n-M6" / "n-皿Ø6.6 (Ø12)" / "n-10×20";
    nhóm chỉ MỘT lỗ tròn thường → dim đường kính Ø thay leader (bản chuẩn 130996-3). Lỗ khoá (loai khoa: d + d_nho lệch, MỌI lỗ cùng hướng goc
    như hình chi tiết của khách, mặc định 180 = Ø nhỏ bên trái) — ve_lo_khoa + hình chi tiết A, B… bên trái tấm (ve_chi_tiet_khoa). y_nhan_duoi: dim đặt phía trên (theo khách) → nhãn leader xuống dưới tấm, từ cao độ này.
    Trả (tâm x, tâm y cho chuỗi dim, [Ø đã ghi nhãn], [báo thiếu])."""
    import math
    import moi_truong as mt
    bx0, by0, bx1, by1 = mt.khung_bao(nen)
    xs, ys, phi, thieu = [], [], [], []
    k = nhan_dau
    so_chi_tiet = 0
    for g in t.get("lo", []) or []:
        if not isinstance(g, dict):
            continue
        d = float(g.get("d") or 0)
        taro = str(g.get("taro") or "").strip().upper()
        co = "M" + taro.lstrip("M").split("X")[0].split("×")[0].split("-")[0].strip() if taro else ""
        dai = str(g.get("loai") or "") == "dai" and float(g.get("dai") or 0) > float(g.get("rong") or 0) > 0
        pts = [(float(p["x"]), float(p["y"])) for p in (g.get("vi_tri") or []) if isinstance(p, dict) and p.get("x") is not None and p.get("y") is not None]
        khoa = str(g.get("loai") or "") == "khoa" and d > 0 and float(g.get("d_nho") or 0) > 0 and float(g.get("lech") or 0) > 0
        if dai:
            nhan = "%g×%g" % (float(g["rong"]), float(g["dai"]))
        elif khoa:
            nhan = "変形孔 Ø%g+Ø%g" % (d, float(g["d_nho"]))
        elif taro:
            nhan = co
        elif g.get("sara"):
            nhan = "皿Ø%g" % d + (" (Ø%g)" % float(g["d_sara"]) if g.get("d_sara") else "")
        else:
            nhan = "Ø%g" % d
        if not pts:
            thieu.append("lỗ %s ×%g: chưa có vị trí — nhập ở ✎ Sửa thông số → Lỗ" % (nhan, float(g.get("so_luong") or 1)))
            continue
        for px, py in pts:
            if dai:
                w, l, goc = float(g["rong"]), float(g["dai"]), math.radians(float(g.get("goc") or 0))
                r, nua = w / 2.0, (l - w) / 2.0
                ux, uy = math.cos(goc), math.sin(goc)
                vx, vy = -uy, ux
                a1, a2 = (px - ux * nua, py - uy * nua), (px + ux * nua, py + uy * nua)
                nen.duong((a1[0] + vx * r, a1[1] + vy * r), (a2[0] + vx * r, a2[1] + vy * r))
                nen.duong((a1[0] - vx * r, a1[1] - vy * r), (a2[0] - vx * r, a2[1] - vy * r))
                gd = math.degrees(goc)
                nen.cung(a2, r, gd - 90, gd + 90)
                nen.cung(a1, r, gd + 90, gd + 270)
                nen.dau_tam(px, py, (l / 2.0 + 1.6) if abs(math.sin(goc)) < 0.5 else (w / 2.0 + 1.6), (w / 2.0 + 1.6) if abs(math.sin(goc)) < 0.5 else (l / 2.0 + 1.6))
            elif khoa:
                ve_lo_khoa(nen, px, py, d, float(g["d_nho"]), float(g["lech"]), huong_khoa(g), g.get("tam") != "lon")
            else:
                dv = TARO_MOI.get(co, d) if taro else d
                if dv <= 0:
                    thieu.append("lỗ %s: chưa có Ø" % nhan)
                    break
                nen.lo_tron(px, py, dv)
                nen.dau_tam(px, py, dv / 2.0 + 1.6)
            xs.append(px)
            ys.append(py)
        if taro and co not in TARO_MOI:
            thieu.append("taro %s: ngoài bảng Ø mồi TMT — vẽ theo Ø %g, kiểm lại" % (co, d))
        if not taro and not dai and d > 0:
            phi.append(d)
        if khoa:
            phi.append(float(g["d_nho"]))
            ref = min(pts, key=lambda p: (p[0], abs(p[1] - (by0 + by1) / 2.0)))
            ve_chi_tiet_khoa(nen, "ABCDEFGH"[so_chi_tiet % 8], d, float(g["d_nho"]), float(g["lech"]), huong_khoa(g), g.get("tam") != "lon",
                             (bx0 - 140.0 * nen.ti_le, (by0 + by1) / 2.0 - so_chi_tiet * 160.0 * nen.ti_le), ref, (bx0, by0, bx1, by1))
            so_chi_tiet += 1
        if g.get("noi_tam"):
            tam_noi = [hai_tam_khoa(px, py, float(g["lech"]), huong_khoa(g), g.get("tam") != "lon")[0] for px, py in pts] if khoa else pts
            for cot in (0, 1):
                for v in (min(p[cot] for p in tam_noi), max(p[cot] for p in tam_noi)):
                    hang = sorted(p[1 - cot] for p in tam_noi if abs(p[cot] - v) <= 0.5)
                    if len(hang) >= 2:
                        a_, b_ = ((hang[0], v), (hang[-1], v)) if cot else ((v, hang[0]), (v, hang[-1]))
                        nen.duong_tam(a_, b_)
        thuong = not taro and not dai and not khoa and not g.get("sara") and d > 0
        if len(pts) == 1 and thuong:
            nen.dim_phi(pts[0][0], pts[0][1], d, le=le or 80.0)
            continue
        if thuong:
            gx, gy = min(pts, key=lambda p: (p[0] - p[1], p[0]))
            nen.dim_phi(gx, gy, d, goc=-45.0, le=(le or 80.0) / 2.0, chu="%d-<>" % len(pts), chu_ngang=True)
            continue
        s_ = nen.ti_le
        yn = y1 + (53 + k * 26) * s_ if y_nhan_duoi is None else y_nhan_duoi - (53 + k * 26) * s_
        gx, gy = min(pts, key=lambda p: (abs(p[1] - yn), p[0]))
        if khoa:
            (cx_, cy_), ban_kinh = hai_tam_khoa(gx, gy, float(g["lech"]), huong_khoa(g), g.get("tam") != "lon")[0], d / 2.0
        else:
            cx_, cy_, ban_kinh = gx, gy, (float(g["rong"]) / 2.0 if dai else (TARO_MOI.get(co, d) if taro else d) / 2.0)
        ex, ey = gx + 23 * s_ - cx_, yn - cy_
        dd = math.hypot(ex, ey) or 1.0
        nen.leader([(cx_ + ex / dd * ban_kinh, cy_ + ey / dd * ban_kinh), (gx + 23 * s_, yn), (gx + 24 * s_, yn)], "%d-%s" % (len(pts), nhan))
        k += 1
    return xs, ys, phi, thieu


def lech_tam_r(msp, d, sai=0.05):
    """dim_khach R có khai tâm (tu, den): cung cùng R gần nhất phải có tâm cách đó ≤ sai (131654-1: 65 tới tâm R27.5, vẽ tới góc)."""
    import moi_truong as mt
    if d.get("loai") != "r" or not (d.get("tu") or d.get("den")):
        return None
    so, tu, den = float(d.get("gia_tri", 0) or 0), float(d.get("tu") or 0), float(d.get("den") or 0)
    kc = sorted((((e.dxf.center.x - tu) ** 2 + (e.dxf.center.y - den) ** 2) ** 0.5, e.dxf.center.x, e.dxf.center.y)
                for e in msp.query('ARC[layer=="%s"]' % mt.LOP_CAT) if abs(float(e.dxf.radius) - so) <= 0.05)
    if kc and kc[0][0] > sai:
        return "R%g tâm lệch %.2f: khách (%g, %g), vẽ (%.2f, %.2f) — kiểm dim tới tâm cung" % (so, kc[0][0], tu, den, kc[0][1], kc[0][2])
    return None


def _thu_lech_tam_r():
    import ezdxf
    import moi_truong as mt
    msp = ezdxf.new().modelspace()
    msp.add_arc((87.3663, 16), 27.5, 144.42, 215.58, dxfattribs={"layer": mt.LOP_CAT})
    d = {"loai": "r", "gia_tri": 27.5, "tu": 65, "den": 16}
    assert "tâm lệch 22.37" in lech_tam_r(msp, d)
    msp.add_arc((65, 16), 27.5, 144.42, 215.58, dxfattribs={"layer": mt.LOP_CAT})
    assert lech_tam_r(msp, d) is None
    assert lech_tam_r(msp, {"loai": "r", "gia_tri": 27.5}) is None


def du_dim_khach(nen, t,x0, y0, x1, y1, hang_x, hang_y, lo_phi=(), co_them=(), le=None, buoc=None, tren=False, hinh=None):
    """Quy tắc 12/11: bản vẽ phải có ĐỦ kích thước khách (dim_khach). So với dim đã vẽ (kể cả dim tổng sắp vẽ);
    thiếu dim ngang / dọc → thêm một hàng dim (dưới / phải, sau chuỗi dim); thiếu R có tâm → dim R; còn lại báo thiếu.
    co_them = [(loai, số)] đã thể hiện bằng nhãn (C / R góc, rộng × dài lỗ dài, bước P của chuỗi gộp) — coi là đủ.
    25/11: chân dim phải chạm đối tượng (chan_dim, sai số 0.05) — không chạm thì báo thiếu, không vẽ; dim xiên / góc theo "diem".
    Trả (số hàng ngang, số hàng dọc đã dùng, [mô tả dim thiếu])."""
    import chan_dim
    import moi_truong as mt
    hinh = chan_dim.hinh_tu_nen(nen) if hinh is None else hinh
    le, buoc = le or mt.LE_DIM, buoc or mt.BUOC_DIM
    co = dim_da_ve(nen) + [("ngang", x1 - x0), ("doc", y1 - y0)] + [("phi", d) for d in lo_phi] + list(co_them)
    thieu, so_pcd = [], 0
    for d in t.get("dim_khach", []):
        loai, so = d.get("loai", ""), float(d.get("gia_tri", 0) or 0)
        loi_tam = lech_tam_r(nen.msp, d)
        if loi_tam:
            thieu.append(loi_tam)
        if so <= 0 or any(l == loai and abs(m - so) <= 0.05 for l, m in co):
            continue
        tu, den = float(d.get("tu", 0) or 0), float(d.get("den", 0) or 0)
        a, b = min(tu, den), max(tu, den)
        if loai == "ngang" and abs((b - a) - so) <= 0.5 and x0 - 0.01 <= a and b <= x1 + 0.01:
            yd = (y1 + le + hang_x * buoc) if tren else (y0 - le - hang_x * buoc)
            ya, yb = chan_dim.chan(hinh, "x", a, yd), chan_dim.chan(hinh, "x", b, yd)
            if ya is None or yb is None:
                thieu.append("%g (ngang %g → %g): chân dim không chạm hình" % (so, a, b))
                continue
            nen.dim_ngang(a, b, ya, yd, y_a=ya, y_b=yb)
            hang_x += 1
        elif loai == "doc" and abs((b - a) - so) <= 0.5 and y0 - 0.01 <= a and b <= y1 + 0.01:
            xd = x1 + le + hang_y * buoc
            xa, xb = chan_dim.chan(hinh, "y", a, xd), chan_dim.chan(hinh, "y", b, xd)
            if xa is None or xb is None:
                thieu.append("%g (dọc %g → %g): chân dim không chạm hình" % (so, a, b))
                continue
            nen.dim_doc(a, b, xa, xd, x_a=xa, x_b=xb)
            hang_y += 1
        elif loai == "pcd":
            # PCD: vòng chia qua tâm nhóm lỗ; tu / den = tâm (bỏ trống = tâm khung bao tấm)
            nen.vong_pcd(tu if (tu or den) else (x0 + x1) / 2.0, den if (tu or den) else (y0 + y1) / 2.0, so, goc=270.0 if so_pcd % 2 else 90.0, le=le / 2.0)
            so_pcd += 1  # PCD thứ hai xuống dưới, không chồng chữ PCD đầu (đơn 131883-3)
        elif loai in ("xien", "goc"):
            loi = ve_dim_diem(nen, hinh, loai, so, d.get("diem"), (x0, y0, x1, y1), le)
            if loi:
                thieu.append(loi)
                continue
        elif loai == "r":
            cung = [e for e in nen.msp.query('ARC[layer=="%s"]' % mt.LOP_CAT) if abs(float(e.dxf.radius) - so) <= 0.05]
            if tu or den:
                cung.sort(key=lambda e: (e.dxf.center.x - tu) ** 2 + (e.dxf.center.y - den) ** 2)
            if not cung:
                thieu.append("R%g lệch — bản vẽ không có cung R%g (kiểm thông số mẫu)" % (so, so))
                continue
            c, g0 = cung[0].dxf.center, cung[0].dxf.start_angle
            quet = (cung[0].dxf.end_angle - g0) % 360
            goc = next((g for g in (45, 225, 135, 315) if 1 < (g - g0) % 360 < quet - 1), g0 + quet / 2.0)
            d2 = nen.msp.add_radius_dim(center=(c.x, c.y), radius=so, angle=goc, dimstyle=nen.kieu_dim, override=nen.ov(), dxfattribs={"layer": mt.LOP_DIM})
            d2.render()
        else:
            thieu.append(("R" if loai == "r" else "Ø" if loai == "phi" else "") + ("%g" % so) + ("°" if loai == "goc" else "") + " (" + loai + ")")
            continue
        co.append((loai, so))
    return hang_x, hang_y, thieu


def ve_dim_diem(nen, hinh, loai, so, diem, khung, le):
    """Dim khách xiên (diem = [p1, p2]) / góc (diem = [điểm cạnh 1, đỉnh, điểm cạnh 2]): mọi điểm phải nằm trên hình
    (chan_dim.tren_hinh, 0.05); số đo lệch số khách ghi (xiên > 0.5 mm, góc > 0.5°) → không vẽ. Trả None = đã vẽ, chữ = lý do thiếu."""
    import chan_dim
    import math
    ten = ("%g" % so) + ("°" if loai == "goc" else "") + " (" + loai + ")"
    can = 2 if loai == "xien" else 3
    try:
        pts = [(float(p[0]), float(p[1])) for p in (diem or [])][:can]
    except (TypeError, ValueError, IndexError):
        pts = []
    if len(pts) < can:
        return ten + ": chưa có điểm (dim_khach.diem)"
    if not all(chan_dim.tren_hinh(hinh, p) for p in pts):
        return ten + ": chân dim không chạm hình"
    cx, cy = (khung[0] + khung[2]) / 2.0, (khung[1] + khung[3]) / 2.0
    if loai == "xien":
        (ax, ay), (bx, by) = pts
        dai = math.hypot(bx - ax, by - ay)
        if dai < 0.01 or abs(dai - so) > 0.5:
            return ten + ": hai điểm cách %g, khác số khách" % round(dai, 2)
        nx, ny = -(by - ay) / dai, (bx - ax) / dai
        mx, my = (ax + bx) / 2.0, (ay + by) / 2.0
        if nx * (mx - cx) + ny * (my - cy) < 0:
            nx, ny = -nx, -ny
        nen.dim_xien((ax, ay), (bx, by), (mx + nx * le * 0.5, my + ny * le * 0.5))
        return None
    p1, c, p2 = pts
    g1, g2 = math.atan2(p1[1] - c[1], p1[0] - c[0]), math.atan2(p2[1] - c[1], p2[0] - c[0])
    goc = math.degrees(abs((g2 - g1 + math.pi) % (2 * math.pi) - math.pi))
    if abs(goc - so) > 0.5:
        return ten + ": góc giữa 3 điểm là %g°, khác số khách" % round(goc, 2)
    r = 0.6 * min(math.hypot(p1[0] - c[0], p1[1] - c[1]), math.hypot(p2[0] - c[0], p2[1] - c[1]))
    gb = g1 + ((g2 - g1 + math.pi) % (2 * math.pi) - math.pi) / 2.0
    if (g2 - g1) % (2 * math.pi) > math.pi:
        p1, p2 = p2, p1
    nen.dim_goc(c, p1, p2, (c[0] + r * math.cos(gb), c[1] + r * math.sin(gb)))
    return None


def chuoi_khach(t, loai, a0, a1):
    """Dim ngang / doc của khách (bỏ dim tổng a0 → a1) → các chuỗi mốc nối liền (đầu đoạn sau = cuối đoạn trước), như khách dim từng nhóm.
    Chuỗi ngắn trước (sát tấm), dài sau (ngoài, sát dim tổng) — như bản khách 18/11.
    tai = toạ độ đường dim khách đặt (ngang: y, doc: x; có thể nằm TRONG hình) — đoạn cùng chuỗi phải cùng tai (±5). Trả [(mốc, tai | None)]."""
    doan = set()
    for d in t.get("dim_khach", []) or []:
        if not isinstance(d, dict) or str(d.get("loai") or "") != loai:
            continue
        a, b = sorted((float(d.get("tu") or 0), float(d.get("den") or 0)))
        if b - a <= 0.01 or (abs(a - a0) <= 0.5 and abs(b - a1) <= 0.5) or a < a0 - 0.5 or b > a1 + 0.5:
            continue
        tai = d.get("tai")
        doan.add((round(a, 3), round(b, 3), None if tai in (None, "") else round(float(tai), 1)))
    ds = []
    for a, b, tai in sorted(doan, key=lambda x: (x[0], x[1], -1e9 if x[2] is None else x[2])):
        c = next((c for c in ds if abs(c[0][-1] - a) <= 0.5 and ((c[1] is None and tai is None) or (c[1] is not None and tai is not None and abs(c[1] - tai) <= 5))), None)
        if c:
            c[0].append(b)
        else:
            ds.append([[a, b], tai])
    return [(c, tai) for c, tai in sorted(ds, key=lambda c: (c[0][-1] - c[0][0], c[0][0]))]


assert chuoi_khach({"dim_khach": [{"loai": "ngang", "tu": 0, "den": 635}, {"loai": "ngang", "tu": 0, "den": 10}, {"loai": "ngang", "tu": 10, "den": 160},
                                  {"loai": "ngang", "tu": 0, "den": 190, "tai": 20}, {"loai": "ngang", "tu": 190, "den": 310, "tai": 22}, {"loai": "doc", "tu": 0, "den": 9}]},
                   "ngang", 0, 635) == [([0, 10, 160], None), ([0, 190, 310], 20)]


from moi_truong import NGAN_DIM, chu_ngoai  # noqa: E402


def them_chung(nen, t, x0, y0, x1, y1, chi_dim=False, nhan_goc=(), tu_dim=False):
    """Phần chung mọi tấm theo bản chuẩn xưởng (12/11): ケガキ + leader, chuỗi dim chi tiết dưới / phải (1-SUNPOU),
    dim tổng X dưới cùng + Y bên phải (1-XY), F-name dưới hoặc phải tấm (bên nào Khung_IN nhỏ hơn), Khung_IN tỉ lệ khổ A ngang.
    Bản chuẩn 130996-3: khoảng dim theo cỡ tấm, gióng dim kéo từ tâm lỗ, chuỗi chỉ 1 mốc giữa thì dim mép → mốc (đoạn còn lại = tổng − đoạn đầu).
    18/11: khách có dim vị trí (dim_khach ngang / doc) → vẽ ĐÚNG các chuỗi đó, mỗi chuỗi một hàng (ngang ở TRÊN, dọc ở PHẢI như bản khách),
    không tự dựng chuỗi; chỉ thêm dim tổng (1-XY, ngoài cùng); nhãn leader xuống dưới tấm; đường tâm (CENTER) qua tâm tấm.
    Không có dim khách → tự dựng chuỗi từ mốc (dưới / phải) như trước.
    chi_dim: bỏ F-name + khung (ảnh hướng dẫn). tu_dim: mẫu (TU_DIM, vd cuon) tự vẽ đủ dim → chỉ F-name + Khung_IN."""
    import moi_truong as mt
    if tu_dim:
        thieu = ["mẫu '%s' chưa vẽ %s — thêm tay trên CAD" % (t.get("bien_dang"), k) for k in ("lo", "ke_gaki", "slit") if t.get(k) and k not in (t.get("_mau_da_ve") or ())]
        if not chi_dim:
            dat_fname_khung(nen, t, x0, y1, cx=(x0 + x1) / 2.0)
        return thieu
    le, buoc = mt.khoang_dim_nen(x1 - x0, y1 - y0, nen.ti_le)
    ck_x, ck_y = chuoi_khach(t, "ngang", x0, x1), chuoi_khach(t, "doc", y0, y1)
    tren = bool(ck_x or ck_y)
    import chan_dim
    vien = chan_dim.hinh_tu_nen(nen)
    kg = sorted((mt.ke_gaki_so(k) for k in t.get("ke_gaki", [])), key=lambda k: k[0])
    for kx, ky, canh, huong, cao in kg:
        bo_day = canh > 0 and all(chan_dim.tren_hinh(vien, p) for p in mt.dinh_tam_giac(kx, ky, canh, huong, cao)[1:])
        nen.ke_gaki(kx, ky, canh, huong, cao, bo_day)
    sl = [[float(v) for v in s[:4]] for s in (t.get("slit") or []) if isinstance(s, (list, tuple)) and len(s) >= 4]
    for s in sl:
        nen.slit((s[0], s[1]), (s[2], s[3]))
    for d in t.get("duong_tam") or []:
        if isinstance(d, (list, tuple)) and len(d) >= 4:
            nen.duong_tam_khach_ve((float(d[0]), float(d[1])), (float(d[2]), float(d[3])))
    y_duoi = y0 - 10.0 * nen.ti_le if tren else None
    if sl:
        mx, my = (sl[0][0] + sl[0][2]) / 2.0, (sl[0][1] + sl[0][3]) / 2.0
        xk, yk = x0 - 25 * nen.ti_le, my - 40 * nen.ti_le
        nen.leader([(mx, my), (xk, yk), (xk - 1, yk)], "スリット" if len(sl) == 1 else "%d-スリット" % len(sl))
    if kg:
        gx, gy = kg[len(kg) // 2][:2]
        yk = y1 + 53 * nen.ti_le if not tren else y_duoi - 53 * nen.ti_le
        nen.leader([(gx, gy), (gx + 23 * nen.ti_le, yk), (gx + 24 * nen.ti_le, yk)], "%d-ケガキ" % len(kg))
    lo_x, lo_y, lo_phi, thieu_lo = ve_lo(nen, t, y1, 1 if kg else 0, le, y_duoi)
    hinh = chan_dim.hinh_tu_nen(nen)
    bo = []

    def chan2(truc, a, b, duong):
        ca, cb = chan_dim.chan(hinh, truc, a, duong), chan_dim.chan(hinh, truc, b, duong)
        if ca is None or cb is None:
            bo.append("%g (%s %g → %g): chân dim không chạm hình" % (round(b - a, 2), "ngang" if truc == "x" else "dọc", a, b))
        return ca, cb
    hang_x = hang_y = 0
    if tren:
        dx = [x for c, _ in ck_x for x in doan_gop(c)]
        dy = [x for c, _ in ck_y for x in doan_gop(c)]
        tren_max, phai_max = y1, x1
        for c, tai in ck_x:
            yd = tai if tai is not None else y1 + le + hang_x * buoc
            yb = min(max(yd, y0), y1)
            dg = doan_gop(c)
            for i, (a, b, chu) in enumerate(dg):
                ya, yb2 = chan2("x", a, b, yd)
                if ya is None or yb2 is None:
                    continue
                nen.dim_ngang(a, b, yb, yd, chu=chu, y_a=ya, y_b=yb2, vi_tri_chu=chu_ngoai(i, len(dg), a, b, yd, 0, nen.ti_le))
            hang_x += tai is None
            tren_max = max(tren_max, yd)
        for c, tai in ck_y:
            xd = tai if tai is not None else x1 + le + hang_y * buoc
            xb = min(max(xd, x0), x1)
            dg = doan_gop(c)
            for i, (a, b, chu) in enumerate(dg):
                xa, xb2 = chan2("y", a, b, xd)
                if xa is None or xb2 is None:
                    continue
                nen.dim_doc(a, b, xb, xd, chu=chu, x_a=xa, x_b=xb2, vi_tri_chu=chu_ngoai(i, len(dg), a, b, xd, 1, nen.ti_le))
            hang_y += tai is None
            phai_max = max(phai_max, xd)
        cx, cy, ra = (x0 + x1) / 2.0, (y0 + y1) / 2.0, 10.0
        if any(abs(m - cx) <= 0.5 for c, _ in ck_x for m in c[1:-1]):
            nen.duong_tam((cx, y0 - ra), (cx, y1 + ra))
        if any(abs(m - cy) <= 0.5 for c, _ in ck_y for m in c[1:-1]):
            nen.duong_tam((x0 - ra, cy), (x1 + ra, cy))
    elif any(d.get("loai") == "pcd" for d in t.get("dim_khach", []) or []):
        dx = dy = []   # khách cho PCD: không tự dựng chuỗi dim toạ độ lỗ (người check xoá hết, đơn 131303-1)
    else:
        be_x, be_y = ([], []) if getattr(nen, "dim_be_rieng", False) else (list(t.get("be_x", [])), list(t.get("be_y", [])))
        mx = chuoi(be_x + [k[0] for k in kg] + nen.moc_x + lo_x, x0, x1)
        my = chuoi(be_y + nen.moc_y + lo_y, y0, y1)
        mx = [m for m in mx if chan_dim.chan(hinh, "x", m, y0 - le) is not None]
        my = [m for m in my if chan_dim.chan(hinh, "y", m, x1 + le) is not None]
        dx, dy = doan_gop(mx) if len(mx) > 2 else [], doan_gop(my) if len(my) > 2 else []
        dx, dy = dx[:1] if len(dx) == 2 else dx, dy[:1] if len(dy) == 2 else dy
        for i in range(0, len(dx), mt.MOC_TOI_DA):
            hang = dx[i:i + mt.MOC_TOI_DA]
            for j, (a, b, chu) in enumerate(hang):
                yd = y0 - le - hang_x * buoc
                ya, yb2 = chan2("x", a, b, yd)
                if ya is not None and yb2 is not None:
                    nen.dim_ngang(a, b, y0, yd, chu=chu, y_a=ya, y_b=yb2, vi_tri_chu=chu_ngoai(j, len(hang), a, b, yd, 0, nen.ti_le))
            hang_x += 1
        for i in range(0, len(dy), mt.MOC_TOI_DA):
            hang = dy[i:i + mt.MOC_TOI_DA]
            for j, (a, b, chu) in enumerate(hang):
                xd = x1 + le + hang_y * buoc
                xa, xb2 = chan2("y", a, b, xd)
                if xa is not None and xb2 is not None:
                    nen.dim_doc(a, b, x1, xd, chu=chu, x_a=xa, x_b=xb2, vi_tri_chu=chu_ngoai(j, len(hang), a, b, xd, 1, nen.ti_le))
            hang_y += 1
    co_them = [(l, v) for k, v in nhan_goc for l in (("r",) if k == "R" else ("ngang", "doc"))]
    for g in t.get("lo", []) or []:
        if isinstance(g, dict) and str(g.get("loai") or "") == "dai":
            co_them += [(l, float(g.get(k) or 0)) for k in ("rong", "dai") for l in ("ngang", "doc")]
    co_them += [("ngang", (b - a) / int(chu.split("×")[1].split("=")[0])) for a, b, chu in dx if chu != "<>"]
    co_them += [("doc", (b - a) / int(chu.split("×")[1].split("=")[0])) for a, b, chu in dy if chu != "<>"]
    dn = t.get("dinh") or []
    rt, cx, cy = (x1 - x0) / 2.0, (x0 + x1) / 2.0, (y0 + y1) / 2.0
    tron = (len(dn) >= 2 and abs((x1 - x0) - (y1 - y0)) <= 0.05
            and all(isinstance(q, (list, tuple)) and len(q) > 2 and abs(abs(float(q[2] or 0)) - rt) <= 0.05
                    and abs(math.hypot(float(q[0]) - cx, float(q[1]) - cy) - rt) <= 0.05 for q in dn))
    if tron:
        co_them.append(("phi", x1 - x0))
    hx, hy, thieu = du_dim_khach(nen, t, x0, y0, x1, y1, hang_x, hang_y, lo_phi, co_them, le, buoc, tren, hinh)
    y_tong = max(y1 + le + hx * buoc, tren_max + buoc) if tren else (y0 - le - hx * buoc)
    x_tong = max(x1 + le + hy * buoc, phai_max + buoc) if tren else x1 + le + hy * buoc
    if tron:
        nen.dim_phi((x0 + x1) / 2.0, (y0 + y1) / 2.0, x1 - x0, goc=225.0, le=le / 2.0, lop=mt.LOP_XY)
    else:
        ya, yb2 = chan2("x", x0, x1, y_tong)
        if ya is not None and yb2 is not None:
            nen.dim_ngang(x0, x1, ya, y_tong, lop=mt.LOP_XY, y_a=ya, y_b=yb2)
        xa, xb2 = chan2("y", y0, y1, x_tong)
        if xa is not None and xb2 is not None:
            nen.dim_doc(y0, y1, xa, x_tong, lop=mt.LOP_XY, x_a=xa, x_b=xb2)
    thieu = list(dict.fromkeys(thieu_lo + bo + thieu))
    if chi_dim:
        return thieu
    dat_fname_khung(nen, t, x0, y1, None if tren else y_tong - mt.DUOI_FNAME * nen.ti_le_fname, **fname_giua(x0, x1))
    return thieu


def fname_giua(x0, x1):
    """Tấm dài (ngang ≥ CANH_FNAME_LON): F-name canh giữa dưới tấm, không nới khung đối xứng (bản người dùng 131905)."""
    import moi_truong as mt
    return {"cx": (x0 + x1) / 2.0, "doi_xung": False} if x1 - x0 >= mt.CANH_FNAME_LON else {}


def dat_fname_khung(nen, t, x0, y1, y_fname=None, cx=None, doi_xung=True):
    """F-name (2-F-NAME) dưới hình (cách mép trái 100) hoặc bên phải (cạnh trên) — bên nào Khung_IN nhỏ hơn — rồi Khung_IN bao hết (cả F-name).
    Chỗ đặt tính từ hộp bao, AI không truyền vị trí. y_fname: chân dòng đầu khi đặt dưới (None → dưới mọi thứ đã vẽ 40 + cao chữ).
    cx (mẫu cuộn): khối F-name canh giữa tại cx, dưới hình; hộp bao nới đối xứng quanh cx → lề trái = lề phải, lề trên = lề dưới (khung_a giữ tâm)."""
    import moi_truong as mt
    _, day, phai, _ = mt.bao_tat_ca(nen)
    f = nen.ti_le_fname
    y_duoi = (day - (40.0 + mt.CAO_FNAME) * f) if y_fname is None else y_fname
    if cx is not None:
        st = nen.doc.styles.get(nen.kieu_chu) if nen.kieu_chu in nen.doc.styles else None
        font = st.dxf.font if st is not None and st.dxf.get("font") else "MS PGothic.ttf"
        rong = max([mt.do_rong_chu(s, mt.CAO_FNAME * f, font) for s in t.get("fname", [])] or [0.0])
        cho = [(cx - rong / 2.0, y_duoi)]
    else:
        cho = [(x0 + mt.LECH_FNAME * f, y_duoi), (phai + mt.DACH_FNAME * f, y1 - 6.0 * f)]
    tot = None
    for fx, fy in cho:
        nen.fname(fx, fy, t.get("fname", []))
        bx0, by0, bx1, by1 = mt.bao_tat_ca(nen)
        if cx is not None and doi_xung:
            nua = max(cx - bx0, bx1 - cx)
            bx0, bx1 = cx - nua, cx + nua
        le_k = mt.LE_KHUNG * f
        k = mt.khung_a(bx0 - le_k, by0 - le_k, bx1 + le_k, by1 + le_k)
        if tot is None or (k[2] - k[0]) < (tot[1][2] - tot[1][0]) - 0.01:
            tot = ((fx, fy), k)
        for e in list(nen.msp.query('TEXT[layer=="%s"]' % mt.LOP_FNAME)):
            nen.msp.delete_entity(e)
    nen.fname(tot[0][0], tot[0][1], t.get("fname", []))
    nen.khung_in(*tot[1])


def noi_khung(nen):
    """Khung_IN ghi cứng trong .py hụt chữ (vd đổi bango dài hơn, đơn 131613) → vẽ lại bao hết, giữ lề LE_KHUNG."""
    import moi_truong as mt
    from ezdxf import bbox
    khung = list(nen.msp.query('LWPOLYLINE[layer=="%s"]' % mt.LOP_KHUNG))
    if len(khung) != 1:
        return False
    k = bbox.extents(khung)
    fn = next(iter(nen.msp.query('TEXT[layer=="%s"]' % mt.LOP_FNAME)), None)
    le = mt.LE_KHUNG * (fn.dxf.height / mt.CAO_FNAME if fn is not None else 1.0)
    b = mt.bao_tat_ca(nen, [e for e in nen.msp if e.dxf.layer != mt.LOP_KHUNG])
    if b[0] - le >= k.extmin.x - 0.01 and b[1] - le >= k.extmin.y - 0.01 and b[2] + le <= k.extmax.x + 0.01 and b[3] + le <= k.extmax.y + 0.01:
        return False
    nen.msp.delete_entity(khung[0])
    nen.khung_in(*mt.khung_a(b[0] - le, b[1] - le, b[2] + le, b[3] + le))
    return True


def ve_tam(viec, t, mau, so_tay, co_anh):
    import ma_tam
    import moi_truong as mt
    tep_ma = t.get("tep_ma")
    dung_lai_ma = bool(t.get("dung_lai_ma"))

    tach = t.get("bien_dang") == "tach_hinh"
    bao_tach = []
    if tach:
        import tach_hinh
        bao_tach = tach_hinh.chuan_bi(viec, t, tep_ma)
    tu_dim = t.get("bien_dang") in mau and bool(getattr(nap(mau[t["bien_dang"]]), "TU_DIM", False))
    if tach or (tep_ma and os.path.exists(tep_ma) and not dung_lai_ma and not tu_dim):
        nen = mt.NenVe(viec["moi_truong"])
        ma_tam.chay_ma_tam(nen, tep_ma)
        x0, y0, x1, y1 = mt.khung_bao(nen)
        if x1 <= x0 or y1 <= y0:
            raise ValueError("file .py cua tam '%s' khong ve vien cat nao" % os.path.basename(tep_ma))
        if t.get("fname") and not viec.get("chi_hinh") and not any(True for _ in nen.msp.query('TEXT MTEXT[layer=="%s"]' % mt.LOP_FNAME)):
            # .py không đặt F-name (AI chỉ đưa dữ liệu) → chương trình đặt theo hộp bao như mẫu; Khung_IN cũ (nếu có) vẽ lại để bao F-name
            for e in list(nen.msp.query('LWPOLYLINE[layer=="%s"]' % mt.LOP_KHUNG)):
                nen.msp.delete_entity(e)
            nen.ti_le_fname = mt.cao_fname(max(float(t.get("x") or x1 - x0), float(t.get("y") or y1 - y0))) / mt.CAO_FNAME
            dat_fname_khung(nen, t, x0, y1)
        if tach:
            tach_hinh.kiem_fname(nen, t)
        noi_khung(nen)
        thieu, canh_bao = [], bao_tach
    else:
        ten = t.get("bien_dang", "")
        if ten not in mau:
            raise ValueError("chưa có mẫu biên dạng '%s' trong thư viện" % ten)
        nen = mt.NenVe(viec["moi_truong"])
        mod = nap(mau[ten])
        thieu_ts = [ts[0] for ts in tham_so_mau(mod) if ts[2] is None and ts[0] not in (t.get("tham_so") or {})]
        if thieu_ts:
            raise ValueError("thiếu thông số mẫu '%s': %s — nhập ở ✎ Sửa thông số → Thông số mẫu" % (ten, ", ".join(thieu_ts)))
        nen.dat_ti_le(float(t.get("x") or 0), float(t.get("y") or 0))
        mod.ve(nen, t)
        import goc_khoet
        diem_goc = goc_khoet.diem_goc(nen, t)
        _, nhan_goc, canh_bao = goc_khoet.ap_dung(nen, t, lo_tron(t))
        x0, y0, x1, y1 = mt.khung_bao(nen)
        if x1 <= x0 or y1 <= y0:
            raise ValueError("mẫu '%s' không vẽ viền cắt nào" % ten)
        ve_sau = None if tu_dim else getattr(mod, "ve_sau", None)
        thieu = them_chung(nen, t, x0, y0, x1, y1, chi_dim=bool(viec.get("chi_hinh")) or ve_sau is not None, nhan_goc=nhan_goc, tu_dim=tu_dim)
        if ve_sau is not None:
            thieu += ve_sau(nen, t) or []
            if not viec.get("chi_hinh"):
                dat_fname_khung(nen, t, x0, y1, **fname_giua(x0, x1))
        import chua_chac
        chua_chac.to_vang(nen, t, diem_goc)
        if tep_ma and not tu_dim:
            ma_tam.xuat_ma_tam(nen, t, tep_ma)

    tep = ten_ra(viec["thu_muc_ra"], t["bango"], so_tay)
    nen.luu(tep)
    so_tay[os.path.basename(tep)] = ma_bam(tep)
    anh = None
    if co_anh:
        try:
            from ezdxf.addons.drawing import matplotlib as dm
            anh = os.path.splitext(tep)[0] + ".png"
            dm.qsave(nen.msp, anh, bg="#FFFFFF", size_inches=(6, 4), dpi=110)
        except Exception:
            anh = None
    return tep, anh, thieu, canh_bao


LE_ANH = 0.03
LE_ANH_VUNG = 0.3
DPI_ANH = 250


def cat_anh(tep_viec):
    """ANH.json: [{"nguon": pdf / dxf, "trang": 1, "vung": {"x0", "y0", "x1", "y1"} tỉ lệ 0–1 gốc trái trên (rỗng = cả trang), "ra": png}]."""
    with open(tep_viec, encoding="utf-8") as f:
        ds = json.load(f)
    kq = []
    for v in ds:
        try:
            vg = v.get("vung") or {}
            hop = None
            if vg:
                x0, y0, x1, y1 = float(vg["x0"]), float(vg["y0"]), float(vg["x1"]), float(vg["y1"])
                lx, ly = max(LE_ANH, (x1 - x0) * LE_ANH_VUNG), max(LE_ANH, (y1 - y0) * LE_ANH_VUNG)
                hop = (max(0.0, x0 - lx), max(0.0, y0 - ly), min(1.0, x1 + lx), min(1.0, y1 + ly))
            if v["nguon"].lower().endswith(".pdf"):
                fitz = _fitz()
                with fitz.open(v["nguon"]) as d:
                    trang = d[min(max(int(v.get("trang") or 1), 1), d.page_count) - 1]
                    r = trang.rect
                    vung = r if hop is None else fitz.Rect(r.x0 + r.width * hop[0], r.y0 + r.height * hop[1], r.x0 + r.width * hop[2], r.y0 + r.height * hop[3])
                    trang.get_pixmap(dpi=DPI_ANH, clip=vung).save(v["ra"])
            else:
                import ezdxf
                from ezdxf.addons.drawing import matplotlib as dm
                dm.qsave(ezdxf.readfile(v["nguon"]).modelspace(), v["ra"], bg="#FFFFFF", dpi=150)
                if hop is not None:
                    from PIL import Image
                    with Image.open(v["ra"]) as a:
                        w, h = a.size
                        a.crop((int(w * hop[0]), int(h * hop[1]), int(w * hop[2]), int(h * hop[3]))).save(v["ra"])
            kq.append({"ra": v["ra"], "loi": None})
        except Exception as ex:
            kq.append({"ra": v.get("ra"), "loi": "%s: %s" % (type(ex).__name__, ex)})
    return kq


def lo_tron(t):
    """Lỗ của tấm → [(x, y, bán kính, nhãn)] để kiểm khoét đè lỗ."""
    kq = []
    for g in t.get("lo", []) or []:
        if not isinstance(g, dict):
            continue
        taro = str(g.get("taro") or "").strip().upper()
        co = "M" + taro.lstrip("M").split("X")[0].split("×")[0].split("-")[0].strip() if taro else ""
        dai = str(g.get("loai") or "") == "dai" and float(g.get("dai") or 0) > float(g.get("rong") or 0) > 0
        d = float(g["dai"]) if dai else TARO_MOI.get(co, float(g.get("d") or 0)) if taro else float(g.get("d") or 0)
        nhan = co or ("%g×%g" % (float(g["rong"]), float(g["dai"])) if dai else "Ø%g" % d)
        for p in g.get("vi_tri") or []:
            if isinstance(p, dict) and p.get("x") is not None and p.get("y") is not None:
                kq.append((float(p["x"]), float(p["y"]), d / 2.0, nhan))
    return kq


def so_do_viec(tep_viec):
    """VIEC.json như khi vẽ; mỗi tấm → ảnh sơ đồ đỉnh t["anh_dinh"] (mặc định <thu_muc_ra>/<bango>/<bango>-dinh.png — thư mục hồ sơ của tấm, 18/11)."""
    import goc_khoet
    import moi_truong as mt
    with open(tep_viec, encoding="utf-8") as f:
        viec = json.load(f)
    mau = cac_mau(viec.get("thu_vien", []))
    kq = []
    for t in viec["tam"]:
        ra = t.get("anh_dinh") or os.path.join(viec["thu_muc_ra"], t.get("bango", "tam"), t.get("bango", "tam") + "-dinh.png")
        try:
            if t.get("bien_dang", "") not in mau:
                raise ValueError("chưa có mẫu biên dạng '%s'" % t.get("bien_dang", ""))
            nen = mt.NenVe(viec["moi_truong"])
            nap(mau[t["bien_dang"]]).ve(nen, t)
            os.makedirs(os.path.dirname(ra) or ".", exist_ok=True)
            kq.append({"bango": t.get("bango"), "anh": ra, "so_dinh": goc_khoet.so_do(nen, t, ra), "loi": None})
        except Exception as ex:
            kq.append({"bango": t.get("bango"), "anh": None, "so_dinh": 0, "loi": "%s: %s" % (type(ex).__name__, ex)})
    return kq


def ve_viec(tep_viec):
    with open(tep_viec, encoding="utf-8") as f:
        viec = json.load(f)
    os.makedirs(viec["thu_muc_ra"], exist_ok=True)
    tep_so = os.path.join(viec["thu_muc_ra"], ".ve_dxf.json")
    so_tay = {}
    if os.path.exists(tep_so):
        try:
            with open(tep_so, encoding="utf-8") as f:
                so_tay = json.load(f)
        except ValueError:
            so_tay = {}
    mau = cac_mau(viec.get("thu_vien", []))
    co_anh = kiem()["matplotlib"]
    kq = []
    for t in viec["tam"]:
        try:
            tep, anh, thieu, canh_bao = ve_tam(viec, t, mau, so_tay, co_anh)
            kq.append({"bango": t["bango"], "tep": tep, "anh": anh, "loi": None, "thieu_dim": thieu, "canh_bao": canh_bao})
        except Exception as ex:
            kq.append({"bango": t.get("bango", "?"), "tep": None, "anh": None,
                       "loi": "%s: %s" % (type(ex).__name__, ex), "chi_tiet": traceback.format_exc(limit=3)})
    with open(tep_so, "w", encoding="utf-8") as f:
        json.dump(so_tay, f, ensure_ascii=False, indent=1)
    return {"ket_qua": kq}


def main(argv):
    if len(argv) > 1 and argv[1] == "--kiem":
        in_json(kiem())
    elif len(argv) > 2 and argv[1] == "--so-do":
        in_json(so_do_viec(argv[2]))
    elif len(argv) > 2 and argv[1] == "--cat-anh":
        in_json(cat_anh(argv[2]))
    elif len(argv) > 1 and argv[1] == "--thu-vien":
        ds = []
        for ten, tep in sorted(cac_mau(argv[2:]).items(), key=lambda x: (nhom_mau(x[1], argv[2:]), x[0])):
            anh = os.path.splitext(tep)[0] + ".png"
            nhom = nhom_mau(tep, argv[2:])
            try:
                mod = nap(tep)
                if getattr(mod, "AN", False):
                    continue
                ds.append({"ten": ten, "nhom": nhom, "mo_ta": getattr(mod, "MO_TA", ""), "tep": tep, "tham_so": [list(x) for x in tham_so_mau(mod)],
                           "vi_du": getattr(mod, "VI_DU", None) or {}, "anh": anh if os.path.exists(anh) else None})
            except Exception as ex:
                ds.append({"ten": ten, "nhom": nhom, "mo_ta": "", "tep": tep, "loi": str(ex), "tham_so": [], "vi_du": {}, "anh": None})
        in_json(ds)
    elif len(argv) > 3 and argv[1] == "--huong-dan":
        in_json(anh_huong_dan(argv[2], argv[3]))
    elif len(argv) > 1:
        in_json(ve_viec(argv[1]))
    else:
        print(__doc__)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
