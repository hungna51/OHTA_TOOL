using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Text.RegularExpressions;
using OhtaTool.Plugin.Core;

namespace GiaCongTool.Core
{
    public sealed class OThamSo
    {
        public string Ten { get; set; }
        public string YNghia { get; set; }
        public string GiaTri { get; set; }
        public bool LaDanhSach { get; set; }
        public bool TrongThamSo { get; set; }
    }

    public sealed class MauBienDang
    {
        public string Ten { get; set; }
        public string Nhom { get; set; }
        public string MoTa { get; set; }
        public string Anh { get; set; }
        public List<OThamSo> ThamSo { get; } = new List<OThamSo>();
    }

    public sealed class KetQuaVe
    {
        public string Tep { get; set; }
        public string Loi { get; set; }
        public List<string> CanhBao { get; } = new List<string>();
    }

    public sealed class CuonThongSo
    {
        public bool ToanPhan { get; set; } = true;
        public double R { get; set; } = 250;
        public double Goc { get; set; } = 360;
        public double Y { get; set; } = 300;
        public double T { get; set; } = 2.3;
        public bool RTheoNgoai { get; set; }
        public bool OmoteNgoai { get; set; }
        public double L1 { get; set; } = 200;
        public double L2 { get; set; }
        public int Huong { get; set; } = 1;
    }

    public sealed class FnameVatLieu
    {
        public string M { get; set; }
        public string Loai { get; set; }
        public string Z { get; set; }
        public List<string> TList { get; } = new List<string>();
    }

    public sealed class MucDieuKienCuon
    {
        public double TMax { get; set; }
        public double RMin { get; set; }
        public double RMax { get; set; }
        public double LMax { get; set; }
    }

    public sealed class BangDieuKienCuon
    {
        public List<MucDieuKienCuon> MayNho { get; } = new List<MucDieuKienCuon>();
        public double MayLonLMax { get; set; } = 2300;

        public static BangDieuKienCuon MacDinh()
        {
            var b = new BangDieuKienCuon { MayLonLMax = 2300 };
            b.MayNho.Add(new MucDieuKienCuon { TMax = 3.2, RMin = 100, RMax = 300, LMax = 1700 });
            b.MayNho.Add(new MucDieuKienCuon { TMax = 4.5, RMin = 120, RMax = 300, LMax = 1500 });
            b.MayNho.Add(new MucDieuKienCuon { TMax = 6.0, RMin = 120, RMax = 300, LMax = 1000 });
            b.MayNho.Add(new MucDieuKienCuon { TMax = 8.0, RMin = 120, RMax = 300, LMax = 500 });
            b.MayNho.Add(new MucDieuKienCuon { TMax = 10.0, RMin = 120, RMax = 300, LMax = 300 });
            return b;
        }

        public static string DuongDanTep(string gocOhta) =>
            System.IO.Path.Combine(gocOhta, "02_GiaCong", "data", "dieu_kien_cuon.json");

        public static BangDieuKienCuon DocTuThuMuc(string gocOhta)
        {
            string tep = DuongDanTep(gocOhta);
            if (!System.IO.File.Exists(tep)) return MacDinh();
            try { return ParseJson(System.IO.File.ReadAllText(tep)); }
            catch { return MacDinh(); }
        }

        public void LuuVaoThuMuc(string gocOhta)
        {
            string tep = DuongDanTep(gocOhta);
            System.IO.Directory.CreateDirectory(System.IO.Path.GetDirectoryName(tep));
            System.IO.File.WriteAllText(tep, ToJson());
        }

        private static double So(JsonObject o, string k, double md)
        {
            object v = o.Get(k);
            return v != null && MauVe.DocSo(Convert.ToString(v, CultureInfo.InvariantCulture), out double d) ? d : md;
        }

        public static BangDieuKienCuon ParseJson(string json)
        {
            var o = JsonLite.Parse(json) as JsonObject;
            if (o == null) return MacDinh();
            var b = new BangDieuKienCuon { MayLonLMax = So(o, "may_lon_l_max", 2300) };
            foreach (JsonObject m in (o.Get("may_nho") as List<object> ?? new List<object>()).OfType<JsonObject>())
            {
                b.MayNho.Add(new MucDieuKienCuon
                {
                    TMax = So(m, "t_max", 0),
                    RMin = So(m, "r_min", 0),
                    RMax = So(m, "r_max", 300),
                    LMax = So(m, "l_max", 0),
                });
            }
            return b.MayNho.Count > 0 ? b : MacDinh();
        }

        public string ToJson()
        {
            var ds = MayNho.Select(m => (object)new Dictionary<string, object>
            {
                { "t_max", m.TMax }, { "r_min", m.RMin }, { "r_max", m.RMax }, { "l_max", m.LMax },
            }).ToList();
            return JsonLite.Serialize(new Dictionary<string, object>
            {
                { "may_nho", ds },
                { "may_lon_l_max", MayLonLMax },
            });
        }
    }

    public static class MauVe
    {
        private static readonly Dictionary<string, string> NhanDanhSach = new Dictionary<string, string>
        {
            { "be_x", "Vị trí đường bẻ theo X" },
            { "be_y", "Vị trí đường bẻ theo Y" },
            { "doan_x", "Các đoạn phẳng theo X" },
            { "doan_y", "Các đoạn phẳng theo Y" },
            { "dinh", "Đỉnh viền [x, y] hoặc [x, y, R]" },
        };

        public static string TenNhom(string nhom)
        {
            switch (nhom)
            {
                case "tam_don": return "Tấm đơn";
                case "tam_be": return "Tấm bẻ";
                case "tam_cuon": return "Tấm cuốn";
                case "tam_vat": return "Tấm vát (開先)";
                default: return string.IsNullOrEmpty(nhom) ? "Khác" : nhom;
            }
        }

        public static List<MauBienDang> DocThuVien(string json)
        {
            var kq = new List<MauBienDang>();
            if (!(JsonLite.Parse(json) is List<object> ds))
                return kq;
            foreach (JsonObject o in ds.OfType<JsonObject>())
            {
                var mau = new MauBienDang
                {
                    Ten = o.GetString("ten"),
                    Nhom = o.GetString("nhom") ?? "",
                    MoTa = o.GetString("mo_ta") ?? "",
                    Anh = o.GetString("anh"),
                };
                var viDu = o.Get("vi_du") as JsonObject ?? new JsonObject();
                var viDuTs = viDu.Get("tham_so") as JsonObject ?? new JsonObject();
                var daCo = new HashSet<string>();
                foreach (List<object> ts in (o.Get("tham_so") as List<object> ?? new List<object>()).OfType<List<object>>())
                {
                    string ten = ts.Count > 0 ? Convert.ToString(ts[0]) : null;
                    if (string.IsNullOrEmpty(ten) || !daCo.Add(ten))
                        continue;
                    bool trong = ten != "x" && ten != "y";
                    object vd = trong ? viDuTs.Get(ten) : viDu.Get(ten);
                    string macDinh = ts.Count > 2 ? ts[2] as string : null;
                    mau.ThamSo.Add(new OThamSo
                    {
                        Ten = ten,
                        YNghia = ts.Count > 1 ? Convert.ToString(ts[1]) : "",
                        GiaTri = vd != null ? GonJson(vd) : (LaSo(macDinh) ? macDinh : ""),
                        TrongThamSo = trong,
                    });
                }
                foreach (var kv in viDu.Items)
                {
                    if (kv.Key == "tham_so" || !daCo.Add(kv.Key))
                        continue;
                    bool ds2 = kv.Value is List<object>;
                    mau.ThamSo.Add(new OThamSo
                    {
                        Ten = kv.Key,
                        YNghia = NhanDanhSach.TryGetValue(kv.Key, out string nhan) ? nhan : kv.Key,
                        GiaTri = GonJson(kv.Value),
                        LaDanhSach = ds2,
                    });
                }
                if (!string.IsNullOrEmpty(mau.Ten))
                    kq.Add(mau);
            }
            return kq;
        }

        public static List<string> DongFname(string n, string m, string t, string q, string z)
        {
            var d = new List<string> { "N=" + n.Trim(), "M=" + m.Trim(), "T=" + t.Trim(), "Q=" + q.Trim() };
            if (!string.IsNullOrWhiteSpace(z))
                d.Add("Z=" + z.Trim());
            return d;
        }

        public static string TaoViec(string moiTruong, string thuMucRa, string thuVien, MauBienDang mau,
            string bango, double tDay, List<string> fname, bool chiHinh)
        {
            var tam = new JsonObject();
            tam.Set("bango", bango);
            tam.Set("bien_dang", mau.Ten);
            var thamSo = new JsonObject();
            foreach (OThamSo o in mau.ThamSo)
            {
                if (string.IsNullOrWhiteSpace(o.GiaTri))
                    continue;
                object v = DocGiaTri(o);
                if (o.TrongThamSo)
                    thamSo.Set(o.Ten, v);
                else
                    tam.Set(o.Ten, v);
            }
            tam.Set("tham_so", thamSo);
            tam.Set("t_day", tDay);
            tam.Set("fname", fname.Cast<object>().ToList());

            var viec = new JsonObject();
            viec.Set("moi_truong", moiTruong);
            viec.Set("thu_muc_ra", thuMucRa);
            viec.Set("thu_vien", new List<object> { thuVien });
            viec.Set("chi_hinh", chiHinh);
            viec.Set("tam", new List<object> { tam });
            return JsonLite.Serialize(viec);
        }

        public static KetQuaVe DocKetQua(string json)
        {
            var kq = new KetQuaVe();
            var o = JsonLite.Parse(json) as JsonObject;
            var tam = (o?.Get("ket_qua") as List<object>)?.OfType<JsonObject>().FirstOrDefault();
            if (tam == null)
            {
                kq.Loi = "ve.py không trả kết quả";
                return kq;
            }
            kq.Tep = tam.GetString("tep");
            kq.Loi = tam.GetString("loi");
            foreach (string k in new[] { "thieu_dim", "canh_bao" })
                foreach (object c in tam.Get(k) as List<object> ?? new List<object>())
                    kq.CanhBao.Add(c is string s ? s : GonJson(c));
            return kq;
        }

        public static bool DocSo(string s, out double so) =>
            double.TryParse((s ?? "").Trim().Replace(',', '.'), NumberStyles.Float, CultureInfo.InvariantCulture, out so);

        private static bool LaSo(string s) => DocSo(s, out _);

        private static object DocGiaTri(OThamSo o)
        {
            string s = o.GiaTri.Trim();
            if (!o.LaDanhSach && DocSo(s, out double so))
                return so;
            if (o.LaDanhSach && !s.StartsWith("["))
                s = "[" + s + "]";
            try
            {
                return JsonLite.Parse(s);
            }
            catch (FormatException)
            {
                throw new FormatException("Ô \"" + o.YNghia + "\" không phải số hay danh sách [..]: " + o.GiaTri);
            }
        }

        private static string GonJson(object v) => Regex.Replace(JsonLite.Serialize(v), @"\s+", " ").Trim()
            .Replace("[ ", "[").Replace(" ]", "]");

        public static double TinhRTb(CuonThongSo c) =>
            c.RTheoNgoai ? Math.Max(c.R - c.T / 2.0, 0.5) : c.R + c.T / 2.0;

        public static double TinhChieuDaiCuon(CuonThongSo c)
        {
            double rTb = TinhRTb(c);
            double arc = 2.0 * Math.PI * rTb * (c.Goc / 360.0);
            return c.ToanPhan ? arc : Math.Max(c.L1, 0) + arc + Math.Max(c.L2, 0);
        }

        public static List<Tuple<double, double>> TaoDuongTrungHoaCuon(CuonThongSo c, int buoc = 36)
        {
            var pts = new List<Tuple<double, double>>();
            double rTb = TinhRTb(c);
            if (c.ToanPhan)
            {
                double g = Math.Min(Math.Max(c.Goc, 5), 360) * Math.PI / 180.0;
                bool kin = c.Goc >= 359.5;
                double a0 = kin ? 0 : Math.PI / 2.0 - g / 2.0;
                double a1 = kin ? Math.PI * 2.0 : Math.PI / 2.0 + g / 2.0;
                int n = kin ? Math.Max(buoc, 40) : buoc;
                for (int i = 0; i <= n; i++)
                {
                    double a = a0 + (a1 - a0) * i / n;
                    pts.Add(Tuple.Create(rTb * Math.Cos(a), rTb + rTb * Math.Sin(a)));
                }
                return pts;
            }

            double l1 = Math.Max(c.L1, 0);
            double l2 = Math.Max(c.L2, 0);
            double dir = c.Huong >= 0 ? 1.0 : -1.0;
            double gRad = Math.Min(Math.Max(c.Goc, 5), 350) * Math.PI / 180.0;
            if (l1 > 0) pts.Add(Tuple.Create(-l1, 0.0));
            pts.Add(Tuple.Create(0.0, 0.0));
            double cyR = dir * rTb;
            double aStart = dir > 0 ? -Math.PI / 2.0 : Math.PI / 2.0;
            double aEnd = aStart + dir * gRad;
            for (int i = 1; i <= buoc; i++)
            {
                double a = aStart + (aEnd - aStart) * i / buoc;
                pts.Add(Tuple.Create(rTb * Math.Cos(a), cyR + rTb * Math.Sin(a)));
            }
            if (l2 > 0)
            {
                var pEnd = pts[pts.Count - 1];
                double tx = Math.Cos(aEnd + dir * Math.PI / 2.0);
                double ty = Math.Sin(aEnd + dir * Math.PI / 2.0);
                pts.Add(Tuple.Create(pEnd.Item1 + tx * l2, pEnd.Item2 + ty * l2));
            }
            return pts;
        }

        public static List<FnameVatLieu> DocCatalogFname(string gocOhta)
        {
            string tep = System.IO.Path.Combine(gocOhta, "01_Fname", "data", "catalog.csv");
            return System.IO.File.Exists(tep) ? ParseCatalogFname(System.IO.File.ReadAllLines(tep)) : new List<FnameVatLieu>();
        }

        public static List<FnameVatLieu> ParseCatalogFname(IEnumerable<string> lines)
        {
            var kq = new List<FnameVatLieu>();
            bool dau = true;
            foreach (string raw in lines ?? Array.Empty<string>())
            {
                string line = (raw ?? "").Trim();
                if (line.Length == 0) continue;
                if (dau && line.StartsWith("M,", StringComparison.OrdinalIgnoreCase)) { dau = false; continue; }
                dau = false;
                string[] c = line.Split(',');
                if (c.Length < 4) continue;
                var vl = new FnameVatLieu { M = c[0].Trim(), Loai = c[1].Trim(), Z = c[2].Trim() };
                foreach (string t in c[3].Split(new[] { ' ', '\t' }, StringSplitOptions.RemoveEmptyEntries))
                    vl.TList.Add(t.Trim());
                kq.Add(vl);
            }
            return kq;
        }

        public static Dictionary<string, double> DocBangTThuc(string gocOhta)
        {
            var kq = new Dictionary<string, double>(StringComparer.OrdinalIgnoreCase);
            string tep = System.IO.Path.Combine(gocOhta, "01_Fname", "data", "tam.csv");
            if (!System.IO.File.Exists(tep)) return kq;
            bool dau = true;
            foreach (string raw in System.IO.File.ReadAllLines(tep))
            {
                string line = (raw ?? "").Trim();
                if (line.Length == 0) continue;
                if (dau && line.StartsWith("Loai,", StringComparison.OrdinalIgnoreCase)) { dau = false; continue; }
                dau = false;
                string[] c = line.Split(',');
                if (c.Length >= 3 && DocSo(c[1], out double tDanhNghia) && DocSo(c[2], out double tThuc))
                    kq[c[0].Trim() + "|" + tDanhNghia.ToString("0.###", CultureInfo.InvariantCulture)] = tThuc;
            }
            return kq;
        }

        public static string KiemDieuKienCuon(CuonThongSo c, out bool hopLe, BangDieuKienCuon bang = null)
        {
            BangDieuKienCuon b = bang ?? BangDieuKienCuon.MacDinh();
            double rIn = c.RTheoNgoai ? c.R - c.T : c.R;
            double t = c.T;
            double l = c.Y;
            if (l <= 0 || t <= 0 || rIn <= 0)
            {
                hopLe = false;
                return "Thông số T, R trong, Y phải > 0.";
            }
            double rMayNhoMax = b.MayNho.Count > 0 ? b.MayNho.Max(m => m.RMax) : 300.0;
            if (rIn > rMayNhoMax)
            {
                if (l < b.MayLonLMax)
                {
                    hopLe = true;
                    return $"Đủ điều kiện (Máy lớn: R trong {rIn:0.#} > {rMayNhoMax:0.#}, Y < {b.MayLonLMax:0.#})";
                }
                hopLe = false;
                return $"Không đủ điều kiện máy lớn: Y = {l:0.#} phải < {b.MayLonLMax:0.#} mm";
            }

            MucDieuKienCuon muc = b.MayNho.OrderBy(m => m.TMax).FirstOrDefault(m => t <= m.TMax + 1e-6);
            if (muc == null)
            {
                double tMaxAll = b.MayNho.Count > 0 ? b.MayNho.Max(m => m.TMax) : 10.0;
                hopLe = false;
                return $"Không đủ điều kiện máy nhỏ: T = {t:0.#} > {tMaxAll:0.#} mm khi R trong <= {rMayNhoMax:0.#}";
            }
            if (rIn < muc.RMin - 1e-6)
            {
                hopLe = false;
                return $"Không đủ điều kiện máy nhỏ (T={t:0.#}): R trong = {rIn:0.#} phải >= {muc.RMin:0.#} mm";
            }
            if (l >= muc.LMax - 1e-6)
            {
                hopLe = false;
                return $"Không đủ điều kiện máy nhỏ (T={t:0.#}): Y = {l:0.#} phải < {muc.LMax:0.#} mm";
            }
            hopLe = true;
            return $"Đủ điều kiện (Máy nhỏ: R trong {rIn:0.#} ∈ [{muc.RMin:0.#},{muc.RMax:0.#}], Y < {muc.LMax:0.#})";
        }
    }
}
