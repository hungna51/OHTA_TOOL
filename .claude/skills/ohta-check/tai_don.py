import argparse, json, os, shutil, subprocess, sys, zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8")
KENH = "2026.1-VN"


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


def chay(*a):
    r = subprocess.run([CLI, *a, "--kenh", KENH, "--json"], capture_output=True, encoding="utf-8")
    try:
        return json.loads(r.stdout)
    except ValueError:
        return {"ok": False, "loi": (r.stdout or "") + (r.stderr or "")}


def ten_zip(i):
    if i.flag_bits & 0x800:
        return i.filename
    try:
        return i.filename.encode("cp437").decode("cp932")
    except UnicodeError:
        return i.filename


def giai_nen(zp, out):
    with zipfile.ZipFile(zp) as z:
        for i in z.infolist():
            n = ten_zip(i)
            if n.endswith("/"):
                continue
            p = (out / n).resolve()
            if out.resolve() not in p.parents:
                continue
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_bytes(z.read(i))


def chat_txt(cd):
    out = []
    for th in (cd.get("data") or {}).get("threads", []):
        out.append("## " + th.get("nhom_ten", ""))
        for m in th.get("messages", []):
            tep = [t.get("ten") or t.get("name") or str(t) for t in m.get("tep", [])]
            out.append("- %s %s | %s%s%s" % (m.get("luc", "")[5:16], m.get("nguoi"), (m.get("chu") or "").replace("\n", " / "),
                                            " [tệp: " + ", ".join(tep) + "]" if tep else "", " [ảnh %d]" % len(m["anh"]) if m.get("anh") else ""))
    return "\n".join(out)


def mot(goc, ma):
    d = goc / ma
    (d / "goc").mkdir(parents=True, exist_ok=True)
    (d / "kiem").mkdir(exist_ok=True)
    (d / "order.json").write_text(json.dumps(chay("orders", "get", ma), ensure_ascii=False, indent=1), encoding="utf-8")
    fd = chay("files", "download", ma, "--out-dir", str(d / "goc"))
    cd = chay("chat", "read", ma)
    (d / "chat.json").write_text(json.dumps(cd, ensure_ascii=False, indent=1), encoding="utf-8")
    (d / "chat.txt").write_text(chat_txt(cd), encoding="utf-8")
    loi = []
    for z in (d / "goc").glob("*.zip"):
        try:
            giai_nen(z, d / "zip" / z.stem)
        except (RuntimeError, zipfile.BadZipFile) as e:
            loi.append("%s: %s" % (z.name, str(e)[:80]))
    return ma, fd.get("ok"), sorted(p.name for p in (d / "goc").iterdir()), loi


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description="Tải order, tệp, chat của từng đơn vào <out>\\<mã>\\ (goc, zip đã giải nén, chat.txt, kiem\\)")
    ap.add_argument("--out", required=True)
    ap.add_argument("ma", nargs="+")
    a = ap.parse_args()
    CLI = tim_cli()
    with ThreadPoolExecutor(4) as n:
        for ma, ok, tep, loi in n.map(lambda m: mot(Path(a.out), m), a.ma):
            print(ma, "| tải:", ok, "|", ", ".join(tep), "| ZIP LỖI (mã hoá? mật khẩu thường ở mail): " + "; ".join(loi) if loi else "")
