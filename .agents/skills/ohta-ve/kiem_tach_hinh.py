"""Kiem tam tach hinh: file S (0-KAKOU + 3-KEGAKI) co du moi vong kin / lo tron cua HINH CHI TIET khach khong (don 131611).
Hinh chi tiet = hinh cung kich thuoc khong co net khuat; vong noi khe tu doan va vong det bi bo qua.

python -I kiem_tach_hinh.py <thu muc don>   -> in tung tam tach_hinh; ma thoat 1 khi co LOI
python -I kiem_tach_hinh.py --test
"""
import glob, io, json, math, os, sys, tempfile

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8")
GOC = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
for p in (os.path.join(GOC, "_apps", "OhtaTeams", "ve_dxf"),
          r"D:\OneDrive - OFT\laptrinhlisp\OHTA_TOOL\_apps\OhtaTeams\ve_dxf"):
    if os.path.exists(os.path.join(p, "tach_hinh.py")):
        sys.path.insert(0, p)
        break
import ezdxf
import tach_hinh as th

SAI = 0.05
LECH_KHUNG = 0.5


def khop(d, ds):
    a, b, h = d
    for c, e, g in ds:
        if h[0] != g[0]:
            continue
        if h[0] == "A" and (math.dist(h[1:3], g[1:3]) > SAI or abs(h[3] - g[3]) > SAI):
            continue
        if (math.dist(a, c) <= SAI and math.dist(b, e) <= SAI) or (math.dist(a, e) <= SAI and math.dist(b, c) <= SAI):
            return True
    return False


def doi(ds, x0, y0):
    return [((a[0] - x0, a[1] - y0), (b[0] - x0, b[1] - y0), h if h[0] != "A" else (h[0], h[1] - x0, h[2] - y0, *h[3:]))
            for a, b, h in ds]


def hinh_s(tep, W, H):
    """Cac tam trong file S co khung W x H -> [(segs, tron)] doi ve goc tam."""
    msp = ezdxf.readfile(tep).modelspace()
    segs, tron = [], []
    for e in msp:
        if e.dxf.layer not in ("0-KAKOU", "3-KEGAKI"):
            continue
        if e.dxftype() == "CIRCLE":
            tron.append((e.dxf.center.x, e.dxf.center.y, e.dxf.radius))
        else:
            segs += [d for d in th.doan_cua(e) if math.dist(d[0], d[1]) > th.NUT]
    ra = []
    for v in th.Khach._dung_vong(None, segs):
        h = th.hop_bao(v)
        if abs(h[2] - h[0] - W) <= LECH_KHUNG and abs(h[3] - h[1] - H) <= LECH_KHUNG:
            ra.append((doi([d for d in segs if th.trong(th.diem_giua(d), h, SAI)], h[0], h[1]),
                       [(x - h[0], y - h[1], r) for x, y, r in tron if th.trong((x, y), h, SAI)]))
    return ra


def hinh_khach(k, W, H):
    """Moi hinh khach co khung W x H -> dict: goc, khoi, vong cat (net lien), lo tron, so net khuat (khong tinh net tam)."""
    khoi = {}
    for e in k.doc.modelspace():
        if e.dxftype() == "INSERT":
            try:
                v = [d for c in e.virtual_entities() for d in th.doan_cua(c)]
                if v:
                    khoi[e.dxf.name] = th.hop_bao(v)[:2]
            except Exception:
                pass
    ra = []
    for vien in k.vong:
        h = th.hop_bao(vien)
        if abs(h[2] - h[0] - W) > LECH_KHUNG or abs(h[3] - h[1] - H) > LECH_KHUNG:
            continue
        x0, y0 = h[0], h[1]
        vong = [doi(v, x0, y0) for v in k.vong if v is not vien
                and th.trong(th.hop_bao(v)[:2], h, -th.TOL) and th.trong(th.hop_bao(v)[2:], h, -th.TOL)
                and not any(d[2][0] == "N" for d in v)
                and min(th.hop_bao(v)[2] - th.hop_bao(v)[0], th.hop_bao(v)[3] - th.hop_bao(v)[1]) > th.TOL]
        tron = [(x - x0, y - y0, r) for x, y, r in k.tron if th.trong((x, y), h, -th.TOL)]
        tron = [o for o in tron if not any(math.dist(o[:2], q[:2]) <= SAI and q[2] < o[2] - SAI for q in tron)]  # vong ngoai dong tam = mieng 皿 / 座ぐり
        khuat = sum(1 for d, lt in k.khuat if not any(s in lt for s in th.TAM)
                    and th.trong(d[0], h, -th.TOL) and th.trong(d[1], h, -th.TOL))
        ten = next((n for n, g in khoi.items() if math.dist(g, (x0, y0)) <= LECH_KHUNG), "")
        ra.append({"goc": (round(x0, 1), round(y0, 1)), "khoi": ten, "vien": doi(vien, x0, y0),
                   "vong": vong, "tron": tron, "khuat": khuat})
    return ra


def lat(c, W):
    """Lat trai-phai hinh khach (tam SIMA da lat)."""
    m = lambda p: (W - p[0], p[1])
    lv = lambda v: [(m(a), m(b), h if h[0] != "A" else (h[0], W - h[1], *h[2:])) for a, b, h in v]
    return dict(c, vong=[lv(v) for v in c["vong"]], tron=[(W - x, y, r) for x, y, r in c["tron"]])


def thieu_cua(c, s, W, cho_lat):
    segs, tron = s
    ra = []
    for cc in (c, lat(c, W))[:1 + cho_lat]:
        tv = [v for v in cc["vong"] if not all(khop(d, segs) for d in v)]
        tt = [o for o in cc["tron"] if not any(math.dist(o[:2], q[:2]) <= SAI and abs(o[2] - q[2]) <= SAI for q in tron)]
        ra.append((tv, tt, cc is not c))
    return min(ra, key=lambda t: len(t[0]) + len(t[1]))


def kiem_tam(ds_khach, tep_s, ten, W, H, cho_lat=False):
    """-> (cac dong bao, co_loi)."""
    ung = [c for k in ds_khach for c in hinh_khach(k, W, H)]
    if not ung:
        return ["%s: khong co vien kin %g x %g (vien tron?) - bo qua, tu so bang anh" % (ten, W, H)], False
    ds_s = hinh_s(tep_s, W, H)
    if not ds_s:
        return ["%s: khong thay tam %g x %g tren 0-KAKOU cua file S" % (ten, W, H)], True
    bao = []
    if len(ung) > 1:
        bao.append("%s: %d hinh khach cung %g x %g (hinh lap + hinh chi tiet?) - nguon dung phai la HINH CHI TIET" % (ten, len(ung), W, H))
    chi_tiet = [c for c in ung if c["khuat"] == 0] or ung
    loi = True
    for c in ung:
        tot = min((thieu_cua(c, s, W, cho_lat) for s in ds_s), key=lambda t: len(t[0]) + len(t[1]))
        nhan = "hinh chi tiet" if c in chi_tiet and len(ung) > 1 else ("nghi hinh lap: %d net khuat" % c["khuat"] if c["khuat"] else "")
        bao.append("  goc %s%s%s: S co %d/%d vong kin, %d/%d lo tron%s" % (
            c["goc"], " khoi " + c["khoi"] if c["khoi"] else "", " (%s)" % nhan if nhan else "",
            len(c["vong"]) - len(tot[0]), len(c["vong"]), len(c["tron"]) - len(tot[1]), len(c["tron"]),
            " (S lat trai-phai)" if tot[2] else ""))
        for v in tot[0]:
            h = th.hop_bao(v)
            bao.append("    THIEU vong %gx%g tai (%g, %g)" % (round(h[2] - h[0], 2), round(h[3] - h[1], 2), round(h[0], 2), round(h[1], 2)))
        for x, y, r in tot[1]:
            bao.append("    THIEU lo d%g tai (%g, %g)" % (round(2 * r, 2), round(x, 2), round(y, 2)))
        if c in chi_tiet and not tot[0] and not tot[1]:
            loi = False
    bao.append("  => %s" % ("LOI: file S thieu vong / lo cua hinh chi tiet khach" if loi else "OK"))
    return bao, loi


def kiem_don(tm):
    ct = json.load(open(os.path.join(tm, "ai", "chi_tiet.json"), encoding="utf-8"))
    tams = ct.get("tam", ct) if isinstance(ct, dict) else ct
    tams = [t for t in tams if t.get("bien_dang") == "tach_hinh"]
    if not tams:
        print("khong co tam tach_hinh")
        return 0
    s = [p for p in glob.glob(os.path.join(tm, "*-s.dxf")) if "(" not in os.path.basename(p)]
    if not s:
        print("chua co file -s.dxf")
        return 1
    ds_khach = [th.Khach(p) for p in glob.glob(os.path.join(tm, "ai", "goc", "*")) if p.lower().endswith(".dxf")]
    co_loi = False
    for t in tams:
        W, H = float(t.get("td_x") or t.get("x") or 0), float(t.get("td_y") or t.get("y") or 0)
        bao, loi = kiem_tam(ds_khach, s[0], t.get("ten", "?"), W, H, th.la_sima(t))
        print("\n".join(bao))
        co_loi |= loi
    return 1 if co_loi else 0


def tu_test():
    d = tempfile.mkdtemp()
    def chu_nhat(msp, x, y, w, h, **kw):
        msp.add_lwpolyline([(x, y), (x + w, y), (x + w, y + h), (x, y + h)], close=True, dxfattribs=kw)
    kh = ezdxf.new()
    kh.linetypes.add("HIDDEN", pattern=[5, 3, -2])
    m = kh.modelspace()
    blk = kh.blocks.new("GRP-1")
    chu_nhat(blk, 0, 0, 100, 50)
    chu_nhat(blk, 10, 5, 3.4, 15.3, color=4)
    m.add_blockref("GRP-1", (0, 0))
    chu_nhat(m, 0, 200, 100, 50)
    chu_nhat(m, 10, 205, 3.4, 15.3, linetype="HIDDEN")
    m.add_circle((50, 225), 8)
    tk = os.path.join(d, "khach.dxf")
    kh.saveas(tk)
    for co_ranh, mong in ((False, True), (True, False)):
        s = ezdxf.new()
        ms = s.modelspace()
        chu_nhat(ms, 500, 0, 100, 50, layer="0-KAKOU")
        if co_ranh:
            chu_nhat(ms, 510, 5, 3.4, 15.3, layer="0-KAKOU")
        ts = os.path.join(d, "s.dxf")
        s.saveas(ts)
        bao, loi = kiem_tam([th.Khach(tk)], ts, "T", 100, 50)
        assert loi == mong, "\n".join(bao)
        assert (any("THIEU vong 3.4x15.3" in b for b in bao)) == mong, "\n".join(bao)
        assert any("2 hinh khach" in b for b in bao), "\n".join(bao)
    print("test OK")


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        tu_test()
    elif len(sys.argv) == 2:
        sys.exit(kiem_don(sys.argv[1]))
    else:
        print(__doc__)
        sys.exit(2)
