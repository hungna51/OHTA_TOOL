using System;
using System.Collections.Generic;
using System.IO;
using System.IO.Compression;
using System.Linq;
using OhtaTool.Plugin.Core;

namespace TeamsTool.Core
{
    /// <summary>Một câu hỏi xác nhận đã hỏi người dùng khi làm đơn (Q1, Q2…) — chi_tiet.json "hoi_dap".</summary>
    public sealed class HoiDap
    {
        public string Ma = "", Tam = "", CauHoi = "", DeXuat = "", TraLoi = "";
    }

    /// <summary>
    /// Tin trả lời vào chuỗi đơn (--gui-chuoi-don không có --chu-tep): ghép tệp mẫu _apps\OhtaTeams\data\mau_tin_don.txt
    /// với dữ liệu đơn, và đóng gói &lt;mã&gt;.zip để đính kèm.
    /// </summary>
    public static class TinChuoiDon
    {
        public static readonly string[] O = { "{nhan_ai}", "{ma}", "{sua_tay}", "{can_check}", "{hoi_dap}" };

        /// <summary>Dùng khi thiếu tệp mẫu — giống bản gốc của mau_tin_don.txt.</summary>
        public const string MauMacDinh = "{nhan_ai}\nĐơn {ma} đã triển khai xong, nhờ anh check.\nVẽ DXF trải phẳng + gom {ma}-s.dxf{sua_tay}.\nNhờ check kỹ: {can_check}\n{hoi_dap}\n";

        /// <summary>Thay ô trống trong mẫu; dòng có ô trống mà giá trị rỗng thì bỏ cả dòng ({sua_tay} rỗng thì giữ dòng).</summary>
        public static string Ghep(string mau, string ma, string nhanAi, bool suaTay, ChiTiet ct)
        {
            var gt = new Dictionary<string, string>
            {
                ["{nhan_ai}"] = string.IsNullOrWhiteSpace(nhanAi) ? "" : "[AI-" + nhanAi.Trim() + "]",
                ["{ma}"] = ma ?? "",
                ["{sua_tay}"] = suaTay ? " (người đã sửa tay -s.dxf)" : "",
                ["{can_check}"] = CanCheck(ct),
                ["{hoi_dap}"] = KhoiHoiDap(ct),
            };
            var ra = new List<string>();
            foreach (string dong in (mau ?? "").Replace("\r", "").Split('\n'))
            {
                if (O.Any(o => o != "{sua_tay}" && dong.Contains(o) && gt[o].Length == 0)) continue;
                string d = dong;
                foreach (var kv in gt) d = d.Replace(kv.Key, kv.Value);
                ra.Add(d.TrimEnd());
            }
            return string.Join("\n", ra).Trim();
        }

        /// <summary>Ô can_check AI ghi; trống thì ghép từ các tấm có ô không chắc.</summary>
        public static string CanCheck(ChiTiet ct)
        {
            if (ct == null) return "";
            if (!string.IsNullOrWhiteSpace(ct.CanCheck)) return ct.CanCheck.Trim();
            return string.Join("; ", ct.Tam.Where(t => t.KhongChac.Count > 0).Select(t => t.Ten + " (" + string.Join(", ", t.KhongChac.OrderBy(s => s)) + ")"));
        }

        /// <summary>"Đã xác nhận:" (hoi_dap có trả lời) + "Cần hỏi khách:" (nghi_van còn mở); khối trống thì bỏ.</summary>
        public static string KhoiHoiDap(ChiTiet ct)
        {
            if (ct == null) return "";
            var k = new List<string>();
            var da = ct.HoiDap.Where(h => h.TraLoi.Trim().Length > 0).ToList();
            if (da.Count > 0)
            {
                k.Add("Đã xác nhận:");
                k.AddRange(da.Select(h => h.Ma + (h.Tam.Length > 0 ? " (" + h.Tam + ")" : "") + ". " + h.CauHoi.Trim() + " → " + h.TraLoi.Trim()));
            }
            var mo = ct.NghiVan.Where(v => v.ConMo).ToList();
            if (mo.Count > 0)
            {
                k.Add("Cần hỏi khách:");
                k.AddRange(mo.Select(v => "- " + (v.Tam.Length > 0 ? v.Tam + ": " : "") + v.NoiDung.Trim()));
            }
            return string.Join("\n", k);
        }

        /// <summary>Tệp vào zip: mọi tệp của thư mục đơn trừ ai\, bản "(2)" và zip cũ.</summary>
        public static List<string> TepDongGoi(string tm) =>
            Directory.GetFiles(tm, "*", SearchOption.AllDirectories)
                .Where(f =>
                {
                    string rel = f.Substring(tm.TrimEnd('\\', '/').Length + 1), ten = Path.GetFileName(f);
                    return !rel.StartsWith("ai" + Path.DirectorySeparatorChar, StringComparison.OrdinalIgnoreCase)
                        && !ten.EndsWith(".zip", StringComparison.OrdinalIgnoreCase) && !ten.Contains(" (");
                })
                .OrderBy(f => f, StringComparer.OrdinalIgnoreCase).ToList();

        /// <summary>Ghi &lt;tm&gt;\&lt;mã&gt;.zip (đè zip cũ); tên tệp không phải ASCII (番号) lưu UTF-8.</summary>
        public static string DongGoi(string tm, string ma)
        {
            tm = Path.GetFullPath(tm).TrimEnd('\\', '/');
            string ra = Path.Combine(tm, ma + ".zip"), tam = ra + ".tmp";
            List<string> tep = TepDongGoi(tm);
            if (tep.Count == 0) throw new InvalidOperationException("Thư mục đơn không có tệp nào để đóng gói.");
            if (File.Exists(tam)) File.Delete(tam);
            using (ZipArchive z = ZipFile.Open(tam, ZipArchiveMode.Create))
                foreach (string f in tep) z.CreateEntryFromFile(f, f.Substring(tm.Length + 1).Replace('\\', '/'), CompressionLevel.Optimal);
            if (File.Exists(ra)) File.Delete(ra);
            File.Move(tam, ra);
            return ra;
        }

        /// <summary>
        /// -s.dxf khác lần gom gần nhất (ai\gom_s.moc = st_mtime_ns gom_s.py ghi) → người đã sửa tay.
        /// Cùng luật tep_ra của gom_s.py: có -s.dxf mà không có mốc cũng tính là sửa tay.
        /// </summary>
        public static bool SDaSuaTay(string fileS, string fMoc)
        {
            if (!File.Exists(fileS)) return false;
            if (!File.Exists(fMoc)) return true;
            long ns = (File.GetLastWriteTimeUtc(fileS).Ticks - 621355968000000000L) * 100;
            return File.ReadAllText(fMoc).Trim() != ns.ToString();
        }

        public static JsonObject Ghi(HoiDap h)
        {
            var o = new JsonObject();
            o.Set("ma", h.Ma); o.Set("tam", h.Tam); o.Set("cau_hoi", h.CauHoi); o.Set("de_xuat", h.DeXuat); o.Set("tra_loi", h.TraLoi);
            return o;
        }

        public static HoiDap Doc(JsonObject x) => new HoiDap
        {
            Ma = x.Get("ma") as string ?? "", Tam = x.Get("tam") as string ?? "", CauHoi = x.Get("cau_hoi") as string ?? "",
            DeXuat = x.Get("de_xuat") as string ?? "", TraLoi = x.Get("tra_loi") as string ?? "",
        };
    }
}
