"""python -I test_tra_kho.py: khong can kho, khong can mang."""
import json
import os
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tra_kho  # noqa: E402

KHOA = "khoa-thu-123"
HOI = {"ket_luan": "Hỏi", "vuong": [{"ma": "GC-07", "muc": "Hỏi", "vi": "Lỗ gần đường bẻ", "bang_chung": "x"}],
       "chua_kiem": [], "luat_ai": [{"ma": "CK-04", "khi": "a", "thi": "b"}],
       "cua": [{"luat": [{"ma": "GC-07", "muc": "Hỏi", "vi": "Lỗ gần đường bẻ"}, {"ma": "KH-07", "muc": "Báo", "vi": "mới"}]}]}
NHANH = {"cong_cu": "kiem-tra", "hanh_dong": "nhanh", "tam": "T-1", "vat_lieu": "SUS304 2B"}


class TraKho(unittest.TestCase):
    def setUp(self):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        self.don = os.path.join(t.name, "Don 999901-2")
        self.plugin = os.path.join(t.name, "plugin")
        os.makedirs(self.don + "/ai")
        os.makedirs(self.plugin)
        self.cai(khoa_truy_cap=KHOA)
        for p in (mock.patch.object(tra_kho, "PLUGIN", self.plugin), mock.patch("builtins.print")):
            self.in_ra = p.start()
            self.addCleanup(p.stop)

    def cai(self, **k):
        tra_kho.ghi(self.plugin + "/settings.json", {"may_chu": "https://kho.invalid", "chung_chi": "c.crt", **k})

    def chay(self, cau, ra=None, loi=None):
        kq = subprocess.CompletedProcess([], 0, json.dumps(ra).encode(), b"")
        with mock.patch.object(tra_kho.subprocess, "run", return_value=kq, side_effect=loi) as run:
            lan = tra_kho.Lan("ohta-ve", self.don)
            for c in cau:
                lan.hoi(c)
            lan.xong()
        return run, tra_kho.doc(self.don + "/ai/tra_kho.json")

    def test_ghi_ho_so_va_khai_skill(self):
        run, so = self.chay([NHANH], {"result": HOI})
        vao = json.loads(run.call_args.kwargs["input"])
        self.assertEqual(vao["dau_vet"], {"ai": "skill", "skill": "ohta-ve"})
        self.assertNotIn("tam", vao)
        self.assertEqual((so["lan_tra"][0]["ket_qua"], so["lan_tra"][0]["luat"]), ("đã tra", ["GC-07", "KH-07"]))
        k = so["ket_luan"]
        self.assertEqual([(x["muc"], x["tam"], x["dau_vet"]["luat"]) for x in k], [("Hỏi", "T-1", ["GC-07"])])
        # Hoi lai: giu cau tra loi da co, khong nhan doi.
        k[0]["tra_loi"] = "Không rạch"
        tra_kho.ghi(self.don + "/ai/tra_kho.json", so)
        so = self.chay([NHANH], {"result": HOI})[1]
        self.assertEqual((len(so["lan_tra"]), len(so["ket_luan"]), so["ket_luan"][0]["tra_loi"]), (2, 1, "Không rạch"))

    def test_chi_kiem_tam_moi_thanh_ket_luan(self):
        be = {"cong_cu": "du-lieu", "hanh_dong": "be", "do_day": "4.5"}
        run, so = self.chay([be], {"result": HOI})
        self.assertEqual((json.loads(run.call_args.kwargs["input"])["do_day"], so["ket_luan"]), (4.5, []))
        so = self.chay([{"cong_cu": "du-lieu", "hanh_dong": "tim"}], {"result": {"muc": []}})[1]  # khong co `cua`
        self.assertEqual(so["lan_tra"][-1]["ket_qua"], "đã tra")
        # Cau chua tra loi: con khi lan sau chua du so, thay khi lan sau kiem du.
        for kl, con in (("Hỏi", 1), ("Chưa đủ số để kết luận", 1), ("Được", 0)):
            so = self.chay([NHANH], {"result": {**HOI, "ket_luan": kl, "cua": HOI["cua"] if kl == "Hỏi" else []}})[1]
            self.assertEqual(len(so["ket_luan"]), con, kl)

    def test_khong_tra_duoc_thi_khong_dung_don(self):
        run, so = self.chay([NHANH, NHANH], loi=subprocess.TimeoutExpired("x", 10))
        self.assertEqual((run.call_count, run.call_args.kwargs["timeout"]), (1, 10))
        self.assertEqual({x["ket_qua"] for x in so["lan_tra"]}, {"chưa tra được kho: kho không trả lời trong 10 giây"})
        self.assertNotIn("luat", so["lan_tra"][0])
        run, so = self.chay([NHANH, NHANH], {"error": "Không tới được máy chủ kho tại https://kho.invalid:1 (x)"})
        self.assertEqual(run.call_count, 1)
        self.assertNotIn("kho.invalid", so["lan_tra"][-1]["ket_qua"])
        for loi, ra in ((OSError(), None), (None, {"error": f"sai khóa {KHOA}"}), (None, "hỏng"), (None, {"result": 1}), (None, {"result": {"cua": "x"}})):
            kq = self.chay([NHANH], ra, loi)[1]["lan_tra"][-1]["ket_qua"]
            self.assertTrue(kq.startswith("chưa tra được kho: "), kq)
            self.assertNotIn(KHOA, kq)
        self.cai()
        run, so = self.chay([NHANH])
        self.assertIn("chưa có khóa", so["lan_tra"][-1]["ket_qua"])
        os.remove(self.plugin + "/settings.json")
        self.assertIn("chưa cài", self.chay([NHANH])[1]["lan_tra"][-1]["ket_qua"])
        self.assertEqual(run.call_count, 0)

    def test_khong_hoi_gia_khong_ghi_kho(self):
        for c in ({"cong_cu": "du-lieu", "hanh_dong": "xem", "bang": "gia_tam"},
                  {"cong_cu": "kiem-tra", "hanh_dong": "so", "so": [{"bang": "phan_loai_gia"}]},
                  {"cong_cu": "kiem-tra", "hanh_dong": "gia"}, {"cong_cu": "du-lieu", "hanh_dong": "them"},
                  {"cong_cu": "nap", "ma": "999901"}):
            self.assertEqual(self.chay([c])[0].call_count, 0, c)

    def test_kiem_gom_tam_giong_nhau(self):
        lo = [{"cach_duong_be": -1}, {"cach_duong_be": 8}, {"cach_duong_be": 0}]
        ct = {"tam": [{"ten": "a", "M": "SS400", "T": "6"}, {"ten": "b", "M": "SS400", "T": 6, "lo": lo[:1]},
                      {"ten": "c", "M": "SS400", "T": 6, "lo": lo}]}
        cau = tra_kho.cau_kiem(ct, "Khách A", {"c": "V32"}, "999901")
        self.assertEqual([(c["tam"], c.get("khuon"), c.get("cach"), c.get("chua_do")) for c in cau],
                         [("a, b", None, None, None), ("c", "V32", 0, True)])
        run, so = self.chay([cau[1]], {"result": {"ket_luan": "Được", "cua": []}})
        self.assertNotIn("chua_do", json.loads(run.call_args.kwargs["input"]))
        self.assertIn("cach_duong_be", so["lan_tra"][0]["chua_kiem"][0]["vi"])
        with self.assertRaises(SystemExit):
            tra_kho.cau_kiem(ct, "Khách A", {"d": "V32"}, "999901")

    def test_don_cu_cung_vat_lieu_do_day(self):
        ds = {"don": [{"id": i, "ma": m, "khach": "Khách A", "ngay_hoan_thanh": n, "loi": []}
                      for i, m, n in ((1, "999903", "02/01/2026"), (2, "999901-2", "01/01/2026"), (3, "999904", None))]}
        cu = {"don": [{"id": 1, "tam": [{"ten": "x", "vat_lieu": "ＳＳ400", "do_day": 6}, {"ten": "y", "vat_lieu": "SS400", "do_day": 9}]}]}
        kq = [subprocess.CompletedProcess([], 0, json.dumps({"result": {**r, "cua": []}}).encode(), b"") for r in (ds, cu)]
        lan = tra_kho.Lan("ohta-thamkhao", self.don)
        with mock.patch.object(tra_kho.subprocess, "run", side_effect=kq) as run:
            lan.don_cu("Khách A", {"tam": [{"ten": "a", "M": "SS400", "T": "6"}, {"ten": "b", "M": "SPHC", "T": 6}]})
        self.assertEqual(json.loads(run.call_args.kwargs["input"])["cac_id"], [1])
        a, b = (g["don_cu"] for g in lan.moi[-1]["goi_y"])
        self.assertEqual(([(d["don"], d["xong"], d["tam"]) for d in a], b), ([("999903", "02/01/2026", ["x"])], "không có"))

    def test_gom_ket_luan_vao_du_lieu(self):
        self.chay([NHANH], {"result": HOI})
        tep = self.plugin + "/du_lieu.json"
        tra_kho.ghi(tep, {"don": []})
        tra_kho.gom(tep, "An", [self.don, self.don])
        k = tra_kho.doc(tep)["ket_luan"]["999901-2"]
        self.assertEqual((len(k), k[0]["dau_vet"]["thay_mat"]), (1, "An"))


if __name__ == "__main__":
    unittest.main()
