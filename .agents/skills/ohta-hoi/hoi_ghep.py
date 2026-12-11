r"""To hoi khach dang ghep: MOI CAU MOT TRANG = cat phieu (注文書) + cat ban ve + mot callout,
mui ten gap khuc ngang/doc di ra tu MOT goc o giua canh hop, re nhanh toi tung khung.

Chay:  python -I hoi_ghep.py <tep json> vi|ja
  vi -> <ma>-hoi-khach-VI.pdf (duyet truoc) ; ja -> <ma>-お問い合わせ.pdf ; kem <ten>-<trang>.png de xem
Duong dan trong json tinh tu thu muc chua json. Toa do vung / khung: point tren trang KHACH DA XOAY
(nhu nguoi nhin, = pixel cua page.get_pixmap(dpi=72)). Toa do hop / diem qua: point tren trang ghep A4 ngang (842x595).
Diem trong "qua": so, hoac chuoi "g", "g+15", "k", "k-10" (g = goc, k = diem dich, theo truc tuong ung).
Mau: D:\OneDrive - OFT\DTK\131871\ai\hoi_ghep.json
"""
import json, math, sys
from pathlib import Path

import fitz

DO = (0.85, 0, 0)
FONTS = {"vi": r"C:\Windows\Fonts\arial.ttf", "ja": r"C:\Windows\Fonts\meiryo.ttc"}
W, H = 842, 595


def gia_tri(v, g, k):
    if isinstance(v, (int, float)):
        return v
    v = v.replace(" ", "")
    co = {"g": g, "k": k}[v[0]]
    return co + (float(v[1:]) if len(v) > 1 else 0)


def mui_ten(p, pts):
    for a, b in zip(pts[:-1], pts[1:]):
        p.draw_line(a, b, color=DO, width=1)
    a, b = pts[-2], pts[-1]
    g = math.atan2(b[1] - a[1], b[0] - a[0])
    for d in (0.43, -0.43):
        p.draw_line((b[0] - 8 * math.cos(g + d), b[1] - 8 * math.sin(g + d)), b, color=DO, width=1)


def diem_canh(r, canh):
    cx, cy = (r.x0 + r.x1) / 2, (r.y0 + r.y1) / 2
    return {"tren": (cx, r.y0), "duoi": (cx, r.y1), "trai": (r.x0, cy), "phai": (r.x1, cy)}[canh]


def chay(spec, lang):
    spec = Path(spec).resolve()
    g = json.loads(spec.read_text(encoding="utf-8"))
    tm = spec.parent
    src = fitz.open(tm / g["pdf"])
    ff = FONTS[lang]
    font = fitz.Font(fontfile=ff)
    vung = {k: (v[0] - 1, fitz.Rect(v[1:])) for k, v in g["vung"].items()}
    khung = {k: (v[0] - 1, fitz.Rect(v[1:])) for k, v in g["khung"].items()}
    doc = fitz.open()
    for c in g["cau"]:
        p = doc.new_page(width=W, height=H)
        p.insert_font(fontname="f", fontfile=ff)
        p.insert_text((20, 38), g["tieu"][lang].format(n=c["so"]), fontname="f", fontsize=15, color=DO)
        dat = {}
        for ten, x, y, s in c["cat"]:
            pg, clip = vung[ten]
            dst = fitz.Rect(x, y, x + clip.width * s, y + clip.height * s)
            p.insert_image(dst, pixmap=src[pg].get_pixmap(dpi=220, clip=clip))
            p.draw_rect(dst, color=(0.6, 0.6, 0.6), width=0.5)
            dat[pg] = (clip, dst, s)
        o_k = {}
        for ten in {n["khung"] for n in c["nhanh"]}:
            pg, r = khung[ten]
            clip, dst, s = dat[pg]
            q = fitz.Rect(dst.x0 + (r.x0 - clip.x0) * s, dst.y0 + (r.y0 - clip.y0) * s,
                          dst.x0 + (r.x1 - clip.x0) * s, dst.y0 + (r.y1 - clip.y0) * s)
            p.draw_rect(q, color=DO, width=1.6)
            o_k[ten] = q
        lines = c[lang] + [g["cuoi"][lang]]
        fs = c.get("co", 10)
        w = max(font.text_length(l, fontsize=fs) for l in lines) + 14
        hop = fitz.Rect(c["hop"][0], c["hop"][1], c["hop"][0] + w, c["hop"][1] + len(lines) * fs * 1.45 + 10)
        goc = diem_canh(hop, c["goc"])
        for n in c["nhanh"]:
            dich = diem_canh(o_k[n["khung"]], n["canh"])
            pts = [goc] + [(gia_tri(x, goc[0], dich[0]), gia_tri(y, goc[1], dich[1])) for x, y in n.get("qua", [])] + [dich]
            mui_ten(p, pts)
        p.draw_rect(hop, color=DO, fill=(1, 1, 1), width=1.4)
        for i, l in enumerate(lines):
            p.insert_text((hop.x0 + 7, hop.y0 + 5 + fs * (1 + 1.45 * i)), l, fontname="f", fontsize=fs, color=DO)
        if hop.x1 > W or hop.y1 > H:
            raise SystemExit(f"Cau {c['so']}: hop tran trang {hop} - doi 'hop' hoac giam 'co'.")
    out = tm / (f"{g['ma']}-hoi-khach-VI.pdf" if lang == "vi" else f"{g['ma']}-お問い合わせ.pdf")
    doc.save(out, garbage=3, deflate=True)
    for i in range(len(doc)):
        doc[i].get_pixmap(dpi=90).save(out.with_name(f"{out.stem}-{i + 1}.png"))
    print(out, len(doc))


if __name__ == "__main__":
    assert gia_tri("g+15", 100, 0) == 115 and gia_tri("k", 0, 7) == 7 and gia_tri(3, 0, 0) == 3
    chay(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "vi")
