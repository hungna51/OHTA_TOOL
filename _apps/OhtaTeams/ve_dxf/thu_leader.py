"""Kiểm chỗ đặt leader đường kính lỗ (moi_truong.dat_leader) + cảnh báo góc ghi bằng leader. Chạy: python thu_leader.py"""
import math
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import moi_truong as mt

HOP = (0.0, 0.0, 400.0, 300.0)
VIEN = [((0, 0), (400, 0)), ((400, 0), (400, 300)), ((400, 300), (0, 300)), ((0, 300), (0, 0))]
LO = [(385.0, 285.0), (200.0, 150.0)]
tron = [(x, y, 5.0) for x, y in LO]


def dat(tams, doan):
    p0, p1, p2 = mt.dat_leader(tams, 5.0, 40.0, 14.0, doan, tron, HOP)
    assert any(math.isclose(math.dist(p0, c), 5.0) for c in tams), "mui ten phai cham mep lo"
    assert math.isclose(abs(p1[0] - p0[0]), abs(p1[1] - p0[1])), "doan xien 45 do"
    assert math.dist(p0, p1) <= 14.0 * 3 + 1e-6, "doan xien phai ngan"
    x2 = p1[0] + 40.0 * (p2[0] - p1[0])
    return p0, p1, (min(p1[0], x2), p1[1], max(p1[0], x2), p1[1] + 17)


p0, p1, h = dat(LO[:1], VIEN)
assert p1[0] < p0[0] and p1[1] < p0[1], "lo o goc tren phai: chu phai quay vao trong tam"
net = ((0, 170), (400, 170))
_, _, h = dat(LO[1:], VIEN + [net])
assert not mt.cat_hop(*net, h), "chu khong de net"
_, _, h2 = dat(LO[1:], VIEN + [net, ((h[0], h[1]), (h[2], h[1]))])
assert h2[2] <= h[0] or h2[0] >= h[2] or h2[3] <= h[1] or h2[1] >= h[3], "hai nhan khong chong nhau"

tep = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "data", "quy_chuan", "4_trien_khai", "moi_truong", "moi-truong-ve.dxf")
if os.path.exists(tep):
    nen = mt.NenVe(tep)
    nen.lo_tron(100, 100, 10)
    nen.leader_lo([(100.0, 100.0)], 5.0, "1-Ø10", HOP)
    assert not nen.goc_leader
    nen.leader([(0, 0), (20, 20), (21, 20)], "45%%D")
    assert nen.goc_leader == ["45°"]
    import ve
    nen = mt.NenVe(tep)
    for y in (0, 500):
        nen.khung_in(0, y, 200, y + 141)
        nen.fname(150, y + 80, ["N=132444-1-B"])
    assert ve.noi_khung(nen) and not ve.noi_khung(nen), "nhieu khung: moi khung bao het chu cua no"
    assert len(nen.msp.query('LWPOLYLINE[layer=="%s"]' % mt.LOP_KHUNG)) == 2
print("thu_leader: dat")
