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

        Console.WriteLine(_loi == 0 ? "GiaCongTool.Tests: tat ca PASS" : "GiaCongTool.Tests: " + _loi + " FAIL");
        return _loi == 0 ? 0 : 1;
    }
}
