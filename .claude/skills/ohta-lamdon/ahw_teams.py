"""Goi plugin Teams cua AHW bang tai khoan AI: python -I ahw_teams.py <cong-cu> <tham-so.json> [--thu]"""
import json
import os
import subprocess
import sys

PLUGIN = os.path.expanduser("~/AHWorkflow/plugins/teams")
KIEM = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "ohta-gui", "kiem_goi_check.py")


def doc(path):
    with open(path, encoding="utf-8-sig") as f:
        return json.load(f)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    cong_cu, tep_ts = sys.argv[1], sys.argv[2]
    ts = doc(tep_ts)
    ts.setdefault("tai_khoan", "AI")
    ts.setdefault("nguon", doc(os.environ["LOCALAPPDATA"] + "/ahw-plugin-teams/sources.json")["nguon"][0]["ten"])
    for tep in ts.get("tep", []):
        tm = os.path.dirname(os.path.abspath(tep))
        if cong_cu == "gui-tin" and tep.lower().endswith(".zip") and os.path.isfile(os.path.join(tm, "ai", "chi_tiet.json")):
            if subprocess.run([sys.executable, "-I", KIEM, tm]).returncode:
                sys.exit("Chan gui check: kiem_goi_check.py chua dat.")
    if "--thu" in sys.argv:
        print(json.dumps(ts, ensure_ascii=False, indent=1))
        return
    env = dict(os.environ)
    env.update({"AHW_SETTING_" + k.upper(): str(v) for k, v in doc(PLUGIN + "/settings.json").items()})
    r = subprocess.run([PLUGIN + "/teams-plugin.exe", "tool", cong_cu], input=json.dumps(ts).encode(),
                       capture_output=True, env=env, timeout=600)
    ra = r.stdout.decode("utf-8", "replace")
    print(ra or r.stderr.decode("utf-8", "replace"))
    if r.returncode or '"error"' in ra[:20]:
        sys.exit(1)


if __name__ == "__main__":
    main()
