"""Môi trường vẽ phòng 4 (OhtaTeams): mở moi-truong-ve.dxf làm nền và các hàm vẽ theo quy ước OHTA.

Mẫu biên dạng trong thu_vien/ chỉ gọi các hàm của lớp NenVe — không tự đặt layer / kiểu chữ / kiểu dim,
nên đổi môi trường (thay tệp DXF) là mọi mẫu theo.
"""
import math
import re
import sys

import ezdxf

LOP_CAT = "0-KAKOU"
LOP_DIM = "1-SUNPOU"
LOP_FNAME = "2-F-NAME"
LOP_SLIT = "4-SHT"
LOP_KHUNG = "Khung_IN"
LOP_XY = "1-XY"
LOP_KEGAKI = "3-KEGAKI"
NET_BE = "DASHED"
KIEU_CHU = "Text"
KIEU_DIM = "ISO-26"
CAO_FNAME = 24.0
CAO_GHI_CHU = 14.0
LE_DIM = 80.0
BUOC_DIM = 44.0
LE_DIM_NHO = 32.0
BUOC_DIM_NHO = 32.0
DACH_FNAME = 28.0
MOC_TOI_DA = 12
KHOANG_FNAME = 40.0
LECH_FNAME = 100.0
DUOI_FNAME = 98.0
LE_KHUNG = 30.0
CO_TI_LE = 400.0
CO_TAM_DAI = 635.0
CANH_DAI = 3000.0
TI_LE_DAI = 1.8
BUOC_DIM_DAI = 60.0
TI_LE_NHO_NHAT = 0.35
TI_LE_KHUNG = 2 ** 0.5
CO_KEGAKI = 5.0


def ke_gaki_so(k):
    """Một dấu ケガキ: [x, y] | [x, y, cạnh, hướng[, cao]] | {x, y, canh, goc, cao}
    → (x, y, cạnh (0 = chữ thập), hướng mũi tam giác °, cao mũi → đáy (0 = tam giác đều))."""
    if isinstance(k, dict):
        k = [k.get("x"), k.get("y"), k.get("canh"), k.get("goc"), k.get("cao")]
    k = list(k) + [None, None, None]
    return float(k[0]), float(k[1]), float(k[2] or 0), float(90 if k[3] is None else k[3]), float(k[4] or 0)


def dinh_tam_giac(x, y, canh, goc, cao=0.0):
    """Mũi (x, y) chỉ hướng goc; đáy rộng canh lùi sau mũi một đoạn cao (0 = tam giác đều) → [mũi, góc đáy 1, góc đáy 2]."""
    ux, uy = math.cos(math.radians(goc)), math.sin(math.radians(goc))
    h = cao if cao and cao > 0 else canh * math.sqrt(3.0) / 2.0
    bx, by = x - ux * h, y - uy * h
    return [(x, y), (bx - uy * canh / 2.0, by + ux * canh / 2.0), (bx + uy * canh / 2.0, by - ux * canh / 2.0)]


assert ke_gaki_so([1, 2]) == (1.0, 2.0, 0.0, 90.0, 0.0) and ke_gaki_so({"x": 1, "y": 2, "canh": 30, "goc": 0}) == (1.0, 2.0, 30.0, 0.0, 0.0)
assert [tuple(round(v, 3) for v in p) for p in dinh_tam_giac(0, 0, 30, 270, 24.869)] == [(0, 0), (15.0, 24.869), (-15.0, 24.869)]


CAO_VN = 30.0
HE_SO_VN = 2.5
TI_LE_BE_VN = 10.0


def cao_vn(chu_dim, dai_be):
    """Cao nhãn V/N theo tỉ lệ bản vẽ, đủ nhìn (người dùng chốt 05/12/2026, đơn 131540: 2.5 × dim đè dim / lỗ):
    HE_SO_VN × chữ dim, không quá dài đường bẻ / TI_LE_BE_VN, không nhỏ hơn chữ dim. Không có dim → CAO_VN, cũng không quá dài / 10."""
    tran = dai_be / TI_LE_BE_VN if dai_be > 0 else float("inf")
    if chu_dim <= 0:
        return max(min(CAO_VN, tran), 2.5)
    return max(chu_dim, min(HE_SO_VN * chu_dim, tran))


assert cao_vn(14.4, 120) == 14.4 and cao_vn(14.4, 1000) == 36.0 and cao_vn(2.5, 120) == 6.25 and cao_vn(0, 120) == 12.0


def ky_hieu_be(msp, a, b, huong, goc=90, cao=CAO_VN, kieu="Standard"):
    """Ký hiệu bẻ y như lệnh VN (More/lisp/Tao_ky_hieu_be(VN)_ZW.lsp): TEXT "V(90%%D)" / "N(90%%D)" trên 1-SUNPOU,
    V đỏ (1) / N xanh (3), căn giữa-giữa tại trung điểm đường bẻ a→b, xoay theo đường bẻ đưa về [0, 180).
    cao: cao_vn(chữ dim của tấm, dài đường bẻ) — NenVe / ky_hieu_be.py tự tính."""
    huong = str(huong).upper()
    if huong not in ("V", "N"):
        raise ValueError("huong phai la V hoac N: %r" % huong)
    goc_chu = math.degrees(math.atan2(b[1] - a[1], b[0] - a[0])) % 360.0
    if goc_chu >= 180.0:
        goc_chu -= 180.0
    if abs(goc_chu - 180.0) < 0.1:
        goc_chu = 0.0
    giua = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0)
    t = msp.add_text("%s(%s%%%%D)" % (huong, ("%g" % float(goc))), height=float(cao), rotation=goc_chu,
                     dxfattribs={"layer": LOP_DIM, "color": 1 if huong == "V" else 3, "style": kieu})
    t.set_placement(giua, align=ezdxf.enums.TextEntityAlignment.MIDDLE_CENTER)
    return t


def _tt(lop, net=None, mau=None):
    d = {"layer": lop}
    if net is not None:
        d["linetype"] = net
    if mau is not None:
        d["color"] = int(mau)
    return d


def cat_hop(a, b, hop):
    """Đoạn ab có đi qua hộp (x0, y0, x1, y1)? (Liang–Barsky)"""
    t0, t1 = 0.0, 1.0
    for i in (0, 1):
        d = b[i] - a[i]
        for p, q in ((-d, a[i] - hop[i]), (d, hop[i + 2] - a[i])):
            if p == 0:
                if q < 0:
                    return False
            elif p < 0:
                t0 = max(t0, q / p)
            else:
                t1 = min(t1, q / p)
    return t0 <= t1


def cham_tron(c, hop):
    """Đường tròn (x, y, r) có chạm / nằm trong hộp? Hộp lọt hẳn trong lòng tròn thì không."""
    x, y, r = c
    gan = math.hypot(max(hop[0] - x, 0, x - hop[2]), max(hop[1] - y, 0, y - hop[3]))
    xa = math.hypot(max(x - hop[0], hop[2] - x), max(y - hop[1], hop[3] - y))
    return gan <= r <= xa


def dat_leader(tams, r, rong, cao, doan, tron, hop):
    """Chỗ đặt leader đường kính lỗ (chốt 23/12, đơn 132444): một đoạn chéo 45° NGẮN ngay cạnh MỘT lỗ của nhóm + gạch ngang
    dài bằng chữ; chọn lỗ / hướng / độ dài sao cho chữ không đè nét, lỗ, dim, chữ khác, đường chéo không cắt nét, nằm trong tấm
    (dim ở ngoài tấm). doan = [(a, b)], tron = [(x, y, r)], hop = hộp bao tấm. Trả 3 điểm cho NenVe.leader."""
    tot = None
    for cx, cy in tams:
        for dx, dy in ((1, 1), (-1, 1), (1, -1), (-1, -1)):
            for k in (1.5, 3.0, 5.0):
                u = (dx * math.sqrt(0.5), dy * math.sqrt(0.5))
                p0 = (cx + r * u[0], cy + r * u[1])
                p1 = (cx + (r + k * cao) * u[0], cy + (r + k * cao) * u[1])
                x2 = p1[0] + dx * rong
                h = (min(p1[0], x2), p1[1], max(p1[0], x2), p1[1] + 3 + cao)
                khac = [c for c in tron if math.hypot(c[0] - cx, c[1] - cy) > 0.01]
                de = sum(cat_hop(a, b, h) for a, b in doan) + sum(cham_tron(c, h) for c in tron)
                cat = sum(cat_hop(p0, p1, (min(a[0], b[0]), min(a[1], b[1]), max(a[0], b[0]), max(a[1], b[1])))
                          and _giao(p0, p1, a, b) for a, b in doan)
                cat += sum(_cach(p0, p1, c[:2]) <= c[2] for c in khac)
                ngoai = not (h[0] >= hop[0] and h[1] >= hop[1] and h[2] <= hop[2] and h[3] <= hop[3])
                diem = 100 * de + 20 * cat + 50 * ngoai + k
                if tot is None or diem < tot[0]:
                    tot = (diem, [p0, p1, (p1[0] + dx, p1[1])])
    return tot[1]


def _giao(a, b, c, d):
    """Hai đoạn ab, cd có cắt nhau?"""
    ben = lambda p, q, s: (q[0] - p[0]) * (s[1] - p[1]) - (q[1] - p[1]) * (s[0] - p[0])
    return ben(a, b, c) * ben(a, b, d) <= 0 and ben(c, d, a) * ben(c, d, b) <= 0


def _cach(a, b, p):
    """Khoảng cách từ điểm p tới đoạn ab."""
    vx, vy = b[0] - a[0], b[1] - a[1]
    t = max(0.0, min(1.0, ((p[0] - a[0]) * vx + (p[1] - a[1]) * vy) / (vx * vx + vy * vy or 1.0)))
    return math.hypot(p[0] - a[0] - t * vx, p[1] - a[1] - t * vy)


class NenVe:
    """Một bản vẽ: môi trường + Model để vẽ. Toạ độ mm, tấm đặt từ gốc (0, 0)."""

    def __init__(self, tep_moi_truong):
        self.doc = ezdxf.readfile(tep_moi_truong)
        self.msp = self.doc.modelspace()
        self.doc.header["$PDMODE"] = 1
        for e in list(self.msp):
            self.msp.delete_entity(e)
        self.moc_x, self.moc_y = [], []
        self.goc_leader = []
        self.diem_kegaki = []
        self.duong_tam_khach = []
        for ten in (LOP_CAT, LOP_DIM, LOP_FNAME, LOP_SLIT, LOP_KHUNG, LOP_XY, LOP_KEGAKI):
            if ten not in self.doc.layers:
                self.doc.layers.add(ten)
        self.kieu_chu = KIEU_CHU if KIEU_CHU in self.doc.styles else "Standard"
        self.kieu_dim = KIEU_DIM if KIEU_DIM in self.doc.dimstyles else "Standard"
        self.net_be = NET_BE if NET_BE in self.doc.linetypes else "Continuous"
        self.ti_le = 1.0
        self.ti_le_fname = 1.0
        st = self.doc.dimstyles.get(self.kieu_dim) if self.kieu_dim in self.doc.dimstyles else None
        if st is not None:
            st.dxf.dimdsep, st.dxf.dimdec, st.dxf.dimzin = ord("."), 2, 8
        self.dimscale0 = float(st.dxf.get("dimscale", 1.0) or 1.0) if st is not None else 1.0

    def dat_ti_le(self, w, h):
        """Đặt tỉ lệ dim + F-name theo cạnh lớn của tấm (gọi trước khi mẫu vẽ)."""
        self.ti_le = ti_le_dim(w, h)
        self.ti_le_fname = cao_fname(max(w, h)) / CAO_FNAME
        return self.ti_le

    def dat_cao_chu_dim(self, h):
        """Chu dim cao h mm (theo ban khach): ti le dim = h / (dimtxt * dimscale cua kieu dim)."""
        st = self.doc.dimstyles.get(self.kieu_dim) if self.kieu_dim in self.doc.dimstyles else None
        goc = float(st.dxf.get("dimtxt", 0) or 0) * self.dimscale0 if st is not None else 0.0
        if goc > 0 and h > 0:
            self.ti_le = h / goc

    def ov(self, them=None):
        """Override kiểu dim theo tỉ lệ (DIMSCALE gốc × ti_le) + override riêng."""
        o = {"dimscale": self.dimscale0 * self.ti_le}
        o.update(them or {})
        return o

    @property
    def cao_chu(self):
        return CAO_GHI_CHU * self.ti_le


    def vien(self, diem, mau=None):
        """Viền cắt kín (danh sách đỉnh, không lặp đỉnh đầu)."""
        return self.msp.add_lwpolyline(diem, close=True, dxfattribs=_tt(LOP_CAT, mau=mau))

    def duong(self, a, b, mau=None):
        """Một cạnh viền cắt rời (LINE 0-KAKOU) — viền có cung thì vẽ bằng duong + cung, không chia cung thành điểm."""
        return self.msp.add_line(a, b, dxfattribs=_tt(LOP_CAT, mau=mau))

    def cung(self, tam, r, goc_dau, goc_cuoi, dim=False, mau=None):
        """Cung viền cắt thật (ARC 0-KAKOU), góc độ ngược chiều kim đồng hồ từ goc_dau tới goc_cuoi.
        dim=True: thêm dim bán kính R ở giữa cung và đưa tâm vào chuỗi dim (như bản chuẩn xưởng)."""
        a = self.msp.add_arc(tam, r, goc_dau, goc_cuoi, dxfattribs=_tt(LOP_CAT, mau=mau))
        if dim:
            quet = (goc_cuoi - goc_dau) % 360
            goc = 45.0 if (45.0 - goc_dau) % 360 <= quet else goc_dau + quet / 2.0
            self.dim_r(tam, r, goc=goc)
            self.moc_x.append(tam[0])
        return a

    def chu_nhat(self, x0, y0, x1, y1, mau=None):
        return self.vien([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], mau=mau)

    def dau_tam(self, x, y, nua_x, nua_y=None):
        """Dấu tâm lỗ: chữ thập trên 1-SUNPOU (nét theo layer), mỗi nhánh dài nua_x / nua_y từ tâm (bản sửa 18/11: r + 1.6)."""
        nua_y = nua_x if nua_y is None else nua_y
        self.msp.add_line((x - nua_x, y), (x + nua_x, y), dxfattribs={"layer": LOP_DIM})
        self.msp.add_line((x, y - nua_y), (x, y + nua_y), dxfattribs={"layer": LOP_DIM})

    def duong_tam_khach_ve(self, a, b):
        """Đường tâm khách dùng làm gốc dim (dim góc / dim khoảng cách tới cạnh song song): vẽ như duong_tam + nhớ để chân dim chạm được."""
        self.duong_tam_khach.append((tuple(a), tuple(b)))
        return self.duong_tam(a, b)

    def duong_tam(self, a, b):
        """Đường tâm (nét CENTER) trên 1-SUNPOU — chỉ để đọc, không cắt / không khắc."""
        return self.msp.add_line(a, b, dxfattribs={"layer": LOP_DIM, "linetype": "CENTER" if "CENTER" in self.doc.linetypes else "Continuous"})

    def duong_be(self, a, b, mau=None):
        """Đường bẻ: LINE trên 0-KAKOU, nét DASHED."""
        return self.msp.add_line(a, b, dxfattribs=_tt(LOP_CAT, net=self.net_be, mau=mau))

    def ky_hieu_be(self, a, b, huong, goc=90, cao=None):
        """Nhãn V/N của đường bẻ a→b theo lệnh VN, cao = cao_vn(chữ dim, dài đường bẻ) — không tự ghi chữ V/N bằng chu()."""
        if cao is None:
            st = self.doc.dimstyles.get(self.kieu_dim) if self.kieu_dim in self.doc.dimstyles else None
            txt = float(st.dxf.get("dimtxt", 0) or 0) if st is not None else 0.0
            cao = cao_vn(txt * self.dimscale0 * self.ti_le, math.hypot(b[0] - a[0], b[1] - a[1]))
        return ky_hieu_be(self.msp, a, b, huong, goc, cao, self.kieu_chu)

    def slit(self, a, b, mau=None):
        return self.msp.add_line(a, b, dxfattribs=_tt(LOP_SLIT, mau=mau))

    def duong_lop(self, lop, a, b, net=None, mau=None):
        """Vẽ đoạn thẳng trên layer chỉ định (vd 3-KEGAKI, 1-SUNPOU...)."""
        return self.msp.add_line(a, b, dxfattribs=_tt(lop, net=net, mau=mau))

    def cung_lop(self, lop, tam, r, goc_dau, goc_cuoi, net=None, mau=None):
        """Vẽ cung tròn trên layer chỉ định."""
        return self.msp.add_arc(tam, r, goc_dau, goc_cuoi, dxfattribs=_tt(lop, net=net, mau=mau))

    def tron_lop(self, lop, x, y, d, net=None, mau=None):
        """Vẽ đường tròn trên layer chỉ định."""
        return self.msp.add_circle((x, y), d / 2.0, dxfattribs=_tt(lop, net=net, mau=mau))


    def chu(self, x, y, noi_dung, cao=None, lop=LOP_DIM):
        cao = self.cao_chu if cao is None else cao
        return self.msp.add_text(noi_dung, height=cao, dxfattribs={"layer": lop, "style": self.kieu_chu, "insert": (x, y)})

    def lo_tron(self, x, y, d, mau=None):
        """Lỗ tròn cắt: CIRCLE trên 0-KAKOU (lệnh TMT / GRO nhận Ø)."""
        return self.msp.add_circle((x, y), d / 2.0, dxfattribs=_tt(LOP_CAT, mau=mau))

    def ke_gaki(self, x, y, canh=0.0, goc=90.0, cao=0.0, bo_day=False, mau=None):
        """Dấu ケガキ trên 3-KEGAKI: canh = 0 → chữ thập 10 mm tâm (x, y); canh > 0 → tam giác đáy canh,
        MŨI tại (x, y) (khách dim tới mũi), mũi chỉ hướng goc (độ, 90 = lên; dấu quanh tâm tròn thì chỉ vào tâm),
        đáy lùi sau mũi một đoạn cao (0 = tam giác đều). bo_day: chỉ vẽ chữ V 2 nét (đáy là mép tấm — bản đúng 25/11). → các đỉnh (chữ thập: [])."""
        self.diem_kegaki.append((x, y))
        tt = _tt(LOP_KEGAKI, mau=mau)
        if not canh or canh <= 0:
            self.msp.add_line((x, y - CO_KEGAKI), (x, y + CO_KEGAKI), dxfattribs=tt)
            self.msp.add_line((x - CO_KEGAKI, y), (x + CO_KEGAKI, y), dxfattribs=tt)
            return []
        dinh = dinh_tam_giac(x, y, canh, goc, cao)
        for a, b in ((dinh[0], dinh[1]), (dinh[0], dinh[2])) + (() if bo_day else ((dinh[1], dinh[2]),)):
            self.msp.add_line(a, b, dxfattribs=tt)
        self.diem_kegaki += dinh[1:] + [((dinh[1][0] + dinh[2][0]) / 2.0, (dinh[1][1] + dinh[2][1]) / 2.0)]
        return dinh

    def rong_chu(self, noi_dung, cao):
        """Bề rộng chữ (mm) đo bằng font thật của kiểu chữ vẽ."""
        st = self.doc.styles.get(self.kieu_chu) if self.kieu_chu in self.doc.styles else None
        return do_rong_chu(noi_dung, cao, (st.dxf.font if st is not None and st.dxf.get("font") else "MS PGothic.ttf"))

    def vat_can(self):
        """Nét đang có trên bản vẽ → (đoạn thẳng, đường tròn) để leader né; chữ tính bằng 4 cạnh hộp bao."""
        from ezdxf import bbox
        doan, tron = [], []
        ds = list(self.msp)
        while ds:
            e = ds.pop()
            k = e.dxftype()
            if k == "LINE":
                doan.append(((e.dxf.start.x, e.dxf.start.y), (e.dxf.end.x, e.dxf.end.y)))
            elif k in ("CIRCLE", "ARC"):
                tron.append((e.dxf.center.x, e.dxf.center.y, e.dxf.radius))
            elif k in ("LWPOLYLINE", "DIMENSION"):
                ds.extend(e.virtual_entities())
            elif k == "LEADER":
                p = [(v[0], v[1]) for v in e.vertices]
                doan.extend(zip(p, p[1:]))
            elif k in ("TEXT", "MTEXT"):
                b = bbox.extents([e])
                if b.has_data:
                    (x0, y0, _), (x1, y1, _) = b.extmin, b.extmax
                    g = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
                    doan.extend(zip(g, g[1:] + g[:1]))
        return doan, tron

    def leader_lo(self, tams, r, noi_dung, hop):
        """Leader đường kính / ký hiệu lỗ: tự chọn chỗ (dat_leader). Gọi SAU khi đã vẽ hết lỗ."""
        rong = self.rong_chu(noi_dung, self.cao_chu) + 4 * self.ti_le
        return self.leader(dat_leader(tams, r, rong, self.cao_chu, *self.vat_can(), hop), noi_dung)

    def leader(self, diem, noi_dung, cao=None):
        """Leader 1-SUNPOU: mũi tên diem[0] (mép lỗ / điểm chỉ) → gãy tại diem[1] → đoạn ngang dài bằng chữ làm GẠCH CHÂN (bản sửa 18/11);
        chữ MTEXT nằm trên gạch chân, hướng theo diem[-1] (trái / phải của điểm gãy). Chữ gắn vào leader (annotation) — kéo chữ trong CAD leader theo."""
        if re.fullmatch(r"\s*[\d.]+\s*(°|%%[dD])\s*", noi_dung):
            self.goc_leader.append(noi_dung.replace("%%d", "°").replace("%%D", "°").strip())
        (x, y), huong = diem[1], (-1 if len(diem) > 2 and diem[-1][0] < diem[1][0] else 1)
        cao = self.cao_chu if cao is None else cao
        rong = self.rong_chu(noi_dung, cao) + 4 * self.ti_le
        mt = self.msp.add_mtext(noi_dung, dxfattribs={"layer": LOP_DIM, "style": self.kieu_chu, "char_height": cao,
                                                     "insert": (x + huong * 2, y + 3), "attachment_point": 7 if huong > 0 else 9})
        ld = self.msp.add_leader([diem[0], (x, y), (x + huong * rong, y)], dimstyle=self.kieu_dim, override=self.ov(), dxfattribs={"layer": LOP_DIM})
        ld.dxf.annotation_type = 0
        ld.dxf.annotation_handle = mt.dxf.handle
        ld.dxf.has_hookline = 0
        ld.dxf.text_height = cao
        ld.dxf.text_width = rong
        mt.append_reactor_handle(ld.dxf.handle)
        return mt

    def ov_mau(self, mau):
        return self.ov(None if mau is None else {"dimclrd": int(mau), "dimclre": int(mau), "dimclrt": int(mau)})

    def dim_ngang(self, x0, x1, y, y_dim, lop=LOP_DIM, chu="<>", y_a=None, y_b=None, vi_tri_chu=None, mau=None):
        """Dim ngang đo x0 → x1 tại cao độ y, đường dim ở y_dim. chu: chữ thay số đo ("<>" = số đo, vd "100P×5=500").
        y_a / y_b: đường gióng mỗi đầu kéo từ điểm thật (vd tâm lỗ) thay vì mép tấm. vi_tri_chu=(x, y): chữ ra ngoài (dim ngắn ở đầu chuỗi)."""
        d = self.msp.add_linear_dim(base=(x0, y_dim), p1=(x0, y if y_a is None else y_a), p2=(x1, y if y_b is None else y_b), angle=0, text=chu, location=vi_tri_chu,
                                    dimstyle=self.kieu_dim, override=self.ov_mau(mau), dxfattribs={"layer": lop})
        d.render()
        return d

    def dim_doc(self, y0, y1, x, x_dim, lop=LOP_DIM, vi_tri_chu=None, chu="<>", x_a=None, x_b=None, mau=None):
        """Dim dọc đo y0 → y1 tại hoành độ x, đường dim ở x_dim. vi_tri_chu=(x, y): đặt chữ ra ngoài khi đoạn ngắn (vd 2 dim nửa chiều cao).
        x_a / x_b: đường gióng mỗi đầu kéo từ điểm thật (vd tâm lỗ)."""
        d = self.msp.add_linear_dim(base=(x_dim, y0), p1=(x if x_a is None else x_a, y0), p2=(x if x_b is None else x_b, y1), angle=90, location=vi_tri_chu, text=chu,
                                    dimstyle=self.kieu_dim, override=self.ov_mau(mau), dxfattribs={"layer": lop})
        d.render()
        return d

    def dim_xien(self, p1, p2, qua, lop=LOP_DIM):
        """Dim theo cạnh xiên p1 → p2 (đo chiều dài thật), đường dim đi qua điểm qua (đặt phía ngoài hình)."""
        goc = math.degrees(math.atan2(p2[1] - p1[1], p2[0] - p1[0]))
        d = self.msp.add_linear_dim(base=qua, p1=p1, p2=p2, angle=goc, dimstyle=self.kieu_dim, override=self.ov(), dxfattribs={"layer": lop})
        d.render()
        return d

    def dim_goc(self, dinh, p1, p2, qua, lop=LOP_DIM):
        """Dim góc tại đỉnh giữa hai cạnh tới p1, p2; cung dim đi qua điểm qua."""
        d = self.msp.add_angular_dim_3p(base=qua, center=dinh, p1=p1, p2=p2, dimstyle=self.kieu_dim, override=self.ov(), dxfattribs={"layer": lop})
        d.render()
        return d

    def dim_r(self, tam, r, goc=45.0, le=None, lop=LOP_DIM, chu="<>"):
        """Dim bán kính R của cung tròn."""
        ra = r + (LE_DIM * self.ti_le if le is None else le)
        vi_tri = (tam[0] + ra * math.cos(math.radians(goc)), tam[1] + ra * math.sin(math.radians(goc)))
        d = self.msp.add_radius_dim(center=tam, radius=r, angle=goc, location=vi_tri, text=chu,
                                    dimstyle=self.kieu_dim, override=self.ov(), dxfattribs={"layer": lop})
        d.render()
        d.dimension.dxf.actual_measurement = float(r)  # ezdxf không ghi số đo: Lisp / CSV đọc ra -1 (đơn 131303-1)
        return d

    def dim_phi(self, x, y, d, goc=60.0, le=LE_DIM, chu="<>", chu_ngang=False, lop=LOP_DIM):
        """Dim đường kính Ø một lỗ tròn, chữ ra ngoài theo góc goc (bản chuẩn 130996-3); chu "4-<>" = nhóm 4 lỗ (bản sửa 18/11)."""
        r, a = d / 2.0, math.radians(goc)
        d2 = self.msp.add_diameter_dim(center=(x, y), radius=r, angle=goc, text=chu, location=(x + (r + 2 * le) * math.cos(a), y + (r + 2 * le) * math.sin(a)),
                                       dimstyle=self.kieu_dim, override=self.ov(dict({"dimtmove": 0}, **({"dimtoh": 1} if chu_ngang else {}))), dxfattribs={"layer": lop})
        d2.render()
        d2.dimension.dxf.actual_measurement = float(d)  # như dim_r: không có thì CSV lấy X, Y = -1
        return d2

    def vong_pcd(self, x, y, d, goc=225.0, le=None, lop=LOP_DIM):
        """PCD (Pitch Circle Diameter, đường kính vòng chia): vòng tròn tưởng tượng qua tâm một nhóm lỗ quanh tâm chung.
        Vẽ vòng Ø d nét CENTER + dim Ø ghi "PCD<giá trị>" (cả hai trên 1-SUNPOU) — thay cho chuỗi dim toạ độ từng lỗ."""
        self.msp.add_circle((x, y), d / 2.0, dxfattribs={"layer": lop, "linetype": "CENTER" if "CENTER" in self.doc.linetypes else "Continuous"})
        return self.dim_phi(x, y, d, goc=goc, le=LE_DIM * self.ti_le if le is None else le, chu="PCD<>", lop=lop)

    def fname(self, x, y_dau, dong):
        """F-name: mỗi dòng một TEXT trên 2-F-NAME (N=, M=, T=, Q=, V=, Z=); y_dau = chân dòng đầu, các dòng cách KHOANG_FNAME."""
        for i, s in enumerate(dong):
            self.chu(x, y_dau - i * KHOANG_FNAME * self.ti_le_fname, s, CAO_FNAME * self.ti_le_fname, LOP_FNAME)

    def khung_in(self, x0, y0, x1, y1):
        """Khung_IN: LWPOLYLINE kín đúng 4 đỉnh."""
        return self.msp.add_lwpolyline([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], close=True, dxfattribs={"layer": LOP_KHUNG})

    def luu(self, tep):
        for e in self.msp.query("DIMENSION LEADER"):
            e.dxf.linetype = "Continuous"  # layer 1-SUNPOU là CENTER, đường dim hiện nét đứt nếu để BYLAYER
            blk = self.doc.blocks.get(e.dxf.get("geometry")) if e.dxftype() == "DIMENSION" and e.dxf.get("geometry") else None
            for x in blk or []:
                if x.dxftype() in ("LINE", "ARC") and not x.dxf.hasattr("linetype"):
                    x.dxf.linetype = "ByBlock"  # nét trong khối dim thuộc layer 0 → BYLAYER sẽ lấy CENTER của layer chứa dim
        self.doc.saveas(tep)


def khoang_dim(w, h):
    """(viền → chuỗi dim, giữa các hàng dim) theo cỡ tấm: tấm lớn 80 / 44 (bản chuẩn 12/11), tấm nhỏ 32 / 32 (bản chuẩn 130996-3),
    ở giữa nội suy theo cạnh lớn. shortcut: nội suy tuyến tính 80 → 200 mm là đoán, có bản chuẩn tấm cỡ vừa thì chỉnh."""
    k = min(1.0, max(0.0, (max(w, h) - 80.0) / 120.0))
    return LE_DIM_NHO + k * (LE_DIM - LE_DIM_NHO), BUOC_DIM_NHO + k * (BUOC_DIM - BUOC_DIM_NHO)


assert khoang_dim(80, 80) == (32.0, 32.0) and khoang_dim(600, 140) == (80.0, 44.0)


def ti_le_dim(w, h):
    """Tỉ lệ dim theo cạnh lớn tấm: < CO_TI_LE thu theo (không dưới TI_LE_NHO_NHAT), tới CO_TAM_DAI là 1,
    tấm dài hơn tăng tuyến tính, CANH_DAI → TI_LE_DAI (người dùng chốt 09/12/2026, đơn 131905: 3000 × 333 chữ dim ≈ 26).
    shortcut: đường tăng chỉ chốt từ một bản (3000 → 1.8), có bản chuẩn tấm 1000–2000 thì chỉnh."""
    canh = max(w, h)
    if canh <= 0:
        return 1.0
    if canh > CO_TAM_DAI:
        return 1.0 + (TI_LE_DAI - 1.0) * (canh - CO_TAM_DAI) / (CANH_DAI - CO_TAM_DAI)
    return max(TI_LE_NHO_NHAT, min(1.0, canh / CO_TI_LE))


def khoang_dim_nen(w, h, ti_le):
    """(viền → hàng dim đầu, giữa các hàng) đã nhân tỉ lệ. Tấm dài (ti_le > 1): từ 80 / 44 về 60 / 60 ở TI_LE_DAI
    (bản 131905: tầng cách 60 với chữ 26), lớn hơn nữa tăng theo chữ."""
    if ti_le <= 1.0:
        le, buoc = khoang_dim(w, h)
        return max(10.0, le * ti_le), max(8.0, buoc * ti_le)
    k = (ti_le - 1.0) / (TI_LE_DAI - 1.0)
    if k >= 1.0:
        return BUOC_DIM_DAI * ti_le / TI_LE_DAI, BUOC_DIM_DAI * ti_le / TI_LE_DAI
    return LE_DIM + k * (BUOC_DIM_DAI - LE_DIM), BUOC_DIM + k * (BUOC_DIM_DAI - BUOC_DIM)


CANH_FNAME_LON = 2000.0


def cao_fname(canh_lon):
    """Cao chữ F-name theo cạnh lớn tấm (bậc như bản người sửa 131464: 68×35 → 6, 125 / 190 → 12): < 100 → 6, < 400 → 12, < 2000 → 24,
    tấm dài hơn 48 (bản người dùng 131905, 3000 × 333)."""
    return 6.0 if canh_lon < 100 else 12.0 if canh_lon < 400 else CAO_FNAME if canh_lon < CANH_FNAME_LON else 2 * CAO_FNAME


assert cao_fname(68) == 6.0 and cao_fname(125) == 12.0 and cao_fname(190) == 12.0 and cao_fname(400) == 24.0
assert ti_le_dim(635, 460) == 1.0 and ti_le_dim(100, 50) == 0.35 and ti_le_dim(200, 80) == 0.5
assert abs(ti_le_dim(3000, 333) - 1.8) < 1e-9 and 1.0 < ti_le_dim(1200, 300) < 1.8 and cao_fname(3000) == 48.0 and cao_fname(1999) == 24.0
assert khoang_dim_nen(600, 140, 1.0) == (80.0, 44.0) and khoang_dim_nen(3000, 333, 1.8) == (60.0, 60.0)


def do_rong_chu(s, cao, font="MS PGothic.ttf"):
    """Bề rộng chữ (mm) cho gạch chân leader: đo bằng font thật của kiểu chữ (ezdxf.fonts); máy thiếu font → ước lượng
    (chữ Nhật / Hán ~ 1 cao, Latinh / số ~ 0.9 cao — gần MS PGothic, thà dài hơn chữ còn hơn hụt)."""
    try:
        from ezdxf.fonts import fonts
        return float(fonts.make_font(font, cao).text_width(s))
    except Exception:
        return sum(cao * (1.0 if ord(c) >= 0x2E80 else 0.9) for c in s)


assert do_rong_chu("Ø12", 14) > 20


NGAN_DIM = 25.0


def chu_ngoai(i, n, a, b, duong, doc, s=1.0):
    """Chỗ đặt chữ dim thứ i / n của chuỗi: đoạn đầu / cuối ngắn hơn NGAN_DIM → ra ngoài (trước a / sau b);
    đoạn giữa quá hẹp (< 8*s) → lệch xuống dưới/phải đường dim để tránh đè chữ; còn lại None (giữa đường dim)."""
    if n < 2:
        return None
    if 0 < i < n - 1:
        if b - a < 8.0 * s:
            m = (a + b) / 2.0
            return (duong + 6.0 * s, m) if doc else (m, duong - 6.0 * s)
        return None
    if b - a >= NGAN_DIM * s:
        return None
    v = a - NGAN_DIM * s if i == 0 else b + NGAN_DIM * s
    return (duong, v) if doc else (v, duong)


assert chu_ngoai(0, 6, 0, 10, 530, 0) == (-25.0, 530) and chu_ngoai(5, 6, 620, 635, 530, 0) == (660.0, 530) and chu_ngoai(2, 6, 160, 170, 530, 0) is None


def khung_a(x0, y0, x1, y1):
    """Nới hộp (đã cộng lề) cho đủ tỉ lệ khổ A nằm ngang (√2), giữ tâm."""
    w, h = x1 - x0, y1 - y0
    if w < h * TI_LE_KHUNG:
        them = (h * TI_LE_KHUNG - w) / 2.0
        return x0 - them, y0, x1 + them, y1
    them = (w / TI_LE_KHUNG - h) / 2.0
    return x0, y0 - them, x1, y1 + them


def bao_tat_ca(nen, ds=None):
    """Hộp bao mọi thứ đã vẽ (viền, dim, chữ, ケガキ) — để đặt Khung_IN. ds: chỉ các đối tượng này."""
    from ezdxf import bbox
    b = bbox.BoundingBox()
    for e in (nen.msp if ds is None else ds):
        try:
            b.extend(bbox.extents([e], fast=True))
        except Exception as ex:
            print("bao_tat_ca: bỏ %s (%s)" % (e.dxftype(), ex), file=sys.stderr)
    return (b.extmin.x, b.extmin.y, b.extmax.x, b.extmax.y)


def ve_khoi_tren(nen, ve_khoi, hop_duoi, khe, cx):
    """Xếp một khối (vd mặt cắt cuộn + dim + ghi chú) NGAY TRÊN hộp hop_duoi (x0, y0, x1, y1), tâm ngang cx, cách khe — không chạm nhau.
    ve_khoi(cx, cy) vẽ khối quanh tâm (cx, cy): vẽ nháp tại (0, 0) để đo hộp bao thật (cả chữ dim), xoá nháp, rồi vẽ thật. → cy."""
    cy = hop_duoi[3] + khe - do_khoi(nen, ve_khoi)[1]
    ve_khoi(cx, cy)
    return cy


def do_khoi(nen, ve_khoi):
    """Vẽ nháp ve_khoi(0, 0), đo hộp bao thật (cả chữ dim) rồi xoá nháp → (x0, y0, x1, y1) của khối khi đặt tại (0, 0)."""
    cu = {e.dxf.handle for e in nen.msp}
    ve_khoi(0.0, 0.0)
    nhap = [e for e in nen.msp if e.dxf.handle not in cu]
    hop = bao_tat_ca(nen, nhap)
    for e in nhap:
        khoi = e.dxf.get("geometry") if e.dxftype() in ("DIMENSION", "ARC_DIMENSION") else None
        nen.msp.delete_entity(e)
        if khoi and khoi in nen.doc.blocks:
            nen.doc.blocks.delete_block(khoi, safe=False)
    return hop


def khung_bao(nen):
    """Khung bao các đối tượng trên 0-KAKOU (để đặt dim, F-name, Khung_IN)."""
    from ezdxf import bbox
    b = bbox.extents(nen.msp.query('*[layer=="%s"]' % LOP_CAT), fast=False)
    return (b.extmin.x, b.extmin.y, b.extmax.x, b.extmax.y) if b.has_data else (0.0, 0.0, 0.0, 0.0)
