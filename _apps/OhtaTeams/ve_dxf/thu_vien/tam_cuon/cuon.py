"""Mẫu biên dạng: cuộn (lốc tròn / cung) — theo lisp CN (lispcuonv2.2(fix)(CN).LSP) + bản người dùng sửa 131663 (03/12).

Hai khối: HÌNH TRẢI (chữ nhật 0-KAKOU + dim 1-XY dài phía trên, rộng bên trái, lệch R/4) và HÌNH CHIẾU (mặt cắt trên
layer "0": vòng / cung trong + ngoài, đường trung hoà màu đỏ; dim 1-SUNPOU 外<> / 内<> / độ dày / độ dài cung; オモテ面).
Hình chiếu xếp NGAY TRÊN hình trải, tâm ngang trùng tâm hình trải, cách R/10 (moi_truong.ve_khoi_tren đo hộp bao thật).
Cuốn kín 360°: đường trung hoà chỉ vẽ NỬA vòng 0°–180° và dim cung nửa vòng đó (người dùng không dim được cung cả vòng).
"""
import math

import moi_truong as mt

MO_TA = ("Cuộn / lốc (ống tròn, nửa ống, cung): hình trải chữ nhật X × Y (X = 2π × R trung hoà × góc / 360, R trung hoà = "
         "R trong + T thực / 2 (mặt In) hoặc R ngoài − T thực / 2 (mặt Out)) + mặt cắt cuộn phía trên (vòng trong / ngoài, "
         "trung hoà đỏ, dim 外 / 内 / độ dày / cung, オモテ面).")

THAM_SO = [("x", "Chiều dài trải phẳng theo hướng cuộn (đường trung hoà, T thực)", "tự tính"),
           ("y", "Chiều rộng", "tự tính"),
           ("r", "Bán kính khách cho: mặt In → R trong, mặt Out → R ngoài (trống: lấy từ dòng 'cuộn R… cung …°' của triển khai)", "tự tính"),
           ("g", "Góc cuộn ° (360 = cuốn kín; trống: lấy từ triển khai)", "tự tính"),
           ("m", "Mặt triển khai theo R: 0 = trong (In), 1 = ngoài (Out)", "0"),
           ("omote", "Mặt đẹp (オモテ面): 0 = trong (In), 1 = ngoài (Out)", "0"),
           ("l1", "Đoạn thẳng đầu trái trước cung (mm, 0 = không có)", "0"),
           ("l2", "Đoạn thẳng đầu phải sau cung (mm, 0 = không có)", "0")]
VI_DU = {"x": 1580, "y": 300, "tham_so": {"r": 250, "g": 360, "m": 0}}

TU_DIM = True
HE_SO_FNAME_CUON = 1.0
DAY_LECH = 3.1       # dim độ dày: đường dim dưới tâm 3.1 × DIMSCALE (bản người làm 131320: 68 / 21.87)
DAY_CHU_TREN = 1.4   # tâm chữ độ dày trên đường dim 1.4 × DIMSCALE (131320: 30.6 / 21.87); chữ trái cách mép ngoài 2 × mũi tên
CHU_OMOTE = "オモテ面"
KHE_OMOTE = 0.5      # hộp chữ オモテ面 (+ gạch chân) cách hộp chữ 内R… tối thiểu 0.5 × cao chữ
CAO_HOP_CHU = 1.2    # chiều cao hộp chữ MTEXT ≈ 1.2 × cao chữ (chữ Nhật)
GOC_OMOTE = 210.0  # mũi leader オモテ面: 8 giờ (12h = 90°, mỗi giờ 30° theo chiều kim đồng hồ). Bản người dùng 131663 đặt ở 180° (9 giờ).


def so_cuon(t):
    """→ (R khách cho, góc °, chiều dài trải theo đường trung hoà). Tham số r / g thắng; thiếu thì đọc dòng triển khai
    'cuộn R900 cung 360°: + 5668.06' (OhtaTeams_Rust unfold.rs ghi, đã dùng T thực)."""
    ts = t.get("tham_so") or {}
    r, g, dai, r_rust = ts.get("r"), ts.get("g"), None, None
    for s in t.get("ghi_chu") or []:
        i = str(s).find("cuộn R")
        if i < 0:
            continue
        p = str(s)[i + 6:].replace("°", " ").replace(":", " ").split()
        try:
            r_rust, dai = float(p[0]), float(p[4])
            r = r_rust if r is None else r
            g = float(p[2]) if g is None else g
        except (IndexError, ValueError):
            r_rust = dai = None
        break
    if r is None:
        raise ValueError("cuộn: thiếu bán kính — ghi tham số r (hoặc td_x dạng c360r900)")
    return float(r), float(g if g is not None else 360.0), dai, r_rust


assert so_cuon({"x": 5668.1, "ghi_chu": ["X: 0 + 0 | cuộn R900 cung 360°: + 5668.06 ⇒ 5668.1"]}) == (900.0, 360.0, 5668.06, 900.0)


def ve(nen, t):
    x, y = float(t["x"]), float(t["y"])
    r, g, dai, r_rust = so_cuon(t)
    ts = t.get("tham_so") or {}
    l1, l2 = (max(float(ts.get(k) or 0), 0.0) for k in ("l1", "l2"))
    x_cung = x - l1 - l2
    ngoai = str(t.get("mat") or "").strip().lower() in ("out", "o", "ngoai", "ngoài") or float(ts.get("m") or 0) == 1
    om_raw = ts.get("omote")
    omote_ngoai = ngoai if om_raw in (None, "") else float(om_raw) == 1
    if r_rust is not None:   # dòng Rust: dai = 2π(R_rust ± T thực/2)·g/360 (Rust mới: − khi Out; Rust cũ: luôn +) → |…| = T thực/2
        nua_t = abs(dai * 360.0 / (2.0 * math.pi * g) - r_rust)
        r_tb = r - nua_t if ngoai else r + nua_t
    else:                    # không có dòng Rust: X là chiều dài trải đúng
        r_tb = x_cung * 360.0 / (2.0 * math.pi * g)
        nua_t = r - r_tb if ngoai else r_tb - r
    T = float(t.get("t_day") or 0) or 2.0 * nua_t       # T danh nghĩa → R còn lại
    r_ngoai, r_trong = (r, r - T) if ngoai else (r + T, r)
    kin = g >= 359.99
    nen.ti_le_fname *= max(1.0, min(3.0, max(x, y) / 2500.0))
    nen.ti_le = (r / (18.75 if kin else 24.0)) / nen.dimscale0
    st = nen.doc.dimstyles.get(nen.kieu_dim) if nen.kieu_dim in nen.doc.dimstyles else None
    cao = (float(st.dxf.get("dimtxt", 0) or 0) if st is not None else 0.0) * nen.dimscale0 * nen.ti_le or nen.cao_chu

    # Khối hình trải
    nen.chu_nhat(0, 0, x, y)
    nen.dim_ngang(0, x, y, y + r / 4.0, lop=mt.LOP_XY)
    nen.dim_doc(0, y, 0, -r / 4.0, lop=mt.LOP_XY)
    thang = not kin and (l1 > 0 or l2 > 0)
    le = max(r * 0.15, 12.0)
    if thang:
        moc = [0.0] + ([l1] if l1 > 0 else []) + ([x - l2] if l2 > 0 else []) + [x]
        for a, b in zip(moc, moc[1:]):
            if b < x:
                nen.duong_be((b, 0), (b, y))
            nen.dim_ngang(a, b, 0, -le, y_a=0, y_b=0)
    _ve_lo(nen, t, x, y, le, thang)

    # cung đặt giữa phía trên (lisp xoay về 90°); có đoạn thẳng: cung 0°→g, l1 nối đầu g (sang trái), l2 nối đầu 0° (xuống)
    a0, a1 = (0.0, 360.0) if kin else ((0.0, g) if thang else (90.0 - g / 2.0, 90.0 + g / 2.0))

    def mat_cat(cx, cy):
        c = (cx, cy)
        cu = {e.dxf.handle for e in nen.msp}

        def P(rr, a):
            return (cx + rr * math.cos(math.radians(a)), cy + rr * math.sin(math.radians(a)))
        if kin:
            nen.tron_lop("0", cx, cy, 2 * r_trong)
            nen.tron_lop("0", cx, cy, 2 * r_ngoai)
            nen.cung_lop("0", c, r_tb, 0.0, 180.0, mau=1)
            cung_dim, goc_phi, goc_r, le_r = (0.0, 180.0), -45.0, 225.0, -0.4 * r_trong
            vt_phi = P(1.3 * r_ngoai, goc_phi)
        else:
            for rr in (r_trong, r_ngoai):
                nen.cung_lop("0", c, rr, a0, a1)
            mut = {}
            for a, l, s in ((a0, l2, -1.0), (a1, l1, 1.0)):
                tx, ty = -s * math.sin(math.radians(a)), s * math.cos(math.radians(a))
                dau = [P(rr, a) for rr in (r_trong, r_tb, r_ngoai)]
                cuoi = [(p[0] + l * tx, p[1] + l * ty) for p in dau]
                if l > 0:
                    nen.duong_lop("0", dau[0], cuoi[0])
                    nen.duong_lop("0", dau[2], cuoi[2])
                    nen.duong_lop("0", dau[1], cuoi[1], mau=1)
                nen.duong_lop("0", cuoi[0], cuoi[2])
                mut[a] = cuoi
            nen.cung_lop("0", c, r_tb, a0, a1, mau=1)
            cung_dim = (a0, a1)
            goc_phi = a0 + 5.0 * g / 6.0 if g <= 180 else 135.0
            goc_r, le_r = (a0 + g / 6.0 if g <= 180 else 45.0), -2.0 * r_trong / 3.0
            vt_phi = P(2.0 * r_ngoai / 3.0, goc_phi)
        d = nen.msp.add_diameter_dim(center=c, radius=r_ngoai, angle=goc_phi, location=vt_phi, text="外<>", dimstyle=nen.kieu_dim,
                                     override=nen.ov({"dimtmove": 1, "dimtix": 0}), dxfattribs={"layer": mt.LOP_DIM})
        d.render()
        d.dimension.dxf.actual_measurement = 2 * r_ngoai
        d_r = nen.dim_r(c, r_trong, goc=goc_r, le=le_r, chu="内<>")
        if kin:   # độ dày: chép dạng bản người làm 131320 (dim ngang 2 mép vòng ở 0°, mũi tên ngoài, chữ bên phải ngồi trên đường dim kéo dài)
            ds = nen.dimscale0 * nen.ti_le
            asz = (float(st.dxf.get("dimasz", 0) or 0) if st is not None else 0.0) * ds
            xa, xb, yd = cx + r_trong, cx + r_ngoai, cy - DAY_LECH * ds
            w = nen.rong_chu("%g" % T, cao)
            dd = nen.dim_ngang(xa, xb, cy, yd, vi_tri_chu=(xb + 2 * asz + w / 2.0, yd + DAY_CHU_TREN * ds))
            khoi = nen.doc.blocks.get(dd.dimension.dxf.geometry)
            tt = {"layer": mt.LOP_DIM, "color": 0}
            khoi.add_line((xa - asz, yd), (xa - 2 * asz, yd), dxfattribs=tt)       # đuôi mũi tên trái
            khoi.add_line((xb + asz, yd), (xb + 2 * asz + w, yd), dxfattribs=tt)   # đường dim kéo dài dưới chữ
            nen.duong_lop(mt.LOP_DIM, (xa, cy), (xb, cy))
        else:
            pi, po = mut[a0][0], mut[a0][2]
            nen.dim_xien(pi, po, (po[0], po[1] - r / 2.0))
            bx0, by0, bx1, by1 = mt.bao_tat_ca(nen, [e for e in nen.msp if e.dxf.handle not in cu and e.dxf.layer == "0"])
            for d_ in (nen.dim_ngang(bx0, bx1, by1, by1 + r / 2.0, chu="%.1f" % (bx1 - bx0)),
                       nen.dim_doc(by0, by1, bx1, bx1 + r / 2.0, chu="%.1f" % (by1 - by0))):
                d_.dimension.dxf.linetype = "Continuous"
        da = nen.msp.add_arc_dim_cra(center=c, radius=r_tb, start_angle=cung_dim[0], end_angle=cung_dim[1], distance=r / 4.0,
                                     dimstyle=nen.kieu_dim, override=nen.ov(), dxfattribs={"layer": mt.LOP_DIM})
        da.render()
        da.dimension.dxf.actual_measurement = r_tb * math.radians(cung_dim[1] - cung_dim[0])
        # オモテ面: mũi trên vòng trong (In) / ngoài (Out) ở GOC_OMOTE; cung không qua góc đó → a0 + g/4 như lisp
        goc = GOC_OMOTE if kin or a0 <= GOC_OMOTE <= a1 else a0 + g / 4.0
        mui = P(r_ngoai if omote_ngoai else r_trong, goc)
        sgn = 1.0 if omote_ngoai else -1.0
        u = (sgn * math.cos(math.radians(goc)), sgn * math.sin(math.radians(goc)))
        gay = (mui[0] + r * (0.221 * u[0] - 0.188 * u[1]), mui[1] + r * (0.221 * u[1] + 0.188 * u[0]))
        h = 1 if gay[0] <= cx else -1
        # Dạng LE (nen.leader, như nhãn lỗ): mũi → xiên tới gãy → gạch ngang dài bằng chữ (font thật) + lề, chữ ngồi trên gạch.
        # Hộp chữ không được chạm chữ 内R… : dời gãy (cả chữ + gạch) lên từng bước tới khi cách KHE_OMOTE × cao.
        rong = nen.rong_chu(CHU_OMOTE, cao) + 4 * nen.ti_le
        bao_r = mt.bao_tat_ca(nen, [e for e in d_r.dimension.virtual_entities() if e.dxftype() in ("MTEXT", "TEXT")])
        khe = KHE_OMOTE * cao

        def cham(gy):
            x0, x1 = sorted((gay[0], gay[0] + h * rong))
            return not (x1 + khe < bao_r[0] or x0 - khe > bao_r[2] or gy + 3 + cao * CAO_HOP_CHU + khe < bao_r[1] or gy - khe > bao_r[3])
        gy = gay[1]
        for _ in range(40):
            if not cham(gy):
                break
            gy += cao / 2.0
        _ve_leader_sach(nen, mui, (gay[0], gy), h, rong, CHU_OMOTE, cao)

    mt.ve_khoi_tren(nen, mat_cat, mt.bao_tat_ca(nen), r / 10.0, x / 2.0)


def _ve_lo(nen, t, x, y, le, xuong):
    """Lỗ tròn của tấm cuộn (t["lo"]): CIRCLE + dấu tâm, leader "n-Ød", dim vị trí từ đầu gần nhất (dưới) và chuỗi dọc (phải)."""
    xs, ys = set(), set()
    for g in t.get("lo") or []:
        d = float(g.get("d") or 0)
        pts = [(float(p["x"]), float(p["y"])) for p in g.get("vi_tri") or [] if p.get("x") is not None]
        if d <= 0 or not pts:
            continue
        for px, py in pts:
            nen.lo_tron(px, py, d)
            nen.dau_tam(px, py, d / 2.0 + 1.6)
            xs.add(round(px, 3))
            ys.add(round(py, 3))
        px, py = max(pts, key=lambda p: (p[1], -p[0]))
        h = 1 if px < x / 2.0 else -1
        nen.leader([(px + h * d * 0.35, py - d * 0.35), (px + h * 4 * le, py - 2.5 * le), (px + h * 4 * le + h, py - 2.5 * le)],
                   "%d-Ø%g" % (len(pts), d) if len(pts) > 1 else "Ø%g" % d)
    if not xs:
        return
    t["_mau_da_ve"] = ("lo",)
    yd = -(2.2 if xuong else 1.0) * le
    for px in sorted(xs):
        a = 0.0 if px <= x / 2.0 else x
        ya, yb = (0.0, min(ys)) if a == 0.0 else (min(ys), 0.0)
        nen.dim_ngang(min(a, px), max(a, px), 0, yd, y_a=ya, y_b=yb)
    moc = sorted({0.0, y} | ys)
    for a, b in zip(moc, moc[1:]):
        nen.dim_doc(a, b, x, x + le, x_a=x, x_b=x)


def _ve_leader_sach(nen, mui, gay, huong, rong, chu, cao):
    x0, y0 = gay
    nen.msp.add_mtext(chu, dxfattribs={
        "layer": mt.LOP_DIM, "style": nen.kieu_chu, "char_height": cao,
        "insert": (x0 + huong * 2.0, y0 + 3.0), "attachment_point": 7 if huong > 0 else 9,
    })
    ld = nen.msp.add_leader([mui, (x0, y0), (x0 + huong * rong, y0)],
                            dimstyle=nen.kieu_dim, override=nen.ov(), dxfattribs={"layer": mt.LOP_DIM})
    ld.dxf.annotation_type = 3
    ld.dxf.has_hookline = 0
