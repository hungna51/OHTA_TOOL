"""Mẫu biên dạng: tấm bẻ 4 cạnh có khe góc (khay / nắp hộp hở) — chốt với người dùng 07/12/2026, đơn 131563-1.

Hình trải tính từ KÍCH THƯỚC NGOÀI 3D (tiết diện X và Y) trừ denta của dao V trong bảng TV (không dùng hình trải của khách trừ khi
denta khách khớp một dao V của mình). Quy tắc vẽ đầy đủ: QUY_CHUAN_VE.md mục "Tấm bẻ".
  - 4 đường bẻ DASHED (0-KAKOU), mỗi đường nhãn V(90°) đỏ (bẻ lên) hoặc N(90°) xanh lá (bẻ xuống), tâm chữ = trung điểm đường bẻ,
    đường dọc xoay chữ theo đường, cao chữ theo cạnh lớn tấm (moi_truong.cao_fname). KHÔNG ghi tên dao V / denta lên bản vẽ.
  - 6 dim theo đường bẻ (mép → đường bẻ → đường bẻ → mép, mỗi hướng 3 dim) tô đỏ, thêm vào dim cũ.
  - Hình chiếu theo góc thứ ba: mặt cắt Y (hình Z / U / L) BÊN TRÁI hình trải, mặt cắt X (hình U) BÊN DƯỚI hình trải; dim ngoài của
    đáy và từng chân tô đỏ, dim độ dày ở giữa đáy, KHÔNG có chữ tên view. Dim không được va vào nhau.
Mẫu tự vẽ đủ dim (TU_DIM): ve.py chỉ thêm F-name + Khung_IN; lỗ / ケガキ chưa vẽ, thêm tay hoặc dùng .py riêng của tấm.
"""
import moi_truong as mt

MO_TA = ("Tấm bẻ 4 cạnh có khe góc (khay, nắp, hộp hở): nhập kích thước NGOÀI 3D mỗi hướng (chân / đáy / chân) + denta dao V; "
         "hình trải = tổng ngoài − 4 × denta, 4 đường bẻ có nhãn V(90°) đỏ / N(90°) xanh, 6 dim theo đường bẻ đỏ, "
         "hình chiếu Z bên trái + U bên dưới (dim ngoài đỏ + độ dày). Cánh dưới rộng bằng đáy, cánh trên thụt mỗi bên một khe, "
         "cánh trái / phải ngắn hơn đáy mỗi đầu một khe.")

THAM_SO = [("nx1", "X: chân ngoài bên trái (kích thước NGOÀI 3D)", None),
           ("nx", "X: đáy (ngoài, giữa hai chân)", None),
           ("nx2", "X: chân ngoài bên phải", None),
           ("ny1", "Y: chân dưới (ngoài)", None),
           ("ny", "Y: đáy (ngoài, giữa hai chân)", None),
           ("ny2", "Y: chân trên (ngoài)", None),
           ("dn", "Denta mỗi chỗ bẻ (bảng TV, dao V đầu tiên đủ Lmin); flat = tổng ngoài − 4 × denta mỗi hướng", None),
           ("khe", "Khe góc (mm)", "6"),
           ("hx1", "Chân trái: 1 = V (bẻ lên, đỏ), −1 = N (bẻ xuống, xanh lá)", "1"),
           ("hx2", "Chân phải: 1 = V, −1 = N", "1"),
           ("hy1", "Chân dưới: 1 = V, −1 = N", "1"),
           ("hy2", "Chân trên: 1 = V, −1 = N", "-1"),
           ("g", "Góc bẻ ° (ghi trong ngoặc sau V / N)", "90")]
VI_DU = {"x": 860.2, "y": 738.2, "tham_so": {"nx1": 70, "nx": 730, "nx2": 71, "ny1": 150, "ny": 549, "ny2": 50, "dn": 2.7}}

TU_DIM = True
DO, XANH_LA = 1, 3


def _h(ts, k, mac_dinh):
    v = ts.get(k)
    return 1 if (mac_dinh if v is None else float(v)) >= 0 else -1


def ve(nen, t):
    ts = t.get("tham_so") or {}
    nx1, nx, nx2 = (float(ts[k]) for k in ("nx1", "nx", "nx2"))
    ny1, ny, ny2 = (float(ts[k]) for k in ("ny1", "ny", "ny2"))
    dn = float(ts["dn"])
    khe = float(ts["khe"]) if ts.get("khe") is not None else 6.0
    goc = float(ts["g"]) if ts.get("g") is not None else 90.0
    hx1, hx2, hy1, hy2 = _h(ts, "hx1", 1), _h(ts, "hx2", 1), _h(ts, "hy1", 1), _h(ts, "hy2", -1)
    day = float(t.get("t_day") or ts.get("d") or 3.0)
    X, Y = nx1 + nx + nx2 - 4 * dn, ny1 + ny + ny2 - 4 * dn
    xs0, ys0 = nx1 - 2 * dn, ny1 - 2 * dn
    xs1, ys1 = xs0 + nx, ys0 + ny
    xb1, xb2, yb1, yb2 = xs0 + dn, xs1 - dn, ys0 + dn, ys1 - dn
    f0, f1, h1 = ys0 + khe, ys1 - khe, ny1 - khe
    k = nen.ti_le

    def do(f, *a, **kw):
        ov0 = nen.ov
        nen.ov = lambda them=None: dict(ov0(them), dimclrd=DO, dimclre=DO, dimclrt=DO)
        try:
            return f(*a, **kw)
        finally:
            nen.ov = ov0

    nen.vien([(xs0, 0), (xs1, 0), (xs1, h1), (xs1 - khe, h1), (xs1 - khe, f0), (X, f0), (X, f1), (xs1 - khe, f1),
              (xs1 - khe, Y), (xs0 + khe, Y), (xs0 + khe, f1), (0, f1), (0, f0), (xs0 + khe, f0), (xs0 + khe, h1), (xs0, h1)])
    for v in (xb1, xb2):
        nen.duong_be((v, f0), (v, f1))
    for v in (yb1, yb2):
        nen.duong_be((xs0 + khe, v), (xs1 - khe, v))

    cao = mt.cao_fname(max(X, Y))
    for (x, y, rot, h) in ((xb1, (f0 + f1) / 2, 90, hx1), (xb2, (f0 + f1) / 2, 90, hx2),
                           ((xs0 + xs1) / 2, yb1, 0, hy1), ((xs0 + xs1) / 2, yb2, 0, hy2)):
        nen.msp.add_text(('V' if h > 0 else 'N') + '(%g°)' % goc,
                         dxfattribs={'layer': mt.LOP_DIM, 'style': nen.kieu_chu, 'height': cao, 'color': DO if h > 0 else XANH_LA,
                                     'insert': (x, y), 'align_point': (x, y), 'halign': 1, 'valign': 2, 'rotation': rot})

    nen.dim_ngang(0, X, f1, Y + 70 * k, lop='1-XY')
    nen.dim_doc(0, Y, xs1, X + 80 * k, lop='1-XY', x_a=xs1, x_b=xs1 - khe)
    nen.dim_ngang(0, xs0 + khe, f1, Y + 30 * k, y_a=f1, y_b=Y)
    nen.dim_ngang(xs0 + khe, xs1 - khe, Y, Y + 30 * k)
    nen.dim_ngang(xs1 - khe, X, Y, Y + 30 * k, y_a=Y, y_b=f1)
    nen.dim_ngang(0, xs0, f0, -55 * k, y_a=f0, y_b=0)
    nen.dim_ngang(xs0, xs1, 0, -55 * k)
    nen.dim_ngang(xs1, X, 0, -55 * k, y_a=0, y_b=f0)
    nen.dim_doc(0, f0, xs0, -60 * k, x_a=xs0, x_b=0)
    nen.dim_doc(f0, f1, 0, -30 * k, x_a=0, x_b=0)
    nen.dim_doc(f1, Y, 0, -30 * k, x_a=0, x_b=xs0 + khe)

    do(nen.dim_doc, 0, yb1, xs0, -100 * k, x_a=xs0, x_b=xs0 + khe)
    do(nen.dim_doc, yb1, yb2, xs0 + khe, -100 * k, x_a=xs0 + khe, x_b=xs0 + khe)
    do(nen.dim_doc, yb2, Y, xs0 + khe, -100 * k, x_a=xs0 + khe, x_b=xs0 + khe)
    do(nen.dim_ngang, 0, xb1, f0, -125 * k, y_a=f0, y_b=f0)
    do(nen.dim_ngang, xb1, xb2, f0, -125 * k)
    do(nen.dim_ngang, xb2, X, f0, -125 * k, y_a=f0, y_b=f0)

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
    chieu(-150 * k - hi_y, ys0, True, ny, ny1, hy1, ny2, hy2)
    chieu(xs0, -170 * k - hi_x, False, nx, nx1, hx1, nx2, hx2)
