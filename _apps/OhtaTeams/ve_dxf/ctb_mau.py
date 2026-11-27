"""Tạo kiểu in ohta_mau.ctb cho PDF xuất tự động (lệnh OHTA_XUAT_DON): giữ màu theo đối tượng / layer,
chỉ màu 4 (cyan, khó nhìn trên giấy trắng) và 7 (trắng) in thành đen.

Chạy: python ctb_mau.py [thư mục ...]
Không truyền thư mục → ghi vào thư mục Plot Styles của ZWCAD 2026 (PLOTSTYLEPATH trong registry) và AutoCAD 2027 nếu có.
In ra mỗi dòng 1 file đã ghi.
"""
import glob
import os
import sys

from ezdxf.addons import acadctb

TEN = "ohta_mau.ctb"
DEN = (4, 7)


def tao_ctb():
    ctb = acadctb.new_ctb()          # mặc định mọi màu: dùng màu đối tượng
    ctb.description = "OHTA: mau theo layer, cyan/trang in den"
    for aci in DEN:
        ctb[aci].color = (0, 0, 0)
    return ctb


def thu_muc_mac_dinh():
    ds = []
    try:
        import winreg
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r"Software\ZWSOFT\ZWCAD\2026\en-US\Profiles\Default\Config") as k:
            ds.append(winreg.QueryValueEx(k, "PLOTSTYLEPATH")[0])
    except OSError:
        pass
    ad = os.environ.get("APPDATA", "")
    ds += glob.glob(os.path.join(ad, "Autodesk", "AutoCAD 2027", "*", "*", "Plotters", "Plot Styles"))
    return [d for d in ds if d and os.path.isdir(d)]


def main(tm):
    ctb = tao_ctb()
    for d in tm or thu_muc_mac_dinh():
        f = os.path.join(d, TEN)
        ctb.save(f)
        print(f)


if __name__ == "__main__":
    # tự kiểm: cyan / trắng thành đen, màu khác giữ màu đối tượng
    _c = tao_ctb()
    assert _c[4].color == (0, 0, 0) and _c[7].color == (0, 0, 0) and _c[1].has_object_color()
    main(sys.argv[1:])
