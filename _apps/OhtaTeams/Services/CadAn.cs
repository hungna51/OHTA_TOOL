using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.Win32;
using OhtaTool.Plugin.Core;

namespace TeamsTool.Services
{
    /// <summary>
    /// CAD riêng để xuất đơn không cần người mở bản vẽ: tự khởi động một ZWCAD 2026 RIÊNG (thu nhỏ, KHÔNG ẩn hẳn — CAD vô hình nhận mất file người dùng mở) (không có thì AutoCAD 2027)
    /// với script /b — không dùng COM, vì COM của ZWCAD luôn bám vào CAD người dùng đang mở (DLL cũ, hiện trên màn hình).
    /// Script: nạp CSVTOOL → OHTA_XUAT_DON_TEP (mở &lt;đơn&gt;-s.dxf chỉ đọc, chạy OHTA_XUAT_DON) → CAD đóng bản vẽ đó (không lưu) khi ai\xuat_don.json có "xong"
    /// và chỉ thoát khi không còn bản vẽ nào của người dùng; không bao giờ bị kill.
    /// shortcut: mỗi đơn mở một CAD mới (~20 giây khởi động); nhiều đơn liên tục thì đổi sang CAD chờ việc qua thư mục hàng đợi.
    /// Ranh giới với phần còn lại là đường dẫn + JSON, để sau thay bằng chương trình khác (Rust) dễ.
    /// </summary>
    public static class CadAn
    {
        public const int GiayToiDa = 600;
        private static readonly SemaphoreSlim Mot = new SemaphoreSlim(1, 1);

        [DllImport("user32.dll")] private static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);

        /// <summary>Kết quả đọc từ ai\xuat_don.json (null khi lệnh chưa chạy tới bước ghi).</summary>
        public sealed class KetQua
        {
            public bool Xong, ThanhCong;
            public string Csv, FileA, Pdf, TrangThai = "";
            public int SoTam;
            public List<string> Loi = new List<string>(), CanhBao = new List<string>();
        }

        public static KetQua Doc(string fJson)
        {
            try
            {
                string s;
                using (var f = new FileStream(fJson, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete))
                using (var r = new StreamReader(f)) s = r.ReadToEnd();
                if (!(JsonLite.Parse(s) is JsonObject o)) return null;
                List<string> Ds(string k) => (o.Get(k) as List<object> ?? new List<object>()).OfType<string>().ToList();
                return new KetQua
                {
                    Xong = o.Get("xong") as bool? == true, ThanhCong = o.Get("thanh_cong") as bool? == true,
                    Csv = o.GetString("csv"), FileA = o.GetString("file_a"), Pdf = o.GetString("pdf"), TrangThai = o.GetString("trang_thai") ?? "",
                    SoTam = int.TryParse(o.Get("so_tam")?.ToString(), out int n) ? n : 0,   // JsonLite giữ số dạng JsonNumber (chuỗi gốc)
                    Loi = Ds("loi"), CanhBao = Ds("canh_bao"),
                };
            }
            catch (Exception) { return null; }   // chưa có / đang ghi dở: đọc lại lần sau
        }

        private static void HienCad(Process p)
        {
            try { p.Refresh(); if (!p.HasExited && p.MainWindowHandle != IntPtr.Zero) ShowWindow(p.MainWindowHandle, 9); } catch (Exception) { }   // 9 = SW_RESTORE
        }

        /// <summary>Chuỗi LISP: \ → /, bỏ " (đường dẫn Windows không chứa ").</summary>
        private static string Lisp(string s) => "\"" + s.Replace('\\', '/').Replace("\"", "") + "\"";

        /// <summary>exe CAD: ZWCAD trước, rồi AutoCAD. Lấy từ đăng ký COM (LocalServer32 "…\ZWCAD.exe /Automation", máy này không có App Paths), dự phòng thư mục cài mặc định.</summary>
        private static (string Exe, string Loai) TimCad()
        {
            foreach (var (progId, macDinh, loai) in new[] { ("ZWCAD.Application", @"C:\Program Files\ZWSOFT\ZWCAD 2026\ZWCAD.exe", "ZwCAD"), ("AutoCAD.Application", @"C:\Program Files\Autodesk\AutoCAD 2027\acad.exe", "AutoCAD") })
            {
                string f = null;
                try
                {
                    using (RegistryKey k = Registry.ClassesRoot.OpenSubKey(progId + @"\CLSID"))
                    using (RegistryKey s = k?.GetValue("") is string clsid ? Registry.ClassesRoot.OpenSubKey(@"CLSID\" + clsid + @"\LocalServer32") : null)
                        f = ExeTuLenh(s?.GetValue("") as string);
                }
                catch (Exception) { }
                if (f != null && File.Exists(f)) return (f, loai);
                if (File.Exists(macDinh)) return (macDinh, loai);
            }
            throw new InvalidOperationException("Máy chưa cài ZWCAD 2026 / AutoCAD 2027.");
        }

        /// <summary>"C:\…\ZWCAD.exe /Automation" hoặc "\"C:\…\acad.exe\" /Automation" → đường dẫn exe.</summary>
        public static string ExeTuLenh(string lenh)
        {
            if (string.IsNullOrWhiteSpace(lenh)) return null;
            lenh = lenh.Trim();
            if (lenh.StartsWith("\"")) { int j = lenh.IndexOf('"', 1); return j > 0 ? lenh.Substring(1, j - 1) : null; }
            int i = lenh.IndexOf(".exe", StringComparison.OrdinalIgnoreCase);
            return i > 0 ? lenh.Substring(0, i + 4) : lenh;
        }

        /// <summary>
        /// Script /b: mỗi dòng như gõ trên dòng lệnh; dòng trống = Enter (công ty đã lưu). OHTATOOL (in PDF) thường đã được
        /// OHTA_Loader nạp lúc mở CAD; nạp lại cũng chỉ báo trên dòng lệnh.
        /// Dòng tệp / công ty trong script chỉ để chạy tay; khi OhtaTeams mở CAD, giá trị thật đi qua biến môi trường BienTep / BienCongTy.
        /// </summary>
        /// <summary>Tên biến môi trường OHTA_XUAT_DON_TEP đọc (giống hằng trong CsvCommands).</summary>
        public const string BienTep = "OHTA_XUAT_DON_TEP", BienCongTy = "OHTA_XUAT_DON_CONG_TY";

        public static string Script(string fileS, string congTy, string dllOhta, string dllCsv) =>
            "FILEDIA 0\n"
            + "(command \"_.NETLOAD\" " + Lisp(dllOhta) + ")\n"
            + "(command \"_.NETLOAD\" " + Lisp(dllCsv) + ")\n"
            + "OHTA_XUAT_DON_TEP\n" + fileS + "\n" + (congTy ?? "").Replace("\n", " ").Trim() + "\n";

        /// <summary>
        /// Xuất đơn từ &lt;đơn&gt;-s.dxf: CSV có giá, file A, PDF (lệnh OHTA_XUAT_DON). Mỗi lúc chỉ 1 đơn.
        /// congTy: tên công ty cho tính giá; rỗng = công ty đã lưu của đơn.
        /// </summary>
        public static async Task<KetQua> XuatDon(string fileS, string congTy, string goc, Action<string> bao, CancellationToken huy)
        {
            if (!File.Exists(fileS)) throw new FileNotFoundException("Chưa có " + Path.GetFileName(fileS) + " — vẽ DXF trước.", fileS);
            string fJson = Path.Combine(Path.GetDirectoryName(fileS), "ai", "xuat_don.json");
            await Mot.WaitAsync(huy);
            string scr = Path.Combine(Path.GetTempPath(), "ohta_xuat_don_" + Guid.NewGuid().ToString("N") + ".scr");
            Process p = null;
            try
            {
                var (exe, loai) = TimCad();
                string dll = Path.Combine(goc, "07_CSV", "bin", loai, "CSVTOOL.dll");
                if (!File.Exists(dll)) throw new FileNotFoundException("Chưa build CSVTOOL.dll (" + dll + ").", dll);
                File.WriteAllText(scr, Script(fileS, congTy, Path.Combine(goc, "_system", "bin", loai, "OHTATOOL.dll"), dll), new UTF8Encoding(false));
                DateTime truoc = File.Exists(fJson) ? File.GetLastWriteTimeUtc(fJson) : DateTime.MinValue;
                bao("Đang mở " + (loai == "ZwCAD" ? "ZWCAD" : "AutoCAD") + " riêng (thu nhỏ trên thanh tác vụ)…");
                // KHÔNG ẩn hẳn (27/11): CAD vô hình vẫn nhận file người dùng bấm đúp / CAD người dùng mở sau → người dùng không thấy gì.
                // Thu nhỏ một lần lúc cửa sổ hiện; người dùng bấm mở ra thì để yên.
                var psi = new ProcessStartInfo(exe, "/nologo /b \"" + scr + "\"") { UseShellExecute = false, WindowStyle = ProcessWindowStyle.Minimized };
                // CAD đọc script theo mã trang ANSI (CP932): chữ Nhật / Việt trong dòng script hỏng (田坂鋼業 → 逕ｰ蝮…).
                // Truyền nguyên văn qua biến môi trường; OHTA_XUAT_DON_TEP ưu tiên biến này hơn dòng script.
                psi.EnvironmentVariables[BienTep] = fileS;
                psi.EnvironmentVariables[BienCongTy] = (congTy ?? "").Replace("\n", " ").Trim();
                p = Process.Start(psi);
                KetQua kq = null;
                bool daBao = false, daThuNho = Environment.GetEnvironmentVariable("OHTA_CAD_HIEN") == "1";   // =1: để cửa sổ CAD như thường khi gỡ lỗi
                var dongHo = Stopwatch.StartNew();
                while (dongHo.Elapsed.TotalSeconds < GiayToiDa)
                {
                    await Task.Delay(1000, huy);
                    try { p.Refresh(); if (!daThuNho && p.MainWindowHandle != IntPtr.Zero) { ShowWindow(p.MainWindowHandle, 7); daThuNho = true; } } catch (Exception) { }   // 7 = SW_SHOWMINNOACTIVE
                    if (File.Exists(fJson) && File.GetLastWriteTimeUtc(fJson) > truoc)
                    {
                        if (!daBao) { bao("CAD đang quét, tạo file A, in PDF…"); daBao = true; }
                        kq = Doc(fJson);
                        if (kq?.Xong == true) break;
                    }
                    if (p.HasExited) { kq = File.Exists(fJson) && File.GetLastWriteTimeUtc(fJson) > truoc ? Doc(fJson) : null; break; }
                }
                if (kq?.Xong != true)
                {
                    HienCad(p);
                    throw new TimeoutException((p.HasExited ? "CAD đã tắt trước khi xuất xong" : "CAD chưa xuất xong sau " + GiayToiDa / 60 + " phút (cửa sổ CAD đã mở ra để xem)")
                        + (kq != null ? " (" + kq.TrangThai + ")" : "") + ". Mở " + Path.GetFileName(fileS) + " trên CAD, gõ OHTA_XUAT_DON xem dòng lệnh báo gì.");
                }
                // CAD tự thoát khi chỉ còn bản vẽ nó mở; còn bản vẽ của người dùng thì nó ở lại — không bao giờ kill (mất bản vẽ người dùng)
                if (!p.WaitForExit(30000)) { HienCad(p); bao("CAD còn bản vẽ khác đang mở nên chưa thoát — để nguyên, đã hiện cửa sổ."); }
                return kq;
            }
            finally
            {
                try { File.Delete(scr); } catch (Exception) { }
                Mot.Release();
            }
        }
    }
}
