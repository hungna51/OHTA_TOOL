using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;
using OhtaTool.Plugin.Core;

namespace TeamsTool.Core
{
    public sealed class AnhChuyen
    {
        public string TamId, LoaiNoiDung;
        public byte[] Byte;
    }

    public sealed class TepChuyen
    {
        public string Ten, Url;
        public string Id;
    }

    public static class ChuyenTiep
    {
        public static List<TinNhan> DocTinKenh(string json)
        {
            var kq = new List<TinNhan>();
            foreach (JsonObject goc in ((JsonLite.Parse(json) as JsonObject)?.Get("value") as List<object> ?? new List<object>()).OfType<JsonObject>())
            {
                var cacTin = new List<JsonObject> { goc };
                cacTin.AddRange((goc.Get("replies") as List<object> ?? new List<object>()).OfType<JsonObject>());
                foreach (TinNhan t in TraoDoi.DocTin("{\"value\":[" + string.Join(",", cacTin.Select(x => JsonLite.Serialize(x))) + "]}"))
                {
                    t.GocId = goc.GetString("id");
                    kq.Add(t);
                }
            }
            return kq;
        }

        public static DateTime? HoatDongCuoi(IEnumerable<TinNhan> chuoi) => chuoi.Max(t => t.Luc);

        public static List<TinNhan> TinCanChuyen(IEnumerable<TinNhan> tatCa, DateTime moc, ICollection<string> gocCuaDon) =>
            tatCa.Where(t => t.LaTinNguoi && t.Luc != null && t.Luc.Value > moc && gocCuaDon.Contains(t.GocId))
                 .OrderBy(t => t.Luc).ToList();

        public static string DauChuyen(string nhomNguon, TinNhan t) =>
            "[" + nhomNguon + "] " + t.Nguoi + " · " + (t.Luc?.ToString("dd/MM HH:mm") ?? "");

        private static string Gon(string s) => Regex.Replace(s ?? "", @"\s+", " ").Trim();

        public static bool DaChuyen(IEnumerable<TinNhan> dich, string nhomNguon, TinNhan t)
        {
            string dau = DauChuyen(nhomNguon, t), doan = Gon(t.Chu);
            if (doan.Length > 40) doan = doan.Substring(0, 40);
            return dich.Any(x => Gon(x.Chu).Contains(dau) && Gon(x.Chu).Contains(doan));
        }

        public static string HtmlChuyen(string html, IList<string> anh)
        {
            string s = Regex.Replace(html ?? "", @"<at\b[^>]*>(.*?)</at>", "@$1", RegexOptions.IgnoreCase | RegexOptions.Singleline);
            s = Regex.Replace(s, @"<attachment\b[^>]*>\s*</attachment>", "", RegexOptions.IgnoreCase);
            for (int i = 0; i < anh.Count; i++)
            {
                string goc = anh[i];
                s = Regex.Replace(s, "src=\"([^\"]+)\"", m =>
                    System.Net.WebUtility.HtmlDecode(m.Groups[1].Value) == goc ? "src=\"../hostedContents/" + (i + 1) + "/$value\"" : m.Value);
            }
            return s;
        }

        public static string LoaiAnh(byte[] b)
        {
            if (b != null && b.Length > 3 && b[0] == 0xFF && b[1] == 0xD8) return "image/jpeg";
            if (b != null && b.Length > 3 && b[0] == (byte)'G' && b[1] == (byte)'I' && b[2] == (byte)'F') return "image/gif";
            return "image/png";
        }

        public static List<NguoiTag> NguoiCanTag(DonTeams d, IEnumerable<CotList> cots, IEnumerable<NguoiTag> danhBa)
        {
            var ten = new HashSet<string>(cots.Where(c => c.Loai == "personOrGroup"
                                                         && (PhanTichTeams.BoDau(c.TieuDe).Contains("trien khai") || PhanTichTeams.BoDau(c.TieuDe).Contains("check")))
                                              .SelectMany(c => BangDon.TachNhan(d.TatCa.FirstOrDefault(kv => kv.Key == c.TieuDe).Value)));
            return danhBa.Where(n => ten.Contains(n.Ten)).GroupBy(n => n.Id).Select(g => g.First()).ToList();
        }

        public static string BodyChuyen(string dau, string htmlNoiDung, IEnumerable<AnhChuyen> anh, IEnumerable<TepChuyen> tep, IEnumerable<NguoiTag> tag = null)
        {
            var dsTag = (tag ?? Enumerable.Empty<NguoiTag>()).ToList();
            var (htmlTag, mentions) = TraoDoi.TagHtml(string.Join(" ", dsTag.Select(t => "@" + t.Ten)), dsTag);
            var dsTep = (tep ?? Enumerable.Empty<TepChuyen>()).Select(t => (Id: !string.IsNullOrEmpty(t.Id) ? t.Id : Guid.NewGuid().ToString(), t)).ToList();
            string html = "<p><b>" + TraoDoi.HtmlTraLoi(dau) + "</b></p>" + (mentions.Count > 0 ? "<p>" + htmlTag + "</p>" : "") + htmlNoiDung
                        + string.Concat(dsTep.Select(x => "<attachment id=\"" + x.Id + "\"></attachment>"));
            var b = new JsonObject();
            b.Set("contentType", "html");
            b.Set("content", html);
            var o = new JsonObject();
            o.Set("body", b);
            var dsAnh = (anh ?? Enumerable.Empty<AnhChuyen>()).ToList();
            if (dsAnh.Count > 0)
                o.Set("hostedContents", dsAnh.Select(a =>
                {
                    var h = new JsonObject();
                    h.Set("@microsoft.graph.temporaryId", a.TamId);
                    h.Set("contentBytes", Convert.ToBase64String(a.Byte));
                    h.Set("contentType", a.LoaiNoiDung);
                    return (object)h;
                }).ToList());
            if (dsTep.Count > 0)
                o.Set("attachments", dsTep.Select(x =>
                {
                    var a = new JsonObject();
                    a.Set("id", x.Id);
                    a.Set("contentType", "reference");
                    a.Set("contentUrl", x.t.Url);
                    a.Set("name", x.t.Ten);
                    return (object)a;
                }).ToList());
            return TraoDoi.GanMentions(JsonLite.Serialize(o), mentions);
        }

        public static string GuidTuETag(string eTag)
        {
            Match m = Regex.Match(eTag ?? "", @"\{?([0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12})\}?");
            return m.Success ? m.Groups[1].Value.ToLowerInvariant() : null;
        }

        public static string ThuMucTep(string nhomNguon, string title) =>
            Regex.Replace("Chuyển từ " + nhomNguon, "[\"*:<>?/\\\\|#%]", "_") + "/" + Regex.Replace(title ?? "don", "[\"*:<>?/\\\\|#%]", "_");
    }
}
