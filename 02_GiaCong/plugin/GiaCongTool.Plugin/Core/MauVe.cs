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
    }
}
