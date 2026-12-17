import argparse, csv, io, json, os, re, shutil, subprocess, sys, zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8")


def tim_cli():
    co_san = os.environ.get("OHTA_CLI") or shutil.which("cli-anything-ohta-teams")
    if co_san:
        return co_san
    for goc in Path(__file__).resolve().parents:
        cli = goc / "_apps" / "OhtaTeams_Rust" / "bin" / "cli-anything-ohta-teams.exe"
        if cli.exists():
            return str(cli)
    raise SystemExit("Không thấy cli-anything-ohta-teams.exe (đặt biến OHTA_CLI nếu để ở chỗ khác)")


CLI = None
KENH = "2026.1-VN"
TAG = "Đã nhập giá"


def chay(*a):
    r = subprocess.run([CLI, *a, "--json"], capture_output=True, encoding="utf-8")
    try:
        return json.loads(r.stdout)
    except ValueError:
        return {"ok": False, "loi": (r.stdout + r.stderr)[:300]}


def bang():
    ds = chay("orders", "list", "--all", "--limit", "100000", "--refresh")["data"]["items"]
    return {i["id"]: i for i in ds if (i.get("kenh") or "").endswith(KENH)}


def doc(b):
    try:
        t = b.decode("utf-8-sig")
    except UnicodeDecodeError:
        t = b.decode("cp932")
    return [r for r in csv.reader(io.StringIO(t)) if r and r[0] and not r[0].startswith("エクスポ")]


def ten(i):
    if i.flag_bits & 0x800:
        return i.filename
    try:
        return i.filename.encode("cp437").decode("cp932")
    except UnicodeError:
        return i.filename


def thieu_gia(rows):
    return [x[0] for x in rows if "-GZ-" not in x[0].upper() and (len(x) < 10 or x[9].strip() in ("", "0", "-1"))]


def phan_loai(ma, cty, cap1, csvs):
    if (cty or "").strip().upper() == "GURO":
        return "bo_qua", "Guro"
    if not (cap1 or "").strip():
        return "bo_qua", "không có Công ty (cấp 1)"
    chinh = [c for c in csvs if not c["rp"]]
    if not csvs:
        return "thieu", "không có CSV mang mã đơn trong zip"
    if not chinh:
        return "bo_qua", "repeat (chỉ có -rp.csv)"
    thieu = list(dict.fromkeys(t for c in chinh for t in c["thieu"]))
    return ("du", "") if not thieu else ("thieu", "thiếu giá: " + ", ".join(thieu))


def mot(it, out):
    id_, ma = it["id"], it["title"]
    d = chay("orders", "get", id_, "--kenh", KENH).get("data") or {}
    c = d.get("OFT BY OHTA", {})
    so = re.match(r"\d+", ma.lstrip("ＣC"))
    so = so.group(0) if so else ma
    dd = out / ma
    dd.mkdir(parents=True, exist_ok=True)
    csvs = []
    for f in chay("files", "list", id_, "--kenh", KENH).get("data", {}).get("files", []):
        z = f["ten"]
        if not z.lower().endswith(".zip"):
            continue
        p = dd / z
        if not p.exists():
            chay("files", "download", id_, "--kenh", KENH, "--name", z, "--out-dir", str(dd))
        try:
            zf = zipfile.ZipFile(p)
        except (OSError, zipfile.BadZipFile):
            csvs.append({"ten": z, "rp": False, "thieu": ["(zip hỏng / không tải được)"]})
            continue
        for i in zf.infolist():
            n = ten(i).split("/")[-1]
            rp = "-rp.csv" in n.lower()
            if not n.startswith(so) or n.lower().endswith("-data.csv") or not (n.lower().endswith(".csv") or rp):
                continue
            rows = [] if n.lower().endswith(".xlsx") else doc(zf.read(i))
            csvs.append({"ten": n, "rp": rp, "thieu": [] if rp else thieu_gia(rows)})
    loai, ly_do = phan_loai(ma, c.get("CÔNG TY"), c.get("Công ty (cấp 1)"), csvs)
    return {"id": id_, "ma": ma, "loai": loai, "ly_do": ly_do, "cty": c.get("CÔNG TY"), "cap1": c.get("Công ty (cấp 1)"),
            "lam": it.get("trien_khai"), "ht": c.get("Dữ liệu hoàn thành"), "csv": [x["ten"] for x in csvs]}


def tu_kiem():
    assert phan_loai("1", "GURO", "", [])[0] == "bo_qua"
    assert phan_loai("1", "X", "", [])[0] == "bo_qua"
    assert phan_loai("1", "X", "Y", [{"rp": True, "thieu": []}])[0] == "bo_qua"
    assert phan_loai("1", "X", "Y", [{"rp": False, "thieu": []}, {"rp": True, "thieu": []}])[0] == "du"
    assert phan_loai("1", "X", "Y", [{"rp": False, "thieu": ["1-1"]}])[0] == "thieu"
    assert thieu_gia([["1-GZ-1", *[""] * 9], ["1-1", *[""] * 8, "500"], ["1-2", *[""] * 8, "0"]]) == ["1-2"]
    print("tu kiem OK")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--tu-id", type=int, default=0)
    ap.add_argument("--out", default="_gia")
    ap.add_argument("--that", action="store_true")
    ap.add_argument("--test", action="store_true")
    a = ap.parse_args()
    if a.test:
        tu_kiem()
        sys.exit()
    CLI = tim_cli()
    out = Path(a.out)
    b = bang()
    ds = [i for i in b.values() if i["da_xong"] and not i.get("bao_gia") and TAG not in (i["trang_thai"] or "") and int(i["id"]) >= a.tu_id]
    with ThreadPoolExecutor(4) as n:
        kq = list(n.map(lambda i: mot(i, out), ds))
    (out / "gia_tag.json").write_text(json.dumps(kq, ensure_ascii=False, indent=1), encoding="utf-8")
    for loai, tieu_de in (("thieu", "CHƯA NHẬP GIÁ"), ("du", "ĐỦ GIÁ - CẦN TAG"), ("bo_qua", "BỎ QUA THEO QUY CHUẨN")):
        nhom = [r for r in kq if r["loai"] == loai]
        print("==", tieu_de, len(nhom))
        for r in nhom:
            print(r["ma"], "|", r["ht"], "|", r["lam"], "|", r["cty"], "/", r["cap1"], "|", r["ly_do"])
    if a.that:
        sua = [r for r in kq if r["loai"] == "du"]
        for r in sua:
            it = b[r["id"]]
            cu = [x.strip() for x in (it["trang_thai"] or "").split(",") if x.strip()]
            e = chay("orders", "edit", r["id"], "--kenh", KENH, "--etag", it["etag"], "--set", "TRẠNG THÁI=" + ", ".join(cu + [TAG]))
            if not e.get("ok"):
                print(r["ma"], "| LỖI", str(e)[:200])
        b = bang()
        for r in sua:
            print(r["ma"], "|", "OK" if TAG in (b[r["id"]]["trang_thai"] or "") else "CHƯA", "|", b[r["id"]]["trang_thai"])
