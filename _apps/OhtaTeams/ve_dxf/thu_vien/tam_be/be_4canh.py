"""Mẫu biên dạng: tấm bẻ 4 cạnh (khay / nắp hộp hở), cánh đứng 90° hoặc nghiêng góc tù — chốt với người dùng 07/12/2026
(đơn 131563-1, sửa góc theo bản người dùng đơn 131852-1).

Hình trải tính từ KÍCH THƯỚC NGOÀI 3D (tiết diện X và Y) trừ denta của dao V trong bảng TV. Quy tắc vẽ: QUY_CHUAN_VE.md mục "Tấm bẻ".
  - Góc khay: cánh thụt theo độ dày. Liên kết hở: cả 2 cặp cánh thụt, kín: chỉ cặp trái / phải thụt. Cánh nghiêng (góc > 90°) luôn
    liên kết hở, kích thước cánh là CHẠM TRONG: mép cánh = mép ngoài − 2 × T·cos(góc − 90°), cạnh bên cắt chéo độ dốc sin(góc − 90°).
  - Chỉ thụt ở góc mà 2 cánh kề bẻ cùng phía. Cạnh bên cánh: xiên hết đoạn a (mặt trong cánh) rồi thẳng đoạn c tới đường bẻ.
  - Lỗ thoát góc: tâm = giao hai đoạn c, Ø2.5 khi T ≥ 3.2, Ø1.5 khi T < 3.2, cạnh bên bo R1 vào lỗ.
  - 4 đường bẻ DASHED (0-KAKOU), nhãn V(g°) đỏ / N(g°) xanh lá ở trung điểm; 6 dim đường bẻ đỏ; dim mép cánh trên hình trải.
  - Hình chiếu góc thứ ba: mặt cắt Y bên TRÁI, mặt cắt X bên DƯỚI. Cánh nghiêng thêm dim cánh xiên (đỏ), dim góc, dim lệch,
    dim mép ngoài và mép trong (chạm trong) để người xem so với kích thước bẻ đỏ + denta.
Mẫu tự vẽ đủ dim (TU_DIM): ve.py chỉ thêm F-name + Khung_IN; lỗ / ケガキ chưa vẽ, thêm tay hoặc dùng .py riêng của tấm.
"""
import math
import moi_truong as mt

MO_TA = ("Tấm bẻ 4 cạnh (khay, nắp, hộp hở), cánh đứng 90° hoặc nghiêng góc tù: nhập kích thước NGOÀI 3D mỗi hướng "
         "(chân / đáy / chân; cánh nghiêng nhập chiều dài cánh xiên) + denta dao V + góc. Hình trải = tổng ngoài − 4 × denta, "
         "cánh thụt theo độ dày (liên kết hở: 2 cặp, kín: 1 cặp; cánh nghiêng luôn hở, chạm trong), lỗ thoát góc Ø2.5 / Ø1.5, "
         "nhãn V / N, dim đường bẻ đỏ, dim mép cánh, hình chiếu trái + dưới.")

THAM_SO = [("nx1", "X: chân ngoài bên trái (kích thước NGOÀI 3D; cánh nghiêng: chiều dài cánh xiên)", None),
           ("nx", "X: đáy (ngoài, giữa hai chân)", None),
           ("nx2", "X: chân ngoài bên phải", None),
           ("ny1", "Y: chân dưới (ngoài)", None),
           ("ny", "Y: đáy (ngoài, giữa hai chân)", None),
           ("ny2", "Y: chân trên (ngoài)", None),
           ("dn", "Denta mỗi chỗ bẻ (bảng TV, dao V đầu tiên đủ Lmin); flat = tổng ngoài − 4 × denta mỗi hướng", None),
           ("lk", "Liên kết góc: 1 = hở (2 cặp cánh thụt), 0 = kín (chỉ cặp trái / phải thụt). Góc > 90° luôn hở", "1"),
           ("khe", "Thụt mỗi đầu cánh (mm), 0 = theo độ dày T; chỉ đổi khi khách ghi khe", "0"),
           ("hx1", "Chân trái: 1 = V (bẻ lên, đỏ), −1 = N (bẻ xuống, xanh lá)", "1"),
           ("hx2", "Chân phải: 1 = V, −1 = N", "1"),
           ("hy1", "Chân dưới: 1 = V, −1 = N", "1"),
           ("hy2", "Chân trên: 1 = V, −1 = N", "-1"),
           ("g", "Góc bẻ ° (90 = cánh đứng, > 90 = cánh nghiêng ra ngoài)", "90")]
VI_DU = {"x": 860.2, "y": 738.2, "tham_so": {"nx1": 70, "nx": 730, "nx2": 71, "ny1": 150, "ny": 549, "ny2": 50, "dn": 2.7}}

TU_DIM = True
DO, XANH_LA = 1, 3


def _h(ts, k, mac_dinh):
    v = ts.get(k)
    return 1 if (mac_dinh if v is None else float(v)) >= 0 else -1


def phi_lo_thoat(day):
    return 2.5 if day >= 3.2 - 1e-9 else 1.5


RF = 1.0


def chieu_dai_trong(l, s, c, day):
    """Chiều dài mặt trong của cánh (đoạn a trên sơ đồ người dùng 07/12/2026): từ đầu cánh tới góc trong với mặt trong đáy."""
    t = day * (1 - s) / c
    return math.hypot(-l * s + day * c - (day * c - t * s), l * c + day * s - day)


def _cung(a, b, tam):
    g = math.atan2((a[0] - tam[0]) * (b[1] - tam[1]) - (a[1] - tam[1]) * (b[0] - tam[0]),
                   (a[0] - tam[0]) * (b[0] - tam[0]) + (a[1] - tam[1]) * (b[1] - tam[1]))
    return math.tan(g / 4)


def _cham_tron(duong, C, r):
    """Đi theo đường gấp khúc duong (kết thúc ở tâm C) tới lúc chạm vòng (C, r) → (chỉ số đoạn, điểm chạm)."""
    for i in range(len(duong) - 1):
        a, b = duong[i], duong[i + 1]
        d = (b[0] - a[0], b[1] - a[1])
        dd = d[0] ** 2 + d[1] ** 2
        if dd < 1e-18:
            continue
        f = (a[0] - C[0], a[1] - C[1])
        B = f[0] * d[0] + f[1] * d[1]
        D = B * B - dd * (f[0] ** 2 + f[1] ** 2 - r * r)
        if D < 0:
            continue
        t = (-B - math.sqrt(D)) / dd
        if 0 <= t <= 1:
            return i, (a[0] + t * d[0], a[1] + t * d[1])
    return 0, duong[0]


def _bo(duong, i_cham, C, r, ben):
    """Bo RF giữa cạnh (đoạn i_cham hoặc đoạn trước nó) và lỗ thoát; ben = +1 vật liệu bên phải hướng đi, -1 bên trái.
    → (chỉ số đoạn, tiếp điểm trên cạnh, tâm bo, tiếp điểm trên lỗ) hoặc None."""
    R = r + RF
    for i in range(i_cham, -1, -1):
        a, b = duong[i], duong[i + 1]
        n = math.hypot(b[0] - a[0], b[1] - a[1])
        if n < 1e-12:
            continue
        d = ((b[0] - a[0]) / n, (b[1] - a[1]) / n)
        nm = (ben * d[1], -ben * d[0])
        w = (a[0] + RF * nm[0] - C[0], a[1] + RF * nm[1] - C[1])
        B = w[0] * d[0] + w[1] * d[1]
        D = B * B - (w[0] ** 2 + w[1] ** 2 - R * R)
        if D < 0:
            continue
        t = -B - math.sqrt(D)
        if -1e-9 <= t <= n + 1e-9:
            T1 = (a[0] + t * d[0], a[1] + t * d[1])
            F = (T1[0] + RF * nm[0], T1[1] + RF * nm[1])
            T2 = (C[0] + r * (F[0] - C[0]) / R, C[1] + r * (F[1] - C[1]) / R)
            return i, T1, F, T2
    return None


def _goc_local(am, aA, bm, aB, s, r):
    """Góc trái-dưới, hệ cục bộ (p từ mép trái, q từ mép dưới). Cạnh bên cánh dưới: xiên từ (am, 0) hết đoạn a = aA rồi thẳng
    (đoạn c) tới đường bẻ; cánh trái tương tự. Tâm lỗ thoát C = giao hai đoạn c. → ([(p, q, bulge)] từ cánh trái sang cánh dưới, C)."""
    C = (am + aA * s, bm + aB * s)
    dA = [(am, 0.0), (C[0], aA), C]
    dB = [(0.0, bm), (aB, C[1]), C]
    iA, _ = _cham_tron(dA, C, r)
    iB, _ = _cham_tron(dB, C, r)
    bA, bB = _bo(dA, iA, C, r, 1), _bo(dB, iB, C, r, -1)
    if bA is None or bB is None:
        return [(C[0], C[1], 0.0)], C
    jB, T1B, FB, T2B = bB
    jA, T1A, FA, T2A = bA
    a0 = math.atan2(T2B[1] - C[1], T2B[0] - C[0])
    a1 = math.atan2(T2A[1] - C[1], T2A[0] - C[0])
    quet = (a1 - a0) % (2 * math.pi)
    if (math.pi / 4 - a0) % (2 * math.pi) >= quet:
        quet -= 2 * math.pi
    ds = [(q[0], q[1], 0.0) for q in dB[1:jB + 1]]
    ds += [(T1B[0], T1B[1], _cung(T1B, T2B, FB)), (T2B[0], T2B[1], math.tan(quet / 4)),
           (T2A[0], T2A[1], _cung(T2A, T1A, FA)), (T1A[0], T1A[1], 0.0)]
    ds += [(q[0], q[1], 0.0) for q in reversed(dA[1:jA + 1])]
    return ds, C


def _goc_khe(am, bm, C, r):
    """Góc 2 cánh bẻ ngược chiều, hệ cục bộ như _goc_local: khe rộng 2r từ góc khoét (am, bm) tới tâm lỗ C (giao hai đường bẻ),
    đầu khe tròn quanh C, bo RF ở hai chỗ khe gặp mép cánh."""
    L = math.hypot(C[0] - am, C[1] - bm)
    u = ((C[0] - am) / L, (C[1] - bm) / L)
    n = (-u[1], u[0])

    def giao(P, d, Q, e):
        k = ((Q[0] - P[0]) * e[1] - (Q[1] - P[1]) * e[0]) / (d[0] * e[1] - d[1] * e[0])
        return (P[0] + k * d[0], P[1] + k * d[1])

    def bo(P, d1, Q, d2):
        X = giao(P, d1, Q, d2)
        phi = math.atan2(d1[0] * d2[1] - d1[1] * d2[0], d1[0] * d2[0] + d1[1] * d2[1])
        k = RF * math.tan(abs(phi) / 2)
        return [(X[0] - k * d1[0], X[1] - k * d1[1], math.tan(phi / 4)), (X[0] + k * d2[0], X[1] + k * d2[1], 0.0)]

    Sp, Sm = (am + r * n[0], bm + r * n[1]), (am - r * n[0], bm - r * n[1])
    ds = bo((0.0, bm), (1.0, 0.0), Sp, u)
    ds += [(C[0] + r * n[0], C[1] + r * n[1], -1.0), (C[0] - r * n[0], C[1] - r * n[1], 0.0)]
    ds += bo(Sm, (-u[0], -u[1]), (am, 0.0), (0.0, -1.0))
    return ds


def hinh_hoc(ts, day):
    nx1, nx, nx2 = (float(ts[k]) for k in ("nx1", "nx", "nx2"))
    ny1, ny, ny2 = (float(ts[k]) for k in ("ny1", "ny", "ny2"))
    dn = float(ts["dn"])
    goc = float(ts["g"]) if ts.get("g") is not None else 90.0
    if goc < 90 - 1e-9:
        raise ValueError("be_4canh: góc bẻ < 90° chưa hỗ trợ")
    nghieng = goc > 90 + 1e-9
    hs = [_h(ts, "hx1", 1), _h(ts, "hx2", 1), _h(ts, "hy1", 1), _h(ts, "hy2", -1)]
    if nghieng and len(set(hs)) > 1:
        raise ValueError("be_4canh: cánh nghiêng chỉ hỗ trợ 4 cánh bẻ cùng một phía")
    ho = nghieng or (float(ts["lk"]) if ts.get("lk") is not None else 1.0) >= 0.5
    khe = float(ts.get("khe") or 0) or day
    th = math.radians(goc - 90)
    s, c = math.sin(th), math.cos(th)
    X, Y = nx1 + nx + nx2 - 4 * dn, ny1 + ny + ny2 - 4 * dn
    xs0, ys0 = nx1 - 2 * dn, ny1 - 2 * dn
    xs1, ys1 = xs0 + nx, ys0 + ny
    xb1, xb2, yb1, yb2 = xs0 + dn, xs1 - dn, ys0 + dn, ys1 - dn
    cx, cy = (xs0 + xs1) / 2, (ys0 + ys1) / 2
    hx1, hx2, hy1, hy2 = hs
    i = khe * c

    def thut(h_tren_duoi, h_trai_phai):
        """Thụt (cánh dưới/trên, cánh trái/phải) ở một góc: 2 cánh kề bẻ cùng phía mới vướng nhau."""
        if h_tren_duoi != h_trai_phai:
            return 0.0, 0.0
        return (i if ho else 0.0), i

    tBL, tBR, tTL, tTR = thut(hy1, hx1), thut(hy1, hx2), thut(hy2, hx1), thut(hy2, hx2)
    Wb, Wt, Wl, Wr = nx + 2 * ny1 * s, nx + 2 * ny2 * s, ny + 2 * nx1 * s, ny + 2 * nx2 * s
    mep = dict(b0=cx - Wb / 2 + tBL[0], b1=cx + Wb / 2 - tBR[0], t0=cx - Wt / 2 + tTL[0], t1=cx + Wt / 2 - tTR[0],
               l0=cy - Wl / 2 + tBL[1], l1=cy + Wl / 2 - tTL[1], r0=cy - Wr / 2 + tBR[1], r1=cy + Wr / 2 - tTR[1])
    a = dict(b=chieu_dai_trong(ny1, s, c, day), t=chieu_dai_trong(ny2, s, c, day),
             l=chieu_dai_trong(nx1, s, c, day), r=chieu_dai_trong(nx2, s, c, day))
    r = phi_lo_thoat(day) / 2
    return dict(X=X, Y=Y, xs0=xs0, xs1=xs1, ys0=ys0, ys1=ys1, xb1=xb1, xb2=xb2, yb1=yb1, yb2=yb2, cx=cx, cy=cy,
                mep=mep, a=a, s=s, c=c, r=r, goc=goc, nghieng=nghieng, hs=hs, dn=dn,
                nx1=nx1, nx=nx, nx2=nx2, ny1=ny1, ny=ny, ny2=ny2)


def cac_goc(g):
    """4 góc theo thứ tự BR, TR, TL, BL (chiều đi ngược kim đồng hồ quanh tấm) → [(đỉnh, tâm lỗ)].
    Hai cánh kề bẻ ngược chiều: khe rộng 2r từ góc khoét tới lỗ thoát ở giao hai đường bẻ (_goc_khe)."""
    X, Y, s, r, m, a = g["X"], g["Y"], g["s"], g["r"], g["mep"], g["a"]
    hx1, hx2, hy1, hy2 = g["hs"]
    kq = []
    for am, aA, bm, aB, ham, dao, h1, h2, giao in (
            (X - m["b1"], a["b"], m["r0"], a["r"], lambda u, v: (X - u, v), True, hy1, hx2, (g["xb2"], g["yb1"])),
            (X - m["t1"], a["t"], Y - m["r1"], a["r"], lambda u, v: (X - u, Y - v), False, hy2, hx2, (g["xb2"], g["yb2"])),
            (m["t0"], a["t"], Y - m["l1"], a["l"], lambda u, v: (u, Y - v), True, hy2, hx1, (g["xb1"], g["yb2"])),
            (m["b0"], a["b"], m["l0"], a["l"], lambda u, v: (u, v), False, hy1, hx1, (g["xb1"], g["yb1"]))):
        if h1 != h2:
            ds, C = _goc_khe(am, bm, ham(*giao), r), ham(*giao)
        else:
            ds, C = _goc_local(am, aA, bm, aB, s, r)
        if dao:
            ds = [(ds[-1 - j][0], ds[-1 - j][1], ds[-2 - j][2] if j < len(ds) - 1 else 0.0) for j in range(len(ds))]
        kq.append(([ham(p, q) + (0.0, 0.0, bl) for p, q, bl in ds], ham(*C)))
    return kq


def vien_diem(g):
    X, Y, m = g["X"], g["Y"], g["mep"]
    br, tr, tl, bl = (d for d, _ in cac_goc(g))
    z = (0.0, 0.0, 0.0)
    return ([(m["b0"], 0.0) + z, (m["b1"], 0.0) + z] + br + [(X, m["r0"]) + z, (X, m["r1"]) + z] + tr +
            [(m["t1"], Y) + z, (m["t0"], Y) + z] + tl + [(0.0, m["l1"]) + z, (0.0, m["l0"]) + z] + bl)


def duong_be_doan(g):
    """4 đường bẻ, mỗi đầu dừng ở mép lỗ thoát (hoặc ở tâm lỗ nếu đường bẻ không cắt lỗ)."""
    r = g["r"]
    (_, Cbr), (_, Ctr), (_, Ctl), (_, Cbl) = cac_goc(g)

    def dau(v, C, i_toa, chieu):
        d = abs(v - C[i_toa])
        return C[1 - i_toa] + chieu * (math.sqrt(r * r - d * d) if d < r else 0.0)

    xb1, xb2, yb1, yb2 = g["xb1"], g["xb2"], g["yb1"], g["yb2"]
    return [((xb1, dau(xb1, Cbl, 0, 1)), (xb1, dau(xb1, Ctl, 0, -1))),
            ((xb2, dau(xb2, Cbr, 0, 1)), (xb2, dau(xb2, Ctr, 0, -1))),
            ((dau(yb1, Cbl, 1, 1), yb1), (dau(yb1, Cbr, 1, -1), yb1)),
            ((dau(yb2, Ctl, 1, 1), yb2), (dau(yb2, Ctr, 1, -1), yb2))]


def mat_cat(b, l1, l2, s, c, day):
    """Mặt cắt cánh bẻ lên nghiêng (s, h): đáy [0, b], cánh dài l (mặt ngoài), đầu cánh cắt vuông góc cánh."""
    t = day * (1 - s) / c
    o1, o2 = (-l1 * s, l1 * c), (b + l2 * s, l2 * c)
    i1, i2 = (o1[0] + day * c, o1[1] + day * s), (o2[0] - day * c, o2[1] + day * s)
    k1, k2 = (day * c - t * s, day), (b - (day * c - t * s), day)
    return [o1, (0.0, 0.0), (b, 0.0), o2, i2, k2, k1, i1]


def ve(nen, t):
    ts = t.get("tham_so") or {}
    day = float(t.get("t_day") or ts.get("d") or 3.0)
    g = hinh_hoc(ts, day)
    X, Y, cx, cy, s, c = g["X"], g["Y"], g["cx"], g["cy"], g["s"], g["c"]
    xb1, xb2, yb1, yb2 = g["xb1"], g["xb2"], g["yb1"], g["yb2"]
    hx1, hx2, hy1, hy2 = g["hs"]
    goc = g["goc"]
    k = nen.ti_le

    def do(f, *a, **kw):
        ov0 = nen.ov
        nen.ov = lambda them=None: dict(ov0(them), dimclrd=DO, dimclre=DO, dimclrt=DO)
        try:
            return f(*a, **kw)
        finally:
            nen.ov = ov0

    nen.vien(vien_diem(g))
    be = duong_be_doan(g)
    for a, b in be:
        nen.duong_be(a, b)

    cao = mt.cao_fname(max(X, Y))
    for (x, y, rot, h) in ((xb1, cy, 90, hx1), (xb2, cy, 90, hx2), (cx, yb1, 0, hy1), (cx, yb2, 0, hy2)):
        nen.msp.add_text(('V' if h > 0 else 'N') + '(%g°)' % goc,
                         dxfattribs={'layer': mt.LOP_DIM, 'style': nen.kieu_chu, 'height': cao, 'color': DO if h > 0 else XANH_LA,
                                     'insert': (x, y), 'align_point': (x, y), 'halign': 1, 'valign': 2, 'rotation': rot})

    m = g["mep"]
    nen.dim_ngang(0, X, Y, Y + 70 * k, lop='1-XY', y_a=m["l1"], y_b=m["r1"])
    nen.dim_doc(0, Y, X, X + 80 * k, lop='1-XY', x_a=m["b1"], x_b=m["t1"])
    nen.dim_ngang(0, m["t0"], Y, Y + 30 * k, y_a=m["l1"], y_b=Y)
    nen.dim_ngang(m["t0"], m["t1"], Y, Y + 30 * k)
    nen.dim_ngang(m["t1"], X, Y, Y + 30 * k, y_a=Y, y_b=m["r1"])
    nen.dim_ngang(0, m["b0"], 0, -55 * k, y_a=m["l0"], y_b=0)
    nen.dim_ngang(m["b0"], m["b1"], 0, -55 * k)
    nen.dim_ngang(m["b1"], X, 0, -55 * k, y_a=0, y_b=m["r0"])
    nen.dim_doc(0, m["l0"], 0, -60 * k, x_a=m["b0"], x_b=0)
    nen.dim_doc(m["l0"], m["l1"], 0, -60 * k)
    nen.dim_doc(m["l1"], Y, 0, -60 * k, x_a=0, x_b=m["t0"])

    by0, bx0 = be[0][0][1], be[2][0][0]
    do(nen.dim_doc, 0, yb1, 0, -100 * k, x_a=m["b0"], x_b=bx0)
    do(nen.dim_doc, yb1, yb2, bx0, -100 * k, x_a=bx0, x_b=bx0)
    do(nen.dim_doc, yb2, Y, bx0, -100 * k, x_a=bx0, x_b=m["t0"])
    do(nen.dim_ngang, 0, xb1, 0, -125 * k, y_a=m["l0"], y_b=by0)
    do(nen.dim_ngang, xb1, xb2, by0, -125 * k)
    do(nen.dim_ngang, xb2, X, by0, -125 * k, y_a=by0, y_b=m["r0"])

    if g["nghieng"]:
        _ve_chieu_nghieng(nen, g, day, do)
    else:
        _ve_chieu_90(nen, g, day, do)


def _ve_chieu_nghieng(nen, g, day, do):
    k, s, c = nen.ti_le, g["s"], g["c"]

    def chieu(ox, oy, doc, b, l1, l2):
        P = (lambda q: (ox + q[1], oy + q[0])) if doc else (lambda q: (ox + q[0], oy + q[1]))
        m = mat_cat(b, l1, l2, s, c, day)
        o1, _, _, o2, i2, _, _, i1 = m
        nen.msp.add_lwpolyline([P(q) for q in m], close=True, dxfattribs={'layer': '0', 'linetype': 'Continuous'})

        def dim_s(s0, s1, ha, hb_, hl_, red=False):
            f = (nen.dim_doc, oy + s0, oy + s1, ox, ox + hl_) if doc else (nen.dim_ngang, ox + s0, ox + s1, oy, oy + hl_)
            kw = dict(x_a=ox + ha, x_b=ox + hb_) if doc else dict(y_a=oy + ha, y_b=oy + hb_)
            (do(*f, **kw) if red else f[0](*f[1:], **kw))

        def dim_h(h0, h1, sa, sb, sl):
            if doc:
                nen.dim_ngang(ox + h0, ox + h1, oy, oy + sl, y_a=oy + sa, y_b=oy + sb)
            else:
                nen.dim_doc(oy + h0, oy + h1, ox, ox + sl, x_a=ox + sa, x_b=ox + sb)

        top = max(o1[1], o2[1])
        dim_s(0, b, 0, 0, -45 * k, red=True)
        dim_s(o1[0], 0, o1[1], 0, -45 * k)
        dim_s(b, o2[0], 0, o2[1], -45 * k)
        dim_s(o1[0], o2[0], o1[1], o2[1], top + 70 * k)
        dim_s(i1[0], i2[0], i1[1], i2[1], top + 35 * k)
        dim_h(0, o1[1], 0, o1[0], o1[0] - 75 * k)
        dim_h(0, o2[1], b, o2[0], o2[0] + 75 * k)
        for goc_d, o, sg in (((0.0, 0.0), o1, -1), ((b, 0.0), o2, 1)):
            n = (sg * c, -s)
            mid = ((goc_d[0] + o[0]) / 2 + 30 * k * n[0], (goc_d[1] + o[1]) / 2 + 30 * k * n[1])
            do(nen.dim_xien, P(goc_d), P(o), P(mid))
            v1 = (-sg * 1.0, 0.0)
            v2 = ((o[0] - goc_d[0]) / math.hypot(o[0] - goc_d[0], o[1]), o[1] / math.hypot(o[0] - goc_d[0], o[1]))
            bis = (v1[0] + v2[0], v1[1] + v2[1])
            nb = math.hypot(*bis)
            qua = (goc_d[0] + 60 * k * bis[0] / nb, goc_d[1] + 60 * k * bis[1] / nb)
            p1, p2 = P((goc_d[0] + v1[0] * 50 * k, 0.0)), P(o)
            if (sg > 0) != doc:
                p1, p2 = p2, p1
            nen.dim_goc(P(goc_d), p1, p2, P(qua))
        if doc:
            ym = 0.55 * b
            nen.dim_ngang(ox, ox + day, oy + ym, oy + ym + 30 * k, y_a=oy + ym, y_b=oy + ym, vi_tri_chu=(ox + 30 * k, oy + ym + 30 * k))
        else:
            nen.dim_doc(oy, oy + day, ox + b / 2, ox + b / 2 + 40 * k, x_a=ox + b / 2, x_b=ox + b / 2,
                        vi_tri_chu=(ox + b / 2 + 55 * k, oy + 13 * k))

    hi_y = max(g["ny1"], g["ny2"]) * c
    hi_x = max(g["nx1"], g["nx2"]) * c
    chieu(-250 * k - hi_y, g["ys0"], True, g["ny"], g["ny1"], g["ny2"])
    chieu(g["xs0"], -260 * k - hi_x, False, g["nx"], g["nx1"], g["nx2"])


def _ve_chieu_90(nen, g, day, do):
    k = nen.ti_le
    hx1, hx2, hy1, hy2 = g["hs"]
    nx1, nx, nx2, ny1, ny, ny2 = g["nx1"], g["nx"], g["nx2"], g["ny1"], g["ny"], g["ny2"]

    def chieu(ox, oy, doc, b, l1, d1, l2, d2):
        """Mặt cắt: trục dọc đáy s (doc: s → y, h → x; ngang: s → x, h → y), đáy [0, b] × [0, day], chân 1 ở s = 0, chân 2 ở s = b.
        Chân bẻ lên (d > 0) dài l tính từ mặt ngoài đáy h = 0; chân bẻ xuống tính từ mặt h = day."""
        lo1, hi1 = (0.0, l1) if d1 > 0 else (day - l1, day)
        lo2, hi2 = (0.0, l2) if d2 > 0 else (day - l2, day)
        p = [(0, 0)] if d1 > 0 else [(0, lo1), (day, lo1), (day, 0)]
        p += [(b, 0)] if d2 > 0 else [(b - day, 0), (b - day, lo2), (b, lo2)]
        p += [(b, hi2), (b - day, hi2), (b - day, day)] if d2 > 0 else [(b, day)]
        p += [(day, day), (day, hi1), (0, hi1)] if d1 > 0 else [(0, day)]
        nen.msp.add_lwpolyline([((ox + h, oy + s) if doc else (ox + s, oy + h)) for s, h in p], close=True,
                               dxfattribs={'layer': '0', 'linetype': 'Continuous'})
        if doc:
            do(nen.dim_doc, oy, oy + b, ox, ox - 90 * k, x_a=ox, x_b=ox)
            do(nen.dim_ngang, ox + lo1, ox + hi1, oy, oy - 45 * k, y_a=oy, y_b=oy)
            do(nen.dim_ngang, ox + lo2, ox + hi2, oy + b, oy + b + 40 * k, y_a=oy + b, y_b=oy + b)
            if d1 != d2:
                nen.dim_ngang(ox + min(lo1, lo2), ox + max(hi1, hi2), oy + b, oy + b + 80 * k, y_a=oy + b, y_b=oy + b)
            nen.dim_ngang(ox, ox + day, oy + 0.55 * b, oy + 0.55 * b + 30 * k, y_a=oy + 0.55 * b, y_b=oy + 0.55 * b,
                          vi_tri_chu=(ox + 30 * k, oy + 0.55 * b + 30 * k))
        else:
            do(nen.dim_ngang, ox, ox + b, oy, oy - 45 * k, y_a=oy, y_b=oy)
            do(nen.dim_doc, oy + lo1, oy + hi1, ox, ox - 45 * k, x_a=ox, x_b=ox)
            do(nen.dim_doc, oy + lo2, oy + hi2, ox + b, ox + b + 45 * k, x_a=ox + b, x_b=ox + b)
            if d1 == d2 == 1:
                nen.dim_ngang(ox + day, ox + b - day, oy + day, oy + day + 37 * k, y_a=oy + day, y_b=oy + day)
            nen.dim_doc(oy, oy + day, ox + b / 2, ox + b / 2 + 40 * k, x_a=ox + b / 2, x_b=ox + b / 2,
                        vi_tri_chu=(ox + b / 2 + 55 * k, oy + 13 * k))

    hi_y = max([l for l, d in ((ny1, hy1), (ny2, hy2)) if d > 0] + [day])
    hi_x = max([l for l, d in ((nx1, hx1), (nx2, hx2)) if d > 0] + [day])
    chieu(-150 * k - hi_y, g["ys0"], True, ny, ny1, hy1, ny2, hy2)
    chieu(g["xs0"], -170 * k - hi_x, False, nx, nx1, hx1, nx2, hx2)
