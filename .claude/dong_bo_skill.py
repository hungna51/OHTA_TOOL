"""So .claude/skills (ban goc) voi .agents/skills: tep lech, thieu, thua.

Dung:  python -I .claude/dong_bo_skill.py            chi kiem
       python -I .claude/dong_bo_skill.py --chep     chep ban goc sang .agents (khong xoa tep thua)
Ma thoat: 0 giong het; 1 con lech.
"""
import shutil
import sys
from pathlib import Path

GOC = ".claude/skills"
BAN = ".agents/skills"
BO_QUA = {"__pycache__"}


def liet_ke(thu_muc):
    return {p.relative_to(thu_muc) for p in thu_muc.rglob("*")
            if p.is_file() and not BO_QUA & set(p.parts)}


def so_sanh(goc, ban):
    a, b = liet_ke(goc), liet_ke(ban)
    lech = sorted(p for p in a & b if (goc / p).read_bytes() != (ban / p).read_bytes())
    return lech, sorted(a - b), sorted(b - a)


def main(argv):
    goc_dir = Path(__file__).resolve().parent.parent
    goc, ban = goc_dir / GOC, goc_dir / BAN
    lech, thieu, thua = so_sanh(goc, ban)
    for ten, ds in (("LECH", lech), ("THIEU o .agents", thieu), ("THUA o .agents", thua)):
        for p in ds:
            print(f"{ten}: {p.as_posix()}")
    if "--chep" in argv:
        for p in lech + thieu:
            (ban / p).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(goc / p, ban / p)
        print(f"Da chep {len(lech) + len(thieu)} tep")
        lech, thieu, _ = so_sanh(goc, ban)
    if not (lech or thieu or thua):
        print("Hai ban giong het")
        return 0
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
