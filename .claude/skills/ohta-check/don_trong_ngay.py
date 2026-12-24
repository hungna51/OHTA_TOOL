import argparse
import json
import os
import shutil
import subprocess
import sys
from datetime import date, datetime, timedelta
from pathlib import Path


def tim_cli():
    co_san = os.environ.get("OHTA_CLI") or shutil.which("cli-anything-ohta-teams")
    if co_san:
        return co_san
    for goc in Path(__file__).resolve().parents:
        cli = goc / "_apps" / "OhtaTeams_Rust" / "bin" / "cli-anything-ohta-teams.exe"
        if cli.exists():
            return str(cli)
    raise SystemExit("Không thấy cli-anything-ohta-teams.exe (đặt biến OHTA_CLI nếu để ở chỗ khác)")


def chay(cli, *args):
    r = subprocess.run([cli, *args, "--json"], capture_output=True, encoding="utf-8")
    try:
        return json.loads(r.stdout)["data"]
    except (ValueError, KeyError):
        return None


def ngay_vn(s):
    try:
        t = datetime.fromisoformat(str(s).replace("Z", "+00:00"))
    except ValueError:
        return ""
    return (t.replace(tzinfo=None) + timedelta(hours=7)).strftime("%d/%m/%Y")


def chu(x):
    if isinstance(x, list):
        return ", ".join(str(y.get("LookupValue", y)) if isinstance(y, dict) else str(y) for y in x)
    return "" if x is None else str(x)


def loc(cot, nguoi, dong, ngay):
    ma_cot = {v: k for k, v in cot.items()}
    if "Dữ liệu hoàn thành" not in ma_cot or "TRẠNG THÁI" not in ma_cot:
        return []

    def o(f, ten):
        k = ma_cot.get(ten, "")
        return chu(f.get(k)) or nguoi.get(str(f.get(k + "LookupId")), "")

    kq = []
    for i in dong:
        f = i["fields"]
        if "Đã hoàn thành" not in o(f, "TRẠNG THÁI"):
            continue
        xong = o(f, "Dữ liệu hoàn thành")
        if ngay_vn(xong or f.get("Modified") or i.get("lastModifiedDateTime")) != ngay:
            continue
        kq.append({
            "id": i["id"],
            "ma": f.get("Title") or "(trống mã)",
            "lam": o(f, "NGƯỜI TRIỂN KHAI"),
            "check": o(f, "NGƯỜI CHECK 1"),
            "trang_thai": o(f, "TRẠNG THÁI"),
            "cong_ty": o(f, "CÔNG TY"),
            "cap1": o(f, "Công ty (cấp 1)"),
            "so_ban_ve": o(f, "SỐ LƯỢNG BẢN VẼ"),
            "trong_ngay": not xong,
        })
    return sorted(kq, key=lambda d: int(d["id"]))


def tu_kiem():
    cot = {"a": "Dữ liệu hoàn thành", "b": "TRẠNG THÁI", "c": "NGƯỜI TRIỂN KHAI"}
    dong = [
        {"id": "10", "fields": {"Title": "x", "a": "2026-12-22T17:00:00Z", "b": ["Đã hoàn thành"], "cLookupId": 5}},
        {"id": "2", "fields": {"Title": "y", "b": "Đã hoàn thành", "Modified": "2026-12-23T04:00:00Z"}},
        {"id": "3", "fields": {"Title": "z", "a": "2026-12-22T17:00:00Z", "b": "Đang check"}},
        {"id": "4", "fields": {"Title": "t", "a": "2026-12-21T17:00:00Z", "b": "Đã hoàn thành"}},
    ]
    kq = loc(cot, {"5": "Lộc"}, dong, "23/12/2026")
    assert [(d["ma"], d["lam"], d["trong_ngay"]) for d in kq] == [("y", "", True), ("x", "Lộc", False)]
    print("tự kiểm OK")


def doc_dem(thu_muc, dau):
    return [v for p in sorted(thu_muc.glob(dau + "*.json")) for v in json.loads(p.read_text("utf-8")).get("value", [])]


def liet_ke(ngay, lam_moi):
    if lam_moi and not chay(tim_cli(), "orders", "list", "--all", "--limit", "1", "--refresh"):
        raise SystemExit("Không lấy được danh sách đơn (kiểm tra đăng nhập: cli-anything-ohta-teams status)")
    kq = []
    for d in (Path(os.environ["LOCALAPPDATA"]) / "OHTA_TOOL" / "teams" / "tam").iterdir():
        if not (d / "cot.json").is_file():
            continue
        cot = {c["name"]: c.get("displayName") for c in doc_dem(d, "cot")}
        nguoi = {str(u["id"]): u.get("fields", {}).get("Title", "") for u in doc_dem(d, "nguoi")}
        kq += loc(cot, nguoi, doc_dem(d, "dong"), ngay)
    return kq


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser()
    ap.add_argument("--ngay", default=date.today().strftime("%d/%m/%Y"))
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--khong-lam-moi", action="store_true")
    ap.add_argument("--test", action="store_true")
    a = ap.parse_args()
    if a.test:
        tu_kiem()
        raise SystemExit
    ds = liet_ke(a.ngay, not a.khong_lam_moi)
    if a.json:
        print(json.dumps(ds, ensure_ascii=False, indent=1))
    else:
        print("Ngày hoàn thành %s: %d đơn" % (a.ngay, len(ds)))
        for d in ds:
            print("%-10s | làm: %-22s | check: %-20s | %s | %s%s" % (d["ma"], d["lam"] or "-", d["check"] or "-", d["trang_thai"], d["cong_ty"] or "", " | TRỐNG NGÀY" if d["trong_ngay"] else ""))
