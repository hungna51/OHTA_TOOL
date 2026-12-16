"""Bộ kiểm hình học mẫu be_4canh theo bản người dùng sửa đơn 131852-1 (khay t3.2, 99.95°): python thu_be_4canh.py"""
import os
import sys

sys.path[:0] = [os.path.dirname(__file__), os.path.join(os.path.dirname(__file__), "thu_vien", "tam_be")]
import be_4canh as m

g = m.hinh_hoc({"nx1": 115.74, "nx": 620, "nx2": 115.74, "ny1": 115.74, "ny": 970, "ny2": 115.74, "dn": 2.06, "g": 99.95, "hy2": 1}, 3.2)
mp = g["mep"]
assert abs(mp["t1"] - mp["t0"] - 653.7) < 0.02 and abs(mp["l1"] - mp["l0"] - 1003.7) < 0.02
assert abs(g["a"]["b"] - 113.05) < 0.01
p = m.vien_diem(g)
assert abs(p[0][0] - 94.77) < 0.01 and p[0][1] == 0
goc = m.cac_goc(g)
bl, C = goc[3]
assert abs(C[0] - 114.31) < 0.01 and abs(C[1] - 114.31) < 0.01
for x, y in ((114.20, 112.40), (112.40, 114.19)):
    assert min(((q[0] - x) ** 2 + (q[1] - y) ** 2) ** 0.5 for q in bl) < 0.03, (x, y, bl)
g90 = m.hinh_hoc({"nx1": 70, "nx": 730, "nx2": 71, "ny1": 150, "ny": 549, "ny2": 50, "dn": 2.7, "hy2": 1, "lk": 0}, 3.0)
assert abs(g90["mep"]["b1"] - g90["mep"]["b0"] - 730) < 1e-9 and abs(g90["mep"]["l1"] - g90["mep"]["l0"] - (549 - 6)) < 1e-9
gvn = m.hinh_hoc({"nx1": 70, "nx": 730, "nx2": 71, "ny1": 150, "ny": 549, "ny2": 50, "dn": 2.7, "hy2": -1}, 3.0)
assert abs(gvn["mep"]["t1"] - gvn["mep"]["t0"] - 730) < 1e-9 and abs(gvn["mep"]["b1"] - gvn["mep"]["b0"] - 724) < 1e-9
assert abs(gvn["mep"]["l1"] - (gvn["cy"] + 549 / 2)) < 1e-9
# góc V/N theo bản người dùng sửa (Desktop	hu-vn.dxf 07/12/2026): khe 2r từ giao 2 đường bẻ tới góc khoét, bo R1
gk = m.hinh_hoc({"nx1": 50, "nx": 110, "nx2": 50, "ny1": 50, "ny": 110, "ny2": 50, "dn": 2.7, "hy2": -1}, 3.0)
tl, Ck = m.cac_goc(gk)[2]
assert max(abs(Ck[0] - 47.3), abs(Ck[1] - 151.9)) < 1e-9
for x, y in ((43.125, 154.6), (43.8322, 154.3071), (46.7697, 151.3697), (47.8303, 152.4303), (44.8929, 155.3678), (44.6, 156.0749)):
    assert min(((q[0] - x) ** 2 + (q[1] - y) ** 2) ** 0.5 for q in tl) < 1e-3, (x, y, tl)
assert all(abs(b[1][1] - (151.9 - 0.75)) < 1e-9 for b in m.duong_be_doan(gk)[:2])
assert m.phi_lo_thoat(3.2) == 2.5 and m.phi_lo_thoat(3.0) == 1.5
print("be_4canh: dat")
