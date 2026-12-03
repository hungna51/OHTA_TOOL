import csv
import io
import math
import re
import sys
from collections import Counter
from pathlib import Path

import ezdxf

LAYER_HOP_LE = {"0-KAKOU", "3-KEGAKI", "4-SHT", "2-F-NAME"}
LOAI_CAM = {"DIMENSION", "MTEXT", "INSERT", "HATCH", "LEADER", "MLEADER", "XLINE", "RAY", "WIPEOUT"}
LOAI_NET = {"LINE", "ARC"}
BACKSLASH = chr(92)


def tim_tep(thu_muc):
    goc = Path(thu_muc)
    a = [p for p in goc.rglob("*") if re.search(r"-a\.dxf$", p.name, re.I) and "dvl" not in p.name.lower() and "(2)" not in p.name]
    c = [p for p in goc.rglob("*.csv") if not re.search(r"data|truoc|-rp", p.name, re.I)]
    if not a:
        raise SystemExit("Không thấy file A (<mã>-A.dxf) trong " + str(goc))
    if not c:
        raise SystemExit("Không thấy CSV trong " + str(goc))
    return a[0], c[0]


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
                m = re.match(r"^([NMTQ])=(.*)$", d)
                if m:
                    muc.append((m.group(1), m.group(2).strip(), e.dxf.insert))
    ten = [(v, p) for k, v, p in muc if k == "N"]
    kq = {}
    for v, p in ten:
        kq[v] = {"N": v, "_p": p}
    for k, v, p in muc:
        if k in "MTQ" and ten:
            gan = min(ten, key=lambda t: abs(p.x - t[1].x) + abs(p.y - t[1].y))[0]
            kq[gan].setdefault(k, v)
    return kq


def diem_ho(msp):
    cac_dau = Counter()
    doan, cung = [], []
    for e in msp:
        if e.dxf.layer != "0-KAKOU" or e.dxftype() not in LOAI_NET:
            continue
        if e.dxftype() == "LINE":
            a, b = e.dxf.start, e.dxf.end
            p, q = (round(a.x, 2), round(a.y, 2)), (round(b.x, 2), round(b.y, 2))
            doan.append((p, q))
        else:
            c, r = e.dxf.center, e.dxf.radius
            s, t = math.radians(e.dxf.start_angle), math.radians(e.dxf.end_angle)
            p = (round(c.x + r * math.cos(s), 2), round(c.y + r * math.sin(s), 2))
            q = (round(c.x + r * math.cos(t), 2), round(c.y + r * math.sin(t), 2))
            cung.append((c.x, c.y, r, e.dxf.start_angle % 360, e.dxf.end_angle % 360))
        cac_dau[p] += 1
        cac_dau[q] += 1
    ho = []
    for p, n in cac_dau.items():
        if n % 2 == 0:
            continue
        if any(q != p and abs(q[0] - p[0]) < 0.05 and abs(q[1] - p[1]) < 0.05 for q in cac_dau):
            continue
        if tren_doan(p, doan) or tren_cung(p, cung):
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


def tren_cung(p, cung):
    for cx, cy, r, s, e in cung:
        if abs(math.hypot(p[0] - cx, p[1] - cy) - r) >= 0.05:
            continue
        ang = math.degrees(math.atan2(p[1] - cy, p[0] - cx)) % 360
        if (s <= e and s - 0.1 <= ang <= e + 0.1) or (s > e and (ang >= s - 0.1 or ang <= e + 0.1)):
            return True
    return False


def kiem(thu_muc):
    fa, fc = tim_tep(thu_muc)
    doc = ezdxf.readfile(fa)
    msp = doc.modelspace()
    csv_hang = doc_csv(fc)
    fname = gom_fname(msp)
    loi = []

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

    tong_a = sum(float(g.get("Q", 0) or 0) for g in fname.values())
    tong_c = sum(float(r[1]) for r in csv_hang.values() if r[1].replace(".", "").isdigit())
    print("%s | CSV %d dòng, file A %d tấm | tổng Q CSV %g, file A %g" % (fa.name, len(csv_hang), len(fname), tong_c, tong_a))
    for x in loi:
        print("  ! " + x)
    if not loi:
        print("  Khớp, không có vấn đề")
    return len(loi)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    if len(sys.argv) < 2:
        raise SystemExit("python -I kiem_file_a.py <thư mục chứa <mã>-A.dxf và <mã>.csv> [thư mục khác ...]")
    for t in sys.argv[1:]:
        kiem(t)
