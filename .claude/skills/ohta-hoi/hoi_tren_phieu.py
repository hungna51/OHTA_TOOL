r"""To hoi khach viet thang tren trang PDF cua khach -> <thu muc json>\<ma>-お問い合わせ.pdf (+ .png de xem lai).

Chay:  python -I hoi_tren_phieu.py <tep json>     (duong dan trong json tinh tu thu muc chua json)
Toa do = ti le 0..1 cua trang DA XOAY (nhu nguoi nhin thay), goc trai tren.
{
  "pdf": "goc/131733.pdf", "trang": 1, "ma": "131733",
  "o_ma": [0.07, 0.035, 0.27, 0.095],
  "khung": [{"o": [0.352, 0.742, 0.442, 0.802], "so": "①"}],
  "hoi": {"o": [0.468, 0.455, 0.955, 0.64], "chu": "①...\nA：...\nB：...", "co": 9.5,
          "anh": "hoi_Q4.png", "cat_anh": [0.495, 0.25, 0.965, 0.73]}
}
"""
import json, sys, tempfile
from pathlib import Path

import fitz
from PIL import Image

DO = (0.85, 0, 0)
FONT = r"C:\Windows\Fonts\meiryo.ttc"


def chay(spec):
    spec = Path(spec).resolve()
    g = json.loads(spec.read_text(encoding="utf-8"))
    tm = spec.parent
    src = fitz.open(tm / g["pdf"])
    doc = fitz.open()
    doc.insert_pdf(src, from_page=g.get("trang", 1) - 1, to_page=g.get("trang", 1) - 1)
    p = doc[0]
    W, H, M, ROT = p.rect.width, p.rect.height, p.derotation_matrix, p.rotation
    R = lambda o: fitz.Rect(o[0] * W, o[1] * H, o[2] * W, o[3] * H)
    U = lambda r: (r * M).normalize()
    p.insert_font(fontname="jp", fontfile=FONT)
    chu = lambda pt, s, co: p.insert_text(pt * M, s, fontname="jp", fontsize=co, color=DO, rotate=ROT)

    mk = R(g.get("o_ma", [0.07, 0.035, 0.27, 0.095]))
    p.draw_rect(U(mk), color=DO, fill=(1, 1, 1), width=1.5)
    chu(fitz.Point(mk.x0 + 8, mk.y1 - mk.height * 0.3), f"オオタNo. {g['ma']}", 15)

    for k in g.get("khung", []):
        r = R(k["o"])
        p.draw_rect(U(r), color=DO, width=1.8)
        if k.get("so"):
            chu(fitz.Point(r.x1 + 3, r.y0 + 12), k["so"], 12)

    h = g["hoi"]
    o = R(h["o"])
    p.draw_rect(U(o), color=DO, fill=(1, 1, 1), width=1.2)
    rong_chu = 0.56 if h.get("anh") else 1.0
    t = fitz.Rect(o.x0 + 6, o.y0 + 6, o.x0 + o.width * rong_chu - 4, o.y1 - 4)
    if p.insert_textbox(U(t), h["chu"], fontname="jp", fontsize=h.get("co", 9.5), color=DO, lineheight=1.35, rotate=ROT) < 0:
        raise SystemExit("Chu khong vua o 'hoi': noi o hoac giam 'co'.")
    if h.get("anh"):
        im = Image.open(tm / h["anh"])
        c = h.get("cat_anh", [0, 0, 1, 1])
        im = im.crop((int(im.width * c[0]), int(im.height * c[1]), int(im.width * c[2]), int(im.height * c[3])))
        tam = Path(tempfile.gettempdir()) / f"hoi_tren_phieu_{g['ma']}.png"
        im.save(tam)
        r = fitz.Rect(o.x0 + o.width * 0.57, o.y0 + 4, o.x1 - 4, o.y1 - 4)
        k = min(r.width / im.width, r.height / im.height)
        p.insert_image(U(fitz.Rect(r.x0, r.y0, r.x0 + im.width * k, r.y0 + im.height * k)), filename=str(tam), rotate=ROT)

    out = tm / f"{g['ma']}-お問い合わせ.pdf"
    doc.save(out, garbage=3, deflate=True)
    p.get_pixmap(dpi=110).save(out.with_suffix(".png"))
    print(out)


if __name__ == "__main__":
    chay(sys.argv[1])
