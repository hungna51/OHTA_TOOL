import collections, csv, glob, io, os, re, sys

sys.stdout.reconfigure(encoding="utf-8")
MAU = {"312-025-52170", "77857-2-1"}


def ten_tam(t):
    m = re.search(r"N=[ \t]*([^\s,]+)", t)
    return m.group(1) if m and not re.match(r"[MTQZV]=", m.group(1)) and m.group(1) not in MAU else None


def doc_csv(p):
    b = open(p, "rb").read()
    try:
        t = b.decode("utf-8-sig")
    except UnicodeDecodeError:
        t = b.decode("cp932")
    return [r[0] for r in csv.reader(io.StringIO(t)) if r and r[0] and not r[0].startswith("エクスポ") and r[0] != "Ten tam"]


def trung(ds):
    return {k: v for k, v in collections.Counter(ds).items() if v > 1}


def kiem(thu_muc):
    import ezdxf
    bao = []
    for f in glob.glob(os.path.join(thu_muc, "**", "*.dxf"), recursive=True):
        ns = []
        for e in ezdxf.readfile(f).modelspace().query("TEXT MTEXT"):
            if e.dxf.layer.upper() == "2-F-NAME":
                n = ten_tam(e.plain_text() if e.dxftype() == "MTEXT" else e.dxf.text)
                if n:
                    ns.append(n)
        bao.append((os.path.basename(f), len(ns), trung(ns)))
    for f in glob.glob(os.path.join(thu_muc, "**", "*.csv"), recursive=True):
        if "data" not in os.path.basename(f).lower():
            ds = doc_csv(f)
            bao.append((os.path.basename(f), len(ds), trung(ds)))
    return bao


def tu_kiem():
    assert ten_tam("N=132318-1\nM=SS400") == "132318-1"
    assert ten_tam("N=\nM=SS400") is None
    assert ten_tam("N=77857-2-1") is None
    assert trung(["a", "b", "a"]) == {"a": 2}
    print("tu kiem OK")


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        tu_kiem()
    elif len(sys.argv) == 2:
        co = False
        for ten, n, t in kiem(sys.argv[1]):
            co |= bool(t)
            print(("TRUNG " if t else "ok    ") + "%s: %d tấm%s" % (ten, n, ", trùng: %s" % t if t else ""))
        print("=> TRÙNG: mở file xem bản nào nằm trong Khung_IN có bango, bản nào là nháp; file A có tấm trùng là cắt thừa" if co else "=> không trùng")
    else:
        print("python -I kiem_fname_trung.py <thư mục gói hoàn thành> | --test")
