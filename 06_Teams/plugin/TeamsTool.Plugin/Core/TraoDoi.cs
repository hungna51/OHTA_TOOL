using System;
using System.Collections.Generic;
using System.Linq;
using OhtaTool.Plugin.Core;

namespace TeamsTool.Core
{
    public sealed class HoiThoai
    {
        public string ConvId, ChannelId, TeamInternalId;
    }

    public sealed class TinNhan
    {
        public string Id, Nguoi, Chu;
        public DateTime? Luc;
        public List<string> Anh = new List<string>();
        public List<TepDinhKem> Tep = new List<TepDinhKem>();
        public int SoTep => Tep.Count;
        public string Html = "";
        public string GocId;
        public bool LaTinNguoi = true;
    }

    public sealed class NguoiTag
    {
        public string Id { get; set; }
        public string Ten { get; set; }
    }

    public sealed class TepDinhKem
    {
        public string Ten, DuongDan;
    }

    public static class TraoDoi
    {
        public static List<HoiThoai> DocHoiThoai(string meta)
        {
            var kq = new List<HoiThoai>();
            if (string.IsNullOrWhiteSpace(meta)) return kq;
            JsonObject o;
            try { o = JsonLite.Parse(meta) as JsonObject; }
            catch (Exception) { return kq; }
            foreach (JsonObject x in (o?.Get("v1") as List<object> ?? new List<object>()).OfType<JsonObject>())
            {
                var h = new HoiThoai { ConvId = x.Get("conversationId")?.ToString(), ChannelId = x.GetString("channelId"), TeamInternalId = x.GetString("teamId") };
                if (!string.IsNullOrEmpty(h.ConvId) && !string.IsNullOrEmpty(h.ChannelId) && !string.IsNullOrEmpty(h.TeamInternalId)) kq.Add(h);
            }
            return kq;
        }

        private static TinNhan DocMotTin(JsonObject m)
        {
            var from = m.Get("from") as JsonObject;
            string nguoi = (from?.Get("user") as JsonObject)?.GetString("displayName")
                        ?? (from?.Get("application") as JsonObject)?.GetString("displayName") ?? "";
            var body = m.Get("body") as JsonObject;
            string chu = body?.GetString("content") ?? "";
            bool html = body?.GetString("contentType") == "html";
            var t = new TinNhan
            {
                Id = m.GetString("id"),
                Nguoi = nguoi,
                Chu = html ? PhanTichTeams.BoHtml(chu) : chu,
                Luc = PhanTichTeams.DocNgay(m.GetString("createdDateTime")),
                Anh = html ? AnhTrongTin(chu) : new List<string>(),
                Tep = (m.Get("attachments") as List<object> ?? new List<object>()).OfType<JsonObject>()
                        .Where(a => a.GetString("contentType") == "reference" && !string.IsNullOrEmpty(a.GetString("contentUrl")))
                        .Select(a => new TepDinhKem { Ten = a.GetString("name") ?? "tệp", DuongDan = a.GetString("contentUrl") }).ToList(),
                Html = html ? chu : HtmlTraLoi(chu),
                GocId = m.GetString("replyToId") ?? m.GetString("id"),
                LaTinNguoi = (m.GetString("messageType") ?? "message") == "message",
            };
            return t;
        }

        public static List<string> AnhTrongTin(string html) =>
            System.Text.RegularExpressions.Regex.Matches(html ?? "", "<img[^>]*?\\ssrc=\"([^\"]+)\"", System.Text.RegularExpressions.RegexOptions.IgnoreCase)
                .Cast<System.Text.RegularExpressions.Match>()
                .Select(x => System.Net.WebUtility.HtmlDecode(x.Groups[1].Value))
                .Where(u => u.StartsWith("https://graph.microsoft.com/", StringComparison.OrdinalIgnoreCase) && u.Contains("/hostedContents/"))
                .Distinct().ToList();

        public static string MaShare(string url) =>
            "u!" + Convert.ToBase64String(System.Text.Encoding.UTF8.GetBytes(url ?? "")).TrimEnd('=').Replace('/', '_').Replace('+', '-');

        public static List<HoiThoai> KenhPhoBien(IEnumerable<DonTeams> don, int soKenh = 2) =>
            don.SelectMany(d => DocHoiThoai(d.HoiThoaiMeta))
               .GroupBy(h => h.ChannelId + "|" + h.TeamInternalId)
               .OrderByDescending(g => g.Count()).ThenBy(g => g.Key, StringComparer.Ordinal)
               .Take(soKenh)
               .Select(g => new HoiThoai { ChannelId = g.First().ChannelId, TeamInternalId = g.First().TeamInternalId })
               .ToList();

        public static string ThemHoiThoai(string meta, HoiThoai moi)
        {
            var ds = new List<object>();
            foreach (HoiThoai h in DocHoiThoai(meta).Concat(new[] { moi }))
            {
                var o = new JsonObject();
                o.Set("conversationId", h.ConvId);
                o.Set("channelId", h.ChannelId);
                o.Set("teamId", h.TeamInternalId);
                ds.Add(o);
            }
            var goc = new JsonObject();
            goc.Set("v1", ds);
            return JsonLite.Serialize(goc).Trim();
        }

        public static string HtmlMoDau(string title, string webUrl, string chu, string htmlChu = null)
        {
            webUrl = PhanTichTeams.UrlMoDon(webUrl);
            string ve = string.IsNullOrEmpty(webUrl) ? "<b>Về đơn " + HtmlTraLoi(title) + "</b>"
                                                     : "<b>Về đơn <a href=\"" + webUrl.Replace("\"", "%22") + "\">" + HtmlTraLoi(title) + "</a></b>";
            return "<p>" + ve + "</p><p>" + (htmlChu ?? HtmlTraLoi(chu)) + "</p>";
        }

        public static string BodyMoDau(string html, string tabId, string title)
        {
            var b = new JsonObject();
            b.Set("contentType", "html");
            var o = new JsonObject();
            if (string.IsNullOrEmpty(tabId))
            {
                b.Set("content", html);
                o.Set("body", b);
                return JsonLite.Serialize(o);
            }
            string id = "tab::" + tabId;
            b.Set("content", html + "<attachment id=\"" + id + "\"></attachment>");
            var the = new JsonObject();
            the.Set("id", id);
            the.Set("contentType", "tabReference");
            the.Set("name", "Về: " + title);
            o.Set("body", b);
            o.Set("attachments", new List<object> { the });
            return JsonLite.Serialize(o);
        }

        public static JsonObject TaoDinhKemTheAdaptive(string title, string webUrl, string idThe)
        {
            webUrl = PhanTichTeams.UrlMoDon(webUrl);
            var chu = new JsonObject();
            chu.Set("type", "TextBlock");
            chu.Set("text", "📋 Về: " + title);
            chu.Set("weight", "Bolder");
            chu.Set("wrap", true);
            var the = new JsonObject();
            the.Set("$schema", "http://adaptivecards.io/schemas/adaptive-card.json");
            the.Set("type", "AdaptiveCard");
            the.Set("version", "1.4");
            the.Set("body", new List<object> { chu });
            if (!string.IsNullOrEmpty(webUrl))
            {
                var mo = new JsonObject();
                mo.Set("type", "Action.OpenUrl");
                mo.Set("title", "Mở đơn " + title);
                mo.Set("url", webUrl);
                the.Set("selectAction", mo);
                the.Set("actions", new List<object> { mo });
            }
            var dk = new JsonObject();
            dk.Set("id", idThe);
            dk.Set("contentType", "application/vnd.microsoft.card.adaptive");
            dk.Set("contentUrl", null);
            dk.Set("name", null);
            dk.Set("content", JsonLite.Serialize(the).Trim());
            return dk;
        }

        public static string BodyMoDauThe(string html, string title, string webUrl, string idThe)
        {
            JsonObject dk = TaoDinhKemTheAdaptive(title, webUrl, idThe);
            var b = new JsonObject();
            b.Set("contentType", "html");
            b.Set("content", html + "<attachment id=\"" + idThe + "\"></attachment>");
            var o = new JsonObject();
            o.Set("body", b);
            o.Set("attachments", new List<object> { dk });
            return JsonLite.Serialize(o);
        }

        public static List<TinNhan> DocTin(string json)
        {
            var goc = JsonLite.Parse(json) as JsonObject;
            if (goc == null) return new List<TinNhan>();
            var ds = goc.Get("value") is List<object> v ? v.OfType<JsonObject>() : new[] { goc };
            return ds.Where(m => m.Get("deletedDateTime") == null).Select(DocMotTin)
                     .OrderBy(t => t.Luc ?? DateTime.MinValue).ToList();
        }

        public static List<TepDinhKem> DocTep(string json) =>
            ((JsonLite.Parse(json) as JsonObject)?.Get("value") as List<object> ?? new List<object>()).OfType<JsonObject>()
                .Select(t => new TepDinhKem { Ten = t.GetString("FileName"), DuongDan = t.GetString("ServerRelativeUrl") })
                .Where(t => !string.IsNullOrEmpty(t.Ten) && !string.IsNullOrEmpty(t.DuongDan)).ToList();

        public static string UrlTaiTep(string web, string duongDan) =>
            web + "/_api/web/GetFileByServerRelativePath(decodedurl='" + Uri.EscapeDataString((duongDan ?? "").Replace("'", "''")) + "')/$value";

        public static string UrlThemTep(string web, string listId, string itemId, string tenTep) =>
            web + "/_api/web/lists(guid'" + listId + "')/items(" + Uri.EscapeDataString(itemId) + ")/AttachmentFiles/add(FileName='"
            + Uri.EscapeDataString((tenTep ?? "").Replace("'", "''")) + "')";

        public static string TenTepKhongTrung(string ten, IEnumerable<string> daCo)
        {
            string sach = string.Concat((ten ?? "").Trim().Split(System.IO.Path.GetInvalidFileNameChars())).Trim();
            if (sach.Length == 0) sach = "tep";
            var tap = new HashSet<string>(daCo ?? Enumerable.Empty<string>(), StringComparer.OrdinalIgnoreCase);
            if (!tap.Contains(sach)) return sach;
            string goc = System.IO.Path.GetFileNameWithoutExtension(sach);
            string ext = System.IO.Path.GetExtension(sach);
            for (int i = 2; ; i++)
            {
                string thu = goc + " (" + i + ")" + ext;
                if (!tap.Contains(thu)) return thu;
            }
        }

        public static string TenTepSharePoint(string ten)
        {
            string s = System.Text.RegularExpressions.Regex.Replace((ten ?? "").Trim(), "[\"*:<>?/\\\\|#%]", "_").Trim();
            return s.Length > 0 ? s : "tep";
        }

        public static string ThuMucTepDon(string title)
        {
            string s = System.Text.RegularExpressions.Regex.Replace((title ?? "").Trim(), "[\"*:<>?/\\\\|#%]", "_").Trim();
            return "Đơn " + (s.Length > 0 ? s : "don");
        }

        public static string BodyTinKemTep(string chu, IEnumerable<NguoiTag> tags, IList<AnhChuyen> anh, IList<TepChuyen> tep,
                                            string dauHtml = null, JsonObject theAdaptive = null)
        {
            var (htmlTag, mentions) = TagHtml(chu ?? "", tags);
            var sb = new System.Text.StringBuilder();
            if (!string.IsNullOrEmpty(dauHtml)) sb.Append(dauHtml);
            if (htmlTag.Length > 0) sb.Append("<p>").Append(htmlTag).Append("</p>");
            var dsAnh = anh ?? new List<AnhChuyen>();
            foreach (AnhChuyen a in dsAnh)
                sb.Append("<p><img src=\"../hostedContents/").Append(a.TamId).Append("/$value\" alt=\"image\"></p>");
            var attachments = new List<object>();
            if (theAdaptive != null)
            {
                string idThe = theAdaptive.GetString("id");
                if (!string.IsNullOrEmpty(idThe))
                {
                    sb.Append("<attachment id=\"").Append(idThe).Append("\"></attachment>");
                    attachments.Add(theAdaptive);
                }
            }
            foreach (TepChuyen f in tep ?? new List<TepChuyen>())
            {
                string id = !string.IsNullOrEmpty(f.Id) ? f.Id : Guid.NewGuid().ToString("D");
                sb.Append("<attachment id=\"").Append(id).Append("\"></attachment>");
                var a = new JsonObject();
                a.Set("id", id);
                a.Set("contentType", "reference");
                a.Set("contentUrl", f.Url);
                a.Set("name", f.Ten);
                attachments.Add(a);
            }
            var b = new JsonObject();
            b.Set("contentType", "html");
            b.Set("content", sb.ToString());
            var o = new JsonObject();
            o.Set("body", b);
            if (dsAnh.Count > 0)
                o.Set("hostedContents", dsAnh.Select(a =>
                {
                    var h = new JsonObject();
                    h.Set("@microsoft.graph.temporaryId", a.TamId);
                    h.Set("contentBytes", Convert.ToBase64String(a.Byte));
                    h.Set("contentType", a.LoaiNoiDung);
                    return (object)h;
                }).ToList());
            if (attachments.Count > 0) o.Set("attachments", attachments);
            return GanMentions(JsonLite.Serialize(o), mentions);
        }

        public static string HtmlTraLoi(string chu) =>
            string.Join("<br>", (chu ?? "").Trim().Replace("&", "&amp;").Replace("<", "&lt;").Replace(">", "&gt;").Replace("\"", "&quot;")
                                             .Replace("\r\n", "\n").Split('\n'));

        public static string BodyTraLoi(string chu, IEnumerable<NguoiTag> tags = null)
        {
            var (html, mentions) = TagHtml(chu, tags);
            var b = new JsonObject();
            b.Set("contentType", "html");
            b.Set("content", html);
            var o = new JsonObject();
            o.Set("body", b);
            return GanMentions(JsonLite.Serialize(o), mentions);
        }

        public static (string Html, List<object> Mentions) TagHtml(string chu, IEnumerable<NguoiTag> tags)
        {
            string html = HtmlTraLoi(chu);
            var mentions = new List<object>();
            foreach (NguoiTag t in (tags ?? Enumerable.Empty<NguoiTag>()).Where(x => !string.IsNullOrEmpty(x.Id) && !string.IsNullOrEmpty(x.Ten))
                                                                         .GroupBy(x => x.Id).Select(g => g.First()).OrderByDescending(x => x.Ten.Length))
            {
                string ten = HtmlTraLoi(t.Ten), tim = "@" + ten;
                if (!html.Contains(tim)) continue;
                int id = mentions.Count;
                html = html.Replace(tim, "<at id=\"" + id + "\">" + ten + "</at>");
                var user = new JsonObject();
                user.Set("id", t.Id);
                user.Set("displayName", t.Ten);
                user.Set("userIdentityType", "aadUser");
                var ai = new JsonObject();
                ai.Set("user", user);
                var m = new JsonObject();
                m.Set("id", id);
                m.Set("mentionText", t.Ten);
                m.Set("mentioned", ai);
                mentions.Add(m);
            }
            return (html, mentions);
        }

        public static string GanMentions(string bodyJson, List<object> mentions)
        {
            if (mentions == null || mentions.Count == 0) return bodyJson;
            var o = (JsonObject)JsonLite.Parse(bodyJson);
            o.Set("mentions", mentions);
            return JsonLite.Serialize(o);
        }

        public static List<NguoiTag> DocNguoiTag(string json) =>
            ((JsonLite.Parse(json) as JsonObject)?.Get("value") as List<object> ?? new List<object>()).OfType<JsonObject>()
                .Where(u => !Equals(u.Get("accountEnabled"), false))
                .Select(u => new NguoiTag { Id = u.GetString("id"), Ten = u.GetString("displayName") })
                .Where(n => !string.IsNullOrEmpty(n.Id) && !string.IsNullOrEmpty(n.Ten))
                .OrderBy(n => n.Ten, StringComparer.CurrentCulture).ToList();

        public static (int ViTri, string Tim) DoanTag(string chu, int conTro)
        {
            chu = chu ?? "";
            conTro = Math.Max(0, Math.Min(conTro, chu.Length));
            int a = chu.LastIndexOf('@', Math.Max(0, conTro - 1));
            if (conTro == 0 || a < 0) return (-1, null);
            if (a > 0 && !char.IsWhiteSpace(chu[a - 1])) return (-1, null);
            string tim = chu.Substring(a + 1, conTro - a - 1);
            if (tim.Length > 30 || tim.Contains('\n') || tim.Contains('\r')) return (-1, null);
            return (a, tim);
        }

        public static string DauVanTayTep(IEnumerable<TepDinhKem> ds)
        {
            if (ds == null) return "";
            return string.Join("\n", ds.Where(t => t != null).Select(t => (t.Ten ?? "") + "|" + (t.DuongDan ?? "")));
        }

        public static string DauVanTayChuoi(IEnumerable<TinNhan> ds)
        {
            if (ds == null) return "";
            return string.Join("\n", ds.Where(t => t != null).Select(t => string.Join("|",
                t.Id ?? "",
                t.Luc?.Ticks.ToString() ?? "",
                t.Nguoi ?? "",
                t.Chu ?? "",
                (t.Anh?.Count ?? 0).ToString(),
                string.Join(",", (t.Tep ?? Enumerable.Empty<TepDinhKem>()).Select(f => f?.Ten ?? "")))));
        }
    }
}
