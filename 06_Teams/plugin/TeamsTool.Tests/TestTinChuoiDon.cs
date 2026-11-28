using System;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Runtime.CompilerServices;
using TeamsTool.Core;

namespace TeamsTool.Tests
{
    /// <summary>
    /// Test tin chuỗi đơn (TinChuoiDon). Chạy trước Main bằng ModuleInitializer để khỏi sửa Program.cs;
    /// có ca hỏng thì thoát mã 1 như Program.
    /// </summary>
    internal static class TestTinChuoiDon
    {
        private static int _hong;

        private static void Kiem(string ten, object duoc, object mongDoi)
        {
            bool dung = Equals(duoc, mongDoi);
            if (!dung) _hong++;
            Console.WriteLine("  {0} {1,-58} -> {2}{3}", dung ? "OK  " : "FAIL", ten, duoc ?? "null", dung ? "" : "   (mong doi " + (mongDoi ?? "null") + ")");
        }

        [ModuleInitializer]
        internal static void Chay()
        {
            var t = new TamAi { Ten = "131464-2" };
            t.KhongChac.Add("kich_thuoc");
            var ct = new ChiTiet { Tam = { t } };
            ct.HoiDap.Add(new HoiDap { Ma = "Q1", Tam = "131464-2", CauHoi = "Thân rộng 10 nằm giữa?", DeXuat = "giữa", TraLoi = "đúng" });
            ct.HoiDap.Add(new HoiDap { Ma = "Q2", CauHoi = "Chưa trả lời", TraLoi = "" });
            ct.NghiVan.Add(new VanDe { Tam = "131464-3", NoiDung = "Lỗ Ø8.6 hay Ø9?" });
            ct.NghiVan.Add(new VanDe { NoiDung = "đã xong", TrangThai = VanDe.Xong });

            string tin = TinChuoiDon.Ghep(TinChuoiDon.MauMacDinh, "131464", "Claude Opus 5.5(Trung bình)", true, ct);
            Kiem("tin: du dong + hoi dap", tin,
                "[AI-Claude Opus 5.5(Trung bình)]\nĐơn 131464 đã triển khai xong, nhờ anh check.\nVẽ DXF trải phẳng + gom 131464-s.dxf (người đã sửa tay -s.dxf).\n"
                + "Nhờ check kỹ: 131464-2 (kich_thuoc)\nĐã xác nhận:\nQ1 (131464-2). Thân rộng 10 nằm giữa? → đúng\nCần hỏi khách:\n- 131464-3: Lỗ Ø8.6 hay Ø9?");

            ct.CanCheck = "hình chữ T";
            Kiem("tin: can_check AI thang", TinChuoiDon.CanCheck(ct), "hình chữ T");
            Kiem("tin: o trong bo ca dong", TinChuoiDon.Ghep(TinChuoiDon.MauMacDinh, "9", "", false, new ChiTiet()),
                "Đơn 9 đã triển khai xong, nhờ anh check.\nVẽ DXF trải phẳng + gom 9-s.dxf.");

            var ct2 = PhongDocBanVe.Doc(PhongDocBanVe.Ghi(ct));
            Kiem("chi_tiet: giu hoi_dap + can_check", ct2.HoiDap.Count + "|" + ct2.HoiDap[0].TraLoi + "|" + ct2.HoiDap[0].Tam + "|" + ct2.CanCheck, "2|đúng|131464-2|hình chữ T");

            string tm = Path.Combine(Path.GetTempPath(), "ohta_test_zip_" + Guid.NewGuid().ToString("N"));
            try
            {
                Directory.CreateDirectory(Path.Combine(tm, "ai"));
                Directory.CreateDirectory(Path.Combine(tm, "data"));
                foreach (string f in new[] { "1-s.dxf", "1-番号.PDF", "1-s (2).dxf", "cu.zip", @"ai\chi_tiet.json", @"data\a.txt" }) File.WriteAllText(Path.Combine(tm, f), "x");
                string zip = TinChuoiDon.DongGoi(tm, "1");
                using (ZipArchive z = ZipFile.OpenRead(zip))
                    Kiem("zip: bo ai\\, (2), zip cu", string.Join(",", z.Entries.Select(e => e.FullName).OrderBy(s => s, StringComparer.Ordinal)), "1-s.dxf,1-番号.PDF,data/a.txt");

                string fS = Path.Combine(tm, "1-s.dxf"), fMoc = Path.Combine(tm, "ai", "gom_s.moc");
                Kiem("sua tay: khong moc = sua", TinChuoiDon.SDaSuaTay(fS, fMoc), true);
                File.WriteAllText(fMoc, ((File.GetLastWriteTimeUtc(fS).Ticks - 621355968000000000L) * 100).ToString());
                Kiem("sua tay: dung moc = chua sua", TinChuoiDon.SDaSuaTay(fS, fMoc), false);
            }
            finally { try { Directory.Delete(tm, true); } catch (IOException) { } }

            if (_hong > 0) { Console.WriteLine("TestTinChuoiDon: " + _hong + " ca hong."); Environment.Exit(1); }
        }
    }
}
