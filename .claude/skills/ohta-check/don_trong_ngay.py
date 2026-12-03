import argparse
import json
import os
import shutil
import subprocess
import sys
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


def liet_ke(ngay, quet, lam_moi):
    cli = tim_cli()
    ds = ["orders", "list", "--all", "--limit", "5000"]
    if lam_moi:
        ds.append("--refresh")
    tat_ca = chay(cli, *ds)
    if not tat_ca:
        raise SystemExit("Không lấy được danh sách đơn (kiểm tra đăng nhập: cli-anything-ohta-teams status)")
    gan_day = [i for i in tat_ca["items"][-quet:] if i["da_xong"]]
    kq = []
    for i in gan_day:
        ct = chay(cli, "orders", "get", i["title"])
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
    ap.add_argument("--quet", type=int, default=130)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--khong-lam-moi", action="store_true")
    a = ap.parse_args()
    da_quet, ds = liet_ke(a.ngay, a.quet, not a.khong_lam_moi)
    if a.json:
        print(json.dumps(ds, ensure_ascii=False, indent=1))
    else:
        print("Ngày hoàn thành %s: %d đơn (quét %d đơn đã xong gần nhất)" % (a.ngay, len(ds), da_quet))
        for d in ds:
            print("%-10s | làm: %-22s | check: %-20s | %s | %s" % (d["ma"], d["lam"] or "-", d["check"] or "-", d["trang_thai"], d["cong_ty"] or ""))
