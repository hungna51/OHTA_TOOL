"""Tạo ai\\bao_gia.txt của một đơn từ data\\<mã>-data.csv (gia công) + <mã>.csv (単価, 数量).

Chạy: python -I tao_bao_gia.py <thư mục đơn> [--vat-lieu-khach] [--chi-cat <tấm>]... [--chi-uon <tấm>]...
"""
import csv, io, os, sys


def doc_csv(p):
    b = open(p, "rb").read()
    for e in ("utf-8-sig", "cp932"):
        try:
            return list(csv.reader(io.StringIO(b.decode(e))))
        except UnicodeDecodeError:
            pass
    raise SystemExit("khong doc duoc " + p)


def so(x):
    try:
        return float(x or 0)
    except ValueError:
        return 0.0


def dong_gia_cong(r, vat_lieu_khach, chi_cat, chi_uon):
    if chi_cat:
        return "切断賃のみ"
    if chi_uon:
        return "曲げのみ"
    ma = [x.strip().lower() for x in r.get("Loai gia cong", "").split(",") if x.strip()]
    be = any(x == "m" or x.startswith("m(") for x in ma) or any(
        so(v) > 0 for k, v in r.items() if k.startswith("Be") and k.endswith("So duong"))
    pitchi = so(r.get("Pitchi - So lan")) > 0 or any(x.startswith("p") for x in ma)
    cuon = any(x in ("r1", "r2") for x in ma) or bool(r.get("Loai cuon", "").strip())
    ten = [t for t, co in (("曲げ", be), ("ピッチ", pitchi), ("ロール", cuon)) if co]
    if not ten:
        return "切板(レーザー)" if vat_lieu_khach else "切板(材料,レーザー)"
    return "+".join(ten) + ("(加工)" if vat_lieu_khach else "(材料＋加工)")


def note(r):
    ds = [t for t, k in (("タップ", "Lo Tappu"), ("皿加工", "Lo Sara"), ("開先加工", "Vat (mm)")) if so(r.get(k)) > 0]
    return "+".join(ds)


def t_str(t):
    v = so(t)
    return str(int(v)) if v == int(v) else f"{v:g}"


def main(a):
    tm = a[0]
    ma = os.path.basename(os.path.normpath(tm))
    vlk = "--vat-lieu-khach" in a
    chi_cat = {a[i + 1] for i, x in enumerate(a) if x == "--chi-cat"}
    chi_uon = {a[i + 1] for i, x in enumerate(a) if x == "--chi-uon"}
    d = doc_csv(os.path.join(tm, "data", f"{ma}-data.csv"))
    data = [dict(zip(d[0], r)) for r in d[1:] if r and r[0]]
    g = doc_csv(os.path.join(tm, f"{ma}.csv"))
    i_gia, i_sl = g[0].index("単価"), g[0].index("数量")
    gia = {r[0]: (int(so(r[i_gia])), int(so(r[i_sl]))) for r in g[1:] if r and r[0]}
    khoi = []
    for r in data:
        ten = r["Ten tam"]
        if ten not in gia or gia[ten][0] <= 0:
            raise SystemExit(f"{ten}: chua co gia trong {ma}.csv")
        don_gia, sl = gia[ten]
        dong = [ten, f"@{don_gia:,}\tx{sl}枚", dong_gia_cong(r, vlk, ten in chi_cat, ten in chi_uon)]
        if note(r):
            dong.append(note(r))
        dong.append(f"{r['Vat lieu']}\tPL{t_str(r['Do day'])}")
        if vlk:
            dong.append("材料支給無償として")
        khoi.append("\n".join(dong))
    out = os.path.join(tm, "ai", "bao_gia.txt")
    open(out, "w", encoding="utf-8", newline="\n").write("\n\n".join(khoi) + "\n")
    tong = sum(gia[r["Ten tam"]][0] * gia[r["Ten tam"]][1] for r in data)
    sys.stdout.buffer.write(f"{out}: {len(khoi)} tam, tong {tong:,}\n".encode("utf-8"))


if __name__ == "__main__":
    assert dong_gia_cong({"Loai gia cong": "m, r1"}, False, False, False) == "曲げ+ロール(材料＋加工)"
    assert dong_gia_cong({"Pitchi - So lan": "2"}, True, False, False) == "ピッチ(加工)"
    assert note({"Lo Tappu": "2", "Vat (mm)": "3"}) == "タップ+開先加工"
    main(sys.argv[1:])
