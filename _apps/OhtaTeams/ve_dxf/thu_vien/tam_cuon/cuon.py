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
           ("m", "Mặt オモテ (mặt triển khai): 0 = trong (In), 1 = ngoài (Out)", "0")]
VI_DU = {"x": 1580, "y": 300, "tham_so": {"r": 250, "g": 360, "m": 0}}

TU_DIM = True        # mẫu tự vẽ đủ dim; ve.py chỉ thêm F-name + Khung_IN, không chạy / xuất <bango>.py (ma_tam chưa chép được ARC_DIMENSION, layer 0, オモテ面)
HE_SO_FNAME_CUON = 4  # người dùng chốt 03/12: F-name cuộn = cỡ bản vẽ thường (6/12/24 theo cạnh lớn) × 4 (x3 cũng được)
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
    ngoai = str(t.get("mat") or "").strip().lower() in ("out", "o", "ngoai", "ngoài") or float(ts.get("m") or 0) == 1
    if r_rust is not None:   # dòng Rust: dai = 2π(R_rust ± T thực/2)·g/360 (Rust mới: − khi Out; Rust cũ: luôn +) → |…| = T thực/2
        nua_t = abs(dai * 360.0 / (2.0 * math.pi * g) - r_rust)
        r_tb = r - nua_t if ngoai else r + nua_t
    else:                    # không có dòng Rust: X là chiều dài trải đúng
        r_tb = x * 360.0 / (2.0 * math.pi * g)
        nua_t = r - r_tb if ngoai else r_tb - r
    T = float(t.get("t_day") or 0) or 2.0 * nua_t       # T danh nghĩa → R còn lại
    r_ngoai, r_trong = (r, r - T) if ngoai else (r + T, r)
    kin = g >= 359.99
    nen.ti_le_fname *= HE_SO_FNAME_CUON   # F-name (cỡ, cách dòng, chỗ đặt, lề khung) = quy tắc thường × hệ số
    nen.ti_le = (r / (18.75 if kin else 24.0)) / nen.dimscale0   # DIMSCALE như lisp: R / 18.75 (toàn vòng), R / 24 (cung)
    st = nen.doc.dimstyles.get(nen.kieu_dim) if nen.kieu_dim in nen.doc.dimstyles else None
    cao = (float(st.dxf.get("dimtxt", 0) or 0) if st is not None else 0.0) * nen.dimscale0 * nen.ti_le or nen.cao_chu

    # Khối hình trải
    nen.chu_nhat(0, 0, x, y)
    nen.dim_ngang(0, x, y, y + r / 4.0, lop=mt.LOP_XY)
    nen.dim_doc(0, y, 0, -r / 4.0, lop=mt.LOP_XY)

    a0, a1 = (0.0, 360.0) if kin else (90.0 - g / 2.0, 90.0 + g / 2.0)   # cung đặt giữa phía trên (lisp xoay về 90°)

    def mat_cat(cx, cy):
        c = (cx, cy)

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
            for a in (a0, a1):
                nen.duong_lop("0", P(r_trong, a), P(r_ngoai, a))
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
            po = P(r_ngoai, a0)
            nen.dim_xien(P(r_trong, a0), po, (po[0], po[1] - r / 2.0))
        da = nen.msp.add_arc_dim_cra(center=c, radius=r_tb, start_angle=cung_dim[0], end_angle=cung_dim[1], distance=r / 4.0,
                                     dimstyle=nen.kieu_dim, override=nen.ov(), dxfattribs={"layer": mt.LOP_DIM})
        da.render()
        da.dimension.dxf.actual_measurement = r_tb * math.radians(cung_dim[1] - cung_dim[0])
        # オモテ面: mũi trên vòng trong (In) / ngoài (Out) ở GOC_OMOTE; cung không qua góc đó → a0 + g/4 như lisp
        goc = GOC_OMOTE if kin or a0 <= GOC_OMOTE <= a1 else a0 + g / 4.0
        mui = P(r_ngoai if ngoai else r_trong, goc)
        u = (-math.cos(math.radians(goc)), -math.sin(math.radians(goc)))       # hướng vào tâm
        gay = (mui[0] + r * (0.221 * u[0] - 0.188 * u[1]), mui[1] + r * (0.221 * u[1] + 0.188 * u[0]))   # tỉ lệ bản người dùng (R900: 199 / 169)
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
        nen.leader([mui, (gay[0], gy), (gay[0] + h, gy)], CHU_OMOTE, cao=cao)

    mt.ve_khoi_tren(nen, mat_cat, mt.bao_tat_ca(nen), r / 10.0, x / 2.0)
