import json
import os
import re
import subprocess
import sys

sys.stderr.reconfigure(encoding="utf-8")
cmd = (json.load(sys.stdin).get("tool_input") or {}).get("command") or ""
m = re.search(r"(?:send-check|--gui-chuoi-don)\s+\"?([^\s\"]+)", cmd)
if not m or re.search(r"--dry-run|--thu\b", cmd):
    sys.exit(0)
d = re.search(r"--(?:dir|tm)\s+(?:\"([^\"]+)\"|(\S+))", cmd)
tm = (d.group(1) or d.group(2)) if d else os.path.join(os.environ.get("OneDrive", ""), "DTK", m.group(1))
if not os.path.isfile(os.path.join(tm, "ai", "chi_tiet.json")):
    sys.exit(0)
r = subprocess.run([sys.executable, "-I", os.path.join(os.path.dirname(os.path.abspath(__file__)), "kiem_goi_check.py"), tm],
                   capture_output=True, text=True, encoding="utf-8")
if r.returncode == 0:
    sys.exit(0)
sys.stderr.write(f"Chặn gửi check đơn {m.group(1)}: kiem_goi_check.py chưa đạt. Sửa các lỗi rồi gửi lại, không lách:\n{r.stdout}{r.stderr}")
sys.exit(2)
