using System;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text;

namespace GiaCongTool.Services
{
    public sealed class ChayVePy
    {
        private static readonly string[][] UngVien = { new[] { "py", "-3" }, new[] { "python" } };
        private string[] _python;

        public ChayVePy(string thuMucModule)
        {
            GocOhta = Path.GetDirectoryName(Path.GetFullPath(thuMucModule).TrimEnd('\\', '/'));
            ThuMucVe = Path.Combine(GocOhta, "_apps", "OhtaTeams", "ve_dxf");
            VePy = Path.Combine(ThuMucVe, "ve.py");
            ThuVien = Path.Combine(ThuMucVe, "thu_vien");
            MoiTruong = Path.Combine(GocOhta, "_apps", "OhtaTeams", "data", "quy_chuan", "4_trien_khai", "moi_truong", "moi-truong-ve.dxf");
        }

        public string GocOhta { get; }
        public string ThuMucVe { get; }
        public string VePy { get; }
        public string ThuVien { get; }
        public string MoiTruong { get; }

        public string Kiem()
        {
            if (!File.Exists(VePy)) return "Thiếu " + VePy + " (cập nhật OHTA TOOL).";
            if (!File.Exists(MoiTruong)) return "Thiếu môi trường vẽ " + MoiTruong + ".";
            foreach (string[] py in UngVien)
            {
                string ra;
                try { ra = Chay(py, "\"" + VePy + "\" --kiem"); }
                catch (Win32Exception) { continue; }
                catch (InvalidOperationException) { continue; }
                _python = py;
                return ra.Contains("\"ezdxf\": null") ? "Máy có Python nhưng chưa có ezdxf (pip install --user ezdxf matplotlib)." : null;
            }
            return "Máy chưa có Python 3 (py / python).";
        }

        public string ThuVienJson() => Chay(_python, "\"" + VePy + "\" --thu-vien \"" + ThuVien + "\"");

        public string Ve(string tepViec) => Chay(_python, "\"" + VePy + "\" \"" + tepViec + "\"");

        private string Chay(string[] py, string thamSo)
        {
            if (py == null) throw new InvalidOperationException("Chưa kiểm Python.");
            var psi = new ProcessStartInfo(py[0], string.Join(" ", py.Skip(1).Concat(new[] { thamSo })))
            {
                WorkingDirectory = ThuMucVe,
                UseShellExecute = false,
                CreateNoWindow = true,
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                StandardOutputEncoding = Encoding.UTF8,
                StandardErrorEncoding = Encoding.UTF8,
            };
            psi.EnvironmentVariables["PYTHONIOENCODING"] = "utf-8";
            using (Process p = Process.Start(psi))
            {
                var loi = p.StandardError.ReadToEndAsync();
                string ra = p.StandardOutput.ReadToEnd();
                if (!p.WaitForExit(180000))
                {
                    try { p.Kill(); } catch (InvalidOperationException) { }
                    throw new TimeoutException("ve.py chạy quá 3 phút.");
                }
                if (p.ExitCode != 0)
                    throw new InvalidOperationException("ve.py lỗi: " + DongCuoi(loi.Result));
                return DongCuoi(ra);
            }
        }

        private static string DongCuoi(string s) =>
            (s ?? "").Split(new[] { '\r', '\n' }, StringSplitOptions.RemoveEmptyEntries).LastOrDefault() ?? "";
    }
}
