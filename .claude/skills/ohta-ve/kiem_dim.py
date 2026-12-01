"""Doi chieu dim 1 tam (ai/ban_ve/<ma>-n.dxf) voi dim cua DXF khach trong 1 khung.

Dung:  python kiem_dim.py <ban_ve.dxf> <goc.dxf> <xmin> <xmax> <ymin> <ymax>
(khung = vung tam tren DXF khach, nhu 'box' khi trich tam; dim khach lay neu diem do nam trong khung noi them 250)
In: khop / lam tron khac (<0.02) / THIEU (khach co, minh khong) / DU (minh co, khach khong).
Thoat ma 1 neu con THIEU hoac DU.
"""
import sys
from collections import Counter

import ezdxf


def val(e):
    try:
        return round(float(e.get_measurement()), 3)
    except Exception:
        return None


def mine(path):
    msp = ezdxf.readfile(path).modelspace()
    return [v for v in (val(e) for e in msp if e.dxftype() == "DIMENSION") if v is not None]


def theirs(path, box, pad=250.0):
    xmin, xmax, ymin, ymax = box
    msp = ezdxf.readfile(path).modelspace()
    out = []
    for e in msp:
        if e.dxftype() != "DIMENSION":
            continue
        pts = [e.dxf.get(a) for a in ("defpoint2", "defpoint3", "defpoint") if e.dxf.hasattr(a)]
        if any(xmin - pad <= p.x <= xmax + pad and ymin - pad <= p.y <= ymax + pad for p in pts):
            v = val(e)
            if v is not None and v > 0:
                out.append(v)
    return out


def main():
    a = sys.argv[1:]
    if len(a) != 6:
        print(__doc__)
        return 2
    box = tuple(float(x) for x in a[2:6])
    m = Counter(round(v, 2) for v in mine(a[0]))
    t = Counter(round(v, 2) for v in theirs(a[1], box))
    thieu, du = [], []
    for v, n in (t - m).items():
        thieu += [v] * n
    for v, n in (m - t).items():
        du += [v] * n
    # ghep cap lam tron khac
    lam_tron = []
    for v in list(thieu):
        for w in list(du):
            if abs(v - w) < 0.02:
                lam_tron.append((v, w))
                thieu.remove(v)
                du.remove(w)
                break
    print("khop:", sum((t & m).values()), "dim")
    for v, w in lam_tron:
        print(f"LAM TRON KHAC: khach {v} / minh {w}  -> bao nguoi dung")
    for v in thieu:
        print(f"THIEU: khach co {v}, minh khong co")
    for w in du:
        print(f"DU: minh co {w}, khach khong co (kiem tra, vd chenh tam)")
    return 1 if thieu or du else 0


if __name__ == "__main__":
    sys.exit(main())
