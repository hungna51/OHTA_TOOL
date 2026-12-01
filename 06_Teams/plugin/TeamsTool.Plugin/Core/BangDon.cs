using System;
using System.Collections.Generic;
using System.Linq;

namespace TeamsTool.Core
{
    public static class BangDon
    {
        public static string MauDong(DonTeams d, DateTime homNay)
        {
            if (d.DaXong) return null;
            if (d.Han != null && d.Han.Value.Date < homNay.Date) return "hong";
            string tt = PhanTichTeams.BoDau(d.TrangThai);
            if (tt.Contains("cau hoi")) return "do";
            if (tt.Contains("dang check")) return "vang";
            if (tt.Contains("dang trien khai")) return "xanh";
            return null;
        }

        private static readonly Dictionary<string, (string Nen, string Chu)> MauTT = new Dictionary<string, (string, string)>
        {
            ["chua trien khai"] = ("#C9C9C9", "#2B2B2B"),
            ["dang trien khai"] = ("#74B9F2", "#1B1B1B"),
            ["cau hoi - xac nhan"] = ("#F0908E", "#1B1B1B"),
            ["dang check"] = ("#E2C18A", "#1B1B1B"),
            ["dang sua"] = ("#A8262E", "#FFFFFF"),
            ["lien lac"] = ("#12C9A8", "#1B1B1B"),
            ["da hoan thanh"] = ("#8EE38A", "#1B1B1B"),
            ["da nhap gia"] = ("#8A3B88", "#FFFFFF"),
            ["du lieu sua doi"] = ("#7C8DF2", "#1B1B1B"),
            ["stop"] = ("#B1262B", "#FFFFFF"),
        };

        public static (string Nen, string Chu)? MauTrangThai(string giaTri) =>
            MauTT.TryGetValue(PhanTichTeams.BoDau(giaTri ?? ""), out var m) ? m : ((string, string)?)null;

        public static int MauNhan(string giaTri, int soMau)
        {
            int h = 17;
            foreach (char ch in giaTri ?? "") h = unchecked(h * 31 + ch);
            return (h & int.MaxValue) % soMau;
        }

        private static readonly string[] ThuTuView =
            { "title", "nguoi trien khai", "nguoi check 1", "加工", "trang thai", "han hoan thanh", "切断スタート", "納期", "担当者", "loai don", "phan loai", "cong ty", "注意" };

        public static List<string> CotMacDinh(List<CotList> cots, List<DonTeams> don, int toiDa = 13)
        {
            var coGiaTri = new HashSet<string>(don.SelectMany(d => d.TatCa.Select(kv => kv.Key)));
            var kq = new List<CotList>();
            foreach (string k in ThuTuView)
            {
                CotList c = cots.FirstOrDefault(x => !kq.Contains(x) && (x.Ten == "Title" ? k == "title" : PhanTichTeams.BoDau(x.TieuDe).Contains(k)));
                if (c != null) kq.Add(c);
            }
            kq.AddRange(cots.Where(c => !kq.Contains(c) && coGiaTri.Contains(c.TieuDe)));
            return kq.Take(toiDa).Select(c => c.Ten).ToList();
        }

        public static List<IGrouping<DateTime?, DonTeams>> NhomTheoHan(IEnumerable<DonTeams> don) =>
            don.GroupBy(d => d.Han?.Date).OrderBy(g => g.Key ?? DateTime.MinValue).ToList();

        public const string PhanNhat = "OHTA COMPANY", PhanViet = "OFT BY OHTA";

        /// shortcut: Graph không trả cấu hình phần của form Lists — chia theo tên cột; xưởng đổi cách chia thì sửa ở đây.
        public static string PhanForm(CotList c) =>
            c.Ten == "Title" || (c.TieuDe ?? "").Any(ch => (ch >= '\u3040' && ch <= '\u30FF') || (ch >= '\u4E00' && ch <= '\u9FFF')) ? PhanNhat : PhanViet;

        public static bool KhopTim(DonTeams d, string tuKhoa)
        {
            string[] tu = PhanTichTeams.BoDau(tuKhoa ?? "").Split(new[] { ' ', '\t' }, StringSplitOptions.RemoveEmptyEntries);
            if (tu.Length == 0) return true;
            string chu = PhanTichTeams.BoDau(d.Title + "\n" + string.Join("\n", d.TatCa.Select(kv => kv.Value)));
            return tu.All(chu.Contains);
        }

        public static List<string> DoiCho(List<string> cot, string tu, string den)
        {
            int a = cot.IndexOf(tu), b = cot.IndexOf(den);
            if (a < 0 || b < 0 || a == b) return null;
            var kq = new List<string>(cot);
            kq.RemoveAt(a);
            kq.Insert(b, tu);
            return kq;
        }

        public static List<string> TachNhan(string giaTri) =>
            (giaTri ?? "").Split(new[] { ", " }, StringSplitOptions.RemoveEmptyEntries).Select(x => x.Trim()).Where(x => x.Length > 0).ToList();

        public const string LocTatCa = "", LocQuaHan = "qua_han", LocCauHoi = "cau_hoi", LocDangCheck = "dang_check", LocDangTk = "dang_tk", LocKhac = "khac";

        public static string NhomNhanh(DonTeams d, DateTime homNay)
        {
            if (d == null || d.DaXong) return "xong";
            switch (MauDong(d, homNay))
            {
                case "hong": return LocQuaHan;
                case "do": return LocCauHoi;
                case "vang": return LocDangCheck;
                case "xanh": return LocDangTk;
                default: return LocKhac;
            }
        }

        public static bool KhopLocNhanh(DonTeams d, string maLoc, DateTime homNay) =>
            string.IsNullOrEmpty(maLoc) || NhomNhanh(d, homNay) == maLoc;

        public static string DauVanTayDanhSach(IEnumerable<DonTeams> ds)
        {
            if (ds == null) return "";
            return string.Join("\n", ds.Where(d => d != null).Select(d => string.Join("|",
                d.Id ?? "",
                d.ETag ?? "",
                d.CoTep ? "1" : "0",
                d.HoiThoaiMeta ?? "",
                d.Title ?? "",
                d.TrangThai ?? "",
                d.StatusJp ?? "",
                d.Han?.Ticks.ToString() ?? "",
                d.TrienKhai ?? "",
                d.Check ?? "")));
        }
    }
}
