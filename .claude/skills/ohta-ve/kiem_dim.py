"""Doi chieu dim 1 tam (ai/ban_ve/<ma>-n.dxf) voi dim cua DXF khach: gia tri + vi tri.

Dung:  python kiem_dim.py <ban_ve.dxf> <goc.dxf> <xmin> <xmax> <ymin> <ymax>
       python kiem_dim.py --test
Khung = khung bao SAT vien tam tren DXF khach (cung co voi vien 0-KAKOU cua ban ve, lech <= 0.05).
Vi tri so theo goc trai duoi cua tam: huong do, phia dat duong dim (tren / duoi / trai / phai / trong),
hai chan dim theo huong do; dim phi / R so tam. Khong so: thu tu hang cung mot phia, vi tri dim goc, chu go de.
In: khop / lam tron khac / SAI VI TRI (cung gia tri, khac cho) / THIEU (khach co, minh khong) / DU.
Ma thoat: 0 dat; 1 con SAI VI TRI / THIEU / DU; 2 khong kiem duoc vi tri (khung khac co vien: chi so gia tri).
"""
import math
import sys

import ezdxf
from ezdxf import bbox

SAI_SO = 0.05  # mm: chan dim, tam lo, co khung
THANG = (0, 1)  # dim thang (quay) va dim aligned
BK = {3: "phi", 4: "R"}


def vi_tri(e, khung):
    """Cho dat cua mot dim so voi tam: (loai, phia, so..., goc)."""
    xmin, xmax, ymin, ymax = khung
    d, loai = e.dxf, e.dimtype & 7
    if loai in BK:
        a = d.defpoint
        b = d.defpoint4 if loai == 3 else a  # phi: giua hai diem tren vong tron; R: defpoint la tam
        return (BK[loai], "", (a.x + b.x) / 2 - xmin, (a.y + b.y) / 2 - ymin, 0.0)
    if loai not in THANG:
        return ("khac", "", 0.0, 0.0, 0.0)
    p2, p3 = d.defpoint2, d.defpoint3
    goc = d.get("angle", 0.0) if loai == 0 else math.degrees(math.atan2(p3.y - p2.y, p3.x - p2.x))
    goc = (goc + 45) % 180 - 45
    c, s = math.cos(math.radians(goc)), math.sin(math.radians(goc))
    t1, t2 = sorted((p.x - xmin) * c + (p.y - ymin) * s for p in (p2, p3))
    q = d.defpoint
    if abs(goc) < 0.5:
        huong, phia = "ngang", "tren" if q.y > ymax + SAI_SO else "duoi" if q.y < ymin - SAI_SO else "trong"
    elif abs(goc - 90) < 0.5:
        huong, phia = "doc", "phai" if q.x > xmax + SAI_SO else "trai" if q.x < xmin - SAI_SO else "trong"
    else:
        huong, phia = "xien", ""
    return (huong, phia, t1, t2, goc)


def cung_cho(a, b):
    return a is None or (a[:2] == b[:2] and all(abs(x - y) <= SAI_SO for x, y in zip(a[2:4], b[2:4]))
                         and abs(a[4] - b[4]) < 0.5)


def mo_ta(vt):
    if vt is None or vt[0] == "khac":
        return ""
    x, y = (round(v, 2) + 0.0 for v in vt[2:4])  # + 0.0: khong in -0.00
    if vt[0] in BK.values():
        return f" ({vt[0]}, tam {x:.2f}, {y:.2f})"
    phia = f", phia {vt[1]}" if vt[1] else f" {vt[4]:.1f} do"
    return f" ({vt[0]}{phia}, chan {x:.2f} - {y:.2f})"


def gia_tri(e):
    """So hien tren dim. Dim goc 2 canh: goc nam o phia co cung dim (get_measurement co the tra goc bu)."""
    if e.dimtype & 7 != 2:
        return float(e.get_measurement())
    d = e.dxf
    a1, a2, b1, b2, q = (d.get(t) for t in ("defpoint2", "defpoint3", "defpoint4", "defpoint", "defpoint5"))
    u, w = a2 - a1, b2 - b1
    cheo = lambda m, n: m.x * n.y - m.y * n.x
    mau = cheo(u, w)
    c = a1 + u * (cheo(b1 - a1, w) / mau)
    r1 = u.normalize() * math.copysign(1, cheo(q - c, w) / mau)
    r2 = w.normalize() * math.copysign(1, cheo(u, q - c) / mau)
    return math.degrees(math.acos(max(-1.0, min(1.0, r1.x * r2.x + r1.y * r2.y))))


def doc_dim(msp, khung, le=None):
    """[(gia tri, vi tri)]. le = None: moi dim; so: chi dim co diem do nam trong khung noi them le.
    khung None: khong tinh vi tri."""
    out = []
    for e in msp.query("DIMENSION"):
        try:
            v = round(gia_tri(e), 2)
        except Exception:
            continue
        out.append((e, v))
    if le is not None:
        box, pad = le
        xmin, xmax, ymin, ymax = box

        def trong(e):
            ten = ("defpoint2", "defpoint3") if e.dimtype & 7 in THANG else (
                "defpoint", "defpoint2", "defpoint3", "defpoint4")
            pts = [e.dxf.get(a) for a in ten if e.dxf.hasattr(a)]
            if pad > 1:  # chi so gia tri: giu cach lay cu, tinh ca diem dat duong dim
                pts += [e.dxf.get("defpoint")]
            return any(xmin - pad <= p.x <= xmax + pad and ymin - pad <= p.y <= ymax + pad for p in pts)

        out = [(e, v) for e, v in out if v > 0 and trong(e)]
    return [(v, vi_tri(e, khung) if khung else None) for e, v in out]


def main(argv=None):
    a = sys.argv[1:] if argv is None else argv
    if len(a) != 6:
        print(__doc__)
        return 2
    box = tuple(float(x) for x in a[2:6])
    msp_m = ezdxf.readfile(a[0]).modelspace()
    msp_k = ezdxf.readfile(a[1]).modelspace()
    vien = bbox.extents(msp_m.query('*[layer=="0-KAKOU"]'), fast=False)
    rong, cao = box[1] - box[0], box[3] - box[2]
    kiem = vien.has_data and abs(vien.size.x - rong) <= SAI_SO and abs(vien.size.y - cao) <= SAI_SO
    if kiem:
        o = (vien.extmin.x, vien.extmax.x, vien.extmin.y, vien.extmax.y)
        minh, khach = doc_dim(msp_m, o), doc_dim(msp_k, box, (box, 1.0))
    else:
        co = f"{vien.size.x:.2f} x {vien.size.y:.2f}" if vien.has_data else "khong co"
        print(f"KHONG KIEM DUOC VI TRI: khung {rong:.2f} x {cao:.2f} khac vien tam 0-KAKOU ({co}). "
              "Dua dung khung bao vien tam tren DXF khach; ban khach xoay / trai phang khac thi kiem vi tri "
              "bang mat va ghi ro trong bao cao. Duoi day chi so gia tri.")
        minh, khach = doc_dim(msp_m, None), doc_dim(msp_k, None, (box, 250.0))

    cap = sorted((abs(v - w), i, j) for i, (v, p) in enumerate(khach) for j, (w, q) in enumerate(minh)
                 if abs(v - w) < 0.02 and cung_cho(p, q))
    xong_k, xong_m, lam_tron = set(), set(), []
    for _, i, j in cap:
        if i not in xong_k and j not in xong_m:
            xong_k.add(i)
            xong_m.add(j)
            if khach[i][0] != minh[j][0]:
                lam_tron.append((khach[i][0], minh[j][0]))
    thieu = [x for i, x in enumerate(khach) if i not in xong_k]
    du = [x for j, x in enumerate(minh) if j not in xong_m]
    sai = []
    for v, p in list(thieu):
        for w, q in du:
            if abs(v - w) < 0.02:
                sai.append((v, p, q))
                thieu.remove((v, p))
                du.remove((w, q))
                break
    print("khop:", len(xong_k), "dim")
    for v, w in lam_tron:
        print(f"LAM TRON KHAC: khach {v} / minh {w}  -> bao nguoi dung")
    for v, p, q in sai:
        print(f"SAI VI TRI: dim {v} - khach{mo_ta(p)} / minh{mo_ta(q)}")
    for v, p in thieu:
        print(f"THIEU: khach co {v}{mo_ta(p)}, minh khong co")
    for w, q in du:
        print(f"DU: minh co {w}{mo_ta(q)}, khach khong co (kiem tra, vd chenh tam)")
    if not kiem:
        return 2
    return 1 if sai or thieu or du else 0


def tu_kiem():
    """python kiem_dim.py --test : dung DXF gia (tam 100 x 60, ban khach doi goc toi (1000, 500))."""
    import contextlib
    import io
    import os
    import tempfile

    def ghi(path, goc, dims, phi):
        doc = ezdxf.new(setup=True)
        msp = doc.modelspace()
        x, y = goc
        msp.add_lwpolyline([(x, y), (x + 100, y), (x + 100, y + 60), (x, y + 60)],
                           close=True, dxfattribs={"layer": "0-KAKOU"})
        for base, p1, p2, ang in dims:
            q = [(x + a, y + b) for a, b in (base, p1, p2)]
            msp.add_linear_dim(base=q[0], p1=q[1], p2=q[2], angle=ang).render()
        for cx, cy in phi:
            msp.add_diameter_dim(center=(x + cx, y + cy), radius=5, angle=45).render()
        doc.saveas(path)

    tren = ((0, 80), (0, 60), (40, 60), 0)        # 40, hang tren, tu mep trai
    trai = ((-20, 0), (0, 0), (0, 60), 90)        # 60, ben trai
    chuan = [tren, trai]
    lo = [(40, 30)]
    xa = ((300, 80), (300, 60), (333, 60), 0)     # dim cua hinh ben canh, cach 200
    ca = [
        ("giong het", chuan, lo, 0, "khop: 3 dim"),
        ("sai phia", [((0, -20), (0, 0), (40, 0), 0), trai], lo, 1, "SAI VI TRI"),
        ("sai chan", [((0, 80), (60, 60), (100, 60), 0), trai], lo, 1, "SAI VI TRI"),
        ("sai huong", [((-20, 0), (0, 0), (0, 40), 90), trai], lo, 1, "SAI VI TRI"),
        ("sai tam lo", chuan, [(70, 30)], 1, "SAI VI TRI"),
        ("thieu", [trai], lo, 1, "THIEU"),
        ("du", chuan + [((0, 100), (0, 60), (25, 60), 0)], lo, 1, "DU:"),
    ]
    loi = 0
    with tempfile.TemporaryDirectory() as tm:
        goc, minh = os.path.join(tm, "goc.dxf"), os.path.join(tm, "minh.dxf")
        # dim goc 2 canh kieu khach (don 131539): cung dim nam trong goc 45, ezdxf doc ra 135
        for tep, hai_canh in ((goc, True), (minh, False)):
            doc = ezdxf.new(setup=True)
            msp = doc.modelspace()
            msp.add_lwpolyline([(0, 0), (60, 0), (60, 60), (0, 60)], close=True, dxfattribs={"layer": "0-KAKOU"})
            if hai_canh:
                d = msp.add_angular_dim_2l(base=(40, 10), line1=((22, 22), (0, 0)), line2=((1, 0), (30, 0))).render()
                e = msp.query("DIMENSION")[0]
                e.dxf.defpoint2, e.dxf.defpoint3 = (22, 22), (0, 0)
                e.dxf.defpoint4, e.dxf.defpoint = (1, 0), (30, 0)
                e.dxf.defpoint5 = (26.2, 10.86)
            else:
                msp.add_angular_dim_3p(base=(26.2, 10.86), center=(0, 0), p1=(30, 0), p2=(22, 22)).render()
            doc.saveas(tep)
        ra = io.StringIO()
        with contextlib.redirect_stdout(ra):
            kq = main([minh, goc, "0", "60", "0", "60"])
        if kq != 0 or "khop: 1 dim" not in ra.getvalue():
            loi += 1
            print(f"HONG 'dim goc 2 canh': ma {kq}\n{ra.getvalue()}")
        ghi(goc, (1000, 500), chuan + [xa], lo)
        khung = ["1000", "1100", "500", "560"]
        ds = [(t, d, p, khung, ma, chu) for t, d, p, ma, chu in ca]
        ds.append(("khung sai co", chuan, lo, ["900", "1200", "400", "700"], 2, "KHONG KIEM DUOC VI TRI"))
        for ten, d, p, k, ma, chu in ds:
            ghi(minh, (0, 0), d, p)
            ra = io.StringIO()
            with contextlib.redirect_stdout(ra):
                kq = main([minh, goc] + k)
            if kq != ma or chu not in ra.getvalue():
                loi += 1
                print(f"HONG '{ten}': ma {kq} (can {ma}), can co '{chu}':\n{ra.getvalue()}")
    print("tu kiem:", "DAT" if not loi else f"HONG {loi}")
    return 1 if loi else 0


if __name__ == "__main__":
    sys.exit(tu_kiem() if sys.argv[1:] == ["--test"] else main())
