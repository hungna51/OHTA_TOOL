r"""PDF cau hoi xac nhan (tieng Viet) cho phu trach / nguoi trich don, khi don co tu 2 cau tro len.

Chay:  python -I pdf_hoi.py <thu muc don>   ->  <thu muc don>\ai\<ma>-hoi-xac-nhan-VI.pdf
Doc ai\hoi_dap.json ({ma|q, tam, cau_hoi, de_xuat, anh, tra_loi}); chi dua cau CHUA co tra_loi, tru khi them --tat-ca.
Khong tao ban tieng Nhat (chi lam khi nguoi dung bao gui khach).
"""
import json, sys
from pathlib import Path

import fitz

FONT = r"C:\Windows\Fonts\arial.ttf"
FONT_B = r"C:\Windows\Fonts\arialbd.ttf"
W, H, L, T, B = 595, 842, 50, 50, 50
RONG = W - 2 * L


def boc(font, text, size, rong):
    dong = []
    for doan in str(text).split("\n"):
        cur = ""
        for tu in doan.split(" "):
            thu = (cur + " " + tu).strip()
            if cur and font.text_length(thu, size) > rong:
                dong.append(cur)
                cur = tu
            else:
                cur = thu
        dong.append(cur)
    return dong


def chay(thu_muc, tat_ca=False):
    tm = Path(thu_muc).resolve()
    ma_don = tm.name
    hd = json.loads((tm / "ai" / "hoi_dap.json").read_text(encoding="utf-8"))
    cau = [c for c in hd if tat_ca or not c.get("tra_loi")]
    if not cau:
        raise SystemExit("Khong co cau hoi nao chua tra loi.")
    f, fb = fitz.Font(fontfile=FONT), fitz.Font(fontfile=FONT_B)
    doc = fitz.open()
    st = {"p": None, "y": 0}

    def trang():
        st["p"] = doc.new_page(width=W, height=H)
        st["y"] = T

    def chu(text, font, size, mau=(0, 0, 0), thut=0):
        if any(ord(ch) > 0x2E7F for ch in str(text)):
            font = jp
        for d in boc(font, text, size, RONG - thut):
            if st["y"] + size * 1.4 > H - B:
                trang()
            tw = fitz.TextWriter(st["p"].rect)
            tw.append((L + thut, st["y"] + size), d, font=font, fontsize=size)
            tw.write_text(st["p"], color=mau)
            st["y"] += size * 1.4

    jp = fitz.Font(fontfile=r"C:\Windows\Fonts\meiryo.ttc")
    trang()
    chu(f"Don {ma_don} - cau hoi xac nhan ({len(cau)} cau)", fb, 15)
    st["y"] += 8
    for c in cau:
        ten = c.get("ma") or c.get("q") or ""
        if st["y"] > H - 160:
            trang()
        chu(f"{ten}" + (f" - tam {c['tam']}" if c.get("tam") else ""), fb, 12, (0.1, 0.2, 0.6))
        chu(c.get("cau_hoi") or c.get("q") or "", f, 11)
        if c.get("de_xuat"):
            chu("De xuat: " + c["de_xuat"], fb, 11, (0.05, 0.4, 0.1))
        anh = c.get("anh")
        if anh and Path(anh).exists():
            pm = fitz.Pixmap(anh)
            tl = min(RONG / pm.width, 330 / pm.height)
            w, h = pm.width * tl, pm.height * tl
            if st["y"] + h > H - B:
                trang()
            st["p"].insert_image(fitz.Rect(L, st["y"] + 4, L + w, st["y"] + 4 + h), filename=anh)
            st["y"] += h + 10
        st["y"] += 14
    out = tm / "ai" / f"{ma_don}-hoi-xac-nhan-VI.pdf"
    doc.save(out, garbage=3, deflate=True)
    print(out)


if __name__ == "__main__":
    a = [x for x in sys.argv[1:] if not x.startswith("--")]
    chay(a[0], "--tat-ca" in sys.argv)
