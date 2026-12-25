import csv
import glob
import json
import os
import re
import sys

DUNG = "python -I kiem_chi_tiet.py <thư mục đơn>   |   python -I kiem_chi_tiet.py --test"
TU_DAY = os.path.dirname(os.path.realpath(__file__))  # through the link of an installed skill


def tim_ohta_tool():
    p = TU_DAY
    while os.path.dirname(p) != p:
        if os.path.isfile(os.path.join(p, "01_Fname", "data", "catalog.csv")):
            return p
        p = os.path.dirname(p)
    # bản cài có thể thiếu dòng này ở SKILL.md của chính nó: tìm cả các skill cùng thư mục
    for md in [os.path.join(TU_DAY, "SKILL.md")] + sorted(glob.glob(os.path.join(TU_DAY, "..", "*", "SKILL.md"))):
        try:
            with open(md, encoding="utf-8") as f:
                m = re.search(r"OHTA_TOOL trên máy này: `([^`]+)`", f.read())
        except OSError:
            continue
        if m and os.path.isfile(os.path.join(m.group(1), "01_Fname", "data", "catalog.csv")):
            return m.group(1)
    return ""


def doc_catalog(ohta, cache=None):
    # cùng nguồn tab FN (fname_store.rs): bản tải Google Sheet trước, rồi repo, cộng catalog_local.csv
    cache = cache or os.path.join(os.environ.get("LOCALAPPDATA", ""), "OHTA_TOOL", "fname_data")
    for p in (os.path.join(cache, "catalog.csv"), os.path.join(ohta, "01_Fname", "data", "catalog.csv")):
        if os.path.isfile(p):
            with open(p, encoding="utf-8-sig") as f:
                cat = {r["M"].strip(): r for r in csv.DictReader(f) if (r.get("M") or "").strip()}
            break
    else:
        cat = {}
    local = os.path.join(cache, "catalog_local.csv")
    if os.path.isfile(local):
        with open(local, encoding="utf-8-sig") as f:
            for r in csv.DictReader(f):
                m = (r.get("M") or "").strip()
                if m:
                    cat[m] = {"M": m, "Loai": r.get("Loai", ""), "Z": r.get("Z", ""), "T_list": r.get("T_list", "")}
    return cat


def ds_mau(ohta):
    return {os.path.splitext(os.path.basename(p))[0] for p in glob.glob(os.path.join(ohta, "_apps", "OhtaTeams", "ve_dxf", "thu_vien", "*", "*.py"))}


def so(v):
    try:
        return float(str(v).replace(",", "."))
    except ValueError:
        return None


def kiem(ct, catalog, mau):
    loi, canh_bao = [], []
    tam = ct.get("tam") or []
    if not tam:
        loi.append("đơn: chi_tiet.json không có tấm nào")
    if "注意" not in (ct.get("ghi_chu_don") or {}):
        loi.append("đơn: ghi_chu_don thiếu khoá 注意 (chép nguyên văn cột 注意, trống thì ghi chuỗi rỗng)")
    for h in ct.get("hoi_dap") or []:
        if not str(h.get("tra_loi") or "").strip():
            loi.append(f"đơn: câu hỏi chưa có trả lời: {str(h.get('cau_hoi') or h.get('q') or '')[:60]}")
    co_hoi = bool(ct.get("hoi_dap")) or bool(str(ct.get("can_check") or "").strip())
    for t in tam:
        ten = t.get("ten") or "(không tên)"
        bao = lambda s: loi.append(f"{ten}: {s}")
        for k in ("M", "T", "Q", "td_x", "td_y"):
            if not str(t.get(k) or "").strip():
                bao(f"thiếu {k}")
        q = so(t.get("Q"))
        if q is not None and (q <= 0 or q != int(q)):
            bao(f"Q={t.get('Q')} phải là số nguyên dương")
        m = str(t.get("M") or "").strip()
        if m and m not in catalog:
            bao(f"M={m} không có trong catalog tab FN (sai tên vật liệu, F-name sẽ sai)")
        elif m and so(t.get("T")) is not None:
            ds_t = [so(x) for x in catalog[m]["T_list"].split()]
            if so(t.get("T")) not in ds_t:
                canh_bao.append(f"{ten}: T={t.get('T')} chưa có trong bảng dày của {m} ({catalog[m]['T_list']}): GIỮ M theo bản vẽ, "
                                "không đổi sang mác khác cho khớp T; ghi vào can_check (đơn 131640)")
        if "ムキ" in m and not re.search("ムキ|CPL|ＣＰＬ", str(t.get("ghi_chu_jp") or ""), re.I):
            bao(f"M={m} nhưng ghi_chu_jp không có ムキ / CPL: khách ghi SS400 縞板 / SS400 Ch thì M=SS400 縞板 (đơn 131640)")
        bd = t.get("bien_dang") or ""
        if bd == "chua_co" or (bd and bd != "tach_hinh" and bd not in mau):
            bao(f"bien_dang='{bd}' không vẽ được; hình không phải chữ nhật dùng da_giac + dinh")
        dinh = t.get("dinh") or []
        tron = len(dinh) == 2 and all(len(d) == 3 and (so(d[2]) or 0) > 0 for d in dinh)
        if bd == "da_giac" and len(dinh) < 3 and not tron:
            bao("bien_dang=da_giac nhưng dinh cần ≥ 3 đỉnh (tấm tròn: 2 đỉnh đối nhau, cả hai có R)")
        if bd == "tach_hinh" and not t.get("vung"):
            bao("tấm tách hình bắt buộc có vung")
        elif not t.get("vung"):
            canh_bao.append(f"{ten}: thiếu vung, ô mã -番号 sẽ nằm ở lề (đơn 131520)")
        for lo in t.get("lo") or []:
            if lo.get("so_luong") != len(lo.get("vi_tri") or []):
                bao(f"lỗ Ø{lo.get('d')}: so_luong={lo.get('so_luong')} khác số vị trí {len(lo.get('vi_tri') or [])}")
            if (so(lo.get("d")) or 0) <= 0:
                bao(f"lỗ có d={lo.get('d')} không hợp lệ")
            if not lo.get("lo_giua") and bd != "tach_hinh":
                for truc, loai, dai in (("x", "ngang", so(t.get("td_x"))), ("y", "doc", so(t.get("td_y")))):
                    giua = [v[truc] for v in lo.get("vi_tri") or [] if dai and so(v.get(truc)) == dai / 2]
                    dau = {so(d.get(k)) for d in t.get("dim_khach") or [] if d.get("loai") == loai for k in ("tu", "den")}
                    if giua and dai / 2 not in dau:
                        canh_bao.append(f"{ten}: lỗ Ø{lo.get('d')} đặt giữa {truc}={giua[0]} mà không dim '{loai}' nào chạm tâm lỗ: đọc lại "
                            "dim vị trí lỗ (thường đo từ một mép), khách thật sự không ghi thì thêm lo_giua='<lý do>' (đơn 131891)")
        chu = " ".join(str(t.get(k) or "") for k in ("ghi_chu_jp", "ghi_chu_vi", "mo_ta", "kich_thuoc"))
        if re.search(r"P\.?\s?C\.?\s?D", chu, re.I) and not any(d.get("loai") == "pcd" for d in t.get("dim_khach") or []):
            bao("bản vẽ có PCD nhưng dim_khach không có dòng loai=pcd (đơn 131303-1)")
        ds = str(t.get("dung_sai") or "").strip()
        lech = re.search(r"[+-]?\d*\.?\d+\s*/\s*[+-]\s*\d", ds)
        if lech and not re.search(r"lấy giữa|lay giua", ds, re.I):
            bao(f"dung_sai '{ds[:40]}' chưa ghi theo dạng '<gốc> → lấy giữa <giá trị>' (chưa áp vào hình)")
        if t.get("khong_chac") and not co_hoi:
            bao(f"có ô không chắc {sorted(t['khong_chac'])} nhưng không có câu hỏi nào và can_check trống")
    return loi, canh_bao


def chay(tm):
    f = os.path.join(tm, "ai", "chi_tiet.json")
    with open(f, encoding="utf-8") as o:
        ct = json.load(o)
    ohta = tim_ohta_tool()
    loi, canh_bao = kiem(ct, doc_catalog(ohta), ds_mau(ohta))
    for s in canh_bao:
        print("CANH BAO", s)
    for s in loi:
        print("LOI", s)
    print(f"{'DAT' if not loi else 'CHUA DAT'}: {len(ct.get('tam') or [])} tấm, {len(loi)} lỗi, {len(canh_bao)} cảnh báo")
    return 1 if loi else 0


def tu_kiem():
    catalog = {"SS400": {"M": "SS400", "T_list": "3.2 4.5 6.0 9.0"}, "SS400 縞板": {"T_list": "4.5"},
               "ムキ 縞板": {"T_list": "6.0"}}
    mau = {"4canh", "da_giac"}
    tot = {"ten": "1", "M": "SS400", "T": "6", "Q": "2", "td_x": "100", "td_y": "50", "bien_dang": "4canh", "vung": {"x0": 0},
           "lo": [{"d": 10, "so_luong": 2, "vi_tri": [{"x": 1, "y": 1}, {"x": 2, "y": 2}]}], "dim_khach": []}
    ct = {"tam": [tot], "ghi_chu_don": {"注意": ""}, "hoi_dap": []}
    assert kiem(ct, catalog, mau) == ([], []), kiem(ct, catalog, mau)
    hong = [("M", "SS41"), ("M", "ムキ 縞板"), ("Q", "1.5"), ("bien_dang", "chua_co"), ("td_x", ""),
            ("lo", [{"d": 10, "so_luong": 3, "vi_tri": []}]), ("ghi_chu_jp", "PCD100"), ("dung_sai", "100 0/-2"),
            ("khong_chac", ["Q"])]
    for k, v in hong:
        t = dict(tot, **{k: v})
        l, _ = kiem(dict(ct, tam=[t]), catalog, mau)
        assert l, f"không bắt được lỗi {k}={v}"
    assert kiem({"tam": [dict(tot, bien_dang="da_giac", dinh=[[0, 0], [5, 5]])], "ghi_chu_don": {"注意": ""}}, catalog, mau)[0]
    assert not kiem({"tam": [dict(tot, bien_dang="da_giac", dinh=[[0, 50, 50], [100, 50, 50]])], "ghi_chu_don": {"注意": ""}}, catalog, mau)[0]
    for ok in ("±0.2", "Ø64 ±0.1", "±0.4 / ±1", "1132 0/-2 → lấy giữa 1131"):
        assert not kiem(dict(ct, tam=[dict(tot, dung_sai=ok)]), catalog, mau)[0], ok
    for hong_ds in ("12 +0.15/+0.05", "1132 0/-2"):
        assert kiem(dict(ct, tam=[dict(tot, dung_sai=hong_ds)]), catalog, mau)[0], hong_ds
    assert kiem({"tam": [tot], "ghi_chu_don": {}}, catalog, mau)[0]
    giua = dict(tot, lo=[{"d": 14, "so_luong": 1, "vi_tri": [{"x": 10, "y": 25}]}])
    assert any("131891" in c for c in kiem(dict(ct, tam=[giua]), catalog, mau)[1])
    assert kiem(dict(ct, tam=[dict(giua, dim_khach=[{"loai": "doc", "tu": 25, "den": 50}])]), catalog, mau) == ([], [])
    assert kiem(dict(ct, tam=[dict(giua, lo=[dict(giua["lo"][0], lo_giua="khach ghi doi xung")])]), catalog, mau) == ([], [])
    assert kiem(dict(ct, hoi_dap=[{"q": "x", "tra_loi": ""}]), catalog, mau)[0]
    assert kiem(dict(ct, tam=[dict(tot, vung={})]), catalog, mau) == ([], ["1: thiếu vung, ô mã -番号 sẽ nằm ở lề (đơn 131520)"])
    l, cb = kiem(dict(ct, tam=[dict(tot, M="SS400 縞板")]), catalog, mau)
    assert not l and any("131640" in c for c in cb), (l, cb)
    assert not kiem(dict(ct, tam=[dict(tot, M="ムキ 縞板", ghi_chu_jp="裏面CPL")]), catalog, mau)[0]
    import tempfile
    with tempfile.TemporaryDirectory() as tmp:
        with open(os.path.join(tmp, "catalog.csv"), "w", encoding="utf-8") as f:
            f.write("M,Loai,Z,T_list\nBON,BON,SPC,1.6\n")
        with open(os.path.join(tmp, "catalog_local.csv"), "w", encoding="utf-8") as f:
            f.write("Ngay,M,Loai,Z,T_list\n2026-12-07,SUS310S No.1,SUS,SUS-N2,10.0\n")
        c = doc_catalog(tmp, tmp)
        assert set(c) == {"BON", "SUS310S No.1"} and c["SUS310S No.1"]["T_list"] == "10.0", c
    print("tu kiem: dat")
    return 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    if len(sys.argv) != 2:
        print(DUNG)
        sys.exit(2)
    sys.exit(tu_kiem() if sys.argv[1] == "--test" else chay(sys.argv[1]))
