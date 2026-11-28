using System;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.CompilerServices;
using OhtaTool.Plugin.Core;
using TeamsTool.Core;

namespace TeamsTool.Tests
{
    /// <summary>Test MocDon (cột đơn tự đổi theo mốc làm đơn). Chạy trước Main (ModuleInitializer), hỏng thì thoát mã 1.</summary>
    internal static class TestMocDon
    {
        private static int _hong;

        private static void Kiem(string ten, object duoc, object mongDoi)
        {
            bool dung = Equals(duoc, mongDoi);
            if (!dung) _hong++;
            Console.WriteLine("  {0} {1,-58} -> {2}{3}", dung ? "OK  " : "FAIL", ten, duoc ?? "null", dung ? "" : "   (mong doi " + (mongDoi ?? "null") + ")");
        }

        private static object Nguoi(string id, string ten)
        {
            var o = new JsonObject(); o.Set("LookupId", new JsonNumber(id)); o.Set("LookupValue", ten);
            return new List<object> { o };
        }

        private static DonTeams Don(string check, params string[] tt)
        {
            var d = new DonTeams { Id = "1", Check = check == null ? "" : "Quang" };
            if (check != null) d.Tho["Check1"] = Nguoi(check, "Quang");
            d.Tho["TrangThai"] = tt.Cast<object>().ToList();
            return d;
        }

        private static string Hien(List<KeyValuePair<CotList, object>> doi) =>
            string.Join(" | ", doi.Select(kv => kv.Key.Ten + "=" + (kv.Value is List<string> ds ? string.Join(",", ds) : kv.Value)));

        [ModuleInitializer]
        internal static void Chay()
        {
            var cots = new List<CotList>
            {
                new CotList { Ten = "NguoiTK", TieuDe = "Người triển khai", Loai = "personOrGroup" },
                new CotList { Ten = "Check1", TieuDe = "Người check 1", Loai = "personOrGroup" },
                new CotList { Ten = "TrangThai", TieuDe = "Trạng thái", Loai = "choice", ChonNhieu = true,
                              LuaChon = { "Chưa triển khai", "Câu hỏi - xác nhận", "Đang triển khai", "Đang check", "Đã nhập giá", "Đã hoàn thành", "STOP" } },
            };

            var (doi, bao) = MocDon.Tinh(cots, Don("7", "Đang triển khai", "Đã nhập giá"), MocDon.GuiCheck, "9", "Hùng");
            Kiem("gui check: ghi de nguoi + doi trang thai", Hien(doi), "Check1=9 | TrangThai=Đã nhập giá,Đang check");
            Kiem("gui check: bao cu -> moi", string.Join(" / ", bao), "Người check 1: Quang → Hùng / Trạng thái: Đang triển khai, Đã nhập giá → Đã nhập giá, Đang check");

            (doi, bao) = MocDon.Tinh(cots, Don(null, "Chưa triển khai", "Câu hỏi - xác nhận"), MocDon.BatDau, "5", "Lâm");
            Kiem("bat dau: dien nguoi trien khai + Dang trien khai", Hien(doi), "NguoiTK=5 | TrangThai=Câu hỏi - xác nhận,Đang triển khai");

            (doi, _) = MocDon.Tinh(cots, Don("9", "Đang check"), MocDon.GuiCheck, "9", "Hùng");
            Kiem("gui check: da dung thi khong doi", doi.Count, 0);

            (doi, bao) = MocDon.Tinh(cots, Don(null, "STOP"), MocDon.GuiCheck, null, null);
            Kiem("STOP: khong doi trang thai, khong tag thi khong doi nguoi", doi.Count + "|" + bao.Single(), "0|Trạng thái đang STOP — không đổi.");

            if (_hong > 0) { Console.WriteLine("TestMocDon: " + _hong + " ca hong."); Environment.Exit(1); }
        }
    }
}
