"""Tach hinh mot tam phang tu DXF khach thanh ai\\ho_so\\<tam>\\<tam>.py (ADR 0014).

Chay qua ve.py (lamdon redraw): tam co bien_dang = "tach_hinh" trong chi_tiet.json, chua co .py thi tim trong ai\\goc\\*.dxf
vong kin cung co (td_x x td_y) va du lo, chon hinh nhieu dim nhat, hoa thi hinh khong net khuat, nam trong block
(hinh chi tiet, khong phai hinh lap rap - don 131611); van hoa ma khac hinh thi CAN XAC NHAN. Chep vien, lo, ranh, dau khac, duong tam, dim ve goc (0, 0),
them dim tong 1-XY, F-name, Khung_IN. Da co .py thi KHONG BAO GIO dung lai (muon tach lai: xoa .py, ban cu o .bak.py).
Canh bao ghi o <tam>-tach.txt. Khong tu doan: khong du can cu thi chi bao.

Thu tach o khoi doc (khong ghi gi): python tach_hinh.py --thu <thu muc don>  (dong CAN XAC NHAN = cau hoi cho nguoi dung)
Anh so tung tam voi phieu:  python tach_hinh.py --so <thu muc don> [ten tam ...]
Tu kiem:                    python tach_hinh.py --test
Tam SIMA (M co 縞板 / Z=*-SIMA): CHI lat trai-phai khi xac dinh khach ve mat gan (ghi_chu_vi 'mat_gan=khach_ve',
hoac ky hieu gan net lien tren hinh); net khuat / 'mat_gan=mat_sau' thi khong lat; khong ro thi khong lat + CAN XAC NHAN (don 131640).
Gioi han: khong xoay 90; dim goc cua tam SIMA lat chua kiem; khong nhan ELLIPSE, SPLINE; chua dinh vi theo layout / vung.
"""
import collections
import glob
import json
import math
import os
import re
import shutil
import statistics
import sys
import tempfile
import unicodedata

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import ezdxf
from ezdxf import recover, upright
from ezdxf.math import Matrix44

import ma_tam
import moi_truong as mt
import ve

TOL = 0.1
TOL_LO = 0.5
NUT = 0.05
SAI_CHAN = 0.05
HO_GIONG = 5.0
TAM_GIAC_NHO = 8.0
NOI = 30.0
DAU_CHU_DAN = re.compile(r"(Ø|ø|φ|∅|C\d|R\d|キリ|M\d|タップ|マーキング|ケガキ|罫書|長孔|皿|面取)")
TAM = ("CENTER", "CHAIN", "DASHDOT", "\u9396\u7dda", "\u4e2d\u5fc3")
KE_GAKI = ("\u30de\u30fc\u30ad\u30f3\u30b0", "\u30b1\u30ac\u30ad", "\u7f6b\u66f8", "\u7f6b\u304c\u304d", "\u7f6b\u63cf", "MARKING")
_f, _pt = ma_tam._f, ma_tam._pt
DAU_LAT = "SIMA: DA LAT TRAI-PHAI (khach ve mat gan)"
DAU_KHONG_LAT = "SIMA: KHONG LAT (khach ve mat sau)"
DAU_CHUA_RO = "SIMA: CHUA XAC DINH MAT GAN, CHUA LAT"
MAT_GAN = re.compile(r"mat_gan\s*=\s*(khach_ve|mat_sau)")


def mat_gan(t):
    """'khach_ve' / 'mat_sau' theo chi_tiet (t['mat_gan'] hoac 'mat_gan=...' trong ghi chu), chua ghi -> None."""
    if t.get("mat_gan") in ("khach_ve", "mat_sau"):
        return t["mat_gan"]
    m = MAT_GAN.search(" ".join(str(t.get(k) or "") for k in ("ghi_chu_vi", "ghi_chu_td", "ghi_chu_jp")))
    return m.group(1) if m else None


def ky_hieu_gan(u, W, H):
    """Ky hieu gan (>= 4 net cheo ngan trong tam, khong thuoc vien): net lien -> 'khach_ve', net khuat -> 'mat_sau', khong ro -> None."""
    h, k = u["h"], u["k"]
    bo = {tuple(round(c, 2) for c in diem_giua(d)) for d in u["vien"] + [d for n in ("v_cat", "v_ke", "v_la", "v_tg") for v in u[n] for d in v]}

    def cheo(d):
        a, b = d[0], d[1]
        dai = math.dist(a, b)
        g = math.degrees(math.atan2(b[1] - a[1], b[0] - a[0])) % 90
        return (d[2][0] == "L" and 1.0 <= dai <= 0.2 * min(W, H) and abs(g - 45) <= 10 and trong(a, h, -TOL) and trong(b, h, -TOL)
                and tuple(round(c, 2) for c in diem_giua(d)) not in bo)

    lien = sum(1 for d in k.ro if cheo(d))
    khuat = sum(1 for d, _ in k.khuat if cheo(d))
    if (lien >= 4) == (khuat >= 4):
        return None
    return "khach_ve" if lien >= 4 else "mat_sau"


def la_sima(t):
    """Tam ton gan: M co 縞板, Z=*-SIMA hoac F-name co 裏から見た図 -> ban cat phai lat trai-phai."""
    fn = [str(c) for c in t.get("fname") or []]
    m = str(t.get("M") or next((c[2:] for c in fn if c.startswith("M=")), ""))
    z = str(t.get("Z") or next((c[2:] for c in fn if c.startswith("Z=")), ""))
    return "縞板" in m or z.strip().upper().endswith("-SIMA") or "裏から見た図" in fn


def lat_trai_phai(doc):
    """Lat modelspace x -> -x; tra so thuc the khong lat duoc (da xoa de khong chep sai cho)."""
    m, bo = Matrix44.scale(-1, 1, 1), 0
    msp = doc.modelspace()
    for e in list(msp):
        if e.dxftype() == "DIMENSION":
            d = e.dxf
            for a in ("defpoint", "defpoint2", "defpoint3", "defpoint4", "defpoint5", "text_midpoint"):
                if d.hasattr(a):
                    v = d.get(a)
                    d.set(a, (-v.x, v.y, v.z))
            if d.hasattr("angle"):
                d.angle = (180.0 - d.angle) % 360
            continue
        try:
            e.transform(m)
        except Exception:
            msp.delete_entity(e)
            bo += 1
    upright.upright_all(msp)
    return bo


def luot(msp, sau=0):
    for e in msp:
        if e.dxftype() == "INSERT" and sau < 4:
            try:
                con = list(e.virtual_entities())
                upright.upright_all(con)
                yield from luot(con, sau + 1)
            except Exception:
                pass
        else:
            yield e


def net_kieu(doc, e):
    lt = e.dxf.get("linetype", "BYLAYER")
    if lt.upper() in ("BYLAYER", "BYBLOCK") and e.dxf.layer in doc.layers:
        lt = doc.layers.get(e.dxf.layer).dxf.linetype
    return lt.upper()


def la_lien(doc, lt):
    """Net lien: ten quen thuoc, hoac kieu net khong co doan gach (vd "実線" = net lien tieng Nhat)."""
    if lt in ("CONTINUOUS", "SOLID", "BYLAYER", "BYBLOCK"):
        return True
    if lt not in doc.linetypes:
        return False
    return not any(c == 40 and v > 0 for c, v in doc.linetypes.get(lt).pattern_tags.tags)


def doan_cua(e, kieu=None):
    """Net ho -> [(dau, cuoi, ("L", kieu) | ("A", cx, cy, r, goc_dau, goc_cuoi, kieu))]; kieu = (layer, mau)."""
    t = e.dxftype()
    kieu = kieu or (e.dxf.layer, e.dxf.color)
    if t == "LINE":
        a, b = e.dxf.start, e.dxf.end
        return [((a.x, a.y), (b.x, b.y), ("L", kieu))]
    if t == "ARC":
        a, b, c = e.start_point, e.end_point, e.dxf.center
        return [((a.x, a.y), (b.x, b.y), ("A", c.x, c.y, e.dxf.radius, e.dxf.start_angle % 360, e.dxf.end_angle % 360, kieu))]
    if t in ("LWPOLYLINE", "POLYLINE"):
        return [d for v in e.virtual_entities() for d in doan_cua(v, kieu)]
    return []


def diem_giua(d):
    a, b, h = d
    if h[0] != "A":
        return ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
    _, cx, cy, r, a0, a1 = h[:6]
    g = math.radians(a0 + ((a1 - a0) % 360) / 2)
    return (cx + r * math.cos(g), cy + r * math.sin(g))


def khoa_doan(d):
    return tuple(round(c, 2) for c in diem_giua(d))


def hop_bao(ds):
    xs, ys = [], []
    for a, b, h in ds:
        pts = [a, b]
        if h[0] == "A":
            _, cx, cy, r, a0, a1 = h[:6]
            pts += [(cx + r * math.cos(math.radians(g)), cy + r * math.sin(math.radians(g)))
                    for g in (0, 90, 180, 270) if (g - a0) % 360 <= (a1 - a0) % 360]
        xs += [p[0] for p in pts]
        ys += [p[1] for p in pts]
    return min(xs), min(ys), max(xs), max(ys)


def cat_tai_dau_cut(ds):
    """Cat doan thang tai dau cut (dau net khong noi voi ai) nam giua no."""
    bac = collections.Counter((round(p[0] / NUT), round(p[1] / NUT)) for a, b, _ in ds for p in (a, b))
    cut = [p for a, b, _ in ds for p in (a, b) if bac[(round(p[0] / NUT), round(p[1] / NUT))] == 1]
    ra = []
    for a, b, h in ds:
        if h[0] != "L":
            ra.append((a, b, h))
            continue
        dai = math.dist(a, b)
        ux, uy = (b[0] - a[0]) / dai, (b[1] - a[1]) / dai
        moc = sorted(t for p in cut if abs((p[0] - a[0]) * uy - (p[1] - a[1]) * ux) <= NUT
                     and NUT < (t := (p[0] - a[0]) * ux + (p[1] - a[1]) * uy) < dai - NUT)
        diem = [a] + [(a[0] + ux * t, a[1] + uy * t) for t in moc] + [b]
        ra += [(q, r, h) for q, r in zip(diem, diem[1:]) if math.dist(q, r) > NUT]
    return ra


def gop_thang(ds):
    """Gop cac doan thang noi tiep cung phuong cua mot vong thanh mot net."""
    ds = list(ds)
    gop = True
    while gop:
        gop = False
        for i, (a, b, h) in enumerate(ds):
            if h[0] == "A":
                continue
            for j in range(i + 1, len(ds)):
                c, d, h2 = ds[j]
                if h2[0] == "A":
                    continue
                for chung, x in ((a, b), (b, a)):
                    for chung2, y in ((c, d), (d, c)):
                        if gop or math.dist(chung, chung2) > NUT:
                            continue
                        dai = math.dist(x, y)
                        if dai > NUT and abs((chung[0] - x[0]) * (y[1] - x[1]) - (chung[1] - x[1]) * (y[0] - x[0])) / dai <= NUT:
                            moi = h if h[0] == "N" else h2
                            ds[i] = (x, y, moi)
                            del ds[j]
                            gop = True
                if gop:
                    break
            if gop:
                break
    return ds


def chu_sach(t):
    """Chu khach: ma %%c %%d %%p cua AutoCAD -> ky hieu, NFKC."""
    t = re.sub(r"%%[cC]", "Ø", t)
    t = re.sub(r"%%[dD]", "°", t)
    t = re.sub(r"%%[pP]", "±", t)
    return unicodedata.normalize("NFKC", t).strip()


def noi_chuoi(ds):
    """Cac doan thang noi tiep nhau -> chuoi diem; None neu khong noi duoc."""
    ds = [list(d) for d in ds]
    chuoi = list(ds.pop(0))
    while ds:
        for d in ds:
            if math.dist(chuoi[-1], d[0]) <= NUT:
                chuoi.append(d[1])
            elif math.dist(chuoi[-1], d[1]) <= NUT:
                chuoi.append(d[0])
            elif math.dist(chuoi[0], d[1]) <= NUT:
                chuoi.insert(0, d[0])
            elif math.dist(chuoi[0], d[0]) <= NUT:
                chuoi.insert(0, d[1])
            else:
                continue
            ds.remove(d)
            break
        else:
            return None
    return [tuple(q) for q in chuoi]


class Khach:
    """Mot DXF khach da loc: cac vong kin, vong tron, net khac, dim."""

    def __init__(self, tep, lat=False):
        try:
            self.doc = ezdxf.readfile(tep)
        except Exception:
            self.doc = recover.readfile(tep)[0]
        self.lat = lat
        self.bo_lat = lat_trai_phai(self.doc) if lat else 0
        self.tep = tep
        self.tron, self.khuat, self.dims, ds = [], [], [], []
        self.co_ke = False
        self.chu_dan = []
        self.chu_tu_do = []
        self.tu_khoi = set()
        for e, khoi in self._thanh_phan():
            t = e.dxftype()
            if t == "LEADER":
                self._leader(e)
                continue
            if t in ("TEXT", "MTEXT"):
                chu = unicodedata.normalize("NFKC", e.plain_text()).upper()
                self.co_ke = self.co_ke or any(k in chu for k in KE_GAKI)
                self.chu_tu_do.append((chu_sach(e.plain_text() if t == "MTEXT" else e.dxf.text), (e.dxf.insert.x, e.dxf.insert.y)))
            if t == "DIMENSION":
                self.dims.append(e)
                continue
            if t not in ("LINE", "ARC", "CIRCLE", "LWPOLYLINE", "POLYLINE"):
                continue
            try:
                lt = net_kieu(self.doc, e)
                if t == "CIRCLE":
                    if la_lien(self.doc, lt):
                        c = (e.dxf.center.x, e.dxf.center.y, e.dxf.radius)
                        if not any(math.dist(c, q) <= NUT for q in self.tron):
                            self.tron.append(c)
                elif la_lien(self.doc, lt):
                    moi = [d for d in doan_cua(e) if math.dist(d[0], d[1]) > NUT]
                    ds += moi
                    if khoi:
                        self.tu_khoi |= {khoa_doan(d) for d in moi}
                else:
                    self.khuat += [(d, lt) for d in doan_cua(e)]
            except Exception:
                pass
        self.ro = ds
        self.vong, da = [], set()
        for lan in (ds, cat_tai_dau_cut(ds)):
            for v in self._dung_vong(lan):
                khoa = tuple(round(c, 1) for c in hop_bao(v))
                if khoa not in da:
                    da.add(khoa)
                    self.vong.append(v)

    def _thanh_phan(self):
        """(thuc the, nam trong block?) cua ban khach, bo cac khoi chu dan (ghi nho rieng)."""
        for e in self.doc.modelspace():
            if e.dxftype() != "INSERT":
                yield e, False
            elif not self._ghi_chu(e):
                yield from ((c, True) for c in luot([e]))

    def _ghi_chu(self, e):
        """INSERT la chu dan (1 chu + 1..3 net, co the them mui ten) thi ghi nho, tra True."""
        try:
            con = list(e.virtual_entities())
        except Exception:
            return False
        chu = [c for c in con if c.dxftype() in ("TEXT", "MTEXT")]
        net = [c for c in con if c.dxftype() == "LINE"]
        if len(chu) != 1 or not 1 <= len(net) <= 3 or any(c.dxftype() == "CIRCLE" for c in con):
            return False
        pts = noi_chuoi([((c.dxf.start.x, c.dxf.start.y), (c.dxf.end.x, c.dxf.end.y)) for c in net])
        if not pts:
            return False
        c0 = chu[0]
        text = c0.plain_text() if c0.dxftype() == "MTEXT" else c0.dxf.text
        self.chu_dan.append({"text": chu_sach(text), "pts": pts})
        return True

    def _leader(self, e):
        h = e.dxf.get("annotation_handle", "")
        a = self.doc.entitydb.get(h) if h else None
        if a is None or a.dxftype() not in ("TEXT", "MTEXT"):
            return
        text = a.plain_text() if a.dxftype() == "MTEXT" else a.dxf.text
        self.chu_dan.append({"text": chu_sach(text), "pts": [(p[0], p[1]) for p in e.vertices]})

    def _dung_vong(self, ds):
        dinh, luoi = [], collections.defaultdict(list)

        def nut(p):
            gx, gy = round(p[0] / NUT), round(p[1] / NUT)
            for dx in (-1, 0, 1):
                for dy in (-1, 0, 1):
                    for k in luoi.get((gx + dx, gy + dy), ()):
                        if math.dist(p, dinh[k]) <= NUT:
                            return k
            dinh.append(p)
            luoi[(gx, gy)].append(len(dinh) - 1)
            return len(dinh) - 1

        canh, da = [], set()
        for d in ds:
            i, j = nut(d[0]), nut(d[1])
            g = diem_giua(d)
            khoa = (min(i, j), max(i, j), round(g[0], 1), round(g[1], 1))
            if i != j and khoa not in da:
                da.add(khoa)
                canh.append((i, j, d))
        bac = collections.Counter(k for i, j, _ in canh for k in (i, j))
        cut = [(k, o) for i, j, d in canh if d[2][0] == "L" for k, o in ((i, j), (j, i)) if bac[k] == 1]
        ung = []
        for n, (k, o) in enumerate(cut):
            for k2, o2 in cut[n + 1:]:
                a, b, a2, b2 = dinh[k], dinh[o], dinh[k2], dinh[o2]
                khe = math.dist(a, a2)
                if k == k2 or not NUT < khe <= NOI:
                    continue
                dai = math.dist(a, b)
                ux, uy = (a[0] - b[0]) / dai, (a[1] - b[1]) / dai
                if (all(abs((p[0] - a[0]) * uy - (p[1] - a[1]) * ux) <= NUT for p in (a2, b2))
                        and (a2[0] - a[0]) * ux + (a2[1] - a[1]) * uy > 0
                        and (b2[0] - a2[0]) * ux + (b2[1] - a2[1]) * uy > 0):
                    ung.append((khe, k, k2))
        dung = set()
        for khe, k, k2 in sorted(ung):
            if k not in dung and k2 not in dung:
                dung |= {k, k2}
                kieu = next(d[2][-1] for i, j, d in canh if k in (i, j))
                canh.append((k, k2, (dinh[k], dinh[k2], ("N", khe, kieu))))
        while True:
            bac = collections.Counter(k for i, j, _ in canh for k in (i, j))
            con = [c for c in canh if bac[c[0]] > 1 and bac[c[1]] > 1]
            if len(con) == len(canh):
                break
            canh = con
        cha = {}

        def tim(k):
            while cha.setdefault(k, k) != k:
                cha[k] = cha[cha[k]]
                k = cha[k]
            return k

        for i, j, _ in canh:
            cha[tim(i)] = tim(j)
        nhom = collections.defaultdict(list)
        for c in canh:
            nhom[tim(c[0])].append(c)
        vong = []
        for g in nhom.values():
            bac = collections.Counter(k for i, j, _ in g for k in (i, j))
            if all(v == 2 for v in bac.values()):
                vong.append([d for _, _, d in g])
        return vong


def trong(p, h, le=0.0):
    return h[0] - le <= p[0] <= h[2] + le and h[1] - le <= p[1] <= h[3] + le


def chan_dim_cua(e):
    loai = e.dimtype & 7
    ten = ("defpoint2", "defpoint3") if loai in (0, 1) else (
        ("defpoint", "defpoint4") if loai in (3, 4) else ("defpoint2", "defpoint3", "defpoint4"))
    return [(e.dxf.get(a).x, e.dxf.get(a).y) for a in ten if e.dxf.hasattr(a)]


def huong_do(e):
    loai = e.dimtype & 7
    if loai not in (0, 1):
        return None
    d = e.dxf
    g = d.get("angle", 0.0) if loai == 0 else math.degrees(math.atan2(d.defpoint3.y - d.defpoint2.y, d.defpoint3.x - d.defpoint2.x))
    g = (g + 45) % 180 - 45
    return next((i for i, hg in enumerate((0.0, 90.0)) if abs(g - hg) < 0.5), None)


def chan_trong_hop(p, i, h):
    if trong(p, h, 1.0):
        return True
    j = 1 - i
    return h[i] - 1.0 <= p[i] <= h[i + 2] + 1.0 and h[j] - HO_GIONG <= p[j] <= h[j + 2] + HO_GIONG


def kieu_vong(v):
    return collections.Counter(d[2][-1] for d in v).most_common(1)[0][0]


def kin_that(v):
    h = hop_bao(v)
    return not any(d[2][0] == "N" for d in v) and min(h[2] - h[0], h[3] - h[1]) > TOL


def phan_loai(k, vien, h):
    """Vong kin nam trong tam -> (cat, ke gaki, chua ro, tam giac nho).

    Ban ve co chu ケガキ: vong khac kieu net (layer, mau) voi vien -> ke gaki; khong co thi vong kin that cung cat
    (don 131611: vien mau 1, 47 lo + 2 ranh mau 4 tung bi bo het), vong phai noi khe / det (ky hieu mui ten, don 132177) thi khong."""
    trong_tam = [v for v in k.vong if v is not vien
                 and trong(hop_bao(v)[:2], h, -TOL) and trong(hop_bao(v)[2:], h, -TOL)]
    if not vien:
        return [], [], trong_tam, []
    goc = kieu_vong(vien)
    tg = [v for v in trong_tam if kieu_vong(v) == goc and len(v) == 3 and all(math.dist(a, b) <= TAM_GIAC_NHO for a, b, _ in v)]
    trong_tam = [v for v in trong_tam if v not in tg]
    co_khac = any(kieu_vong(v) != goc for v in trong_tam)
    cat, ke, la = [], [], []
    for v in trong_tam:
        if kieu_vong(v) != goc:
            (ke if k.co_ke else cat if kin_that(v) else la).append(v)
        else:
            (la if k.co_ke and not co_khac else cat).append(v)
    return cat, ke, la, tg


def net_tam(k, h):
    """Duong / cung tam (net cham gach) nam trong tam."""
    return [d for d, lt in k.khuat if any(s in lt for s in TAM) and trong(diem_giua(d), h)]


def so_khuat(k, h):
    """So net khuat / net dut (khong tinh net tam) nam trong tam: hinh lap rap ve chi tiet an bang net khuat."""
    return sum(1 for d, lt in k.khuat if not any(s in lt for s in TAM) and trong(diem_giua(d), h, -TOL))


def trong_khoi(k, vien):
    """Vien phan lon tu mot block (hinh chi tiet khach hay dong block, hinh lap rap ve net roi); doan bi cat tai dau cut co the khong khop."""
    ds = [d for d in vien if d[2][0] != "N"]
    return 2 * sum(khoa_doan(d) in k.tu_khoi for d in ds) > len(ds)


def thu_tu(u):
    """Khoa xep ung vien: nhieu dim truoc, roi khong net khuat, roi nam trong block."""
    return (-len(u["dim"]), u["khuat"] > 0, not u["khoi"])


def ung_vien(k, W, H, t):
    """(ds ung vien du lo, ds ly do loai)."""
    can = ve.lo_tron(t)
    lat = la_sima(t)
    khung = [(hop_bao(v), v, None) for v in k.vong]
    khung += [((x - r, y - r, x + r, y + r), [], (x, y, r)) for x, y, r in k.tron]
    ra, ly_do = [], []
    for h, v, dia in khung:
        if abs(h[2] - h[0] - W) > TOL or abs(h[3] - h[1] - H) > TOL:
            continue
        x0, y0 = h[0], h[1]
        tron = [(x - x0, y - y0, r) for x, y, r in k.tron
                if trong((x, y), h) and 2 * r < min(W, H) - TOL and (x, y, r) != dia]
        lo, thieu = [], []
        for x, y, r, nhan in can:
            c = next((c for q in ((x, y), (W - x, y))[:1 + lat] for c in tron
                      if abs(c[2] - r) <= 0.025 and math.dist(c[:2], q) <= TOL_LO and c not in lo), None)
            if c:
                lo.append(c)
            else:
                thieu.append("%s tai (%g, %g)" % (nhan.replace("Ø", "d"), x, y))
        if thieu:
            ly_do.append("thieu lo theo phieu: " + ", ".join(thieu))
            continue
        dim, bo, bo_vong = [], [], []
        for e in k.dims:
            chan = chan_dim_cua(e)
            i = huong_do(e)
            n = sum(trong(p, h, 1.0) if i is None else chan_trong_hop(p, i, h) for p in chan)
            if n and n == len(chan):
                dim.append(e)
            elif n:
                bo.append(e)
        cat = lo + ([(dia[0] - x0, dia[1] - y0, dia[2])] if dia else [])
        v_cat, v_ke, v_la, v_tg = phan_loai(k, v, h)
        net = v + [d for w in v_cat + v_ke for d in w] + net_tam(k, h)
        for e in [e for e in dim if e.dimtype & 7 in (3, 4)]:
            d = e.dxf
            a, b = d.defpoint, d.defpoint4
            tam = ((a.x + b.x) / 2 - x0, (a.y + b.y) / 2 - y0) if e.dimtype & 7 == 3 else (a.x - x0, a.y - y0)
            r = math.dist((a.x, a.y), (b.x, b.y)) / (2 if e.dimtype & 7 == 3 else 1)
            cung = any(h[0] == "A" and math.dist((h[1] - x0, h[2] - y0), tam) <= TOL_LO and abs(h[3] - r) <= TOL for _, _, h in net)
            if not cung and not any(math.dist(c[:2], tam) <= TOL_LO and abs(c[2] - r) <= TOL for c in cat):
                dim.remove(e)
                bo_vong.append(e)
        ra.append({"v_cat": v_cat, "v_ke": v_ke, "v_la": v_la, "v_tg": v_tg, "bo_vong": bo_vong, "h": h, "vien": v, "dia": dia, "lo": lo, "la": [c for c in tron if c not in lo],
                   "dim": dim, "bo": bo, "k": k, "khuat": so_khuat(k, h), "khoi": trong_khoi(k, v) if v else False})
    return ra, ly_do


def chu_dim(e):
    s = re.sub(r"\\[A-Za-z][^;\\{}]*;", "", e.dxf.get("text", "") or "").strip("{} ")
    return s or "<>"


def ten_dim(e):
    return chu_dim(e) if chu_dim(e) != "<>" else "%g" % round(float(e.get_measurement()), 2)


def chu_trong_khoi(e):
    """Cac manh chu cua dim trong khoi ve cua no: [(chu, y)] (dung sai, chu go tay chi nam o day)."""
    doc, ten = e.doc, e.dxf.get("geometry", "")
    if doc is None or ten not in doc.blocks:
        return []
    kq = []
    for x in doc.blocks[ten]:
        if x.dxftype() in ("TEXT", "MTEXT"):
            c = chu_sach(x.plain_text() if x.dxftype() == "MTEXT" else x.dxf.text)
            if c:
                kq.append((c, x.dxf.insert.y))
    return kq


def cao_chu_dim(ds):
    """Cao chu dim cua khach: trung vi cua chu cao nhat moi dim."""
    hs = []
    for e in ds:
        g = e.dxf.get("geometry", "")
        if e.doc is not None and g in e.doc.blocks:
            h = [x.dxf.get("char_height", 0) if x.dxftype() == "MTEXT" else x.dxf.get("height", 0)
                 for x in e.doc.blocks[g] if x.dxftype() in ("TEXT", "MTEXT")]
            if h and max(h) > 0:
                hs.append(max(h))
    return statistics.median(hs) if hs else None


def phan_tich_chu(e):
    """Chu khach hien tren dim (trong khoi ve): {base_txt, tol, khac}. tol = {chu, mid, txt} khi co dung sai."""
    ds = chu_trong_khoi(e)
    dau = [(t, y) for t, y in ds if t[:1] in "+-\u00b1"]
    khong = [(t, y) for t, y in ds if t == "0"]
    so = [(t, y) for t, y in ds if re.search(r"\d", t) and (t, y) not in dau and (t, y) not in khong]
    khac = [t for t, _ in ds if not re.search(r"\d", t) and t.strip("() ") not in ("", "R", "C", "t", "\u00d8", "\u00f8", "\u03c6", "\u00b0")]
    r = {"base_txt": so[0][0] if len(so) == 1 else None, "tol": None, "khac": bool(khac) or len(so) > 1 or (not so and bool(dau or khong))}
    if len(so) == 1 and (dau or khong):
        lim = sorted(dau + khong, key=lambda x: -x[1])
        base = float(re.findall(r"\d+(?:\.\d+)?", so[0][0])[-1])
        num = lambda t: float(t.replace("\u00b1", "")) if t != "0" else 0.0
        try:
            if len(lim) == 2 and dau:
                (tt, _), (tl, _) = lim
                r["tol"] = {"chu": "%s{\\H0.6x;\\S%s^ %s;}" % (so[0][0], tt, tl), "mid": base + (num(tt) + num(tl)) / 2, "txt": "%s/%s" % (tt, tl)}
            elif len(lim) == 1 and lim[0][0].startswith("\u00b1"):
                r["tol"] = {"chu": so[0][0] + lim[0][0], "mid": base, "txt": lim[0][0]}
            else:
                r["khac"] = True
        except ValueError:
            r["khac"] = True
    return r


def do_dim(e):
    """So do that tren hinh cua dim (None = khong do duoc)."""
    d, loai = e.dxf, e.dimtype & 7
    if loai in (3, 4):
        return math.dist((d.defpoint.x, d.defpoint.y), (d.defpoint4.x, d.defpoint4.y))
    if loai in (0, 1):
        p2, p3 = d.defpoint2, d.defpoint3
        g = math.radians(d.get("angle", 0.0)) if loai == 0 else math.atan2(p3.y - p2.y, p3.x - p2.x)
        return abs((p3.x - p2.x) * math.cos(g) + (p3.y - p2.y) * math.sin(g))
    if loai in (2, 5):
        g = goc_dim(e)
        if g:
            c, p1, p2, _ = g
            return math.degrees((math.atan2(p2[1] - c[1], p2[0] - c[0]) - math.atan2(p1[1] - c[1], p1[0] - c[0])) % math.tau)
    return None


def kiem_so(e, ph):
    """So khach hien khac so do tren hinh: ("nghi", cau) neu khac qua 0.01 va khong phai lam tron; ("tron", cau) neu chi do lam tron."""
    if ph["base_txt"] is None:
        return None
    so = re.findall(r"\d+(?:\.\d+)?", ph["base_txt"])[-1]
    do = do_dim(e)
    if do is None:
        return None
    sai = abs(do - float(so))
    if sai <= 0.01:
        return None
    dec = len(so.partition(".")[2])
    if sai <= 0.5 * 10 ** -dec + 1e-6:
        return ("tron", "dim khach hien '%s', so do tren hinh %g (lam tron)" % (ph["base_txt"], round(do, 3)))
    return ("nghi", "dim khach hien '%s' nhung so do tren hinh la %g" % (ph["base_txt"], round(do, 3)))


def diem_dac_trung(u):
    """(diem that, diem phu, cung): diem that = dinh, mut / tam / diem cuc cua cung, tam / diem cuc cua lo;."""
    k, h = u["k"], u["h"]
    that, phu, cung = [], [], []
    segs = list(u["vien"]) + [d for v in u["v_cat"] + u["v_ke"] for d in v]
    for a, b, g in segs:
        that += [a, b]
        if g[0] == "A":
            cx, cy, r, a0, a1 = g[1:6]
            that.append((cx, cy))
            cung.append((cx, cy, r))
            that += [(cx + r * math.cos(math.radians(q)), cy + r * math.sin(math.radians(q)))
                     for q in (0, 90, 180, 270) if (q - a0) % 360 <= (a1 - a0) % 360]
    cat = [(x + h[0], y + h[1], r) for x, y, r in u["lo"]] + ([u["dia"]] if u["dia"] else [])
    for x, y, r in cat:
        that += [(x, y), (x + r, y), (x - r, y), (x, y + r), (x, y - r)]
        cung.append((x, y, r))
    for d in net_tam(k, h):
        phu += [d[0], d[1]]
        if d[2][0] == "A":
            cung.append(tuple(d[2][1:4]))
    return that, phu, cung


def kiem_chan(e, dt, x0, y0):
    """Chan dim phai ung voi mot diem dac trung that cua hinh (dong theo huong do, lech <= SAI_CHAN). -> [ly do]."""
    that, phu, cung = dt
    d, loai = e.dxf, e.dimtype & 7
    R = lambda q: "(%.2f, %.2f)" % (q[0] - x0, q[1] - y0)
    ly = []
    if loai in (0, 1):
        p2, p3 = d.defpoint2, d.defpoint3
        g = math.radians((d.get("angle", 0.0) if loai == 0 else math.degrees(math.atan2(p3.y - p2.y, p3.x - p2.x)) + 45) % 180 - 45) if loai == 1 else math.radians((d.get("angle", 0.0) + 45) % 180 - 45)
        c, s = math.cos(g), math.sin(g)
        dai = lambda q: q[0] * c + q[1] * s
        for p in (p2, p3):
            u = dai((p.x, p.y))
            if any(abs(dai(q) - u) <= SAI_CHAN for q in that):
                continue
            gan = min((q for q in that if math.dist(q, (p.x, p.y)) <= 15), key=lambda q: abs(dai(q) - u), default=None)
            tren = "chi nam tren duong tam" if any(abs(dai(q) - u) <= SAI_CHAN for q in phu) else "khong cham gi"
            ly.append("chan %s %s (khong phai dinh / tam / diem cuc cua hinh)%s" % (
                R((p.x, p.y)), tren, "; diem hinh gan nhat %s lech %.2f" % (R(gan), abs(dai(gan) - u)) if gan else ""))
    elif loai in (3, 4):
        a, b = d.defpoint, d.defpoint4
        tam = ((a.x + b.x) / 2, (a.y + b.y) / 2) if loai == 3 else (a.x, a.y)
        r = math.dist(tam, (b.x, b.y))
        if not any(math.dist(q, tam) <= SAI_CHAN for q in that):
            ly.append("tam %s khong trung tam cung / lo / dinh nao cua hinh" % R(tam))
        elif not any(math.dist(c[:2], tam) <= SAI_CHAN and abs(c[2] - r) <= SAI_CHAN for c in cung):
            ly.append("khong co cung / lo tam %s ban kinh %g" % (R(tam), round(r, 3)))
    elif loai in (2, 5):
        g = goc_dim(e)
        if g and not any(math.dist(q, g[0]) <= SAI_CHAN for q in that):
            ly.append("dinh goc %s khong trung dinh nao cua hinh" % R(g[0]))
    return ly


def goc_dim(e):
    """Dim goc cua khach -> (dinh, p1, p2, diem tren cung dim) voi cung di nguoc chieu kim dong ho tu p1 toi p2."""
    d, loai = e.dxf, e.dimtype & 7
    V = lambda ten: (d.get(ten).x, d.get(ten).y)
    tru = lambda a, b: (a[0] - b[0], a[1] - b[1])
    cheo = lambda a, b: a[0] * b[1] - a[1] * b[0]
    huong = lambda v: math.atan2(v[1], v[0])
    if loai == 5:
        c, p1, p2, q = V("defpoint4"), V("defpoint2"), V("defpoint3"), V("defpoint")
        if (huong(tru(q, c)) - huong(tru(p1, c))) % math.tau > (huong(tru(p2, c)) - huong(tru(p1, c))) % math.tau:
            p1, p2 = p2, p1
        return c, p1, p2, q
    canh = [(V("defpoint2"), V("defpoint3")), (V("defpoint4"), V("defpoint"))]
    q = V("defpoint5")
    u, w = (tru(b, a) for a, b in canh)
    mau = cheo(u, w)
    if abs(mau) < 1e-9:
        return None
    k = cheo(tru(canh[1][0], canh[0][0]), w) / mau
    c = (canh[0][0][0] + u[0] * k, canh[0][0][1] + u[1] * k)
    s, t = cheo(tru(q, c), w) / mau, cheo(u, tru(q, c)) / mau
    tia = []
    for (a, b), vec, dau in zip(canh, (u, w), (s, t)):
        dai = math.hypot(*vec)
        r = (vec[0] / dai * math.copysign(1, dau), vec[1] / dai * math.copysign(1, dau))
        xa = max((p[0] - c[0]) * r[0] + (p[1] - c[1]) * r[1] for p in (a, b))
        xa = xa if xa > 0.01 else math.dist(q, c) * 0.9
        tia.append((c[0] + r[0] * xa, c[1] + r[1] * xa))
    if cheo(tru(tia[0], c), tru(tia[1], c)) < 0:
        tia.reverse()
    return c, tia[0], tia[1], q


def dat_chan(p, i, dt, h):
    """Chan ngoai tam (dau duong tam) -> tam lo / dinh co cung toa do theo huong do; khong co thi giu nguyen."""
    j = 1 - i
    if h[j] - TOL <= p[j] <= h[j + 2] + TOL:
        return p
    that, _, cung = dt
    tam = [c for c in cung if abs(c[i] - p[i]) <= SAI_CHAN]
    ung = [q for q in that if abs(q[i] - p[i]) <= SAI_CHAN
           and not any(abs(math.dist(q, c[:2]) - c[2]) <= SAI_CHAN and q != c[:2] for c in tam)]
    return min(ung, key=lambda q: abs(q[j] - p[j]), default=p)


def ma_dim(e, x0, y0, W, H, tong, dt=None):
    """Mot DIMENSION khach -> dong lenh ve (toa do doi ve goc tam); None = khong chep duoc."""
    d, loai = e.dxf, e.dimtype & 7
    P = lambda v: (v.x - x0, v.y - y0)
    chu = chu_dim(e)
    ph = phan_tich_chu(e)
    if chu == "<>" and ph["tol"]:
        chu = ph["tol"]["chu"]
    chu_arg = ", chu=%r" % chu if chu != "<>" else ""
    tm = P(d.text_midpoint) if d.hasattr("text_midpoint") else None
    if loai in (0, 1):
        p2, p3, q = P(d.defpoint2), P(d.defpoint3), P(d.defpoint)
        goc = d.get("angle", 0.0) if loai == 0 else math.degrees(math.atan2(p3[1] - p2[1], p3[0] - p2[0]))
        goc = (goc + 45) % 180 - 45
        for i, (huong, co) in enumerate(((0.0, W), (90.0, H))):
            if abs(goc - huong) < 0.5:
                j = 1 - i
                if dt:
                    p2, p3 = (tuple(c - o for c, o in zip(dat_chan((p[0] + x0, p[1] + y0), i, dt, (x0, y0, x0 + W, y0 + H)), (x0, y0))) for p in (p2, p3))
                a, b = sorted((p2[i], p3[i]))
                lop = ""
                if huong not in tong and abs(a) <= TOL and abs(b - co) <= TOL:
                    tong.add(huong)
                    lop = ", lop='1-XY'"
                ngoai = ""
                if tm and not a <= tm[i] <= b:
                    ngoai = ", vi_tri_chu=%s" % _pt((tm[0], q[1]) if i == 0 else (q[0], tm[1]))
                ten, k1, k2 = ("dim_ngang", "y_a", "y_b") if i == 0 else ("dim_doc", "x_a", "x_b")
                return "    nen.%s(%s, %s, %s, %s%s%s, %s=%s, %s=%s%s)" % (
                    ten, _f(p2[i]), _f(p3[i]), _f(p2[j]), _f(q[j]), lop, chu_arg, k1, _f(p2[j]), k2, _f(p3[j]), ngoai)
        c, s = math.cos(math.radians(goc)), math.sin(math.radians(goc))
        dai = (p3[0] - p2[0]) * c + (p3[1] - p2[1]) * s
        return "    nen.dim_xien(%s, %s, %s)" % (_pt(p2), _pt((p2[0] + dai * c, p2[1] + dai * s)), _pt(q))
    if loai in (3, 4):
        a, b = P(d.defpoint), P(d.defpoint4)
        tam = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2) if loai == 3 else a
        r = math.dist(tam, b)
        huong = tm if tm and math.dist(tm, tam) > 0.01 else b
        goc = math.degrees(math.atan2(huong[1] - tam[1], huong[0] - tam[0]))
        xa = math.dist(huong, tam) - r
        if loai == 3:
            le = ", le=%s" % _f(xa / 2) if xa > 0 else ""
            return "    nen.dim_phi(%s, %s, %s, goc=%s%s%s)" % (_f(tam[0]), _f(tam[1]), _f(2 * r), _f(goc), le, chu_arg)
        le = ", le=%s" % _f(xa) if xa > 0 else ""
        return "    nen.dim_r(%s, %s, goc=%s%s%s)" % (_pt(tam), _f(r), _f(goc), le, chu_arg)
    if loai in (2, 5) and chu == "<>" and not ph["khac"]:  # shortcut: dim goc co chu go de thi bao bo (dim_goc chua nhan chu)
        g = goc_dim(e)
        if g:
            return "    nen.dim_goc(%s)" % ", ".join(_pt((p[0] - x0, p[1] - y0)) for p in g)
    return None


def viet_ma(u, t, W, H):
    """-> (cac dong ma cua ve_tam, canh bao)."""
    k, h_tam = u["k"], u["h"]
    x0, y0 = h_tam[0], h_tam[1]
    D = lambda p: (p[0] - x0, p[1] - y0)
    tron2 = lambda p: tuple(round(c, 2) for c in D(p))
    bao = []
    ma = ["    nen.dat_ti_le(%s, %s)" % (_f(W), _f(H)), "", "    # 1. Vien cat & lo (0-KAKOU)"]
    ch = cao_chu_dim(u["dim"])
    if ch:
        ma.insert(1, "    nen.dat_cao_chu_dim(%s)" % _f(ch))
    cat = u["vien"] + [d for v in u["v_cat"] for d in v]
    for nhom, cau in (("v_cat", "DA CAT (cung kieu net voi vien)"),
                      ("v_ke", "dua sang 3-KEGAKI (khac kieu net, ban ve co chu ke gaki)"),
                      ("v_la", "khong cat, khong chep (khong du can cu la ranh hay dau khac)")):
        for v in u[nhom]:
            h = hop_bao(v)
            khac_net = nhom == "v_cat" and kieu_vong(v) != kieu_vong(u["vien"])
            bao.append("vong kin ben trong %gx%g tai (%g, %g): %s - kiem voi phieu" % (
                round(h[2] - h[0], 2), round(h[3] - h[1], 2), *tron2(h[:2]),
                "DA CAT (net lien khac kieu net vien, ban ve khong co chu ke gaki)" if khac_net else cau))
    bao += ["noi khe %g mm tai (%g, %g) tren vien" % (round(h[1], 2), *tron2(a)) for a, b, h in cat if h[0] == "N"]
    cat = gop_thang(cat)
    for a, b, h in cat:
        if h[0] == "A":
            ma.append("    nen.cung(%s, %s, %s, %s)" % (_pt(D(h[1:3])), _f(h[3]), _f(h[4]), _f(h[5])))
        else:
            ma.append("    nen.duong(%s, %s)" % (_pt(D(a)), _pt(D(b))))
    if u["dia"]:
        ma.append("    nen.lo_tron(%s, %s, %s)" % (_f(W / 2), _f(H / 2), _f(2 * u["dia"][2])))
    ma += ["    nen.lo_tron(%s, %s, %s)" % (_f(x), _f(y), _f(2 * r)) for x, y, r in u["lo"]]
    bao += ["vong d%g tai (%g, %g) khong co trong phieu, khong cat" % (round(2 * r, 2), round(x, 2), round(y, 2))
            for x, y, r in u["la"]]
    ke = [d for v in u["v_ke"] for d in v]
    giua_cat = [diem_giua(d) for d in u["vien"] + [d for v in u["v_cat"] + u["v_tg"] for d in v] + ke]
    dt = diem_dac_trung(u)
    chu_dan = []
    for n in k.chu_dan:
        for pts in (n["pts"], n["pts"][::-1]):
            if len(pts) >= 2 and cham_hinh(pts[0], u, dt, ke_thoi=la_chu_ke(n["text"])):
                chu_dan.append((n["text"], pts))
                break
    for text, tp in k.chu_tu_do:
        if DAU_CHU_DAN.search(text) and trong(tp, h_tam, 0.5 * max(W, H) + 400):
            pts = chuoi_chu_dan(k, u, dt, tp, giua_cat, la_chu_ke(text))
            if pts:
                chu_dan.append((text, pts))
                for a, b, _ in k.ro:
                    if any(math.dist(diem_giua((a, b, ("L",))), diem_giua((q, r, ("L",)))) <= TOL for q, r in zip(pts, pts[1:]))                             or any(math.dist(a, pts[0]) <= NUT or math.dist(b, pts[0]) <= NUT for _ in [0]):
                        giua_cat.append(diem_giua((a, b, ("L",))))
    ro = [d for d in k.ro if trong(d[0], h_tam, -TOL) and trong(d[1], h_tam, -TOL)
          and not any(math.dist(diem_giua(d), g) <= TOL for g in giua_cat)]
    if ro:
        bao.append("%d net lien trong tam CHUA chep (kiem co phai ke gaki): %s" % (
            len(ro), "; ".join("(%g, %g)-(%g, %g)" % (*tron2(a), *tron2(b)) for a, b, _ in ro[:8])))
    tam = net_tam(k, h_tam)
    khac = u["khuat"]
    if khac:
        bao.append("%d net khuat / net dut trong tam khong chep" % khac)
    if tam:
        ma += ["", "    # 2. Duong tam"]
        ma += ["    nen.cung_lop('1-SUNPOU', %s, %s, %s, %s, net='CENTER')" % (_pt(D(h[1:3])), _f(h[3]), _f(h[4]), _f(h[5]))
               if h[0] == "A" else "    nen.duong_tam(%s, %s)" % (_pt(D(a)), _pt(D(b))) for a, b, h in tam]
    if ke:
        ma += ["", "    # Dau khac (3-KEGAKI)"]
        for a, b, h in gop_thang(ke):
            if h[0] == "A":
                ma.append("    nen.cung_lop('3-KEGAKI', %s, %s, %s, %s)" % (_pt(D(h[1:3])), _f(h[3]), _f(h[4]), _f(h[5])))
            else:
                ma.append("    nen.duong_lop('3-KEGAKI', %s, %s)" % (_pt(D(a)), _pt(D(b))))
    ma += ["", "    # 3. Kich thuoc (chep tu khach)"]
    tong = set()
    nhom_nghi, lam_tron = {}, []
    for e in u["dim"]:
        dong = ma_dim(e, x0, y0, W, H, tong, dt)
        if not dong:
            bao.append("bo dim kieu %d (%s): chua chep duoc" % (e.dimtype & 7, e.get_measurement()))
            continue
        ph = phan_tich_chu(e)
        ten = ph["base_txt"] or ten_dim(e)
        ly = kiem_chan(e, dt, x0, y0)
        ks = kiem_so(e, ph)
        if ks and ks[0] == "nghi":
            ly.append(ks[1])
        elif ks:
            lam_tron.append(ks[1])
        if ph["khac"]:
            bao.append("dim %s co chu kem chua chep (%s): them tay trong py" % (ten, " ".join(t for t, _ in chu_trong_khoi(e))))
        if ph["tol"]:
            t = ph["tol"]
            bao.append("CAN XAC NHAN: dim %s co dung sai %s - uu tien lay gia tri giua %g; kich thuoc dang theo DXF %s. "
                       "Neu chot lay giua thi sua trong py" % (ten, t["txt"], round(t["mid"], 4), ph["base_txt"]))
        if ly:
            nhom_nghi.setdefault("; ".join(ly), []).append(ten)
            ma += ["    # NGHI VAN: " + "; ".join(ly), "    _d = " + dong.lstrip(), "    _d.dimension.dxf.color = 2"]
        else:
            ma.append(dong)
    bao += ["CAN XAC NHAN: dim %s: %s" % (", ".join(dict.fromkeys(ds)), ly) for ly, ds in nhom_nghi.items()]
    if lam_tron:
        bao.append("LAM TRON (khong phai loi): " + "; ".join(lam_tron[:6]) + (" ..." if len(lam_tron) > 6 else ""))
    for text, pts in chu_dan:
        ld = [pts[0], pts[1], pts[-1]] if len(pts) >= 3 else [pts[0], pts[1], (pts[1][0] + (1 if pts[1][0] >= pts[0][0] else -1), pts[1][1])]
        ma.append("    nen.leader([%s], %r)" % (", ".join(_pt(D(q)) for q in ld), text))
        bao.append("chu dan '%s' chep (mui ten tai %s)" % (text, tron2(pts[0])))
    bao += ["bo dim %s: mot chan nam ngoai tam" % ten_dim(e) for e in u["bo"]]
    bao += ["bo dim %s: dim cua vong / cung khong cat" % ten_dim(e) for e in u["bo_vong"]]
    if not u["dia"]:  # shortcut: tam tron thieu dim phi tong thi chua tu them
        dinh = [D(p) for a, b, _ in u["vien"] for p in (a, b)]
        duoi = min([0.0] + [e.dxf.defpoint.y - y0 for e in u["dim"]])
        phai = max([W] + [e.dxf.defpoint.x - x0 for e in u["dim"]])
        if 0.0 not in tong:
            ya, yb = (min([p[1] for p in dinh if abs(p[0] - x) <= TOL] or [0.0]) for x in (0.0, W))
            ma.append("    nen.dim_ngang(0, %s, 0, %s, lop='1-XY', y_a=%s, y_b=%s)" % (_f(W), _f(duoi - mt.BUOC_DIM), _f(ya), _f(yb)))
            bao.append("them dim tong X (khach khong ghi)")
        if 90.0 not in tong:
            xa, xb = (max([p[0] for p in dinh if abs(p[1] - y) <= TOL] or [W]) for y in (0.0, H))
            ma.append("    nen.dim_doc(0, %s, %s, %s, lop='1-XY', x_a=%s, x_b=%s)" % (_f(H), _f(W), _f(phai + mt.BUOC_DIM), _f(xa), _f(xb)))
            bao.append("them dim tong Y (khach khong ghi)")
    return ma, bao


def la_chu_ke(text):
    return any(k in unicodedata.normalize("NFKC", text).upper() for k in KE_GAKI)


def chuoi_chu_dan(k, u, dt, tp, loai_tru, ke=False):
    """Chu roi tai tp co net chi toi tam? -> [mui ten, ..., dau gan chu] hoac None (toi da 4 net lien tiep)."""
    ds = [d for d in k.ro if d[2][0] == "L" and not any(math.dist(diem_giua(d), g) <= TOL for g in loai_tru)]

    def kc(d):
        a, b = d[0], d[1]
        dx, dy = b[0] - a[0], b[1] - a[1]
        l2 = dx * dx + dy * dy
        t = 0.0 if l2 <= 1e-12 else max(0.0, min(1.0, ((tp[0] - a[0]) * dx + (tp[1] - a[1]) * dy) / l2))
        return math.dist(tp, (a[0] + t * dx, a[1] + t * dy))

    def tiep(duong, dung):
        if len(duong) >= 5:
            return None
        cuoi = duong[-1]
        if len(duong) > 1 and cham_hinh(cuoi, u, dt, ke_thoi=ke):
            return duong
        for d in ds:
            if id(d) in dung:
                continue
            for x, y in ((d[0], d[1]), (d[1], d[0])):
                if math.dist(x, cuoi) <= NUT:
                    r = tiep(duong + [y], dung | {id(d)})
                    if r:
                        return r
        return None

    for sd in sorted((d for d in ds if kc(d) <= 20), key=kc):
        for x, y in ((sd[0], sd[1]), (sd[1], sd[0])):
            r = tiep([x, y], {id(sd)})
            if r:
                return r[::-1]
    return None


def cham_hinh(p, u, dt, sai=0.1, ke_thoi=False):
    """Diem p nam tren net, cung hoac lo cua tam (ke_thoi: chi tinh dau khac 3-KEGAKI - chu dan ケガキ phai chi vao dau khac)."""
    if not trong(p, u["h"], 1.0):
        return False
    for a, b, g in ([d for v in u["v_ke"] for d in v] if ke_thoi else list(u["vien"]) + [d for v in u["v_cat"] + u["v_ke"] for d in v]):
        if g[0] == "A":
            cx, cy, r, a0, a1 = g[1:6]
            ang = math.degrees(math.atan2(p[1] - cy, p[0] - cx)) % 360
            if abs(math.dist(p, (cx, cy)) - r) <= sai and (ang - a0) % 360 <= (a1 - a0) % 360:
                return True
        else:
            dx, dy = b[0] - a[0], b[1] - a[1]
            l2 = dx * dx + dy * dy
            t = 0.0 if l2 <= 1e-12 else max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2))
            if math.dist(p, (a[0] + t * dx, a[1] + t * dy)) <= sai:
                return True
    return not ke_thoi and any(abs(math.dist(p, (cx, cy)) - r) <= sai for cx, cy, r in dt[2])


def ghi_py(tep_py, ten, W, H, ma, dau_sima=""):
    dau = ['"""Ho so code Python rieng cua tam %s - tach tu DXF khach (ADR 0014): day la BAN GOC, sua truc tiep o day.' % ten,
           'Kich thuoc bao: %s x %s mm.%s"""' % (_f(W), _f(H), " " + dau_sima + "." if dau_sima else ""), "import math", "import moi_truong as mt", "", "", "def ve_tam(nen):"]
    with open(tep_py, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(dau + ma) + "\n")


def tach(ds_dxf, t, moi_truong, tep_py, tep_dxf):
    """Tach tam t -> tep_py + tep_dxf. ds_dxf: duong dan hoac Khach da doc. -> {ok, ly_do, ung_vien, dim, nguon, goc, canh_bao}."""
    W, H = float(t.get("td_x") or t.get("x") or 0), float(t.get("td_y") or t.get("y") or 0)
    if W <= 0 or H <= 0:
        return {"ok": False, "ly_do": "tam chua co kich thuoc trai phang"}
    def tim(lat):
        ung, ly_do = [], []
        for i, k in enumerate(ds_dxf):
            if not isinstance(k, Khach) or k.lat != lat:
                ds_dxf[i] = k = Khach(k.tep if isinstance(k, Khach) else k, lat)
            u, l = ung_vien(k, W, H, t)
            ung += u
            ly_do += l
        ung.sort(key=thu_tu)
        return ung, ly_do

    ds_dxf = list(ds_dxf)
    ung, ly_do = tim(False)
    if not ung:
        return {"ok": False, "ly_do": ly_do[0] if ly_do else "khong tim thay vong kin co %g x %g" % (W, H)}
    u = ung[0]
    dau_sima, ve_mat, nguon = "", None, ""
    if la_sima(t):
        ve_mat, nguon = mat_gan(t), "theo chi_tiet"
        if not ve_mat:
            ve_mat, nguon = ky_hieu_gan(u, W, H), "theo ky hieu gan tren hinh khach"
        dau_sima = {"khach_ve": DAU_LAT, "mat_sau": DAU_KHONG_LAT}.get(ve_mat, DAU_CHUA_RO)
        if ve_mat == "khach_ve":
            ung, ly_do = tim(True)
            if not ung:
                return {"ok": False, "ly_do": "lat SIMA: " + (ly_do[0] if ly_do else "khong tim thay hinh sau khi lat")}
            u = ung[0]
    hd = u["h"]
    Wd, Hd = round(hd[2] - hd[0], 3), round(hd[3] - hd[1], 3)
    lech = [] if abs(Wd - W) <= 0.005 and abs(Hd - H) <= 0.005 else [
        "CAN XAC NHAN: chi_tiet ghi td %gx%g nhung hinh khach do duoc %gx%g - dim va khung ve theo so do; "
        "sua td_x / td_y / kich_thuoc trong chi_tiet.json cho dung (don 131611: 2015.49 thay vi 2015.4)" % (W, H, Wd, Hd)]
    W, H = Wd, Hd
    ma, bao = viet_ma(u, t, W, H)
    bao = lech + bao
    hinh = lambda m: sorted(d for d in m if d.startswith(("    nen.duong(", "    nen.cung(", "    nen.lo_tron(")))
    khac = [v for v in ung[1:] if hinh(viet_ma(v, t, W, H)[0]) != hinh(ma)]
    mo_ta = lambda v: "(%g, %g): %d dim, %d net khuat, %s" % (
        round(v["h"][0], 2), round(v["h"][1], 2), len(v["dim"]), v["khuat"], "trong block" if v["khoi"] else "net roi")
    if any(thu_tu(v) == thu_tu(u) for v in khac) or (u["khuat"] and any(not v["khuat"] for v in khac)):
        bao.insert(0, "CAN XAC NHAN: %d hinh KHAC NHAU cung co %gx%g, khong phan duoc hinh chi tiet; tam lay %s; con lai %s - "
                      "xem PDF chon hinh chi tiet (hinh lap rap co net khuat / bong so), lay sai thi sua tay py (don 131611)"
                   % (len(khac) + 1, W, H, mo_ta(u), "; ".join(mo_ta(v) for v in khac)))
    elif khac:
        bao.insert(0, "%d ung vien KHAC HINH cung co; da chon %s - so ky voi phieu" % (len(khac), mo_ta(u)))
    if ve_mat:
        bao.append("%s (%s)%s" % (dau_sima, nguon, ", bo %d thuc the khong lat duoc" % u["k"].bo_lat if u["k"].bo_lat else ""))
    elif dau_sima:
        bao.append("CAN XAC NHAN: tam SIMA chua xac dinh khach ve mat gan hay mat sau (khong thay ky hieu gan ro rang) - CHUA LAT. "
                   "Xac dinh xong ghi 'mat_gan=khach_ve' (lat) hoac 'mat_gan=mat_sau' vao ghi_chu_vi, doi .py thanh .bak.py roi ve lai")
    bao.sort(key=lambda c: not c.startswith("CAN XAC NHAN"))
    os.makedirs(os.path.dirname(os.path.abspath(tep_py)), exist_ok=True)
    if os.path.exists(tep_py):
        shutil.copyfile(tep_py, tep_py[:-3] + ".bak.py")
    ghi_py(tep_py, t["ten"], W, H, ma, dau_sima)
    nen = mt.NenVe(moi_truong)
    ma_tam.chay_ma_tam(nen, tep_py)
    dong = t.get("fname") or []
    if dong:
        f = nen.ti_le_fname
        fx, fy = mt.bao_tat_ca(nen)[2] + mt.DACH_FNAME * f, H - 6.0 * f
        nen.fname(fx, fy, dong)
        b = mt.bao_tat_ca(nen)
        le = mt.LE_KHUNG * f
        khung = mt.khung_a(b[0] - le, b[1] - le, b[2] + le, b[3] + le)
        ma += ["", "    # 4. F-name & Khung_IN"]
        ma += ["    nen.chu(%s, %s, %r, cao=%s, lop='2-F-NAME')" % (
            _f(fx), _f(fy - i * mt.KHOANG_FNAME * f), s, _f(mt.CAO_FNAME * f)) for i, s in enumerate(dong)]
        ma.append("    nen.khung_in(%s)" % ", ".join(_f(v) for v in khung))
        ghi_py(tep_py, t["ten"], W, H, ma, dau_sima)
        nen = mt.NenVe(moi_truong)
        ma_tam.chay_ma_tam(nen, tep_py)
    if tep_dxf:
        os.makedirs(os.path.dirname(os.path.abspath(tep_dxf)), exist_ok=True)
        nen.luu(tep_dxf)
    h = u["h"]
    return {"ok": True, "ly_do": None, "ung_vien": len(ung), "dim": len(u["dim"]), "nguon": os.path.basename(u["k"].tep),
            "goc": [round(v, 3) for v in (h[0], h[2], h[1], h[3])], "canh_bao": bao}


def chuan_bi(viec, t, tep_py):
    """Cho ve.py: bao dam tam co .py tach tu DXF khach; tra cac dong canh bao cua lan tach."""
    if not tep_py:
        raise ValueError("tach hinh can duong dan file .py cua tam (tep_ma)")
    ghi_chu = tep_py[:-3] + "-tach.txt"
    ct = os.path.join(os.path.dirname(os.path.abspath(viec["thu_muc_ra"])), "chi_tiet.json")
    if la_sima(t) and os.path.isfile(ct):
        with open(ct, encoding="utf-8") as f:
            goc_t = next((x for x in json.load(f).get("tam") or [] if x.get("ten") == t.get("bango")), {})
        t = dict(t, mat_gan=mat_gan(goc_t))
    if not os.path.exists(tep_py):
        goc = os.path.join(os.path.dirname(os.path.abspath(viec["thu_muc_ra"])), "goc")
        ds = sorted(glob.glob(os.path.join(glob.escape(goc), "**", "*.[dD][xX][fF]"), recursive=True))
        if not ds:
            raise ValueError("tach hinh: don khong co DXF khach trong ai\\goc - doi bien_dang sang mau bien dang")
        r = tach(ds, dict(t, ten=t["bango"]), viec["moi_truong"], tep_py, None)
        if not r["ok"]:
            raise ValueError("tach hinh khong duoc (%s) - doi bien_dang sang mau bien dang" % r["ly_do"])
        dong = ["tach tu %s: %d ung vien, %d dim" % (r["nguon"], r["ung_vien"], r["dim"])] + r["canh_bao"]
        with open(ghi_chu, "w", encoding="utf-8") as f:
            f.write("\n".join(dong) + "\n")
    with open(tep_py, encoding="utf-8") as f:
        ma = f.read()
    can = {"khach_ve": DAU_LAT, "mat_sau": DAU_KHONG_LAT}.get(mat_gan(t))
    if la_sima(t) and ("SIMA:" not in ma or (can and can not in ma)):
        raise ValueError("tam SIMA: %s tach chua theo mat gan (%s) (don 131640): doi .py thanh .bak.py roi ve lai de tach lai"
                         % (os.path.basename(tep_py), can or "chua co dau SIMA"))
    if not os.path.exists(ghi_chu):
        return []
    with open(ghi_chu, encoding="utf-8") as f:
        return [d for d in f.read().splitlines() if d]


def kiem_fname(nen, t):
    """F-name nam trong .py (khong dung lai) phai khop so lieu tam; N= duoc doi theo luat cong ty nen khong so."""
    bo_ten = lambda ds: sorted(c for c in ds if not c.startswith("N="))
    can = bo_ten(str(c) for c in t.get("fname") or [])
    co = bo_ten(e.dxf.text for e in nen.msp.query('TEXT[layer=="%s"]' % mt.LOP_FNAME))
    if can and co != can:
        raise ValueError("F-name trong file .py (%s) khac so lieu tam (%s): sua cac dong nen.chu 2-F-NAME trong .py" % (
            ", ".join(co), ", ".join(can)))


def trang_bango(tep_bango, tep_goc, trang):
    """Trang cua -bango.pdf trung voi trang `trang` (tu 1) cua PDF khach: so anh thu nho, tem khong lam doi ket qua."""
    from PIL import Image, ImageChops, ImageStat

    fitz = ve._fitz()

    def nho(tr):
        pm = tr.get_pixmap(dpi=30)
        return Image.frombytes("RGB", (pm.width, pm.height), pm.samples).convert("L").resize((160, 160))

    with fitz.open(tep_goc) as g, fitz.open(tep_bango) as b:
        mau = nho(g[min(max(trang, 1), g.page_count) - 1])
        lech = [ImageStat.Stat(ImageChops.difference(mau, nho(p))).mean[0] for p in b]
    return lech.index(min(lech)) + 1


def anh_so(tm, t, tep_dxf, tep_png):
    """Anh dat canh nhau: vung tam tren phieu bango (khong co thi PDF khach) | vach do | ban ve tam. -> (png, nguon)."""
    from ezdxf.addons.drawing import matplotlib as dm
    from PIL import Image

    goc = os.path.join(glob.escape(tm), "ai", "goc")
    pdf = glob.glob(os.path.join(goc, "**", glob.escape(os.path.basename(t.get("tep") or "?"))), recursive=True)
    if not pdf or not pdf[0].lower().endswith(".pdf"):
        return None, None
    trang = int(re.match(r"\d*", str(t.get("trang") or "1")).group() or 1)
    bango = sorted(f for f in glob.glob(os.path.join(glob.escape(tm), "*.[pP][dD][fF]")) if "-\u756a\u53f7" in f)
    nguon = pdf[0]
    if bango:
        nguon, trang = bango[-1], trang_bango(bango[-1], pdf[0], trang)
    os.makedirs(os.path.dirname(tep_png), exist_ok=True)
    trai, phai, viec = tep_png + ".a.png", tep_png + ".b.png", tep_png + ".json"
    with open(viec, "w", encoding="utf-8") as f:
        json.dump([{"nguon": nguon, "trang": trang, "vung": t.get("vung") or {}, "ra": trai}], f)
    kq = ve.cat_anh(viec)
    os.remove(viec)
    if kq[0]["loi"]:
        return None, None
    dm.qsave(ezdxf.readfile(tep_dxf).modelspace(), phai, bg="#FFFFFF", size_inches=(8, 6), dpi=130)
    with Image.open(trai) as a, Image.open(phai) as b:
        a2 = a.resize((max(1, round(a.width * b.height / a.height)), b.height))
        ra = Image.new("RGB", (a2.width + b.width + 12, b.height), (200, 0, 0))
        ra.paste(a2, (0, 0))
        ra.paste(b, (a2.width + 12, 0))
        ra.save(tep_png)
    os.remove(trai)
    os.remove(phai)
    return tep_png, os.path.basename(nguon)


def main_thu(argv, moi_truong=None):
    """Thu tach (khoi doc): in ket qua va cac cau CAN XAC NHAN, khong ghi gi vao thu muc don."""
    tm = os.path.abspath(argv[0])
    ai = os.path.join(tm, "ai")
    moi_truong = moi_truong or os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "data", "quy_chuan",
                                            "4_trien_khai", "moi_truong", "moi-truong-ve.dxf")
    with open(os.path.join(ai, "chi_tiet.json"), encoding="utf-8") as f:
        ct = json.load(f)
    khach = [Khach(f) for f in sorted(glob.glob(os.path.join(glob.escape(ai), "goc", "**", "*.[dD][xX][fF]"), recursive=True))]
    hong, hoi = 0, []
    for i, tam in enumerate(ct["tam"], 1):
        if tam.get("bien_dang") != "tach_hinh":
            continue
        bg = "%s-%d" % (os.path.basename(tm), i)
        with tempfile.TemporaryDirectory() as tmp:
            r = tach(khach, dict(tam, ten=bg, fname=None), moi_truong, os.path.join(tmp, bg + ".py"), None)
        hong += not r["ok"]
        print("%s: %s" % (bg, "TACH DUOC (%s, %d ung vien, %d dim)" % (r["nguon"], r["ung_vien"], r["dim"])
                          if r["ok"] else "DI DUONG CU - " + r["ly_do"]))
        for c in r.get("canh_bao") or []:
            print("   ! " + c)
            if c.startswith("CAN XAC NHAN"):
                de = ("lay gia tri giua, phu trach xac nhan" if "dung sai" in c
                      else "doi chieu PDF, lay hinh chi tiet (khong net khuat)" if "hinh KHAC NHAU" in c
                      else "giu theo DXF khach (dim to vang), hoi khach xac nhan so do")
                hoi.append("Q: [%s] %s | de xuat: %s" % (bg, c[len("CAN XAC NHAN: "):], de))
    if hoi:
        print("=== CAU HOI: dan nguyen tung dong Q vao ai/hoi_dap.json, khong bo dong nao (bo thi ghi ly do vao ban_giao.md) ===")
        print("\n".join(hoi))
    return 1 if hong else 0


def main_so(argv):
    tm = os.path.abspath(argv[0])
    ai = os.path.join(tm, "ai")
    with open(os.path.join(ai, "chi_tiet.json"), encoding="utf-8") as f:
        ct = json.load(f)
    hong = 0
    for i, tam in enumerate(ct["tam"], 1):
        bg = "%s-%d" % (os.path.basename(tm), i)
        ten = tam.get("ten") or ""
        if ten and os.path.exists(os.path.join(ai, "ban_ve", ten + ".dxf")):
            bg = ten
        dxf = glob.glob(os.path.join(glob.escape(ai), "ban_ve", glob.escape(bg) + "*.dxf"))
        dxf = [f for f in dxf if re.fullmatch(re.escape(bg) + r"( \(\d+\))?\.dxf", os.path.basename(f))]
        if len(argv) > 1 and bg not in argv[1:]:
            continue
        if not dxf:
            print("%s: chua co ban ve" % bg)
            hong += 1
            continue
        png, nguon = anh_so(tm, tam, max(dxf, key=os.path.getmtime), os.path.join(ai, "ho_so", bg, bg + "-so.png"))
        hong += not png
        print("%s: %s" % (bg, "%s (cat tu %s%s)" % (png, nguon, "" if tam.get("vung") else ", ca trang vi thieu vung")
                          if png else "khong tao duoc anh so (thieu PDF)"))
    return 1 if hong else 0


def tu_kiem():
    """python tach_hinh.py --test : DXF khach gia, tam 100 x 60 vat goc, dat tai (1000, 500)."""
    import contextlib
    import io
    import tempfile

    import ve

    from ezdxf import bbox

    loi = []

    def can(dieu, ten):
        if not dieu:
            loi.append(ten)

    with tempfile.TemporaryDirectory() as tm:
        mtr = os.path.join(tm, "mt.dxf")
        ezdxf.new(setup=True).saveas(mtr)
        doc = ezdxf.new(setup=True)
        for st in doc.dimstyles:
            st.dxf.dimlfac = 1
            st.dxf.dimtxt = 4.0
        doc.linetypes.add("\u4e00\u70b9\u9396\u7dda", pattern=[6.0, 4.0, -1.0, 0.0, -1.0])
        m = doc.modelspace()
        X, Y = 1000, 500
        P = lambda x, y: (X + x, Y + y)
        doc.linetypes.add("実線", pattern=[0.0])
        m.add_line(P(10, 0), P(100, 0), dxfattribs={"linetype": "実線"})
        for a, b in [((0, 60), (0, 10)), ((0, 10), (10, 0)),
                     ((100, 60), (65, 60)), ((45, 60), (0, 60)),
                     ((100, 0), (100, 40)), ((100, 40), (100, 75)),
                     ((100, 0), (100, 12))]:
            m.add_line(P(*a), P(*b))
        m.add_diameter_dim(center=P(40, 30), radius=15, angle=135).render()
        m.add_line(P(100, 30), P(130, 30))
        m.add_circle(P(40, 30), 10)
        m.add_circle(P(40, 30), 15)
        m.add_line(P(20, 30), P(60, 30), dxfattribs={"linetype": "CENTER"})
        m.add_linear_dim(base=P(0, 80), p1=P(0, 60), p2=P(40, 60)).render()
        m.add_linear_dim(base=P(0, -20), p1=P(10, 0), p2=P(100, 0)).render()
        m.add_linear_dim(base=P(0, -35), p1=P(0, 10), p2=P(100, 0)).render()
        m.add_linear_dim(base=P(-20, 0), p1=P(10, 0), p2=P(0, 60), angle=90).render()
        m.add_diameter_dim(center=P(40, 30), radius=10, angle=45).render()
        m.add_line(P(65, 15), P(80, 15))
        m.add_line(P(80, 25), P(65, 25))
        m.add_arc(P(80, 20), 5, 270, 90)
        m.add_arc(P(65, 20), 5, 90, 270)
        m.add_radius_dim(center=P(80, 20), radius=5, angle=20).render()
        m.add_arc(P(65, 20), 7, 0, 90, dxfattribs={"linetype": "\u4e00\u70b9\u9396\u7dda"})
        m.add_radius_dim(center=P(65, 20), radius=7, angle=45).render()
        khoi = lambda so: doc.blocks[next(e for e in m.query("DIMENSION") if abs(e.get_measurement() - so) < 0.01).dxf.geometry]
        for a, b in [((15, 35), (30, 35)), ((30, 35), (22, 50)), ((22, 50), (15, 35))]:
            m.add_line(P(*a), P(*b), dxfattribs={"layer": "KG", "color": 4})
        m.add_text("\uff8f\uff70\uff77\uff9d\uff78\uff9e", dxfattribs={"insert": P(200, 40), "height": 5})
        m.add_angular_dim_2l(base=P(13, 4), line1=(P(10, 0), P(100, 0)), line2=(P(10, 0), P(0, 10))).render()
        for x in doc.blocks[next(e for e in m.query("DIMENSION") if e.dimtype & 7 == 2).dxf.geometry]:
            if x.dxftype() == "MTEXT":
                x.text = "135°"
        for x0, c in ((2000, 50), (2010, 20)):
            d = 0 if c == 50 else 10
            for a, b in [((0, 0), (c, 0)), ((c, 0), (c, c)), ((c, c), (0, c)), ((0, c), (0, 0))]:
                m.add_line((x0 + a[0], a[1] + d), (x0 + b[0], b[1] + d))
        for a, b in [((0, 0), (100, 0)), ((100, 0), (100, 60)), ((100, 60), (0, 60)), ((0, 60), (0, 0))]:
            m.add_line((a[0] + 3000, a[1]), (b[0] + 3000, b[1]))
        for ten_k, tip, bend, cuoi, chu in (("FXN1", (47.07, 37.07), (50, 70), (65, 70), "\uff13\uff0d\u00d8\uff12\uff10"),
                                            ("FXN2", (500, 500), (510, 520), (530, 520), "KHAC")):
            kh = doc.blocks.new(ten_k)
            kh.add_line(P(*tip), P(*bend))
            kh.add_line(P(*bend), P(*cuoi))
            kh.add_lwpolyline([P(tip[0] - 1, tip[1] - 1), P(tip[0] + 1, tip[1] - 1), P(*tip)], close=True)
            kh.add_text(chu, dxfattribs={"insert": P(bend[0] + 2, bend[1] + 2), "height": 4})
            m.add_blockref(ten_k, (0, 0))
        for a, b in [((90, 5), (94, 5)), ((94, 5), (92, 8.5)), ((92, 8.5), (90, 5))]:
            m.add_line(P(*a), P(*b))
        for a, b in [((0, 0), (40, 0)), ((40, 0), (40, 30)), ((40, 30), (0, 30)), ((0, 30), (0, 0))]:
            m.add_line((4000 + a[0], a[1]), (4000 + b[0], b[1]))
        m.add_circle((4017, 15), 1)
        m.add_line((4015, 10), (4015, 20), dxfattribs={"linetype": "CENTER"})
        m.add_linear_dim(base=(4000, -10), p1=(4000, 0), p2=(4040, 0)).render()
        m.add_linear_dim(base=(4000, -25), p1=(4000, 10), p2=(4015, 10)).render()
        d17 = m.add_linear_dim(base=(4000, -40), p1=(4000, 0), p2=(4017, 15)).render()
        goc = os.path.join(tm, "goc.dxf")
        for e in m.query("DIMENSION"):
            if e.dxf.defpoint3.x == 4017:
                next(x for x in doc.blocks[e.dxf.geometry] if x.dxftype() == "MTEXT").text = "27"
        khoi(40).add_text("+0.15", dxfattribs={"insert": P(20, 86), "height": 2})
        khoi(40).add_text("+0.05", dxfattribs={"insert": P(20, 84), "height": 2})
        khoi(5).add_text("R", dxfattribs={"insert": P(85, 20), "height": 2})
        next(e for e in khoi(90) if e.dxftype() == "MTEXT").text = "95"
        doc.saveas(goc)
        t = {"ten": "T-1", "td_x": "100", "td_y": "60", "fname": ["N=T-1", "T=6.0"],
             "lo": [{"d": 20, "so_luong": 1, "vi_tri": [{"x": 40, "y": 30}]}]}
        py, ra = os.path.join(tm, "ho_so", "T-1.py"), os.path.join(tm, "ban_ve", "T-1.dxf")
        kq = tach([goc], t, mtr, py, ra)
        can(kq.get("ok"), "tach duoc: %s" % kq.get("ly_do"))
        if kq.get("ok"):
            msp = ezdxf.readfile(ra).modelspace()
            b = bbox.extents(msp.query('*[layer=="0-KAKOU"]'), fast=False)
            can(abs(b.extmin.x) < 0.01 and abs(b.extmin.y) < 0.01 and abs(b.size.x - 100) < 0.01
                and abs(b.size.y - 60) < 0.01, "vien dat o goc, dung co")
            lo = msp.query('CIRCLE[layer=="0-KAKOU"]')
            can(len(lo) == 1 and abs(lo[0].dxf.radius - 10) < 0.01 and abs(lo[0].dxf.center.x - 40) < 0.01, "chi cat lo co trong phieu")
            can(any("d30" in c for c in kq["canh_bao"]), "bao vong d30 khong cat: %s" % kq["canh_bao"])
            can(any("noi khe" in c for c in kq["canh_bao"]), "bao cho noi net dut")
            can(len(msp.query('DIMENSION[layer=="1-XY"]')) == 2, "dung 2 dim tong, khong nhan doi")
            can(len(msp.query("DIMENSION")) == 8, "du 8 dim: %d" % len(msp.query("DIMENSION")))
            to = sorted(round(float(e.get_measurement()), 2) for e in msp.query("DIMENSION") if e.dxf.get("color", 256) == 2)
            can(to == [90.0], "chi dim nghi van (90 hien 95) to vang: %s" % to)
            can(len(msp.query('ARC[layer=="0-KAKOU"]')) == 2, "ranh khoet duoc cat")
            can(len(msp.query('ARC[layer=="1-SUNPOU"]')) == 1, "chep cung tam")
            can(any("CAN XAC NHAN" in c and "+0.15" in c and "40.1" in c for c in kq["canh_bao"]), "dung sai: bao gia tri giua can xac nhan: %s" % kq["canh_bao"])
            can(any("S+0.15" in (e.dxf.get("text", "") or "") and "+0.05" in e.dxf.text for e in msp.query("DIMENSION")), "dim giu chu dung sai cua khach")
            can(any("CAN XAC NHAN" in c and "95" in c and "90" in c for c in kq["canh_bao"]), "bao so hien khac so do: %s" % kq["canh_bao"])
            can(sum("CAN XAC NHAN" in c for c in kq["canh_bao"]) == 2, "chi 2 dim can xac nhan: %s" % kq["canh_bao"])
            can(kq["canh_bao"][0].startswith("CAN XAC NHAN"), "dong can xac nhan len dau")
            cao = []
            for e in msp.query("DIMENSION"):
                cao += [x.dxf.char_height if x.dxftype() == "MTEXT" else x.dxf.height for x in doc_ra.blocks[e.dxf.geometry]
                        if x.dxftype() in ("MTEXT", "TEXT")] if (doc_ra := msp.doc) else []
            can(cao and all(abs(h - 4.0) < 0.1 for h in cao), "chu dim theo co chu cua khach 4 mm: %s" % sorted(set(round(h, 2) for h in cao)))
            can(len(msp.query("MTEXT")) >= 1 and any("3-\u00d820" in x.text for x in msp.query("MTEXT")), "chep chu dan 3-O20")
            can(not any("KHAC" in x.text for x in msp.query("MTEXT")), "chu dan mui ten ngoai tam khong chep")
            can(not any("vong kin ben trong 4x" in c for c in kq["canh_bao"]), "ky hieu tam giac nho khong bi cat / bao")
            can(any("DA CAT" in c for c in kq["canh_bao"]), "bao da cat ranh: %s" % kq["canh_bao"])
            can(len(msp.query('LINE[layer=="3-KEGAKI"]')) == 3, "dau khac sang 3-KEGAKI")
            goc_dim = [round(float(e.get_measurement()), 2) for e in msp.query("DIMENSION") if e.dimtype & 7 in (2, 5)]
            can(goc_dim == [135.0], "dim goc 135: %s" % goc_dim)
            can(any("bo dim 30" in c for c in kq["canh_bao"]), "bao dim bo cua vong khong cat: %s" % kq["canh_bao"])
            so_net = len(msp.query('LINE[layer=="0-KAKOU"]'))
            can(so_net == 7, "canh thang hang gop lam mot (5 vien + 2 ranh): %d net" % so_net)
            can(len(msp.query('TEXT[layer=="2-F-NAME"]')) == 2 and len(msp.query('LWPOLYLINE[layer=="Khung_IN"]')) == 1, "F-name + Khung_IN")
            with open(py, encoding="utf-8") as f:
                can("def ve_tam(nen)" in f.read(), "co file py cua tam")
            sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)),
                                                            "..", "..", "..", ".claude", "skills", "ohta-ve")))
            import kiem_dim
            ra_chu = io.StringIO()
            with contextlib.redirect_stdout(ra_chu):
                ma = kiem_dim.main([ra, goc, str(X), str(X + 100), str(Y), str(Y + 60)])
            r = ra_chu.getvalue()
            can(ma == 1 and "khop: 8 dim" in r and "SAI VI TRI" not in r and "DU:" not in r and r.count("THIEU") == 1,
                "kiem_dim: dim dung cho nhu khach, chi thieu dim d30\n" + r)
            tach([goc], t, mtr, py, ra)
            can(os.path.isfile(py[:-3] + ".bak.py"), "tach lai giu ban cu .bak.py")
        py2, ra2 = os.path.join(tm, "ho_so", "T-2.py"), os.path.join(tm, "ban_ve", "T-2.dxf")
        kq = tach([goc], {"ten": "T-2", "td_x": "50", "td_y": "50", "lo": []}, mtr, py2, ra2)
        can(kq.get("ok") and len(ezdxf.readfile(ra2).modelspace().query('LINE[layer=="0-KAKOU"]')) == 4
            and any("khong cat" in c for c in kq["canh_bao"]), "vong cung kieu net + co chu ke gaki: khong cat, bao: %s" % kq)
        py3, ra3 = os.path.join(tm, "ho_so", "T-3.py"), os.path.join(tm, "ban_ve", "T-3.dxf")
        kq = tach([goc], {"ten": "T-3", "td_x": "40", "td_y": "30",
                          "lo": [{"d": 2, "so_luong": 1, "vi_tri": [{"x": 17, "y": 15}]}]}, mtr, py3, ra3)
        can(kq.get("ok"), "tach T-3: %s" % kq.get("ly_do"))
        if kq.get("ok"):
            nghi = [c for c in kq["canh_bao"] if "CAN XAC NHAN" in c]
            can(len(nghi) == 2 and any("tren duong tam" in c and "dim 15" in c for c in nghi) and any("27" in c and "17" in c for c in nghi),
                "dim chan chi o duong tam lech tam lo + dim hien 27 do 17 = 2 dim nghi: %s" % kq["canh_bao"])
            mau = [round(float(e.get_measurement()), 2) for e in ezdxf.readfile(ra3).modelspace().query("DIMENSION") if e.dxf.get("color", 256) == 2]
            can(sorted(mau) == [15.0, 17.0], "dim nghi to vang: %s" % mau)
        doc5 = ezdxf.new(setup=True)
        for st in doc5.dimstyles:
            st.dxf.dimlfac = 1
        m5, X5 = doc5.modelspace(), 6000
        for a, b in [((0, 0), (200, 0)), ((200, 0), (200, 65)), ((200, 65), (0, 65)), ((0, 65), (0, 0))]:
            m5.add_line((X5 + a[0], a[1]), (X5 + b[0], b[1]))
        for cx in (80, 150):
            m5.add_circle((X5 + cx, 20), 9.5)
            m5.add_line((X5 + cx, -2.15), (X5 + cx, 42.15), dxfattribs={"linetype": "CENTER"})
        for k5, (a, b, ya, yb, yd) in enumerate([(0, 80, 0, -2.15, -20), (80, 150, -2.15, -2.15, -35), (150, 200, -2.15, 0, -20), (0, 200, 0, 0, -50)]):
            m5.add_linear_dim(base=(X5 + a, yd), p1=(X5 + a, ya), p2=(X5 + b, yb)).render()
        m5.add_linear_dim(base=(X5 + 220, 0), p1=(X5 + 200, 0), p2=(X5 + 200, 65), angle=90).render()
        goc5 = os.path.join(tm, "goc5.dxf")
        doc5.saveas(goc5)
        py5, ra5 = os.path.join(tm, "ho_so", "T-5.py"), os.path.join(tm, "ban_ve", "T-5.dxf")
        kq = tach([goc5], {"ten": "T-5", "td_x": "200", "td_y": "65",
                           "lo": [{"d": 19, "so_luong": 2, "vi_tri": [{"x": 80, "y": 20}, {"x": 150, "y": 20}]}]}, mtr, py5, ra5)
        can(kq.get("ok"), "tach T-5: %s" % kq.get("ly_do"))
        if kq.get("ok"):
            ds5 = list(ezdxf.readfile(ra5).modelspace().query("DIMENSION"))
            do5 = sorted(round(float(e.get_measurement()), 2) for e in ds5)
            can(all(v in do5 for v in (50.0, 70.0, 80.0, 200.0)), "chan dim tren dau duong tam ngoai tam 2.15: du 80/70/50/200: %s %s" % (do5, kq["canh_bao"]))
            chan5 = [(round(q.x, 2), round(q.y, 2)) for e in ds5 for q in (e.dxf.defpoint2, e.dxf.defpoint3) if abs(e.get_measurement() - 70) < 0.01]
            can(chan5 == [(80.0, 20.0), (150.0, 20.0)], "chan dim 70 dat ve tam lo, khong de o dau duong tam: %s" % chan5)
            can(not any(q.y < -0.01 for e in ds5 for q in (e.dxf.defpoint2, e.dxf.defpoint3)), "khong chan dim nao ngoai tam")
        ts = dict(t, ten="S-1", fname=["N=S-1", "M=SS400 縞板", "T=6.0", "Q=1", "Z=SS400-SIMA", "裏から見た図"])
        pys, ras = os.path.join(tm, "ho_so", "S-1.py"), os.path.join(tm, "ban_ve", "S-1.dxf")
        kq = tach([goc], ts, mtr, pys, ras)
        can(kq.get("ok") and any("CAN XAC NHAN: tam SIMA" in c for c in kq["canh_bao"]), "SIMA khong ky hieu gan: hoi, khong lat: %s" % kq.get("canh_bao"))
        lo0 = ezdxf.readfile(ras).modelspace().query('CIRCLE[layer=="0-KAKOU"]')
        can(len(lo0) == 1 and abs(lo0[0].dxf.center.x - 40) < 0.01, "SIMA chua ro mat: khong lat")
        with open(pys, encoding="utf-8") as f:
            can(DAU_CHUA_RO in f.read(), "SIMA chua ro: py ghi dau chua ro")
        kq = tach([goc], dict(ts, ghi_chu_vi="khach ve mat sau: mat_gan=mat_sau"), mtr, pys, ras)
        lo0 = ezdxf.readfile(ras).modelspace().query('CIRCLE[layer=="0-KAKOU"]')
        can(kq.get("ok") and abs(lo0[0].dxf.center.x - 40) < 0.01 and not any("CAN XAC NHAN: tam SIMA" in c for c in kq["canh_bao"]),
            "SIMA mat_gan=mat_sau: khong lat, khong hoi")
        for a, b in [((70, 40), (75, 45)), ((75, 40), (80, 45)), ((70, 50), (75, 45)), ((80, 50), (75, 45))]:
            m.add_line(P(*a), P(*b))
        doc.saveas(goc)
        kq = tach([goc], ts, mtr, pys, ras)
        can(kq.get("ok"), "tam SIMA tach duoc (lo theo phieu chua lat van khop): %s" % kq.get("ly_do"))
        can(any(DAU_LAT in c and "ky hieu" in c for c in kq.get("canh_bao") or []), "SIMA ky hieu gan net lien -> lat: %s" % kq.get("canh_bao"))
        if kq.get("ok"):
            msp = ezdxf.readfile(ras).modelspace()
            lo = msp.query('CIRCLE[layer=="0-KAKOU"]')
            can(len(lo) == 1 and abs(lo[0].dxf.center.x - 60) < 0.01, "SIMA: lo 40 lat thanh 60 (don 131640)")
            dau = {(round(p.x, 2), round(p.y, 2)) for e in msp.query('LINE[layer=="0-KAKOU"]') for p in (e.dxf.start, e.dxf.end)}
            can({(100.0, 10.0), (90.0, 0.0)} <= dau and (0.0, 0.0) in dau, "SIMA: goc vat 10 sang phai: %s" % sorted(dau))
            b = bbox.extents(msp.query('*[layer=="0-KAKOU"]'), fast=False)
            can(abs(b.extmin.x) < 0.01 and abs(b.size.x - 100) < 0.01, "SIMA: vien van dat o goc")
            with open(pys, encoding="utf-8") as f:
                can(DAU_LAT in f.read(), "SIMA: py ghi dau da lat")
            can(not la_sima(t) and la_sima({"M": "SUS304 縞板"}) and la_sima({"Z": "ss400-sima"}), "nhan tam SIMA")
            shutil.copyfile(py, pys)
            try:
                chuan_bi({"thu_muc_ra": tm, "moi_truong": mtr}, ts, pys)
                can(False, "SIMA: py cu chua lat phai bi chan")
            except ValueError as e:
                can("131640" in str(e), "SIMA: bao py chua lat: %s" % e)
        don2 = os.path.join(tm, "don2")
        os.makedirs(os.path.join(don2, "ai", "goc"))
        doc.saveas(os.path.join(don2, "ai", "goc", "kh.dxf"))
        with open(os.path.join(don2, "ai", "chi_tiet.json"), "w", encoding="utf-8") as f:
            json.dump({"tam": [dict(t, bien_dang="tach_hinh", kieu_td="phang", fname=None)]}, f)
        truoc = sorted(os.path.join(r, n) for r, _, ns in os.walk(don2) for n in ns)
        ra_thu = io.StringIO()
        with contextlib.redirect_stdout(ra_thu):
            ma_thu = main_thu([don2], mtr)
        can(ma_thu == 0 and "TACH DUOC" in ra_thu.getvalue() and "CAN XAC NHAN" in ra_thu.getvalue(), "--thu in ket qua: %s" % ra_thu.getvalue()[:300])
        out = ra_thu.getvalue()
        can(out.count("   ! CAN XAC NHAN") == out.count("\nQ: [") and out.count("\nQ: [") >= 2 and "=== CAU HOI" in out, "--thu liet ke moi dong can xac nhan thanh mot cau hoi: %s" % out[-400:])
        can(truoc == sorted(os.path.join(r, n) for r, _, ns in os.walk(don2) for n in ns), "--thu khong ghi vao thu muc don")
        don = os.path.join(tm, "don")
        os.makedirs(os.path.join(don, "ai", "goc"))
        doc.saveas(os.path.join(don, "ai", "goc", "kh.dxf"))
        ma = os.path.join(don, "ai", "ho_so", "T-1", "T-1.py")
        mot = {"bango": "T-1", "bien_dang": "tach_hinh", "x": 100, "y": 60, "lo": t["lo"], "fname": t["fname"], "tep_ma": ma}
        viec = {"moi_truong": mtr, "thu_muc_ra": os.path.join(don, "ai", "ban_ve"), "tam": [mot]}
        tv = os.path.join(don, "viec.json")

        def chay():
            with open(tv, "w", encoding="utf-8") as f:
                json.dump(viec, f)
            return ve.ve_viec(tv)["ket_qua"][0]

        r = chay()
        can(not r["loi"] and os.path.isfile(r["tep"] or "") and os.path.isfile(ma), "ve.py tu tach tam: %s" % r.get("loi"))
        can(any("DA CAT" in c for c in r.get("canh_bao") or []), "ve.py tra canh bao tach hinh: %s" % r.get("canh_bao"))
        with open(ma, "a", encoding="utf-8") as f:
            f.write("    nen.lo_tron(5, 30, 4)  # sua tay\n")
        mot.update(dung_lai_ma=True, fname=["N=KHAC", "T=6.0"], x=111)
        r = chay()
        with open(ma, encoding="utf-8") as f:
            can(not r["loi"] and "sua tay" in f.read(), "khong bao gio dung lai py da tach: %s" % r.get("loi"))
        mot["fname"] = ["N=T-1", "T=9.0"]
        r = chay()
        can(r["loi"] and "F-name" in r["loi"], "chan F-name cu trong py: %s" % r.get("loi"))
        os.remove(ma)
        r = chay()
        can(r["loi"] and "khong tim thay" in r["loi"], "xoa py thi tach lai; khong thay hinh thi bao loi: %s" % r["loi"])
        fitz = ve._fitz()
        kh, bg = os.path.join(don, "ai", "goc", "kh.pdf"), os.path.join(don, "T-\u756a\u53f7.pdf")
        with fitz.open() as d:
            for i in range(2):
                tr = d.new_page(width=300, height=200)
                tr.draw_rect(fitz.Rect(20 + 150 * i, 20, 100 + 150 * i, 150), fill=(0, 0, 0))
            d.save(kh)
            with fitz.open() as e:
                e.new_page(width=300, height=200)
                e.insert_pdf(d)
                e[2].draw_rect(fitz.Rect(2, 2, 12, 8), color=(1, 0, 0))
                e.save(bg)
        can(trang_bango(bg, kh, 2) == 3 and trang_bango(bg, kh, 1) == 2, "tim dung trang trong -bango")

        kq = tach([goc], dict(t, td_x="111"), mtr, py, ra)
        can(not kq.get("ok") and "khong tim thay" in kq.get("ly_do", ""), "khong co hinh dung co thi bao")
        kq = tach([goc], dict(t, td_x="100.09"), mtr, py, ra)
        tong = sorted(round(float(e.get_measurement()), 3) for e in ezdxf.readfile(ra).modelspace().query('DIMENSION[layer=="1-XY"]')) if kq.get("ok") else []
        can(kq.get("ok") and 100.0 in tong and 100.09 not in tong and any("CAN XAC NHAN" in c and "100.09" in c for c in kq["canh_bao"]),
            "td_x lech hinh khach: dim theo so do + bao (131611): %s %s" % (tong, kq.get("canh_bao", [])[:1]))
        kq = tach([goc], dict(t, lo=[{"d": 22, "so_luong": 1, "vi_tri": [{"x": 40, "y": 30}]}]), mtr, py, ra)
        can(not kq.get("ok") and "lo" in kq.get("ly_do", ""), "thieu lo theo phieu thi khong nhan")
        chu_nhat = lambda nen, x0, y0, w, h, mau=1: [nen.add_line((x0 + a[0], y0 + a[1]), (x0 + b[0], y0 + b[1]), dxfattribs={
            "color": mau}) for a, b in [((0, 0), (w, 0)), ((w, 0), (w, h)), ((w, h), (0, h)), ((0, h), (0, 0))]]
        doc6 = ezdxf.new(setup=True)
        m6 = doc6.modelspace()
        chu_nhat(m6, 7000, 0, 120, 50)
        chu_nhat(m6, 7020, 20, 10, 10)
        for x in (7050, 7053.4):
            m6.add_line((x, 0), (x, 15.3), dxfattribs={"linetype": "DASHED"})
        ct6 = doc6.blocks.new("GRP-4138")
        chu_nhat(ct6, 0, 0, 120, 50)
        chu_nhat(ct6, 50, 0.5, 3.4, 15.3, mau=4)
        chu_nhat(ct6, 80, 20, 10, 10, mau=4)
        for a, b in [((95, 30), (100, 30)), ((102, 30), (110, 30)), ((110, 30), (102.5, 40)), ((102.5, 40), (95, 30))]:
            ct6.add_line(a, b, dxfattribs={"color": 4})
        m6.add_blockref("GRP-4138", (8000, 0))
        goc6 = os.path.join(tm, "goc6.dxf")
        doc6.saveas(goc6)
        py6, ra6 = os.path.join(tm, "ho_so", "T-6.py"), os.path.join(tm, "ban_ve", "T-6.dxf")
        kq = tach([goc6], {"ten": "T-6", "td_x": "120", "td_y": "50", "lo": []}, mtr, py6, ra6)
        can(kq.get("ok") and kq["goc"][0] == 8000 and not any("hinh KHAC NHAU" in c for c in kq["canh_bao"]),
            "hai hinh cung co cung 0 dim: lay hinh trong block khong net khuat, khong lay hinh lap rap (don 131611): %s" % kq)
        if kq.get("ok"):
            net6 = ezdxf.readfile(ra6).modelspace().query('LINE[layer=="0-KAKOU"]')
            can(len(net6) == 12, "vong kin mau 4 trong vien mau 1, ban ve khong co chu ke gaki: cat ca ranh 3.4x15.3 (don 131611): %d net" % len(net6))
            can(sum("khac kieu net vien" in c for c in kq["canh_bao"]) == 2, "bao da cat vong khac kieu net: %s" % kq["canh_bao"])
            can(any("15x10" in c and "khong cat" in c for c in kq["canh_bao"]), "vong phai noi khe khac kieu net (ky hieu, don 132177): khong cat: %s" % kq["canh_bao"])
        doc7 = ezdxf.new(setup=True)
        m7 = doc7.modelspace()
        for x0, lo_x in ((7000, 20), (8000, 60)):
            chu_nhat(m7, x0, 0, 120, 50)
            chu_nhat(m7, x0 + lo_x, 20, 10, 10)
        goc7 = os.path.join(tm, "goc7.dxf")
        doc7.saveas(goc7)
        kq = tach([goc7], {"ten": "T-7", "td_x": "120", "td_y": "50", "lo": []}, mtr, os.path.join(tm, "ho_so", "T-7.py"), None)
        can(kq.get("ok") and kq["canh_bao"][0].startswith("CAN XAC NHAN") and "hinh KHAC NHAU" in kq["canh_bao"][0],
            "hai hinh khac nhau khong phan duoc: CAN XAC NHAN dau bao cao, khong chon im lang: %s" % kq.get("canh_bao"))
    print("tu kiem:", "DAT" if not loi else "HONG\n - " + "\n - ".join(loi))
    return 1 if loi else 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    if sys.argv[1:] == ["--test"]:
        sys.exit(tu_kiem())
    if sys.argv[1:2] == ["--so"] and sys.argv[2:]:
        sys.exit(main_so(sys.argv[2:]))
    if sys.argv[1:2] == ["--thu"] and sys.argv[2:]:
        sys.exit(main_thu(sys.argv[2:]))
    print(__doc__)
    sys.exit(2)
