import argparse
import json
import os
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from datetime import date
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


def don_gan_day(items, quet):
    theo_kenh = {}
    for i in items:
        if i["da_xong"] and not i.get("bao_gia"):
            theo_kenh.setdefault(i.get("kenh"), []).append(i)
    return [i for ds in theo_kenh.values() for i in sorted(ds, key=lambda x: int(x["id"]))[-quet:]]


def tu_kiem():
    don = [{"id": str(n), "da_xong": True, "bao_gia": False, "kenh": "don"} for n in (3, 1, 10, 2)]
    gia = [{"id": str(n), "da_xong": False, "bao_gia": True, "kenh": "gia"} for n in range(50)]
    assert [i["id"] for i in don_gan_day(don + gia, 2)] == ["3", "10"]
    print("tự kiểm OK")


def liet_ke(ngay, quet, lam_moi):
    cli = tim_cli()
    ds = ["orders", "list", "--all", "--limit", "100000"]
    if lam_moi:
        ds.append("--refresh")
    tat_ca = chay(cli, *ds)
    if not tat_ca:
        raise SystemExit("Không lấy được danh sách đơn (kiểm tra đăng nhập: cli-anything-ohta-teams status)")
    gan_day = don_gan_day(tat_ca["items"], quet)
    with ThreadPoolExecutor(6) as nhom:
        chi_tiet = list(nhom.map(lambda i: chay(cli, "orders", "get", i["title"]), gan_day))
    kq = []
    for i, ct in zip(gan_day, chi_tiet):
        if not ct:
            continue
        f = ct.get("OFT BY OHTA", {})
        if (f.get("Dữ liệu hoàn thành") or "").startswith(ngay):
            kq.append({
                "ma": i["title"],
                "lam": i["trien_khai"],
                "check": i["check"],
                "trang_thai": i["trang_thai"],
                "cong_ty": f.get("CÔNG TY"),
                "cap1": f.get("Công ty (cấp 1)"),
                "so_ban_ve": f.get("SỐ LƯỢNG BẢN VẼ"),
            })
    return len(gan_day), kq


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser()
    ap.add_argument("--ngay", default=date.today().strftime("%d/%m/%Y"))
    ap.add_argument("--quet", type=int, default=300)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--khong-lam-moi", action="store_true")
    ap.add_argument("--test", action="store_true")
    a = ap.parse_args()
    if a.test:
        tu_kiem()
        raise SystemExit
    da_quet, ds = liet_ke(a.ngay, a.quet, not a.khong_lam_moi)
    if a.json:
        print(json.dumps(ds, ensure_ascii=False, indent=1))
    else:
        print("Ngày hoàn thành %s: %d đơn (quét %d đơn đã xong gần nhất)" % (a.ngay, len(ds), da_quet))
        for d in ds:
            print("%-10s | làm: %-22s | check: %-20s | %s | %s" % (d["ma"], d["lam"] or "-", d["check"] or "-", d["trang_thai"], d["cong_ty"] or ""))
