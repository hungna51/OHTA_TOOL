r"""Kiểm chữ hiển thị của DIMENSION có khớp số đo thật không (dim bị làm tròn: đo 148.36 mà hiện "148").

  python -I kiem_chu_dim.py <tệp.dxf> [layer ...]     (mặc định layer 1-SUNPOU 1-XY — dim mình vẽ)
In từng dim lệch: handle, layer, số đo, chữ đang hiện. Mã thoát 1 khi còn dim lệch.
Chữ do người vẽ ghi đè (text khác "<>" / rỗng) không xét.
"""
import re
import sys

from ezdxf import recover

SO = re.compile(r"-?\d+(?:\.\d+)?")


def chu_hien(doc, e):
    b = doc.blocks.get(e.dxf.get("geometry", "")) if e.dxf.get("geometry") else None
    for x in b or []:
        if x.dxftype() in ("MTEXT", "TEXT"):
            return x.plain_text() if x.dxftype() == "MTEXT" else x.dxf.text
    return None


def lech(chu, do, so_le):
    m = SO.findall((chu or "").replace(",", "."))
    return bool(m) and abs(float(m[-1]) - do) > 0.5 * 10 ** -so_le + 1e-9


def kiem(tep, lop=("1-SUNPOU", "1-XY")):
    doc, _ = recover.readfile(tep)
    ra = []
    for e in doc.modelspace().query("DIMENSION"):
        if e.dxf.layer not in lop or e.dxf.get("text", "<>") not in ("<>", ""):
            continue
        try:
            do = e.get_measurement()
            so_le = int(e.override().get("dimdec", 2))
        except Exception:
            continue
        if not isinstance(do, (int, float)) or e.dimtype in (2, 5):
            continue
        chu = chu_hien(doc, e)
        if lech(chu, do, so_le):
            ra.append((e.dxf.handle, e.dxf.layer, round(do, so_le), chu))
    return ra


assert lech("148", 148.36, 2) and not lech("148.36", 148.36, 2) and not lech("148.4", 148.36, 1) and not lech("Ø20", 20.0, 2) and not lech("285,2", 285.2, 2)

if __name__ == "__main__":
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    loi = kiem(sys.argv[1], tuple(sys.argv[2:]) or ("1-SUNPOU", "1-XY"))
    for h, l, d, c in loi:
        print("CHU DIM LAM TRON %s %s: so do %g, dang hien %r" % (h, l, d, c))
    print("OK: chu dim khop so do" if not loi else "%d dim lech -> dung dim.render() (ezdxf) / REGEN dim, khong ghi chu tay" % len(loi))
    sys.exit(1 if loi else 0)
