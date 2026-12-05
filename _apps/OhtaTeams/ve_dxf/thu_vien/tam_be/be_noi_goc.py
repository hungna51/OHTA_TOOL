"""Mẫu biên dạng: tấm bẻ chữ C (U) cắt chéo một đầu ở mối nối góc với tấm bẻ khác (khối đầu ササラ, đơn 131674)."""

MO_TA = ("Tấm bẻ chữ C/U (2 đường bẻ song song trục X) có MỘT đầu cắt chéo để giáp tấm bẻ khác ở mối nối góc (khối đầu ササラ, "
         "đầu thanh cắt chéo). Nhập kích thước NGOÀI theo hình lắp: h_ngoai (bụng), canh (cánh), t_day, k (trừ mỗi bên đường bẻ, V25 t4.5 = 3.7), "
         "l_loi = dài cạnh ngoài ở góc LỒI (cánh đi qua đỉnh góc), l_lom = dài cạnh ngoài ở góc LÕM. "
         "Mẫu tự tính: góc lồi cắt tới MẶT TRONG cánh (l_loi − t·độ dốc, vd 150 → 148.36) để không cấn tấm kia; điểm cắt trải phẳng "
         "= kích thước ngoài − k tính từ mặt ngoài (lồi: t − k dưới đường bẻ, lõm: k ngoài đường bẻ); góc lõm có slit 4-SHT dài slit "
         "qua đường bẻ. Mép tự do ở x = 0, cánh góc lồi ở trên.")

THAM_SO = [("h_ngoai", "Chiều cao bụng ngoài-ngoài", "200"), ("canh", "Cánh ngoài", "50"),
           ("t_day", "Độ dày", "4.5"), ("k", "Trừ mỗi bên đường bẻ (V=25-3.7 → 3.7)", "3.7"),
           ("l_loi", "Dài cạnh ngoài ở góc lồi (theo hình lắp)", "150"),
           ("l_lom", "Dài cạnh ngoài ở góc lõm", "77.21"), ("slit", "Dài slit góc lõm", "7.5")]
VI_DU = {"x": 148.36, "y": 285.2,
         "tham_so": {"h_ngoai": 200, "canh": 50, "t_day": 4.5, "k": 3.7, "l_loi": 150, "l_lom": 77.21, "slit": 7.5}}


def hinh(h_ngoai, canh, t_day, k, l_loi, l_lom, slit=7.5):
    """→ {"vien": [đỉnh], "be": [(a, b)…], "slit": (a, b), "x", "y"}; gốc (0, 0) = mũi cánh góc lõm tại mép tự do."""
    f, w = canh - k, h_ngoai - 2 * k
    doc = (l_lom - l_loi) / h_ngoai
    x_loi = l_loi + doc * t_day
    y_be_tren, y_be_duoi = f + w, f
    y_loi = y_be_tren - (t_day - k)
    y_lom = y_be_tren - (h_ngoai - k)
    Y = 2 * f + w
    vien = [(0.0, 0.0), (l_lom, 0.0), (l_lom, y_lom), (x_loi, y_loi), (x_loi, Y), (0.0, Y)]
    be = [((0.0, y_be_duoi), (l_lom, y_be_duoi)), ((0.0, y_be_tren), (x_loi, y_be_tren))]
    return {"vien": vien, "be": be, "slit": ((l_lom, y_lom), (l_lom, y_lom + slit)), "x": max(x_loi, l_lom), "y": Y}


def _so(t, ten, mac_dinh):
    v = (t.get("tham_so") or {}).get(ten)
    return float(mac_dinh if v in (None, "") else v)


def ve(nen, t):
    g = hinh(_so(t, "h_ngoai", 200), _so(t, "canh", 50), _so(t, "t_day", 4.5), _so(t, "k", 3.7),
             _so(t, "l_loi", 150), _so(t, "l_lom", 77.21), _so(t, "slit", 7.5))
    nen.vien(g["vien"])
    for a, b in g["be"]:
        nen.duong_be(a, b)
    nen.slit(*g["slit"])


_g = hinh(200, 50, 4.5, 3.7, 150, 77.21)
assert [tuple(round(v, 2) for v in p) for p in _g["vien"]] == [(0, 0), (77.21, 0), (77.21, 42.6), (148.36, 238.1), (148.36, 285.2), (0, 285.2)]
assert [tuple(round(v, 2) for v in p) for p in _g["slit"]] == [(77.21, 42.6), (77.21, 50.1)]
_g = hinh(200, 50, 4.5, 3.7, 150, 56.74)
assert round(_g["vien"][3][0], 2) == 147.9
