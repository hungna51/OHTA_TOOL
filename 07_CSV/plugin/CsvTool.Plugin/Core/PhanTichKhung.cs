using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;

namespace CsvTool.Core
{
    public sealed class TextTho { public string Lop, NoiDung; public bool LaMtext; }

    public sealed class DimTho { public string Lop; public int Co70; public double DoDai; public int Dimdec; public double DX, DY; }

    public sealed class KhungTho
    {
        public double MinX, MinY, MaxX, MaxY;
        public long Handle;
        public List<TextTho> Text = new List<TextTho>();
        public List<DimTho> Dim = new List<DimTho>();
    }

    public sealed class TamXuat
    {
        public string N, M, T, Q, X, Y;
        public ThongTinTam Tt;
        public double DiemX, DiemY;
        public long HandleKhung;
    }

    public sealed class LoiQuet
    {
        public long Handle;
        public bool LaLoi;
        public string NoiDung;
        public List<(double MinX, double MinY, double MaxX, double MaxY)> ViTri = new List<(double, double, double, double)>();
    }

    public static class PhanTichKhung
    {
        public const string LopFname = "2-F-NAME";

        private const string LoiKhongFname = "Không tìm thấy F-name.";
        public const string LoiKhungKhongFname = "Không tìm thấy F-name trong khung in. Đưa F-name vào trong khung rồi quét lại.";
        private const string LoiAlignedXien = "2 dim Aligned không theo phương X và Y (cần 1 dim ngang, 1 dim đứng).";
        private const string LoiSoDim = "Sai số dim tổng (cần 2 dim, hoặc 1 dim phi).";

        public const string LoiChuaCoThongTin = "Chưa có thông tin tấm. Bấm Quét.";

        public static (TamXuat Tam, string Loi) Ghep(KhungTho k, string lopDim, int dimzin,
                                                     IReadOnlyDictionary<string, ThongTinTam> cu,
                                                     IReadOnlyDictionary<long, ThongTinTam> quet)
        {
            var (tam, loi) = DocFnameDim(k, lopDim, dimzin);
            if (loi != null) return (null, loi);
            cu.TryGetValue(tam.N, out ThongTinTam daCo);
            if (quet.TryGetValue(k.Handle, out ThongTinTam moi)) tam.Tt = GiuGiaTriNhapTay(moi, daCo);
            else if (daCo != null) tam.Tt = daCo;
            else return (null, LoiChuaCoThongTin);
            return (tam, KiemTra(tam.Tt));
        }

        private static ThongTinTam GiuGiaTriNhapTay(ThongTinTam moi, ThongTinTam cu)
        {
            if (cu == null) return moi;
            moi.PitchiSoLan = cu.PitchiSoLan;
            moi.PitchiDai = cu.PitchiDai;
            moi.GiaBaoGia = cu.GiaBaoGia;
            moi.GiaTay = cu.GiaTay;
            moi.TienVatLieu = cu.TienVatLieu;
            if (CsvXuat.CoPitchi(moi.LoaiGiaCong) && CsvXuat.CoPitchi(cu.LoaiGiaCong))
                moi.LoaiGiaCong = CsvXuat.DatLoaiPitchi(moi.LoaiGiaCong, CsvXuat.LoaiPitchiCua(cu.LoaiGiaCong));
            if (moi.Vat == 0) moi.Vat = cu.Vat;
            return moi;
        }

        private static void ThemLoai(ThongTinTam tt, string loai) =>
            tt.LoaiGiaCong = string.IsNullOrEmpty(tt.LoaiGiaCong) ? loai : tt.LoaiGiaCong + ", " + loai;

        public static List<(double Goc, double Denta)> BeTuFname(IEnumerable<string> dong) =>
            dong.Select(x => KiemTraFname.DocV((x ?? "").Trim().StartsWith("E=") ? "V=" + x.Trim().Substring(2) : x, out _, out double denta, out string goc) &&
                             double.TryParse(goc, NumberStyles.Float, CultureInfo.InvariantCulture, out double g) ? (g, denta) : (-1.0, 0.0))
                .Where(x => x.Item1 > 0).ToList();

        public static void ThemCuonTuHinh(TamXuat t, IReadOnlyList<CungHinh> cung, IReadOnlyList<NetBe> doan = null, IReadOnlyList<(double Goc, double Denta)> be = null)
        {
            if (CsvXuat.LoaiCuon(t.Tt.LoaiGiaCong) != "0") return;
            var so = CultureInfo.InvariantCulture;
            if (!double.TryParse(t.X, NumberStyles.Float, so, out double x) || !double.TryParse(t.Y, NumberStyles.Float, so, out double y) ||
                !double.TryParse((t.T ?? "").Trim(), NumberStyles.Float, so, out double day)) return;
            string r = PhanTichHinh.LoaiCuonTuHinh(cung, x, y, day, doan, be);
            if (r != null) ThemLoai(t.Tt, r);
        }

        public static string TenKhung(KhungTho k) =>
            DongFname(k).Where(d => d.StartsWith("N=") && d.Length > 2).Select(d => d.Substring(2)).FirstOrDefault();

        public static List<string> DongFname(KhungTho k) =>
            k.Text.Where(t => CungLop(t.Lop, LopFname))
                  .SelectMany(t => t.LaMtext ? ThongTinTamParser.TachDong(t.NoiDung, true) : new List<string> { t.NoiDung ?? "" }).ToList();

        public static bool CoFname(KhungTho k) => k.Text.Any(t => CungLop(t.Lop, LopFname));

        public const string LoiKhungChuThich = "Bỏ qua: khung chú thích, không tính vào CSV.";

        public static bool LaKhungChuThich(KhungTho k) => SoDongN(k) >= 2;

        public static int SoDongN(KhungTho k) =>
            k.Text.Where(t => CungLop(t.Lop, LopFname))
                  .Sum(t => t.LaMtext
                      ? ThongTinTamParser.TachDong(t.NoiDung, true).Count(d => d.StartsWith("N="))
                      : (t.NoiDung ?? "").StartsWith("N=") ? 1 : 0);

        public static string KiemTraDongFname(IEnumerable<string> dong, Func<string, bool> khongCanZ = null)
        {
            var ds = dong.Select(x => (x ?? "").Trim()).Where(x => x != "").ToList();
            var loi = new List<string>();
            string m = ds.FirstOrDefault(x => x.StartsWith("M=", StringComparison.OrdinalIgnoreCase))?.Substring(2).Trim();
            foreach (string k in new[] { "N=", "M=", "T=", "Q=", "Z=" })
            {
                int n = ds.Count(x => x.StartsWith(k, StringComparison.OrdinalIgnoreCase));
                if (n == 0 && k == "Z=" && m != null && khongCanZ != null && khongCanZ(m)) continue;
                if (n == 0) loi.Add("thiếu dòng " + k);
                else if (n > 1) loi.Add(n + " dòng " + k);
            }
            var la = ds.Where(x => !OhtaTool.Plugin.Core.FnameParser.IsFnameComponentLine(x)).ToList();
            if (la.Count > 0) loi.Add("dòng thừa \"" + string.Join("\", \"", la) + "\"");
            if (loi.Count == 0) return null;
            int can = ds.Count - la.Count;
            return "F-name có " + ds.Count + " dòng" + (la.Count > 0 ? ", cần " + can : "") + ": " + string.Join(", ", loi) + ". Xoá chữ thừa trên layer " + LopFname + " trong khung.";
        }

        public static string SoDongFname(IEnumerable<string> mongDoi, IEnumerable<string> thucTe)
        {
            string Chuan(string x) => ThongTinTamParser.ChuanHoa((x ?? "").Replace("%%d", "°").Replace("%%D", "°")).Trim();
            var can = mongDoi.Select(Chuan).Where(x => x != "").ToList();
            var co = thucTe.Select(Chuan).Where(x => x != "").ToList();
            var thieu = new List<string>(can);
            var thua = new List<string>();
            foreach (string x in co) if (!thieu.Remove(x)) thua.Add(x);
            if (thieu.Count == 0 && thua.Count == 0) return null;
            return string.Join(", ", new[] { thieu.Count > 0 ? "thiếu \"" + string.Join("\", \"", thieu) + "\"" : null, thua.Count > 0 ? "thừa \"" + string.Join("\", \"", thua) + "\"" : null }.Where(x => x != null)) + ".";
        }

        public static bool LaTamGiaCong(ThongTinTam t) =>
            t.DuongBe.Count > 0 || t.PitchiSoLan > 0 || t.Vat > 0 || t.Tappu > 0 || t.Sara > 0 || CsvXuat.LoaiCuon(t.LoaiGiaCong) != "0";

        public const string LoiThieuPitchi = "Có gia công pitchi, chưa nhập số lần hoặc chiều dài.";

        public static void DongBoDs<T>(System.Collections.ObjectModel.ObservableCollection<T> ds, IList<T> moi) where T : class
        {
            for (int i = ds.Count - 1; i >= 0; i--) if (!moi.Contains(ds[i])) ds.RemoveAt(i);
            for (int i = 0; i < moi.Count; i++)
            {
                if (i < ds.Count && ds[i] == moi[i]) continue;
                int cu = ds.IndexOf(moi[i]);
                if (cu >= 0) ds.Move(cu, i); else ds.Insert(i, moi[i]);
            }
        }

        public static string KiemTra(ThongTinTam tt)
        {
            if (CsvXuat.TachMa(tt.LoaiGiaCong).Any(x => x.Equals("k", StringComparison.OrdinalIgnoreCase)) && tt.Vat <= 0)
                return "Có gia công vát (k), chưa nhập chiều dài vát.";
            if (CsvXuat.CoPitchi(tt.LoaiGiaCong) && (tt.PitchiSoLan <= 0 || tt.PitchiDai <= 0))
                return LoiThieuPitchi;
            return null;
        }

        public static string ChuanHoaGiaCong(string gc) =>
            string.Join(", ", (gc ?? "").Replace("m(pitchi)", "m").Split(new[] { ", " }, StringSplitOptions.None).Distinct()).Trim(' ');

        public static (TamXuat Tam, string Loi) DocFnameDim(KhungTho k, string lopDim, int dimzin)
        {
            var fnMtext = k.Text.Where(t => CungLop(t.Lop, LopFname) && t.LaMtext).ToList();
            var fnText = k.Text.Where(t => CungLop(t.Lop, LopFname) && !t.LaMtext).ToList();
            if (fnMtext.Count > 0 && fnText.Count > 0)
                return (null, "F-name trộn TEXT và MTEXT. Chỉ giữ 1 kiểu.");

            string n = null, m = null, t = null, q = null;
            if (fnMtext.Count > 0)
            {
                if (fnMtext.Count > 1) return (null, "Khung có nhiều hơn 1 F-name.");
                string c = ThongTinTamParser.BoBocMtext(ThongTinTamParser.MtextPhang(fnMtext[0].NoiDung ?? ""));
                if (!new[] { "N=", "M=", "Q=", "T=", "Z=" }.Any(c.Contains)) return (null, LoiKhongFname);
                if (c.Contains("\r")) c = c.Replace("\r", ",").Replace("\n", "").Replace("\\P", "");
                else if (c.Contains("\n")) c = c.Replace("\n", ",").Replace("\\P", "");
                else if (c.Contains("\\P")) c = c.Replace("\\P", ",");
                if (!new[] { "N=", "M=", "Q=", "T=" }.Any(c.Contains)) return (null, "F-name không có N, M, T, Q.");
                n = ExportA2b(c, "N=", ","); m = ExportA2b(c, "M=", ",");
                t = ExportA2b(c, "T=", ","); q = ExportA2b(c, "Q=", ",");
            }
            else if (fnText.Count >= 4)
            {
                foreach (var x in fnText)
                {
                    string s = x.NoiDung ?? "";
                    if (s.StartsWith("N=")) n = s.Substring(2);
                    if (s.StartsWith("M=")) m = s.Substring(2);
                    if (s.StartsWith("T=")) t = s.Substring(2);
                    if (s.StartsWith("Q=")) q = s.Substring(2);
                }
            }
            if (n == null || t == null || q == null || m == null) return (null, LoiKhongFname);
            if (n == "" || m == "" || t == "" || q == "") return (null, "F-name có trường bị trống.");

            var thang = k.Dim.Where(d => CungLop(d.Lop, lopDim) && (d.Co70 == 32 || d.Co70 == 160)).ToList();
            if (thang.Count == 0)
            {
                var canh = k.Dim.Where(d => CungLop(d.Lop, lopDim) && (d.Co70 == 33 || d.Co70 == 161)).ToList();
                bool ngang(DimTho d) => Math.Abs(d.DY) <= 0.002 * Math.Abs(d.DX);
                bool dung(DimTho d) => Math.Abs(d.DX) <= 0.002 * Math.Abs(d.DY);
                if (canh.Count == 2 && canh.Any(ngang) && canh.Any(dung)) thang = canh;
                else if (canh.Count == 2 && !k.Dim.Any(d => CungLop(d.Lop, lopDim) && (d.Co70 == 163 || d.Co70 == 35 || d.Co70 == 3)))
                    return (null, LoiAlignedXien);
            }
            string gx, gy;
            if (thang.Count > 0)
            {
                if (thang.Count != 2) return (null, LoiSoDim);
                string g1 = Rtos(thang[0].DoDai, thang[0].Dimdec, dimzin), g2 = Rtos(thang[1].DoDai, thang[1].Dimdec, dimzin);
                bool dung = Atof(g1) >= Atof(g2);
                gx = dung ? g1 : g2; gy = dung ? g2 : g1;
            }
            else
            {
                var phi = k.Dim.Where(d => CungLop(d.Lop, lopDim) && (d.Co70 == 163 || d.Co70 == 35 || d.Co70 == 3)).ToList();
                if (phi.Count == 0) return (null, "Không tìm thấy dim tổng.");
                if (phi.Count > 1) return (null, LoiSoDim);
                gx = gy = Rtos(phi[0].DoDai, phi[0].Dimdec, dimzin);
            }
            return (new TamXuat
            {
                N = n, M = m, T = t, Q = q, X = gx, Y = gy,
                DiemX = k.MinX, DiemY = k.MaxY, HandleKhung = k.Handle,
            }, null);
        }

        public static string Rtos(double v, int soLe, int dimzin)
        {
            if (soLe < 0) soLe = 0;
            string s = Math.Round(v, soLe, MidpointRounding.AwayFromZero).ToString("F" + soLe, CultureInfo.InvariantCulture);
            if ((dimzin & 8) != 0 && s.Contains(".")) s = s.TrimEnd('0').TrimEnd('.');
            if ((dimzin & 4) != 0)
            {
                if (s.StartsWith("0.")) s = s.Substring(1);
                else if (s.StartsWith("-0.")) s = "-" + s.Substring(2);
            }
            return s;
        }

        public static string ExportA2b(string str, string a, string b)
        {
            int i = a == "" ? 0 : str.IndexOf(a, StringComparison.Ordinal);
            if (i < 0) return null;
            int batDau = i + a.Length;
            int j = str.IndexOf(b, Math.Min(i + 1, str.Length), StringComparison.Ordinal);
            if (j < 0 || j < batDau) return batDau <= str.Length ? str.Substring(batDau) : "";
            return str.Substring(batDau, j - batDau);
        }

        public static string ChuanDoDay(string s)
        {
            s = (s ?? "").Trim().Replace(',', '.');
            return double.TryParse(s, NumberStyles.AllowDecimalPoint, CultureInfo.InvariantCulture, out double d) && d > 0
                ? d.ToString("0.0#####", CultureInfo.InvariantCulture) : null;
        }

        public static string ThayTruongFname(string noiDung, bool laMtext, char truong, string giaTri) =>
            ThayDongFname(noiDung, laMtext, d => d.StartsWith(truong + "=", StringComparison.Ordinal), truong + "=" + giaTri);

        public static string ThayDongFname(string noiDung, bool laMtext, Func<string, bool> khop, string dongMoi)
        {
            noiDung = noiDung ?? "";
            if (!laMtext) return khop(noiDung) ? dongMoi : null;
            string[] doan = noiDung.Split(new[] { "\\P" }, StringSplitOptions.None);
            bool boc = noiDung.StartsWith("{\\") && noiDung.EndsWith("}");
            for (int i = 0; i < doan.Length; i++)
            {
                int batDau = 0;
                if (i == 0 && boc) batDau = doan[0].IndexOf(';') + 1;
                bool cuoi = boc && i == doan.Length - 1;
                string dong = doan[i].Substring(batDau, Math.Max(0, doan[i].Length - batDau - (cuoi ? 1 : 0)));
                if (!khop(dong)) continue;
                doan[i] = doan[i].Substring(0, batDau) + dongMoi + (cuoi ? "}" : "");
                return string.Join("\\P", doan);
            }
            return null;
        }

        private static bool CungLop(string a, string b) => string.Equals(a, b, StringComparison.OrdinalIgnoreCase);

        private static double Atof(string s) =>
            double.TryParse(s, NumberStyles.Float, CultureInfo.InvariantCulture, out double d) ? d :
            (s != null && s.StartsWith(".") && double.TryParse("0" + s, NumberStyles.Float, CultureInfo.InvariantCulture, out d) ? d : 0);
    }
}
