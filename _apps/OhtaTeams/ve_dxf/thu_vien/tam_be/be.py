"""Mẫu biên dạng: bẻ / ấn một hướng (L, C, Z, nhiều đường bẻ song song).

Sau dim chung (ve_sau, người dùng chốt 09/12/2026, đơn 131905 — QUY_CHUAN_VE.md mục "Tấm bẻ"): nhãn V / N tâm chữ trên
từng đường bẻ, chuỗi dim đường bẻ đỏ (mép → bẻ → … → mép) bên trái / phía dưới, hình chiếu tiết diện bên TRÁI (bẻ theo Y)
hoặc phía DƯỚI (bẻ theo X): dim ĐỦ mọi cạnh ngoài (cả cạnh đối xứng) tô đỏ + dim T, chữ dim ngắn ra hẳn ngoài hình.
"""
import re

import moi_truong as mt

MO_TA = ("Bẻ hoặc ấn 1 lần theo MỘT hướng (L, C, Z, U, nhiều đường bẻ song song): hình chữ nhật X × Y, "
         "đường bẻ DASHED chạy hết bề rộng, nhãn V / N, dim đường bẻ đỏ, hình chiếu tiết diện dim đủ mọi cạnh (bẻ 90° cùng phía).")

THAM_SO = [("x", "Chiều dài trải phẳng (đường bẻ song song trục Y tính sẵn từ tiết diện)", "tự tính"),
           ("y", "Chiều rộng trải phẳng", "tự tính"),
           ("huong", "Hướng bẻ: N = bẻ xuống (xanh) / V = bẻ lên (đỏ); một chữ cho mọi đường bẻ hoặc từng đường theo thứ tự (vd NNVV)", "N"),
           ("dn", "Denta mỗi chỗ bẻ (trống = lấy từ dòng V= của F-name)", "")]
VI_DU = {"x": 300, "y": 120, "be_x": [70, 230]}

DO = 1
GIAN_CHU = 1.25


def ve(nen, t):
    x, y = t["x"], t["y"]
    nen.chu_nhat(0, 0, x, y)
    for v in t.get("be_x", []):
        nen.duong_be((v, 0), (v, y))
    for v in t.get("be_y", []):
        nen.duong_be((0, v), (x, v))
    nen.dim_be_rieng = bool(t.get("be_x") or t.get("be_y"))


def doan_ngoai(moc, dn):
    """Mốc trải phẳng (mép, đường bẻ…, mép) → kích thước NGOÀI từng đoạn = phẳng + dn × số đường bẻ kề (131905: 9.7 → 11.6, 101.2 → 105)."""
    n = len(moc) - 1
    return [moc[i + 1] - moc[i] + dn * ((i > 0) + (i < n - 1)) for i in range(n)]


def xoay(d, sg):
    return (-sg * d[1], sg * d[0])


def tiet_dien(L, k, sb0, T, sg):
    """Tiết diện bẻ 90° cùng phía, toạ độ (s dọc hình trải, h vuông góc); đáy = đoạn k nằm trên h = 0 từ s = sb0, chân đi về phía h·sg > 0.
    → (góc ngoài C[0..n], hướng từng đoạn d, pháp tuyến phía vật liệu nm, viền kín ngoài + trong)."""
    n = len(L)
    d = [None] * n
    d[k] = (1.0, 0.0)
    for i in range(k + 1, n):
        d[i] = xoay(d[i - 1], sg)
    for i in range(k - 1, -1, -1):
        d[i] = xoay(d[i + 1], -sg)
    C = [None] * (n + 1)
    C[k], C[k + 1] = (sb0, 0.0), (sb0 + L[k], 0.0)
    for i in range(k + 1, n):
        C[i + 1] = (C[i][0] + d[i][0] * L[i], C[i][1] + d[i][1] * L[i])
    for i in range(k - 1, -1, -1):
        C[i] = (C[i + 1][0] - d[i][0] * L[i], C[i + 1][1] - d[i][1] * L[i])
    nm = [xoay(v, sg) for v in d]
    trong = [(C[0][0] + T * nm[0][0], C[0][1] + T * nm[0][1])]
    trong += [(C[i][0] + T * (nm[i - 1][0] + nm[i][0]), C[i][1] + T * (nm[i - 1][1] + nm[i][1])) for i in range(1, n)]
    trong.append((C[n][0] + T * nm[n - 1][0], C[n][1] + T * nm[n - 1][1]))
    return C, d, nm, C + trong[::-1]


_C, _d, _nm, _v = tiet_dien([11.6, 105, 115, 105, 11.6], 2, 109, 2.3, -1)
assert [tuple(round(v, 3) for v in p) for p in _C] == [(120.6, -105), (109, -105), (109, 0), (224, 0), (224, -105), (212.4, -105)]
assert [round(v, 2) for v in doan_ngoai([0, 9.7, 110.9, 222.1, 323.3, 333], 1.9)] == [11.6, 105, 115, 105, 11.6] and len(_v) == 12


def cao_vn(nen, dai):
    """Nhãn V / N: 2.5 × chữ dim gốc (tấm dài không phóng theo ti_le — 131905 giữ 36 khi chữ dim 26)."""
    st = nen.doc.dimstyles.get(nen.kieu_dim) if nen.kieu_dim in nen.doc.dimstyles else None
    txt = float(st.dxf.get("dimtxt", 0) or 0) if st is not None else 0.0
    return mt.cao_vn(txt * nen.dimscale0 * min(1.0, nen.ti_le), dai)


def ve_sau(nen, t):
    bx, by = sorted(float(v) for v in t.get("be_x") or []), sorted(float(v) for v in t.get("be_y") or [])
    if not bx and not by:
        return []
    if bx and by:
        return ["mẫu 'be': bẻ cả hai hướng — chưa vẽ hình chiếu, nhãn V / N, dim đường bẻ; thêm tay hoặc dùng be_4canh"]
    X, Y = float(t["x"]), float(t["y"])
    doc = bool(by)
    be, L = (by, Y) if doc else (bx, X)
    ts = t.get("tham_so") or {}
    huong = str(ts.get("huong") or "N").strip().upper()
    huong = huong * len(be) if len(huong) == 1 else huong
    if len(huong) != len(be) or set(huong) - set("VN"):
        raise ValueError("mẫu 'be': tham số huong %r phải là V / N, một chữ hoặc đủ %d chữ" % (ts.get("huong"), len(be)))
    m = next((re.match(r"V=[\d.]+-([\d.]+)\(([\d.]+)", s) for s in t.get("fname") or [] if str(s).startswith("V=")), None)
    dn = float(ts.get("dn") or (m.group(1) if m else 0) or 0)
    goc = float(m.group(2)) if m else 90.0
    thieu = []

    for v, h in zip(be, huong):
        a, b = ((0.0, v), (X, v)) if doc else ((v, 0.0), (v, Y))
        nen.ky_hieu_be(a, b, h, goc, cao=cao_vn(nen, X if doc else Y))

    le, buoc = mt.khoang_dim_nen(X, Y, nen.ti_le)
    hop = mt.bao_tat_ca(nen)
    moc = [0.0] + be + [L]
    for i, (a, b) in enumerate(zip(moc, moc[1:])):
        if doc:
            xd = min(hop[0], 0.0) - le
            nen.dim_doc(a, b, 0.0, xd, mau=DO, vi_tri_chu=mt.chu_ngoai(i, len(moc) - 1, a, b, xd, 1, nen.ti_le))
        else:
            yd = min(hop[1], 0.0) - le
            nen.dim_ngang(a, b, 0.0, yd, mau=DO, vi_tri_chu=mt.chu_ngoai(i, len(moc) - 1, a, b, yd, 0, nen.ti_le))

    T = float(t.get("t_day") or 0)
    if not dn or T <= 0 or abs(goc - 90.0) > 0.01 or len(set(huong)) > 1:
        thieu.append("mẫu 'be': chưa vẽ hình chiếu (cần denta, T, bẻ 90° cùng một phía) — thêm tay")
        return thieu
    Ln = doan_ngoai(moc, dn)
    k = len(Ln) // 2
    sg = 1 if huong[0] == "V" else -1
    C, d, nm, vien = tiet_dien(Ln, k, (moc[k] + moc[k + 1]) / 2.0 - Ln[k] / 2.0, T, sg)
    off, ngan = 0.8 * buoc, mt.NGAN_DIM * nen.ti_le
    cuoi = k + 1 < len(Ln)
    ke = k + 1 if cuoi else k - 1

    def ve_mat_cat(ox, oy):
        P = (lambda q: (ox + q[1], oy + q[0])) if doc else (lambda q: (ox + q[0], oy + q[1]))
        nen.msp.add_lwpolyline([P(q) for q in vien], close=True, dxfattribs={"layer": "0", "linetype": "Continuous"})
        hs, hh = [q[0] for q in vien], [q[1] for q in vien]
        tam = P(((min(hs) + max(hs)) / 2.0, (min(hh) + max(hh)) / 2.0))

        def dim(p, q, ra, cach, mau):
            p, q = P(p), P(q)
            ra = (ra[1], ra[0]) if doc else ra
            ngang = abs(p[1] - q[1]) < 1e-6
            i = 0 if ngang else 1
            a, b = sorted((p[i], q[i]))
            chu = None
            if b - a < ngan:
                v = a - ngan * GIAN_CHU if abs(a - tam[i]) > abs(b - tam[i]) else b + ngan * GIAN_CHU
                chu = (v, p[1] + ra[1] * cach) if ngang else (p[0] + ra[0] * cach, v)
            if ngang:
                nen.dim_ngang(a, b, p[1], p[1] + ra[1] * cach, mau=mau, vi_tri_chu=chu)
            else:
                nen.dim_doc(a, b, p[0], p[0] + ra[0] * cach, mau=mau, vi_tri_chu=chu)

        for i in range(len(Ln)):
            dim(C[i], C[i + 1], (-nm[i][0], -nm[i][1]), off + (0.65 * buoc if i == ke else 0.0), DO)
        e = C[k + 1] if cuoi else C[k]
        ra = d[k] if cuoi else (-d[k][0], -d[k][1])
        p, q = P(e), P((e[0] + T * nm[k][0], e[1] + T * nm[k][1]))
        ra = (ra[1], ra[0]) if doc else ra
        ngoai = P((e[0], e[1] - ngan * GIAN_CHU * nm[k][1]))
        if doc:
            nen.dim_ngang(min(p[0], q[0]), max(p[0], q[0]), p[1], p[1] + ra[1] * off, vi_tri_chu=(ngoai[0], p[1] + ra[1] * off))
        else:
            nen.dim_doc(min(p[1], q[1]), max(p[1], q[1]), p[0], p[0] + ra[0] * off, vi_tri_chu=(p[0] + ra[0] * off, ngoai[1]))

    nx0, ny0, nx1, ny1 = mt.do_khoi(nen, ve_mat_cat)
    hop = mt.bao_tat_ca(nen)
    if doc:
        ve_mat_cat(hop[0] - buoc - nx1, 0.0)
    else:
        ve_mat_cat(0.0, hop[1] - buoc - ny1)
    return thieu
