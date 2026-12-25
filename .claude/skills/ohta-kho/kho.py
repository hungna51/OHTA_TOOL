"""Goi mot cong cu cua kho tri thuc. Cach dung: SKILL.md, lenh.md.

python -I kho.py <cong_cu> <yeu_cau.json | -> [--thay-mat "<nguoi da dong y>" --luot "<viec dang lam>"]
python -I kho.py trang-thai

OHTA_KHO_PLUGIN: thu muc plugin khac, de thu tren ban sao kho.
"""
import argparse
import json
import os
import re
import subprocess
import sys

CHO = 120


def goi(cong_cu, yc, thay_mat=None, luot=None):
    """(ket qua, None) hoac (None, ly do). Khoa chi di tu settings.json sang plugin, khong in ra."""
    plugin = os.environ.get("OHTA_KHO_PLUGIN") or os.path.expanduser("~/AHWorkflow/plugins/ohta-kho")
    try:
        with open(plugin + "/settings.json", encoding="utf-8-sig") as f:
            cai = json.load(f)
    except (OSError, ValueError):
        return None, "máy này chưa cài plugin kho"
    if not all(str(cai.get(k) or "").strip() for k in ("may_chu", "khoa_truy_cap", "chung_chi")):
        return None, "máy này chưa có khóa của kho"
    vet = {"ai": "ai", "thay_mat": thay_mat, "luot": luot}
    vao = {**yc, "dau_vet": {k: v for k, v in vet.items() if v}}
    env = {**os.environ, **{"AHW_SETTING_" + k.upper(): str(v) for k, v in cai.items()}}
    try:
        r = subprocess.run([plugin + "/ohta-plugin.exe", "tool", cong_cu], input=json.dumps(vao).encode(),
                           capture_output=True, env=env, timeout=CHO)
    except subprocess.TimeoutExpired:
        return None, f"kho không trả lời trong {CHO} giây; lệnh ghi có thể đã chạy, đọc lại trước khi gửi lần nữa"
    except OSError:
        return None, "không chạy được plugin kho"
    ra = r.stdout.decode("utf-8", "replace").strip() or r.stderr.decode("utf-8", "replace").strip()
    try:
        v = json.loads(ra)
        if "result" in v:
            return v["result"], None
        ra = str(v.get("error", ra))
    except (ValueError, TypeError):
        pass
    return None, re.sub(r"https?://\S+", "địa chỉ đã cài", ra.replace(str(cai["khoa_truy_cap"]), "…"))


def main(a):
    p = argparse.ArgumentParser()
    p.add_argument("cong_cu")
    p.add_argument("yeu_cau", nargs="?")
    p.add_argument("--thay-mat")
    p.add_argument("--luot")
    a = p.parse_args(a)
    yc = {}
    if a.yeu_cau == "-":
        yc = json.loads(sys.stdin.buffer.read().decode("utf-8-sig"))
    elif a.yeu_cau:
        with open(a.yeu_cau, encoding="utf-8-sig") as f:
            yc = json.load(f)
    ra, loi = goi(a.cong_cu, yc, a.thay_mat, a.luot)
    sys.stdout.reconfigure(encoding="utf-8")
    print("LỖI: " + loi if loi else json.dumps(ra, ensure_ascii=False, indent=1))
    return 1 if loi else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
