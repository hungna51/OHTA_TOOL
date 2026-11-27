using System;
using System.Collections.Concurrent;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using OhtaTool.Plugin.Core;

namespace TeamsTool.Services
{
    /// <summary>
    /// CAD chạy ẩn để xuất đơn không cần người mở bản vẽ: mở ZWCAD 2026 riêng qua COM (không có thì AutoCAD 2027),
    /// giữ lại cho các đơn sau. Mỗi đơn: mở &lt;đơn&gt;-s.dxf → nạp OHTATOOL + CSVTOOL → lệnh OHTA_XUAT_DON →
    /// đợi ai\xuat_don.json có "xong" → đóng bản vẽ (không lưu).
    /// Ranh giới với phần còn lại là đường dẫn + JSON, để sau thay bằng chương trình khác (Rust) dễ.
    /// Mọi lời gọi COM chạy trên 1 luồng STA riêng: proxy COM gắn với luồng tạo ra nó.
    /// </summary>
    public static class CadAn
    {
        public const int GiayToiDa = 600;

        private static readonly BlockingCollection<Action> Hang = new BlockingCollection<Action>();
        private static Thread _luong;
        private static dynamic _app;
        private static string _loai;   // "ZwCAD" | "AutoCAD": thư mục bin của plugin
        private static readonly SemaphoreSlim Mot = new SemaphoreSlim(1, 1);

        private static Task<T> TrenLuongCad<T>(Func<T> f)
        {
            if (_luong == null)
            {
                _luong = new Thread(() => { foreach (Action a in Hang.GetConsumingEnumerable()) a(); }) { IsBackground = true, Name = "CadAn" };
                _luong.SetApartmentState(ApartmentState.STA);
                _luong.Start();
            }
            var tcs = new TaskCompletionSource<T>();
            Hang.Add(() => { try { tcs.SetResult(f()); } catch (Exception ex) { tcs.SetException(ex); } });
            return tcs.Task;
        }

        /// <summary>Kết quả đọc từ ai\xuat_don.json (null khi lệnh chưa chạy tới bước ghi).</summary>
        public sealed class KetQua
        {
            public bool Xong, ThanhCong;
            public string Csv, FileA, Pdf, TrangThai = "";
            public int SoTam;
            public System.Collections.Generic.List<string> Loi = new System.Collections.Generic.List<string>(), CanhBao = new System.Collections.Generic.List<string>();
        }

        public static KetQua Doc(string fJson)
        {
            try
            {
                string s;
                using (var f = new FileStream(fJson, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete))
                using (var r = new StreamReader(f)) s = r.ReadToEnd();
                if (!(JsonLite.Parse(s) is JsonObject o)) return null;
                System.Collections.Generic.List<string> Ds(string k) => (o.Get(k) as System.Collections.Generic.List<object> ?? new System.Collections.Generic.List<object>()).OfType<string>().ToList();
                return new KetQua
                {
                    Xong = o.Get("xong") as bool? == true, ThanhCong = o.Get("thanh_cong") as bool? == true,
                    Csv = o.GetString("csv"), FileA = o.GetString("file_a"), Pdf = o.GetString("pdf"), TrangThai = o.GetString("trang_thai") ?? "",
                    SoTam = Convert.ToInt32(o.Get("so_tam") ?? 0), Loi = Ds("loi"), CanhBao = Ds("canh_bao"),
                };
            }
            catch (Exception) { return null; }   // chưa có / đang ghi dở: đọc lại lần sau
        }

        /// <summary>Đuôi chuỗi LISP: \ → /, " bỏ (đường dẫn Windows không chứa ").</summary>
        private static string Lisp(string s) => "\"" + s.Replace('\\', '/').Replace("\"", "") + "\"";

        /// <summary>Mở (hoặc dùng lại) CAD ẩn. Chỉ ẩn khi chính mình vừa mở tiến trình mới — không bao giờ ẩn CAD người dùng đang làm.</summary>
        private static void MoCad()
        {
            if (_app != null)
            {
                try { _ = _app.Documents.Count; return; } catch (Exception) { _app = null; }   // người dùng đã tắt
            }
            foreach (var (progId, loai, tenTienTrinh) in new[] { ("ZWCAD.Application.2026", "ZwCAD", "ZWCAD"), ("ZWCAD.Application", "ZwCAD", "ZWCAD"), ("AutoCAD.Application.26", "AutoCAD", "acad"), ("AutoCAD.Application", "AutoCAD", "acad") })
            {
                Type t = Type.GetTypeFromProgID(progId);
                if (t == null) continue;
                var truoc = Process.GetProcessesByName(tenTienTrinh).Select(p => p.Id).ToList();
                dynamic app = Activator.CreateInstance(t);
                bool moi = Process.GetProcessesByName(tenTienTrinh).Any(p => !truoc.Contains(p.Id));
                if (moi) { try { app.Visible = false; } catch (Exception) { } }
                for (int i = 0; i < 120; i++)   // CAD vừa mở: đợi tới khi nhận lệnh COM
                {
                    try { _ = app.Documents.Count; break; } catch (Exception) { Thread.Sleep(1000); }
                }
                _app = app;
                _loai = loai;
                return;
            }
            throw new InvalidOperationException("Máy chưa cài ZWCAD 2026 / AutoCAD 2027 (không thấy COM ZWCAD.Application / AutoCAD.Application).");
        }

        /// <summary>
        /// Xuất đơn từ &lt;đơn&gt;-s.dxf: CSV có giá, file A, PDF (lệnh OHTA_XUAT_DON). Mỗi lúc chỉ 1 đơn.
        /// congTy: tên công ty cho tính giá; rỗng = công ty đã lưu của đơn.
        /// </summary>
        public static async Task<KetQua> XuatDon(string fileS, string congTy, string goc, Action<string> bao, CancellationToken huy)
        {
            if (!File.Exists(fileS)) throw new FileNotFoundException("Chưa có " + Path.GetFileName(fileS) + " — vẽ DXF trước.", fileS);
            string tm = Path.GetDirectoryName(fileS);
            string fJson = Path.Combine(tm, "ai", "xuat_don.json");
            await Mot.WaitAsync(huy);
            try
            {
                bao("Đang mở CAD ẩn…");
                DateTime truoc = File.Exists(fJson) ? File.GetLastWriteTimeUtc(fJson) : DateTime.MinValue;
                dynamic doc = await TrenLuongCad<object>(() =>
                {
                    MoCad();
                    dynamic d = _app.Documents.Open(fileS, true);   // chỉ đọc: không bao giờ lưu đè bản vẽ S (OVERKILL khi quét chỉ sửa bản trong CAD)
                    try { d.SetVariable("FILEDIA", (short)0); d.SetVariable("CMDECHO", (short)0); } catch (Exception) { }
                    string bin(string mucCon) => Path.Combine(goc, mucCon, "bin", _loai);
                    string nap = "(command \"_.NETLOAD\" " + Lisp(Path.Combine(bin("_system"), "OHTATOOL.dll")) + ") "
                               + "(command \"_.NETLOAD\" " + Lisp(Path.Combine(bin("07_CSV"), "CSVTOOL.dll")) + ") ";
                    d.SendCommand(nap);   // DLL đã nạp thì CAD chỉ báo trên dòng lệnh, không sao
                    d.SendCommand("OHTA_XUAT_DON\n" + (congTy ?? "").Replace("\n", " ").Trim() + "\n");
                    return d;
                });
                bao("CAD đang quét, tạo file A, in PDF…");
                KetQua kq = null;
                var dongHo = Stopwatch.StartNew();
                while (dongHo.Elapsed.TotalSeconds < GiayToiDa)
                {
                    await Task.Delay(1000, huy);
                    if (!File.Exists(fJson) || File.GetLastWriteTimeUtc(fJson) <= truoc) continue;
                    kq = Doc(fJson);
                    if (kq?.Xong == true) break;
                }
                await TrenLuongCad<object>(() => { try { doc.Close(false); } catch (Exception) { } return null; });
                if (kq?.Xong != true)
                    throw new TimeoutException("CAD chưa xuất xong sau " + GiayToiDa / 60 + " phút" + (kq != null ? " (" + kq.TrangThai + ")" : "") + ". Mở " + Path.GetFileName(fileS) + " trên CAD, gõ OHTA_XUAT_DON xem dòng lệnh báo gì.");
                return kq;
            }
            finally { Mot.Release(); }
        }
    }
}
