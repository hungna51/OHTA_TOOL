using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using OhtaTool.Plugin.Core;

namespace GiaCongTool.Core
{
    public readonly struct Diem2D
    {
        public double X { get; }
        public double Y { get; }

        public Diem2D(double x, double y)
        {
            X = x;
            Y = y;
        }
    }

    public sealed class VatThongSo
    {
        public double A { get; set; } = 200;
        public double B { get; set; } = 100;
        public double T { get; set; } = 6.0;
        public double TThuc { get; set; } = 6.0;
        public double GocVat { get; set; } = 60.0;
        public List<Diem2D> Dinh { get; } = new List<Diem2D>();
        public HashSet<int> CanhChon { get; } = new HashSet<int> { 2 };
        public bool MatTruoc { get; set; } = true;
        public bool KhacKegaki { get; set; } = true;
        public bool LaDonGuro { get; set; }

        public List<Diem2D> LayDinhHienTai()
        {
            if (Dinh.Count >= 3)
                return Dinh;
            return new List<Diem2D>
            {
                new Diem2D(0, 0),
                new Diem2D(A, 0),
                new Diem2D(A, B),
                new Diem2D(0, B)
            };
        }

        public void DatChuNhat(double a, double b)
        {
            A = a;
            B = b;
            Dinh.Clear();
        }

        public void DatDaGiac(IEnumerable<Diem2D> dinh)
        {
            Dinh.Clear();
            if (dinh != null)
                Dinh.AddRange(dinh);
            if (Dinh.Count >= 3)
            {
                A = Math.Round(Dinh.Max(p => p.X) - Dinh.Min(p => p.X), 2);
                B = Math.Round(Dinh.Max(p => p.Y) - Dinh.Min(p => p.Y), 2);
            }
            CanhChon.RemoveWhere(i => i < 0 || i >= LayDinhHienTai().Count);
            if (CanhChon.Count == 0)
                CanhChon.Add(0);
        }

        public bool CoCanh(int idx) => CanhChon.Contains(idx);

        public void BatTatCanh(int idx)
        {
            int n = LayDinhHienTai().Count;
            if (idx < 0 || idx >= n) return;
            if (CanhChon.Contains(idx))
            {
                if (CanhChon.Count > 1)
                    CanhChon.Remove(idx);
            }
            else
            {
                CanhChon.Add(idx);
            }
        }

        public static double DienTichCoDau(IReadOnlyList<Diem2D> pts)
        {
            double s = 0;
            for (int i = 0; i < pts.Count; i++)
            {
                Diem2D p1 = pts[i];
                Diem2D p2 = pts[(i + 1) % pts.Count];
                s += p1.X * p2.Y - p2.X * p1.Y;
            }
            return s * 0.5;
        }

        public static bool TinhDoanKegaki(IReadOnlyList<Diem2D> pts, int idx, double k,
            out Diem2D k1, out Diem2D k2)
        {
            k1 = default;
            k2 = default;
            if (pts == null || pts.Count < 3 || idx < 0 || idx >= pts.Count || k <= 0)
                return false;
            Diem2D p1 = pts[idx];
            Diem2D p2 = pts[(idx + 1) % pts.Count];
            double dx = p2.X - p1.X;
            double dy = p2.Y - p1.Y;
            double len = Math.Sqrt(dx * dx + dy * dy);
            if (len < 1e-6) return false;

            bool ccw = DienTichCoDau(pts) >= 0;
            double nx = ccw ? -dy / len : dy / len;
            double ny = ccw ? dx / len : -dx / len;
            k1 = new Diem2D(p1.X + nx * k, p1.Y + ny * k);
            k2 = new Diem2D(p2.X + nx * k, p2.Y + ny * k);
            return true;
        }

        public double ChieuDaiCanh(int idx)
        {
            var pts = LayDinhHienTai();
            if (idx < 0 || idx >= pts.Count) return 0;
            Diem2D p1 = pts[idx];
            Diem2D p2 = pts[(idx + 1) % pts.Count];
            return Math.Sqrt(Math.Pow(p2.X - p1.X, 2) + Math.Pow(p2.Y - p1.Y, 2));
        }

        public double ChieuDaiCanhVatMax
        {
            get
            {
                if (CanhChon.Count == 0) return A;
                return CanhChon.Max(ChieuDaiCanh);
            }
        }

        public double ChieuRongTamMin => Math.Min(A, B);

        public double TinhTThucHieuDung()
        {
            if (TThuc > 0)
                return TThuc;
            if (LaDonGuro && Math.Abs(GocVat - 45.0) < 0.01)
            {
                if (Math.Abs(T - 6.0) < 0.01) return 5.4;
                if (Math.Abs(T - 9.0) < 0.01) return 8.4;
            }
            return T;
        }

        public double TinhK()
        {
            double tDung = TinhTThucHieuDung();
            if (tDung <= 0 || GocVat <= 0 || GocVat >= 90)
                return 0;
            return Math.Round(tDung * Math.Tan(GocVat * Math.PI / 180.0), 2);
        }

        public static List<Diem2D> ParseDinh(string text)
        {
            var kq = new List<Diem2D>();
            if (string.IsNullOrWhiteSpace(text)) return kq;
            var nums = new List<double>();
            foreach (string tok in text.Replace('[', ' ').Replace(']', ' ').Replace(';', ',').Split(new[] { ',' }, StringSplitOptions.RemoveEmptyEntries))
            {
                if (double.TryParse(tok.Trim(), NumberStyles.Float, CultureInfo.InvariantCulture, out double v))
                    nums.Add(v);
            }
            for (int i = 0; i + 1 < nums.Count; i += 2)
                kq.Add(new Diem2D(nums[i], nums[i + 1]));
            return kq;
        }
    }

    public sealed class KetQuaKiemVat
    {
        public bool Dat { get; set; }
        public List<string> Loi { get; } = new List<string>();
        public string TomTat => Dat ? "Đạt chuẩn máy vát VK-2000" : string.Join("; ", Loi);
    }

    public sealed class VungBanVeVat
    {
        public double MinX { get; set; }
        public double MinY { get; set; }
        public double MaxX { get; set; }
        public double MaxY { get; set; }
        public double Rong => Math.Max(0, MaxX - MinX);
        public double Cao => Math.Max(0, MaxY - MinY);
        public List<Diem2D> Dinh { get; } = new List<Diem2D>();
        public string N { get; set; }
        public string M { get; set; }
        public string T { get; set; }
        public string Q { get; set; }
        public string Z { get; set; }
    }

    public static class VatQuyChuan
    {
        public const double ChieuDaiMax = 2000.0;
        public const double ChieuRongMin = 100.0;
        public const double TMin = 6.0;
        public const double TMax = 30.0;
        public const double GocMin = 35.0;
        public const double GocMax = 60.0;

        public static KetQuaKiemVat KiemDieuKien(VatThongSo v)
        {
            var kq = new KetQuaKiemVat();
            double lVat = v.ChieuDaiCanhVatMax;
            double wTam = v.ChieuRongTamMin;
            if (v.A <= 0 || v.B <= 0)
                kq.Loi.Add("Kích thước tấm phải > 0");
            if (lVat > ChieuDaiMax)
                kq.Loi.Add(string.Format(CultureInfo.InvariantCulture, "Cạnh vát dài {0:0.##} > {1:0} mm", lVat, ChieuDaiMax));
            if (wTam < ChieuRongMin)
                kq.Loi.Add(string.Format(CultureInfo.InvariantCulture, "Bề rộng tấm {0:0.##} < {1:0} mm", wTam, ChieuRongMin));
            if (v.T < TMin || v.T > TMax)
                kq.Loi.Add(string.Format(CultureInfo.InvariantCulture, "Độ dày t={0:0.##} ngoài khoảng {1:0}–{2:0} mm", v.T, TMin, TMax));
            if (v.GocVat < GocMin || v.GocVat > GocMax)
                kq.Loi.Add(string.Format(CultureInfo.InvariantCulture, "Góc vát {0:0.##}° ngoài khoảng {1:0}°–{2:0}°", v.GocVat, GocMin, GocMax));
            kq.Dat = kq.Loi.Count == 0;
            return kq;
        }

        public static string TaoViecVat(string moiTruong, string thuMucRa, string thuVien,
            string bango, VatThongSo v, List<string> fname, bool chiHinh)
        {
            var pts = v.LayDinhHienTai();
            double minX = pts.Min(p => p.X);
            double minY = pts.Min(p => p.Y);
            var dinhJson = pts.Select(p => (object)new List<object> { Math.Round(p.X - minX, 3), Math.Round(p.Y - minY, 3) }).ToList();

            var tam = new JsonObject();
            tam.Set("bango", bango);
            tam.Set("bien_dang", "vat");
            tam.Set("x", Math.Round(v.A, 3));
            tam.Set("y", Math.Round(v.B, 3));
            tam.Set("t_day", v.T);
            var ts = new JsonObject();
            ts.Set("t_thuc", v.TinhTThucHieuDung());
            ts.Set("goc", v.GocVat);
            ts.Set("k", v.TinhK());
            ts.Set("dinh", dinhJson);
            ts.Set("canh_chon", v.CanhChon.OrderBy(i => i).Select(i => (object)i).ToList());
            ts.Set("mat_truoc", v.MatTruoc ? 1 : 0);
            ts.Set("khac_kegaki", v.KhacKegaki ? 1 : 0);
            tam.Set("tham_so", ts);
            tam.Set("fname", new List<object>(fname));

            var viec = new JsonObject();
            viec.Set("moi_truong", moiTruong);
            viec.Set("thu_muc_ra", thuMucRa);
            viec.Set("thu_vien", new List<object> { thuVien });
            viec.Set("chi_hinh", chiHinh);
            viec.Set("tam", new List<object> { tam });
            return JsonLite.Serialize(viec);
        }
    }
}
