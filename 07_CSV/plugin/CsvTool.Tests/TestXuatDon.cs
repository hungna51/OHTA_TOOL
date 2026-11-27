using System;
using System.IO;
using CsvTool.Core;

namespace CsvTool.Tests
{
    internal static partial class Program
    {
        private static void TestXuatDon()
        {
            Console.WriteLine("[XuatDon]");
            string f = @"C:\don\131464-A.dxf";
            Kiem("Ten2", XuatDon.Ten2(f), @"C:\don\131464-A (2).dxf");
            Kiem("TepRa_ChuaCo_GhiThang", XuatDon.TepRa(f, 0, _ => false, _ => 5), f);
            Kiem("TepRa_MocKhop_GhiDe", XuatDon.TepRa(f, 5, _ => true, _ => 5), f);
            Kiem("TepRa_SuaTay_Ghi2", XuatDon.TepRa(f, 5, _ => true, _ => 9), @"C:\don\131464-A (2).dxf");
            Kiem("TepRa_CoTuTruoc_ChuaGhiLanNao_Ghi2", XuatDon.TepRa(f, 0, _ => true, _ => 9), @"C:\don\131464-A (2).dxf");

            string tm = Path.Combine(Path.GetTempPath(), "csv_xuatdon_" + Guid.NewGuid().ToString("N"));
            string fk = XuatDon.DuongKetQua(tm);
            Kiem("Doc_ChuaCo_Null", XuatDon.Doc(fk) == null, true);
            var k = new KetQuaXuatDon { Xong = true, SoTam = 3, Pdf = @"C:\don\131464.pdf", MocA = 638000000000000000 };
            k.Loi.Add("Tấm 1: lỗi");
            XuatDon.Ghi(fk, k);
            KetQuaXuatDon d = XuatDon.Doc(fk);
            Kiem("GhiDoc_GiuTruong", d.Xong + "|" + d.SoTam + "|" + d.Pdf + "|" + d.MocA + "|" + d.Loi[0], "True|3|C:\\don\\131464.pdf|638000000000000000|Tấm 1: lỗi");
            Kiem("Ghi_TenTruongSnakeCase", File.ReadAllText(fk).Contains("\"thanh_cong\":false"), true);
            File.WriteAllText(fk, "{hong");
            Kiem("Doc_Hong_Null", XuatDon.Doc(fk) == null, true);
            Directory.Delete(tm, true);

            Kiem("Txt_KieuText_Doi", ChuFileA.DoiSangTxt("Text", "", "A-12"), true);
            Kiem("Txt_FontGothic_Doi", ChuFileA.DoiSangTxt("KHAC", "msgothic.ttc", "SLIT"), true);
            Kiem("Txt_FontRieng_Giu", ChuFileA.DoiSangTxt("KHAC", "romans.shx", "SLIT"), false);
            Kiem("Txt_ChuNhat_Giu", ChuFileA.DoiSangTxt("Text", "", "ケガキ"), false);
            Kiem("Txt_MtextMaFont_Giu", ChuFileA.DoiSangTxt("Standard", "", "{\\fArial|b0;AB}"), false);
        }
    }
}
