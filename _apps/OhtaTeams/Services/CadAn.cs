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
    /// CAD chạy ẩn để xuất đơn không cần người mở bản vẽ: tự khởi động một ZWCAD 2026 RIÊNG (không có thì AutoCAD 2027)
    /// với script /b — không dùng COM, vì COM của ZWCAD luôn bám vào CAD người dùng đang mở (DLL cũ, hiện trên màn hình).
    /// Script: nạp CSVTOOL → OHTA_XUAT_DON_TEP (mở &lt;đơn&gt;-s.dxf chỉ đọc, chạy OHTA_XUAT_DON) → CAD tự đóng bản vẽ
    /// không lưu và thoát khi ai\xuat_don.json có "xong".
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
                    SoTam = Convert.ToInt32(o.Get("so_tam") ?? 0), Loi = Ds("loi"), CanhBao = Ds("canh_bao"),
                };
            }
            catch (Exception) { return null; }   // chưa có / đang ghi dở: đọc lại lần sau
        }

        /// <summary>Chuỗi LISP: \ → /, bỏ " (đường dẫn Windows không chứa ").</summary>
        private static string Lisp(string s) => "\"" + s.Replace('\\', '/').Replace("\"", "") + "\"";

        /// <summary>exe CAD từ App Paths: ZWCAD trước, rồi AutoCAD. Trả (exe, thư mục bin của plugin).</summary>
        private static (string Exe, string Loai) TimCad()
        {
            foreach (var (exe, loai) in new[] { ("ZWCAD.exe", "ZwCAD"), ("acad.exe", "AutoCAD") })
                using (RegistryKey k = Registry.LocalMachine.OpenSubKey(@"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\" + exe))
                    if (k?.GetValue("") is string f && File.Exists(f.Trim('"'))) return (f.Trim('"'), loai);
            throw new InvalidOperationException("Máy chưa cài ZWCAD 2026 / AutoCAD 2027.");
        }

        /// <summary>
        /// Script /b: mỗi dòng như gõ trên dòng lệnh; dòng trống = Enter (công ty đã lưu). OHTATOOL (in PDF) thường đã được
        /// OHTA_Loader nạp lúc mở CAD; nạp lại cũng chỉ báo trên dòng lệnh.
        /// shortcut: script ghi UTF-8, đường dẫn đơn có chữ Nhật có thể hỏng; gặp thì đổi sang ghi theo mã trang của CAD.
        /// </summary>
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
                bao("Đang mở " + (loai == "ZwCAD" ? "ZWCAD" : "AutoCAD") + " riêng (chạy ẩn)…");
                p = Process.Start(new ProcessStartInfo(exe, "/nologo /b \"" + scr + "\"") { UseShellExecute = false, WindowStyle = ProcessWindowStyle.Hidden });
                KetQua kq = null;
                bool daBao = false;
                var dongHo = Stopwatch.StartNew();
                while (dongHo.Elapsed.TotalSeconds < GiayToiDa)
                {
                    await Task.Delay(1000, huy);
                    try { p.Refresh(); if (p.MainWindowHandle != IntPtr.Zero) ShowWindow(p.MainWindowHandle, 0); } catch (Exception) { }   // CAD tự hiện cửa sổ: ẩn lại
                    if (File.Exists(fJson) && File.GetLastWriteTimeUtc(fJson) > truoc)
                    {
                        if (!daBao) { bao("CAD đang quét, tạo file A, in PDF…"); daBao = true; }
                        kq = Doc(fJson);
                        if (kq?.Xong == true) break;
                    }
                    if (p.HasExited) { kq = File.Exists(fJson) && File.GetLastWriteTimeUtc(fJson) > truoc ? Doc(fJson) : null; break; }
                }
                if (kq?.Xong != true)
                    throw new TimeoutException((p.HasExited ? "CAD đã tắt trước khi xuất xong" : "CAD chưa xuất xong sau " + GiayToiDa / 60 + " phút")
                        + (kq != null ? " (" + kq.TrangThai + ")" : "") + ". Mở " + Path.GetFileName(fileS) + " trên CAD, gõ OHTA_XUAT_DON xem dòng lệnh báo gì.");
                if (!p.WaitForExit(30000)) bao("CAD chưa tự thoát, đóng hộ.");
                return kq;
            }
            finally
            {
                try { if (p != null && !p.HasExited) p.Kill(); } catch (Exception) { }
                try { File.Delete(scr); } catch (Exception) { }
                Mot.Release();
            }
        }
    }
}
