"""Bộ kiểm -番号 của tham_khao.py: chỉ ghép trang phiếu của chính đơn được nêu (không cần môi trường vẽ).

    python thu_tham_khao.py

Nhãn đầu trang lấy từ mẫu thật: 129231-番号 ("128462 ー参考", "127877-参考" — đơn đời trước), 128125-番号 ("125057 参考"),
đều là chú thích FreeText; trang 129231 còn bị xoay 90°.
"""
import json
import os
import sys
import tempfile

sys.dont_write_bytecode = True
import tham_khao as tk  # noqa: E402

fitz = tk._fitz()


def phieu(tep, nhan, xoay):
    """Mỗi trang một chú thích FreeText ở đầu trang đang nhìn (None = trang không nhãn)."""
    d = fitz.open()
    for s in nhan:
        p = d.new_page(width=600, height=400)
        p.set_rotation(xoay)
        if s:
            r = fitz.Rect(100, 12, 300, 32)
            p.add_freetext_annot((r * p.derotation_matrix).normalize(), s, fontname="japan", rotate=xoay)
    d.save(tep)
    d.close()
    return tep


# (đơn được nêu, nhãn từng trang, số trang của chính đơn)
MAU = [
    ("129231", ["129231", "128462 ー参考", "127877-参考"], 1),
    ("129231", ["129231", "127877-参考"], 1),
    ("129231", ["129231", "127877－参考"], 1),
    ("128125", [None, "125057 参考"], 1),
    ("128125", [None, "参考125057"], 1),
    ("129231", ["129231", None], 2),              # trang 2 của chính đơn
    ("129231", ["129231", "129231 ー参考"], 2),   # nhãn mang mã của chính đơn
]


def main():
    hong = 0
    with tempfile.TemporaryDirectory() as tm:
        for i, (ma, nhan, can) in enumerate(MAU):
            for xoay in (0, 90):
                with fitz.open(phieu(os.path.join(tm, "%d-%d.pdf" % (i, xoay)), nhan, xoay)) as d:
                    ra = tk.so_trang_rieng(d, ma)
                if ra != can:
                    hong += 1
                    print("FAIL so_trang_rieng %s %s xoay %d: %d, cần %d" % (ma, nhan, xoay, ra, can))
        viec = os.path.join(tm, "viec.json")
        with open(viec, "w", encoding="utf-8") as o:
            json.dump({"ra": os.path.join(tm, "ra.pdf"), "trang_chinh": [phieu(os.path.join(tm, "moi.pdf"), [None], 0)], "nhan": [],
                       "tham_khao": [{"ma": "129231", "pdf": os.path.join(tm, "0-90.pdf")}]}, o)
        ra = tk.bango(viec)["trang"]
        if ra != 2:
            hong += 1
            print("FAIL bango: %d trang, cần 2 (đơn mới + 1 trang của 129231)" % ra)
    print("Tong: %s" % ("OK" if not hong else "%d FAIL" % hong))
    return 1 if hong else 0


if __name__ == "__main__":
    sys.exit(main())
