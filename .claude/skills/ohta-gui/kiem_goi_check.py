import csv
import glob
import json
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "ohta-doc"))
import kiem_chi_tiet as kct

DUNG = "python -I kiem_goi_check.py <thư mục đơn>   |   python -I kiem_goi_check.py --test"


def doc_csv(f):
    for enc in ("utf-8-sig", "cp932"):
        try:
            with open(f, encoding=enc, newline="") as o:
                return list(csv.reader(o))
        except UnicodeDecodeError:
            continue
    return []


def kiem_goi(tm, ct, kiem_tra, ten_ban_ve, s_dxf, csv_rows, repeat_hoan_toan=False):
    loi, canh_bao = [], []
    tam = ct.get("tam") or []
    if kiem_tra is None:
        loi.append("chưa có ai/kiem_tra.json: chạy lamdon redraw (--ve-lai) trước")
    else:
        do = [v for v in kiem_tra.get("van_de") or [] if v.get("muc") == "do"]
        if do and not str(kiem_tra.get("xac_nhan") or "").strip():
            loi += [f"luật 🔴 chưa xử lý: {v.get('tam', '')}: {str(v.get('noi_dung', ''))[:90]}" for v in do]
    ma = os.path.basename(os.path.normpath(tm))
    if repeat_hoan_toan:
        return loi, canh_bao
    for i in range(1, len(tam) + 1):
        if f"{ma}-{i}.dxf" not in ten_ban_ve:
            loi.append(f"thiếu ai/ban_ve/{ma}-{i}.dxf (có {len(tam)} tấm trong chi_tiet.json)")
    if s_dxf is None:
        loi.append(f"thiếu {ma}-s.dxf: chưa gom")
    elif ten_ban_ve and s_dxf < max(ten_ban_ve.values()) - 2:
        loi.append(f"{ma}-s.dxf cũ hơn ai/ban_ve: sửa ban_ve xong chưa gom lại vào -s.dxf")
    if not csv_rows:
        canh_bao.append(f"không có {ma}.csv: bỏ qua so CSV (send-check tự đòi CSV khi đơn có Công ty cấp 1)")
    else:
        dong = [r for r in csv_rows[1:] if r and r[0].strip()]
        if len(dong) != len(tam):
            loi.append(f"{ma}.csv có {len(dong)} dòng tấm, chi_tiet.json có {len(tam)} tấm")
        for i, (t, r) in enumerate(zip(tam, dong), 1):
            ten = str(t.get("ten") or "").split(" ")[0]
            if r[0] not in (ten, f"{ma}-{i}", f"{ma}-{ten}"):
                loi.append(f"CSV dòng '{r[0]}' không khớp tấm '{ten}' (thứ tự hoặc tên khác)")
                continue
            if kct.so(r[1]) != kct.so(t.get("Q")):
                loi.append(f"{ten}: CSV 数量={r[1]} khác Q={t.get('Q')}")
            if r[2].strip() != str(t.get("M") or "").strip():
                loi.append(f"{ten}: CSV 材質={r[2]} khác M={t.get('M')}")
            if kct.so(r[3]) != kct.so(t.get("T")):
                loi.append(f"{ten}: CSV 板厚={r[3]} khác T={t.get('T')}")
    return loi, canh_bao


def kiem_doc_lap(cdl, moc_cdl, moc_goi):
    if cdl is None:
        return ["chưa có ai/check_doc_lap.json: chạy bước 5 (subagent check độc lập, ohta-lamdon/check_doc_lap.md), không tự check"]
    if moc_goi and moc_cdl < moc_goi - 2:
        return ["check_doc_lap.json cũ hơn gói (-s.dxf / CSV / 番号.pdf): sửa xong phải chạy lại bước 5"]
    if str(cdl.get("ket_qua") or "").upper() == "OK" or str(cdl.get("xac_nhan") or "").strip():
        return []
    return [f"check độc lập: {v.get('tam', '')}: {str(v.get('mo_ta', ''))[:90]}" for v in cdl.get("van_de") or []] or \
        ["check độc lập chưa OK (ket_qua khác OK, không có van_de)"]


def chay(tm):
    ma = os.path.basename(os.path.normpath(tm))
    with open(os.path.join(tm, "ai", "chi_tiet.json"), encoding="utf-8") as o:
        ct = json.load(o)
    ohta = kct.tim_ohta_tool()
    loi, canh_bao = kct.kiem(ct, kct.doc_catalog(ohta), kct.ds_mau(ohta))
    cho = [s for s in loi if s.startswith("đơn: câu hỏi chưa có trả lời")]
    loi = [s for s in loi if s not in cho]
    canh_bao += [s + " (đơn sẽ còn trạng thái Câu hỏi - xác nhận)" for s in cho]
    f_kt = os.path.join(tm, "ai", "kiem_tra.json")
    kiem_tra = json.load(open(f_kt, encoding="utf-8")) if os.path.isfile(f_kt) else None
    if kiem_tra is not None and os.path.getmtime(f_kt) < os.path.getmtime(os.path.join(tm, "ai", "chi_tiet.json")) - 2:
        canh_bao.append("kiem_tra.json cũ hơn chi_tiet.json: chạy lại lamdon redraw để luật kiểm bản mới")
    ten_ban_ve = {os.path.basename(p): os.path.getmtime(p) for p in glob.glob(os.path.join(tm, "ai", "ban_ve", "*.dxf"))}
    f_s = os.path.join(tm, f"{ma}-s.dxf")
    f_s2 = os.path.join(tm, f"{ma}-s (2).dxf")
    co_s = os.path.isfile(f_s)
    if co_s and os.path.isfile(f_s2) and os.path.getmtime(f_s2) > os.path.getmtime(f_s):
        canh_bao.append(f"{ma}-s (2).dxf mới hơn -s.dxf: -s.dxf đã sửa tay, bản gom mới nằm ở (2), xem lại trước khi gửi")
    repeat_hoan_toan = not co_s and os.path.isfile(os.path.join(tm, f"{ma}-rp.csv"))
    l2, c2 = kiem_goi(tm, ct, kiem_tra, ten_ban_ve, os.path.getmtime(f_s) if co_s else None,
                      doc_csv(os.path.join(tm, f"{ma}.csv")) if os.path.isfile(os.path.join(tm, f"{ma}.csv")) else [],
                      repeat_hoan_toan)
    loi += l2
    canh_bao += c2
    if not repeat_hoan_toan:
        f_cdl = os.path.join(tm, "ai", "check_doc_lap.json")
        goi = [f for f in (f_s, os.path.join(tm, f"{ma}.csv"), os.path.join(tm, f"{ma}-番号.pdf")) if os.path.isfile(f)]
        loi += kiem_doc_lap(json.load(open(f_cdl, encoding="utf-8")) if os.path.isfile(f_cdl) else None,
                            os.path.getmtime(f_cdl) if os.path.isfile(f_cdl) else 0,
                            max((os.path.getmtime(f) for f in goi), default=0))
    for s in canh_bao:
        print("CANH BAO", s)
    for s in loi:
        print("LOI", s)
    print(f"{'DUOC GUI CHECK' if not loi else 'CHUA DUOC GUI'}: {ma}, {len(loi)} lỗi, {len(canh_bao)} cảnh báo")
    return 1 if loi else 0


def tu_kiem():
    ct = {"tam": [{"ten": "1-1 a", "Q": "2", "M": "SS400", "T": "6"}, {"ten": "1-2", "Q": "1", "M": "SS400", "T": "9"}]}
    kt = {"van_de": [{"muc": "vang"}], "xac_nhan": ""}
    bv = {"1-1.dxf": 100.0, "1-2.dxf": 100.0}
    rows = [["h"], ["1-1", "2", "SS400", "6.0"], ["1-2", "1", "SS400", "9"]]
    assert kiem_goi("x/1", ct, kt, bv, 200.0, rows) == ([], []), kiem_goi("x/1", ct, kt, bv, 200.0, rows)
    assert kiem_goi("x/1", ct, {"van_de": [{"muc": "do"}]}, bv, 200.0, rows)[0]
    assert not kiem_goi("x/1", ct, {"van_de": [{"muc": "do"}], "xac_nhan": "ok"}, bv, 200.0, rows)[0]
    assert kiem_goi("x/1", ct, None, bv, 200.0, rows)[0]
    assert kiem_goi("x/1", ct, kt, {"1-1.dxf": 100.0}, 200.0, rows)[0]
    assert kiem_goi("x/1", ct, kt, bv, 50.0, rows)[0]
    assert kiem_goi("x/1", ct, kt, bv, None, rows)[0]
    assert kiem_goi("x/1", ct, kt, bv, 200.0, rows[:2])[0]
    assert not kiem_goi("x/1", ct, kt, {}, None, [], repeat_hoan_toan=True)[0]
    assert not kiem_goi("x/1", ct, kt, bv, 200.0, [])[0]
    assert kiem_goi("x/1", ct, kt, bv, 200.0, [rows[0], ["1-1", "3", "SS400", "6"], rows[2]])[0]
    assert kiem_goi("x/1", ct, kt, bv, 200.0, [rows[0], ["1-1", "2", "SUS304", "6"], rows[2]])[0]
    assert kiem_goi("x/1", ct, kt, bv, 200.0, [rows[0], ["1-1", "2", "SS400", "4.5"], rows[2]])[0]
    assert kiem_doc_lap(None, 0, 100.0)
    assert kiem_doc_lap({"ket_qua": "OK"}, 50.0, 100.0)
    assert not kiem_doc_lap({"ket_qua": "OK"}, 150.0, 100.0)
    assert kiem_doc_lap({"ket_qua": "LOI", "van_de": [{"tam": "1", "mo_ta": "X 2015.5 khac dim khach 2015.4"}]}, 150.0, 100.0)
    assert not kiem_doc_lap({"ket_qua": "LOI", "van_de": [{"tam": "1"}], "xac_nhan": "phu trach dong y"}, 150.0, 100.0)
    print("tu kiem: dat")
    return 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    if len(sys.argv) != 2:
        print(DUNG)
        sys.exit(2)
    sys.exit(tu_kiem() if sys.argv[1] == "--test" else chay(sys.argv[1]))
