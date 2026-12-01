"""Anh cau hoi xac nhan: trai = vung cat ban ve khach (khung do), phai = so do phong to so sanh phuong an.

Chay:  python -I anh_hoi.py <thu muc don>\\ai\\hoi_Qn.json   ->  hoi_Qn.png canh tep json
Mau du lieu: mau_anh_hoi.json (don 131539 Q2). Toa do so do la mm, y huong len (nhu DXF).
"""
import json, math, sys
from pathlib import Path

import fitz
from PIL import Image, ImageDraw, ImageFont

MAU = {"xanh": (31, 111, 190), "do": (216, 40, 30), "den": (20, 20, 20), "xam": (130, 130, 130)}
NET = {"lien": None, "dut": (7, 5), "tam": (12, 4)}
S = 2                      # ve gap doi roi thu nho cho net muot
CAO, RONG_PHAI = 900, 1020


def ve(spec_path):
    spec_path = Path(spec_path)
    d_ = json.loads(spec_path.read_text(encoding="utf-8"))
    font = lambda c: ImageFont.truetype(r"C:\Windows\Fonts\meiryo.ttc", c * S)  # co chu Nhat

    # --- trai: cat trang PDF theo ti le 0..1 cua trang (da xoay) ---
    page = fitz.open(spec_path.parent / d_["pdf"])[d_["trang"] - 1]
    W, H = page.rect.width, page.rect.height
    x0, y0, x1, y1 = d_["cat"]
    cao = (CAO - 60) * S
    zoom = cao / ((y1 - y0) * H)
    pm = page.get_pixmap(matrix=fitz.Matrix(zoom, zoom), clip=fitz.Rect(x0 * W, y0 * H, x1 * W, y1 * H))
    trai = Image.frombytes("RGB", (pm.width, pm.height), pm.samples)

    goc = trai.width
    im = Image.new("RGB", (goc + RONG_PHAI * S, CAO * S), "white")
    im.paste(trai, (0, 60 * S))
    d = ImageDraw.Draw(im)
    d.text((12 * S, 14 * S), d_["tieu_de_trai"], font=font(18), fill=MAU["den"])
    for kx0, ky0, kx1, ky1 in d_.get("khung", []):
        d.rectangle([(kx0 - x0) * W * zoom, 60 * S + (ky0 - y0) * H * zoom,
                     (kx1 - x0) * W * zoom, 60 * S + (ky1 - y0) * H * zoom], outline=MAU["do"], width=3 * S)
    d.line([goc, 0, goc, CAO * S], fill=MAU["xam"], width=S)
    d.text((goc + 20 * S, 14 * S), d_["tieu_de_phai"], font=font(18), fill=MAU["den"])

    # --- phai: so do, tu co theo khung chua moi diem ---
    def diem_cua(n):
        if "diem" in n:
            return n["diem"]
        cx, cy, r, g0, g1 = n["cung"]
        goc_ = [math.radians(g0 + (g1 - g0) * i / 90) for i in range(91)]
        return [(cx + r * math.cos(g), cy + r * math.sin(g)) for g in goc_]

    tat_ca = [p for n in d_["net"] for p in diem_cua(n)]
    tat_ca += [p for m in d_.get("dim", []) for p in (m["tu"], m["den"], _lech(m)[0], _lech(m)[1])]
    tat_ca += [c["tai"] for c in d_.get("chu", [])]
    xs, ys = [p[0] for p in tat_ca], [p[1] for p in tat_ca]
    vung = (goc + 90 * S, 130 * S, goc + (RONG_PHAI - 90) * S, (CAO - 60) * S)
    k = min((vung[2] - vung[0]) / (max(xs) - min(xs) or 1), (vung[3] - vung[1]) / (max(ys) - min(ys) or 1))
    ox = (vung[0] + vung[2]) / 2 - k * (min(xs) + max(xs)) / 2
    oy = (vung[1] + vung[3]) / 2 + k * (min(ys) + max(ys)) / 2
    P = lambda p: (ox + k * p[0], oy - k * p[1])

    def duong(pts, mau, rong, kieu="lien"):
        pts = [P(p) for p in pts]
        if NET[kieu] is None:
            d.line(pts, fill=MAU[mau], width=round(rong * S), joint="curve")
            return
        a, b = (v * S for v in NET[kieu])
        dang_ve, con = True, a
        for p, q in zip(pts, pts[1:]):
            dai, t = math.dist(p, q), 0.0
            while dai - t > 1e-6:
                buoc = min(con, dai - t)
                if dang_ve:
                    noi = lambda s: (p[0] + (q[0] - p[0]) * s / dai, p[1] + (q[1] - p[1]) * s / dai)
                    d.line([noi(t), noi(t + buoc)], fill=MAU[mau], width=round(rong * S))
                t += buoc
                con -= buoc
                if con <= 1e-6:
                    dang_ve = not dang_ve
                    con = a if dang_ve else b

    tran = []

    def chu(px, s, mau, co, neo):
        hop = d.textbbox(px, s, font=font(co), anchor=neo)
        if hop[0] < goc or hop[2] > im.width or hop[1] < 0 or hop[3] > im.height:
            tran.append(s)
        d.text(px, s, font=font(co), fill=MAU[mau], anchor=neo)

    x = goc + 40 * S
    for c in d_.get("chu_thich", []):
        mau, kieu, s = c["mau"], c.get("kieu", "lien"), c["chu"]
        a, b = NET[kieu] or (40, 0)
        for i in range(0, 40, a + b):
            d.line([x + i * S, 75 * S, x + min(i + a, 40) * S, 75 * S], fill=MAU[mau], width=3 * S)
        chu((x + 50 * S, 75 * S), s, "den", 13, "lm")
        x += 80 * S + d.textlength(s, font=font(13))

    for n in d_["net"]:
        duong(diem_cua(n), n.get("mau", "den"), n.get("rong", 3 if n.get("kieu", "lien") == "lien" else 2), n.get("kieu", "lien"))
    for px, py, mau in d_.get("cham", []):
        cx, cy = P((px, py))
        d.ellipse([cx - 5 * S, cy - 5 * S, cx + 5 * S, cy + 5 * S], fill=MAU[mau])
    for m in d_.get("dim", []):
        a, b = _lech(m)
        duong([m["tu"], a], "xam", 1)
        duong([m["den"], b], "xam", 1)
        duong([a, b], "den", 1)
        pa, pb = P(a), P(b)
        dai = math.dist(pa, pb)
        ux, uy = (pb[0] - pa[0]) / dai, (pb[1] - pa[1]) / dai
        for (tx, ty), h in ((pa, 1), (pb, -1)):
            gx, gy = tx + h * ux * 13 * S, ty + h * uy * 13 * S
            d.polygon([(tx, ty), (gx - uy * 5 * S, gy + ux * 5 * S), (gx + uy * 5 * S, gy - ux * 5 * S)], fill=MAU["den"])
        giua = ((pa[0] + pb[0]) / 2, (pa[1] + pb[1]) / 2)
        if abs(ux) > abs(uy):
            chu((giua[0], giua[1] - 18 * S), m["chu"], m.get("mau", "den"), 18, "mm")
        else:
            chu((giua[0] + 10 * S, giua[1]), m["chu"], m.get("mau", "den"), 18, "lm")
    for c in d_.get("chu", []):
        if "chi_toi" in c:
            duong([c["tai"], c["chi_toi"]], "xam", 1)
        chu(P(c["tai"]), c["chu"], c.get("mau", "den"), c.get("co", 14), c.get("neo", "mm"))

    ra = spec_path.with_suffix(".png")
    im.resize((im.width // S, im.height // S), Image.LANCZOS).save(ra)
    return ra, tran


def _lech(m):
    """Hai dau duong kich thuoc: dim ngang doi theo y, dim doc doi theo x, bang 'lech' mm."""
    (x1, y1), (x2, y2), l = m["tu"], m["den"], m["lech"]
    if m.get("huong", "ngang") == "ngang":
        y = (max if l > 0 else min)(y1, y2) + l
        return (x1, y), (x2, y)
    x = (max if l > 0 else min)(x1, x2) + l
    return (x, y1), (x, y2)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    ra, tran = ve(sys.argv[1])
    print(ra)
    if tran:
        sys.exit("CHU TRAN KHUNG (doi 'tai' / 'neo'): " + " | ".join(tran))
