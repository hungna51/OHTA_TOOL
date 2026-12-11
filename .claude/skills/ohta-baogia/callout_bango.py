"""Ghi callout báo giá (chữ đỏ, khung đỏ, mũi tên chỉ vào tấm) lên file bango.

Chạy: python -I callout_bango.py <bango vào.pdf> <bango ra.pdf> <ai\\bao_gia.txt> <spec.json> [thư mục ảnh xem]
spec.json: [{"tam": "<tên tấm>", "trang": <0-based>, "x": .., "y": .., "co": <cỡ chữ>, "tu": [x, y], "den": [x, y]}]
Toạ độ theo trang như đang nhìn (đã xoay), đơn vị point, gốc trên-trái.
"""
import fitz, json, math, os, sys

F = r"C:\Windows\Fonts\msgothic.ttc"
DO = (1, 0.08, 0.1)


def mui_ten(p, m, a, b):
    p.draw_line(fitz.Point(a) * m, fitz.Point(b) * m, color=DO, width=0.8)
    g = math.atan2(b[1] - a[1], b[0] - a[0])
    for d in (0.43, -0.43):
        q = fitz.Point(b[0] - 7 * math.cos(g + d), b[1] - 7 * math.sin(g + d))
        p.draw_line(q * m, fitz.Point(b) * m, color=DO, width=0.8)


def main(src, out, bg, spec, xem=None):
    khoi = {k.strip().splitlines()[0]: k.strip().splitlines()
            for k in open(bg, encoding="utf-8").read().strip().split("\n\n")}
    ds = json.load(open(spec, encoding="utf-8"))
    doc = fitz.open(src)
    for c in ds:
        p = doc[c["trang"]]
        m = p.derotation_matrix
        x, y, fs = c["x"], c["y"], c["co"]
        dong = [l.replace("\t", " ") for l in khoi[c["tam"]]]
        w = max(fitz.get_text_length(l, fontname="japan", fontsize=fs) for l in dong) + 8
        r = fitz.Rect(x, y, x + w, y + len(dong) * fs * 1.25 + 6)
        p.draw_rect(r * m, color=DO, width=0.8)
        for i, l in enumerate(dong):
            p.insert_text(fitz.Point(x + 4, y + 3 + fs * (1 + 1.25 * i)) * m, l, fontname="msg",
                          fontfile=F, fontsize=fs, color=DO, rotate=p.rotation)
        mui_ten(p, m, c["tu"], c["den"])
        print(c["tam"], "khung", [round(v) for v in r])
    doc.save(out)
    if xem:
        for i in sorted({c["trang"] for c in ds}):
            doc[i].get_pixmap(dpi=72).save(os.path.join(xem, f"xem_bao_gia_{i}.png"))


if __name__ == "__main__":
    main(*sys.argv[1:])
