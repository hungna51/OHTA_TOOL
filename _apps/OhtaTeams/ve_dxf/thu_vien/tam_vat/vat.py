"""Mẫu biên dạng: tấm gia công vát (Kaisaki - 開先), hỗ trợ chữ nhật và đa giác."""
import math

MO_TA = "Tấm gia công vát mép (開先): vẽ biên dạng đa giác/chữ nhật, đường khắc 3-KEGAKI vào trong k = t·tan(x) trên các cạnh chọn, mặt cắt vát và chú thích mặt."

THAM_SO = [
    ("x", "Chiều dài A (mm)", "200"),
    ("y", "Chiều rộng B (mm)", "100"),
    ("goc", "Góc vát x (°)", "60"),
    ("t_thuc", "Độ dày tính k (mm)", "6.0"),
    ("k", "Khoảng khắc k (mm)", "10.39"),
    ("canh_chon", "Danh sách chỉ số cạnh vát", "[2]"),
    ("mat_truoc", "Mặt trước (1) / sau (0)", "1"),
    ("khac_kegaki", "Khắc 3-KEGAKI (1/0)", "1"),
]

VI_DU = {
    "x": 200,
    "y": 100,
    "tham_so": {
        "goc": 60,
        "t_thuc": 6.0,
        "k": 10.39,
        "canh_chon": [2],
        "mat_truoc": 1,
        "khac_kegaki": 1,
    },
}


def _dien_tich_co_dau(pts):
    s = 0.0
    n = len(pts)
    for i in range(n):
        x1, y1 = pts[i]
        x2, y2 = pts[(i + 1) % n]
        s += x1 * y2 - x2 * y1
    return 0.5 * s


def ve(nen, t):
    a = float(t.get("x", 200))
    b = float(t.get("y", 100))
    ts = t.get("tham_so") or {}
    goc = float(ts.get("goc", 60))
    t_thuc = float(ts.get("t_thuc", t.get("t_day", 6.0)))
    k = float(ts.get("k", round(t_thuc * math.tan(math.radians(goc)), 2)))
    mat_truoc = int(float(ts.get("mat_truoc", 1))) != 0
    khac = int(float(ts.get("khac_kegaki", 1 if mat_truoc else 0))) != 0

    raw_dinh = ts.get("dinh")
    if isinstance(raw_dinh, list) and len(raw_dinh) >= 3:
        pts = [(float(p[0]), float(p[1])) for p in raw_dinh]
    else:
        pts = [(0.0, 0.0), (a, 0.0), (a, b), (0.0, b)]

    xs = [p[0] for p in pts]
    ys = [p[1] for p in pts]
    min_x, max_x = min(xs), max(xs)
    min_y, max_y = min(ys), max(ys)
    w = max_x - min_x
    h = max_y - min_y

    nen.vien(pts)

    canh_chon = ts.get("canh_chon")
    if not isinstance(canh_chon, list):
        canh_chon = [2]
    canh_set = {int(i) for i in canh_chon}

    if khac and k > 0:
        ccw = _dien_tich_co_dau(pts) >= 0
        n = len(pts)
        for idx in sorted(canh_set):
            if idx < 0 or idx >= n:
                continue
            p1 = pts[idx]
            p2 = pts[(idx + 1) % n]
            dx = p2[0] - p1[0]
            dy = p2[1] - p1[1]
            L = math.hypot(dx, dy)
            if L < 1e-6:
                continue
            nx = (-dy / L) if ccw else (dy / L)
            ny = (dx / L) if ccw else (-dx / L)
            nen.duong_lop("3-KEGAKI", (p1[0] + nx * k, p1[1] + ny * k), (p2[0] + nx * k, p2[1] + ny * k))

    h_chu = nen.cao_chu()
    mat_txt = "オモテ面" if mat_truoc else "ウラ面"
    nen.chu((min_x + max_x) * 0.5, (min_y + max_y) * 0.5, f"{mat_txt}  開先 {goc:g}°", cao=h_chu)

    sx = max_x + max(60.0, w * 0.25)
    sy = min_y
    w_mc = max(40.0, k + 25.0)
    nen.vien([(sx, sy), (sx + w_mc, sy), (sx + w_mc, sy + t_thuc), (sx + k, sy + t_thuc), (sx, sy)])
    nen.dim_ngang(sx, sx + k, sy + t_thuc, sy + t_thuc + 18)
    nen.dim_doc(sy, sy + t_thuc, sx + w_mc, sx + w_mc + 18)
    nen.chu(sx, sy - h_chu * 1.8, f"断面 {goc:g}° (k={k:g})", cao=h_chu * 0.9)
