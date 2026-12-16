using System;
using System.Linq;
using GiaCongTool.Core;
using OhtaTool.Plugin.Core;

internal static class Program
{
    private static int _loi;

    private static void Kiem(bool dung, string ten)
    {
        Console.WriteLine((dung ? "PASS " : "FAIL ") + ten);
        if (!dung) _loi++;
    }

    private static int Main()
    {
        const string thuVien = "[{\"ten\": \"cuon\", \"nhom\": \"tam_cuon\", \"mo_ta\": \"m\", \"tep\": \"c.py\"," +
            " \"tham_so\": [[\"x\", \"Dai\", \"tự tính\"], [\"y\", \"Rong\", \"tự tính\"], [\"r\", \"Ban kinh\", \"tự tính\"], [\"m\", \"Mat\", \"0\"]]," +
            " \"vi_du\": {\"x\": 1580, \"y\": 300, \"be_x\": [70, 230], \"tham_so\": {\"r\": 250}}, \"anh\": null}]";
        var mau = MauVe.DocThuVien(thuVien).Single();
        Kiem(mau.ThamSo.Select(o => o.Ten).SequenceEqual(new[] { "x", "y", "r", "m", "be_x" }), "thu tu o tham so");
        Kiem(mau.ThamSo[0].GiaTri == "1580" && !mau.ThamSo[0].TrongThamSo, "x lay tu vi_du, nam ngoai tham_so");
        Kiem(mau.ThamSo[2].GiaTri == "250" && mau.ThamSo[2].TrongThamSo, "r lay tu vi_du.tham_so");
        Kiem(mau.ThamSo[3].GiaTri == "0", "m lay mac dinh so");
        Kiem(mau.ThamSo[4].LaDanhSach && mau.ThamSo[4].GiaTri == "[70, 230]", "be_x la danh sach gon");

        mau.ThamSo[1].GiaTri = "";
        mau.ThamSo[3].GiaTri = "1,5";
        mau.ThamSo[4].GiaTri = "60, 200";
        var fname = MauVe.DongFname("A-1", "SS400", "2.3", "2", "");
        Kiem(fname.SequenceEqual(new[] { "N=A-1", "M=SS400", "T=2.3", "Q=2" }), "F-name bo Z trong");
        var viec = (JsonObject)JsonLite.Parse(MauVe.TaoViec("mt.dxf", "ra", "tv", mau, "A-1", 2.3, fname, true));
        var tam = (JsonObject)((System.Collections.Generic.List<object>)viec.Get("tam"))[0];
        Kiem(tam.GetString("bien_dang") == "cuon" && !tam.ContainsKey("y"), "o trong bi bo");
        Kiem(((JsonObject)tam.Get("tham_so")).Get("m").ToString() == "1.5", "dau phay thap phan");
        Kiem(((System.Collections.Generic.List<object>)tam.Get("be_x")).Count == 2, "danh sach khong ngoac");
        Kiem(viec.Get("chi_hinh") is bool b && b, "chi_hinh");

        var kq = MauVe.DocKetQua("{\"ket_qua\": [{\"bango\": \"A-1\", \"tep\": \"a.dxf\", \"loi\": null, \"thieu_dim\": [\"X\"], \"canh_bao\": []}]}");
        Kiem(kq.Tep == "a.dxf" && kq.Loi == null && kq.CanhBao.Single() == "X", "doc ket qua");
        Kiem(MauVe.DocKetQua("{}").Loi != null, "ket qua rong bao loi");

        mau.ThamSo[3].GiaTri = "abc";
        try { MauVe.TaoViec("", "", "", mau, "A", 1, fname, false); Kiem(false, "o sai bao loi"); }
        catch (FormatException) { Kiem(true, "o sai bao loi"); }

        var cIn = new CuonThongSo { ToanPhan = true, R = 250, Goc = 360, T = 2.0, RTheoNgoai = false };
        Kiem(Math.Abs(MauVe.TinhChieuDaiCuon(cIn) - 2.0 * Math.PI * 251.0) < 0.01, "cuon toan phan R trong");
        var c1Out = new CuonThongSo { ToanPhan = false, R = 80, Goc = 180, T = 2.0, L1 = 200, L2 = 50, RTheoNgoai = true };
        Kiem(Math.Abs(MauVe.TinhChieuDaiCuon(c1Out) - (250.0 + Math.PI * 79.0)) < 0.01, "cuon 1 phan R ngoai");
        Kiem(MauVe.TaoDuongTrungHoaCuon(c1Out).Count > 10, "tao duong trung hoa cuon");

        var cat = MauVe.ParseCatalogFname(new[] { "M,Loai,Z,T_list", "SS400,SS,SS400,3.2 4.5", "SPHC,SS,SPC,1.6 2.3" });
        Kiem(cat.Count == 2 && cat[1].Z == "SPC" && cat[1].TList.SequenceEqual(new[] { "1.6", "2.3" }), "doc catalog fname");

        MauVe.KiemDieuKienCuon(new CuonThongSo { R = 100, T = 3.2, Y = 1600, RTheoNgoai = false }, out bool ok1);
        MauVe.KiemDieuKienCuon(new CuonThongSo { R = 120, T = 4.5, Y = 1000, RTheoNgoai = true }, out bool ok2);
        MauVe.KiemDieuKienCuon(new CuonThongSo { R = 350, T = 9.0, Y = 2200, RTheoNgoai = false }, out bool ok3);
        Kiem(ok1 && !ok2 && ok3, "dieu kien cuon may nho / may lon");
        var bParse = BangDieuKienCuon.ParseJson(BangDieuKienCuon.MacDinh().ToJson());
        Kiem(bParse.MayNho.Count == 5 && bParse.MayLonLMax == 2300, "luu doc dieu kien cuon");

        var vOk = new VatThongSo { A = 200, B = 100, T = 6.0, TThuc = 6.0, GocVat = 60.0 };
        Kiem(Math.Abs(vOk.TinhK() - 10.39) < 0.01, "vat tinh k=10.39");
        Kiem(VatQuyChuan.KiemDieuKien(vOk).Dat, "vat dat chuan VK-2000");

        var vGuro = new VatThongSo { A = 500, B = 200, T = 6.0, TThuc = 0, GocVat = 45.0, LaDonGuro = true };
        Kiem(Math.Abs(vGuro.TinhK() - 5.4) < 0.01, "vat guro t6 goc 45 dung t_thuc=5.4");

        var vFail = new VatThongSo { A = 2100, B = 80, T = 4.5, TThuc = 4.5, GocVat = 30.0 };
        var kqFail = VatQuyChuan.KiemDieuKien(vFail);
        Kiem(!kqFail.Dat && kqFail.Loi.Count == 4, "vat vuot nguong VK-2000 bao du 4 loi");

        vOk.BatTatCanh(0);
        Kiem(vOk.CoCanh(2) && vOk.CoCanh(0), "vat chon nhieu canh");
        vOk.BatTatCanh(2);
        vOk.BatTatCanh(0);
        Kiem(vOk.CanhChon.Count == 1 && vOk.CoCanh(0), "vat giu toi thieu 1 canh");

        vOk.DatDaGiac(new[] { new Diem2D(0, 0), new Diem2D(200, 0), new Diem2D(160, 120), new Diem2D(0, 120) });
        Kiem(VatThongSo.TinhDoanKegaki(vOk.LayDinhHienTai(), 0, 10, out var k1, out var k2) && Math.Abs(k1.Y - 10) < 0.01 && Math.Abs(k2.Y - 10) < 0.01, "kegaki da giac huong vao trong");

        Console.WriteLine(_loi == 0 ? "GiaCongTool.Tests: tat ca PASS" : "GiaCongTool.Tests: " + _loi + " FAIL");
        return _loi == 0 ? 0 : 1;
    }
}
