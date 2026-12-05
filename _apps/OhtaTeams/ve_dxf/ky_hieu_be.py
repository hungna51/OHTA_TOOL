r"""Ký hiệu bẻ V/N theo lệnh VN (tab More) — AI dùng tool này, không tự ghi chữ V/N.

  python ky_hieu_be.py chuan TEP.dxf [--ra RA.dxf] [--cao H]
      Chuẩn hoá mọi nhãn V(..)/N(..) đang có: gắn vào đường bẻ (LINE nét DASHED) gần nhất,
      đặt lại đúng lệnh VN (1-SUNPOU, V đỏ / N xanh, căn giữa trung điểm, xoay theo đường bẻ).
      Cao chữ: không --cao thì = moi_truong.cao_vn: 2.5 × chữ dim gần nhất, không quá dài đường bẻ / 10, không nhỏ hơn chữ dim (chốt 05/12/2026, đơn 131540).
  python ky_hieu_be.py dat TEP.dxf VIEC.json [--ra RA.dxf] [--cao H]
      VIEC.json: [{"a": [x, y], "b": [x, y], "huong": "V"|"N", "goc": 90}] — a, b là 2 đầu đường bẻ.
In JSON: {"tep", "da_dat", "bo_qua": [lý do]}. Không --ra thì ghi đè TEP (tệp đang mở trong CAD → ghi "<tên> (2).dxf").
"""
import json
import math
import re
import sys
from pathlib import Path

import ezdxf
from ezdxf import recover

sys.path.insert(0, str(Path(__file__).resolve().parent))
import moi_truong as mt

NHAN = re.compile(r"^\s*([VNvn])\s*\(\s*([\d.]+)\s*(?:%%[dD]|°|\\U\+00B0)\s*\)\s*$")


def _net(e, doc):
    lt = e.dxf.get("linetype", "BYLAYER")
    if lt.upper() == "BYLAYER" and e.dxf.layer in doc.layers:
        lt = doc.layers.get(e.dxf.layer).dxf.get("linetype", "")
    return lt.upper()


def duong_be(doc):
    return [((e.dxf.start.x, e.dxf.start.y), (e.dxf.end.x, e.dxf.end.y))
            for e in doc.modelspace().query("LINE") if "DASH" in _net(e, doc) or "HIDDEN" in _net(e, doc)]


def kc_doan(p, a, b):
    dx, dy = b[0] - a[0], b[1] - a[1]
    l2 = dx * dx + dy * dy
    k = 0.0 if l2 == 0 else max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2))
    return math.hypot(p[0] - a[0] - k * dx, p[1] - a[1] - k * dy)


def _kieu(doc):
    return mt.KIEU_CHU if mt.KIEU_CHU in doc.styles else "Standard"


def chu_dim(doc):
    """[(x, y, chiều cao chữ dim thật = dimtxt × dimscale, kể cả override)] của mọi DIMENSION."""
    ra = []
    for e in doc.modelspace().query("DIMENSION"):
        try:
            o = e.override()
            h = float(o.get("dimtxt", 0) or 0) * float(o.get("dimscale", 1) or 1)
        except Exception:
            continue
        p = e.dxf.get("text_midpoint") or e.dxf.get("defpoint")
        if h > 0 and p is not None:
            ra.append((p[0], p[1], h))
    return ra


def cao_gan(dims, a, b, cao):
    """--cao cho trước thì dùng; không thì mt.cao_vn(chữ dim gần trung điểm đường bẻ a→b nhất, dài đường bẻ)."""
    if cao:
        return cao
    p = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0)
    h = min(dims, key=lambda d: (d[0] - p[0]) ** 2 + (d[1] - p[1]) ** 2)[2] if dims else 0.0
    return mt.cao_vn(h, math.hypot(b[0] - a[0], b[1] - a[1]))


def chuan(doc, cao=None):
    msp, ds, bo, da, dung, dims = doc.modelspace(), duong_be(doc), [], 0, set(), chu_dim(doc)
    for e in list(msp.query("TEXT MTEXT")):
        chu = e.dxf.text if e.dxftype() == "TEXT" else e.plain_text()
        m = NHAN.match(chu)
        if not m:
            continue
        p = e.dxf.align_point if e.dxftype() == "TEXT" and e.dxf.get("halign", 0) else e.dxf.insert
        if not ds:
            bo.append("%s tai (%.1f, %.1f): ban ve khong co duong be net DASHED" % (chu, p.x, p.y))
            continue
        i = min(range(len(ds)), key=lambda k: kc_doan((p.x, p.y), *ds[k]))
        a, b = ds[i]
        h = cao_gan(dims, a, b, cao)
        if kc_doan((p.x, p.y), a, b) > max(4 * h, 0.5 * math.hypot(b[0] - a[0], b[1] - a[1])):
            bo.append("%s tai (%.1f, %.1f): khong co duong be nao gan" % (chu, p.x, p.y))
            continue
        if i in dung:
            bo.append("%s tai (%.1f, %.1f): duong be da co nhan khac, xoa nhan trung" % (chu, p.x, p.y))
            msp.delete_entity(e)
            continue
        dung.add(i)
        msp.delete_entity(e)
        mt.ky_hieu_be(msp, a, b, m.group(1), m.group(2), h, _kieu(doc))
        da += 1
    return da, bo


def dat(doc, viec, cao=None):
    dims = chu_dim(doc)
    for v in viec:
        mt.ky_hieu_be(doc.modelspace(), v["a"], v["b"], v["huong"], v.get("goc", 90), cao_gan(dims, v["a"], v["b"], v.get("cao", cao)), _kieu(doc))
    return len(viec), []


def luu(doc, tep, ra):
    ra = Path(ra or tep)
    try:
        doc.saveas(ra)
    except PermissionError:
        ra = ra.with_name(ra.stem + " (2)" + ra.suffix)
        doc.saveas(ra)
    return str(ra)


def main(argv):
    if len(argv) < 2 or argv[0] not in ("chuan", "dat"):
        raise SystemExit(__doc__)
    lenh, tep = argv[0], argv[1]
    cao = float(argv[argv.index("--cao") + 1]) if "--cao" in argv else None
    ra = argv[argv.index("--ra") + 1] if "--ra" in argv else None
    doc, _ = recover.readfile(tep)
    da, bo = chuan(doc, cao) if lenh == "chuan" else dat(doc, json.loads(Path(argv[2]).read_text(encoding="utf-8")), cao)
    print(json.dumps({"tep": luu(doc, tep, ra), "da_dat": da, "bo_qua": bo}, ensure_ascii=False))


def _tu_kiem():
    doc = ezdxf.new()
    doc.linetypes.add("DASHED", [10, 5, -5])
    msp = doc.modelspace()
    msp.add_line((0, 100), (200, 100), dxfattribs={"layer": "0-KAKOU", "linetype": "DASHED"})
    msp.add_line((50, 0), (50, 300), dxfattribs={"layer": "0-KAKOU", "linetype": "DASHED"})
    msp.add_line((0, 0), (200, 0), dxfattribs={"layer": "0-KAKOU"})
    msp.add_text("N(90%%D)", height=12, dxfattribs={"layer": "1-SUNPOU", "color": 3, "insert": (90, 110)})
    msp.add_text("V(90%%D)", height=12, dxfattribs={"layer": "1-SUNPOU", "color": 3, "insert": (60, 150)})
    msp.add_linear_dim(base=(0, 200), p1=(0, 100), p2=(200, 100), override={"dimtxt": 2.5, "dimscale": 4}).render()
    da, bo = chuan(doc)
    t = {e.dxf.text: e for e in msp.query("TEXT")}
    assert da == 2 and not bo, (da, bo)
    n, v = t["N(90%%D)"], t["V(90%%D)"]
    assert (n.dxf.color, v.dxf.color, n.dxf.height, v.dxf.height, n.dxf.layer) == (3, 1, 20, 25, "1-SUNPOU"), (n.dxf.height, v.dxf.height)
    assert (n.dxf.halign, n.dxf.valign) == (1, 2) and tuple(n.dxf.align_point)[:2] == (100, 100) and n.dxf.rotation == 0
    assert tuple(v.dxf.align_point)[:2] == (50, 150) and v.dxf.rotation == 90
    msp2 = ezdxf.new().modelspace()
    assert mt.ky_hieu_be(msp2, (10, 0), (0, 0), "v", 135).dxf.rotation == 0
    assert mt.ky_hieu_be(msp2, (0, 10), (0, 0), "N").dxf.rotation == 90
    assert mt.ky_hieu_be(msp2, (0, 0), (0, 0), "V").dxf.text == "V(90%%D)"


if __name__ == "__main__":
    _tu_kiem()
    main(sys.argv[1:])
