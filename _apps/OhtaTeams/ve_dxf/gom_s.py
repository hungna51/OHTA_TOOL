"""Gom các DXF rời của đơn (ai\\ban_ve\\<đơn>-n.dxf) thành <đơn>-s.dxf, như lisp GOMDXF nhưng KHÔNG đóng block:
xếp từ trên xuống theo số tấm, cách nhau 20% chiều cao, chép thẳng từng đối tượng (ezdxf.xref giữ layer / kiểu chữ /
kiểu dim, chép cả DIMENSION mà Importer bỏ qua). Góc trái-trên của mỗi bản dời về (0, y).

Chạy: python gom_s.py <thư mục ban_ve> <file -s.dxf>
File ra đã bị sửa tay (giờ sửa khác lần gom trước, ghi ở <ban_ve>\\..\\gom_s.moc) hoặc đang mở → ghi "<tên> (2).dxf".
In dòng cuối "ra <đường dẫn>".
"""
import glob
import os
import re
import sys

import ezdxf
from ezdxf import bbox, xref


def so_tam(f):
    m = re.search(r"-(\d+)\.dxf$", os.path.basename(f), re.I)
    return (int(m.group(1)) if m else 10 ** 9, os.path.basename(f).lower())


def tep_ra(ra, f_moc):
    """Chưa có / đúng bản gom lần trước → ghi đè; bị sửa tay hoặc đang mở → (2)."""
    if not os.path.exists(ra):
        return ra
    moc = open(f_moc).read().strip() if os.path.exists(f_moc) else ""
    try:
        with open(ra, "r+b"):
            dang_mo = False
    except OSError:
        dang_mo = True
    if not dang_mo and moc == str(os.stat(ra).st_mtime_ns):
        return ra
    goc, duoi = os.path.splitext(ra)
    return goc + " (2)" + duoi


def gom(ban_ve, ra):
    tep = sorted((f for f in glob.glob(os.path.join(ban_ve, "*.dxf")) if " (" not in os.path.basename(f)), key=so_tam)  # bỏ bản (2)
    if not tep:
        raise SystemExit("khong co DXF trong " + ban_ve)
    dich = ezdxf.readfile(tep[0])          # nền = bản đầu (cùng môi trường vẽ: layer, kiểu chữ, kiểu dim)
    msp = dich.modelspace()
    for e in list(msp):
        msp.delete_entity(e)
    y = 0.0
    for f in tep:
        nguon = ezdxf.readfile(f)
        truoc = set(e.dxf.handle for e in msp)
        xref.load_modelspace(nguon, dich)
        moi = [e for e in msp if e.dxf.handle not in truoc]
        b = bbox.extents(moi, fast=False)
        if not b.has_data:
            continue
        dx, dy = -b.extmin.x, y - b.extmax.y
        for e in moi:
            e.translate(dx, dy, 0)
        h = b.extmax.y - b.extmin.y
        print(os.path.basename(f), len(moi), "doi tuong, cao %.1f" % h)
        y -= h + 0.2 * max(h, 1.0)
    f_moc = os.path.join(os.path.dirname(os.path.abspath(ban_ve)), "gom_s.moc")
    dung = tep_ra(ra, f_moc)
    dich.saveas(dung)
    if dung == ra:
        with open(f_moc, "w") as o:
            o.write(str(os.stat(ra).st_mtime_ns))
    print("ra", dung)
    return dung


if __name__ == "__main__":
    gom(sys.argv[1], sys.argv[2])
