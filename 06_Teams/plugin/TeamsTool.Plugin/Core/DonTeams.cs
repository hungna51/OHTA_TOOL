using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Net;
using System.Text;
using System.Text.RegularExpressions;
using OhtaTool.Plugin.Core;

namespace TeamsTool.Core
{
    public sealed class TabTeams
    {
        public string Id, Ten, ListUrl, EntityId, WebUrl;
    }

    public sealed class CotList
    {
        public string Ten, TieuDe, Loai;
        public List<string> LuaChon = new List<string>();
        public bool ChonNhieu;
        public bool CoGio;
        public bool ChuHtml;
        public bool NhieuDong;

        public bool SuaDuoc =>
            Loai == "number" || Loai == "choice" || Loai == "boolean" || Loai == "dateTime" || Loai == "personOrGroup" || (Loai == "text" && !ChuHtml);
    }

    public sealed class CotChinh
    {
        public string Han, TrangThai, StatusJp, TrienKhai, Check;
    }

    public sealed class DonTeams
    {
        public string Id, WebUrl, Title, TrangThai, StatusJp, TrienKhai, Check;
        public string ETag;
        public DateTime? Han;
        public bool DaXong;
        public Dictionary<string, object> Tho = new Dictionary<string, object>();
        public string HoiThoaiMeta = "";
        public string HoiThoaiCot = "";
        public bool CoTep;
        public List<KeyValuePair<string, string>> TatCa = new List<KeyValuePair<string, string>>();

        public bool CuaToi(string ten) =>
            !string.IsNullOrEmpty(ten) && ((TrienKhai ?? "").Contains(ten) || (Check ?? "").Contains(ten));
    }

    public static class PhanTichTeams
    {
        private static List<object> Mang(object o, string key) => (o as JsonObject)?.Get(key) as List<object> ?? new List<object>();

        public static (string Tenant, string Client) DocMa(string json)
        {
            var o = JsonLite.Parse(json) as JsonObject;
            return ((o?.GetString("tenantId") ?? "").Trim(), (o?.GetString("clientId") ?? "").Trim());
        }

        public static string GhiMa(string tenant, string client)
        {
            var o = new JsonObject();
            o.Set("tenantId", (tenant ?? "").Trim());
            o.Set("clientId", (client ?? "").Trim());
            return JsonLite.Serialize(o);
        }

        public static List<KeyValuePair<string, string>> DocDanhSach(string json)
        {
            return Mang(JsonLite.Parse(json), "value").OfType<JsonObject>()
                .Select(v => new KeyValuePair<string, string>(v.GetString("id"), v.GetString("displayName")))
                .Where(kv => !string.IsNullOrEmpty(kv.Key)).ToList();
        }

        public static string TrangSau(string json) => (JsonLite.Parse(json) as JsonObject)?.GetString("@odata.nextLink");

        public static List<TabTeams> DocTab(string json)
        {
            var kq = new List<TabTeams>();
            foreach (JsonObject t in Mang(JsonLite.Parse(json), "value").OfType<JsonObject>())
            {
                var cfg = t.Get("configuration") as JsonObject;
                string chuoi = string.Join(" ", cfg?.GetString("contentUrl"), cfg?.GetString("websiteUrl"), cfg?.GetString("entityId"), t.GetString("webUrl"));
                kq.Add(new TabTeams
                {
                    Id = t.GetString("id"),
                    Ten = t.GetString("displayName") ?? "?",
                    ListUrl = TimUrlList(chuoi),
                    EntityId = cfg?.GetString("entityId"),
                    WebUrl = t.GetString("webUrl"),
                });
            }
            return kq;
        }

        private static readonly Regex UrlList = new Regex(@"https://[^\s""'&?#]+?/Lists/[^/\s""'&?#]+", RegexOptions.IgnoreCase);

        private static readonly Regex ThamSoFileBrowser = new Regex(@"[?&]fileBrowser=([^&]+)", RegexOptions.IgnoreCase);

        public static string TimUrlList(string s)
        {
            Match fb = ThamSoFileBrowser.Match(s ?? "");
            if (fb.Success)
            {
                try
                {
                    var o = JsonLite.Parse(Uri.UnescapeDataString(fb.Groups[1].Value)) as JsonObject;
                    var byPath = ((((o?.Get("entry") as JsonObject)?.Get("sharePoint")) as JsonObject)?.Get("byPath")) as JsonObject;
                    string list = byPath?.GetString("list"), web = byPath?.GetString("web");
                    if (!string.IsNullOrEmpty(list) && list.IndexOf("/Lists/", StringComparison.OrdinalIgnoreCase) >= 0)
                    {
                        if (list.StartsWith("http", StringComparison.OrdinalIgnoreCase)) return list;
                        if (Uri.TryCreate(web, UriKind.Absolute, out Uri w)) return w.Scheme + "://" + w.Host + list;
                    }
                }
                catch (Exception) { }
            }
            for (int i = 0; i < 4 && !string.IsNullOrEmpty(s); i++)
            {
                Match m = UrlList.Match(s);
                if (m.Success) return m.Value;
                string giai = Uri.UnescapeDataString(s);
                if (giai == s) break;
                s = giai;
            }
            return null;
        }

        public static (string Host, string DuongSite) TachSite(string listUrl)
        {
            var u = new Uri(listUrl);
            string p = Uri.UnescapeDataString(u.AbsolutePath);
            int i = p.IndexOf("/Lists/", StringComparison.OrdinalIgnoreCase);
            return (u.Host, (i > 0 ? p.Substring(0, i) : "").TrimEnd('/'));
        }

        private static string ChuanUrl(string s) => Uri.UnescapeDataString(s ?? "").TrimEnd('/').ToLowerInvariant();

        public static string TimListId(string json, string listUrl)
        {
            string can = ChuanUrl(listUrl);
            return Mang(JsonLite.Parse(json), "value").OfType<JsonObject>()
                .FirstOrDefault(l => ChuanUrl(l.GetString("webUrl")) == can)?.GetString("id");
        }

        public static string TimListNguoi(string json) =>
            Mang(JsonLite.Parse(json), "value").OfType<JsonObject>()
                .FirstOrDefault(l => (l.GetString("webUrl") ?? "").TrimEnd('/').EndsWith("/_catalogs/users", StringComparison.OrdinalIgnoreCase))?.GetString("id");

        private static readonly string[] CotHeThong ={ "Attachments", "ContentType", "_ColorTag", "ComplianceAssetId", "Edit", "LinkTitle", "LinkTitleNoMenu", "DocIcon", "ItemChildCount", "FolderChildCount", "AppAuthor", "AppEditor" };
        private static readonly string[] LoaiCot ={ "personOrGroup", "dateTime", "choice", "lookup", "boolean", "number", "text" };

        public static List<CotList> DocCot(string json)
        {
            var kq = new List<CotList>();
            foreach (JsonObject c in Mang(JsonLite.Parse(json), "value").OfType<JsonObject>())
            {
                string ten = c.GetString("name");
                if (string.IsNullOrEmpty(ten) || Equals(c.Get("hidden"), true) || CotHeThong.Contains(ten)
                    || ten.StartsWith("teamsConversationMetadata", StringComparison.Ordinal) || ten.StartsWith("_FormSourceId", StringComparison.Ordinal)) continue;
                if (Equals(c.Get("readOnly"), true) && ten != "Title") continue;
                var cot = new CotList { Ten = ten, TieuDe = c.GetString("displayName") ?? ten,
                                        Loai = LoaiCot.FirstOrDefault(l => c.Get(l) != null) ?? "khac" };
                if (c.Get("choice") is JsonObject ch)
                {
                    cot.LuaChon = (ch.Get("choices") as List<object> ?? new List<object>()).OfType<string>().ToList();
                    cot.ChonNhieu = Equals(ch.Get("allowMultiple"), true) || ch.GetString("displayAs") == "checkBoxes";
                }
                if (c.Get("dateTime") is JsonObject dt) cot.CoGio = dt.GetString("format") == "dateTime";
                if (c.Get("personOrGroup") is JsonObject ng) cot.ChonNhieu = Equals(ng.Get("allowMultipleSelection"), true);
                if (c.Get("text") is JsonObject tx)
                {
                    cot.ChuHtml = tx.GetString("textType") == "richText";
                    cot.NhieuDong = Equals(tx.Get("allowMultipleLines"), true);
                }
                kq.Add(cot);
            }
            return kq;
        }

        public static string BoDau(string s)
        {
            var sb = new StringBuilder();
            foreach (char ch in (s ?? "").Normalize(NormalizationForm.FormD))
                if (CharUnicodeInfo.GetUnicodeCategory(ch) != UnicodeCategory.NonSpacingMark) sb.Append(ch);
            return sb.ToString().Normalize(NormalizationForm.FormC).Replace('đ', 'd').Replace('Đ', 'D').ToLowerInvariant().Trim();
        }

        public static CotChinh KhopCot(List<CotList> cots)
        {
            string Tim(Func<string, bool> khop, string uuTienLoai = null) =>
                (cots.FirstOrDefault(c => khop(BoDau(c.TieuDe)) && (uuTienLoai == null || c.Loai == uuTienLoai))
                 ?? cots.FirstOrDefault(c => khop(BoDau(c.TieuDe))))?.Ten;
            return new CotChinh
            {
                Han = Tim(t => t.Contains("han hoan thanh"), "dateTime"),
                TrangThai = Tim(t => t == "trang thai" || t.StartsWith("trang thai")),
                StatusJp = Tim(t => t.Contains("ステータス")),
                TrienKhai = Tim(t => t.Contains("trien khai"), "personOrGroup"),
                Check = Tim(t => t.Contains("check"), "personOrGroup"),
            };
        }

        public static string GiaTri(JsonObject f, CotList c, Func<string, string> tenNguoi)
        {
            object v = f.Get(c.Ten);
            if (v == null)
            {
                object id = f.Get(c.Ten + "LookupId");
                if (id is List<object> ds) return string.Join(", ", ds.Select(x => tenNguoi(x?.ToString())));
                return id == null ? "" : tenNguoi(id.ToString());
            }
            switch (v)
            {
                case List<object> ds:
                    return string.Join(", ", ds.Select(x => x is JsonObject o ? o.GetString("LookupValue") ?? o.GetString("Email") : x?.ToString())
                                               .Where(x => !string.IsNullOrEmpty(x)));
                case JsonObject o:
                    return o.GetString("LookupValue") ?? o.GetString("Email") ?? tenNguoi(o.Get("LookupId")?.ToString());
                case bool b:
                    return b ? "Có" : "Không";
                case string s when c.Loai == "dateTime":
                    return DocNgay(s)?.ToString(c.CoGio ? "dd/MM/yyyy HH:mm" : "dd/MM/yyyy") ?? s;
                case string s:
                    return s.Contains("<") ? BoHtml(s) : s.Trim();
                default:
                    return v.ToString();
            }
        }

        public static DateTime? DocNgay(string s) =>
            DateTime.TryParse(s, CultureInfo.InvariantCulture, DateTimeStyles.AdjustToUniversal | DateTimeStyles.AssumeUniversal, out DateTime d)
                ? d.ToLocalTime() : (DateTime?)null;

        public static string UrlMoDon(string webUrl) =>
            string.IsNullOrEmpty(webUrl) ? webUrl : Regex.Replace(webUrl, @"/(\d+)_\.000$", "/DispForm.aspx?ID=$1");

        public static string UrlTeamsMoDon(TabTeams tab, string kenhId, string itemId, string dispFormUrl, string title = null)
        {
            string urlDon = UrlMoDon(dispFormUrl);
            if (!string.IsNullOrEmpty(urlDon) && urlDon.StartsWith("https://teams.microsoft.com/l/entity/", StringComparison.OrdinalIgnoreCase))
            {
                Match mw = Regex.Match(urlDon, @"[?&]webUrl=([^&]+)", RegexOptions.IgnoreCase);
                if (mw.Success) urlDon = UrlMoDon(Uri.UnescapeDataString(mw.Groups[1].Value));
            }
            if (tab == null || string.IsNullOrEmpty(itemId)) return urlDon;
            string entityId = !string.IsNullOrEmpty(tab.EntityId) ? tab.EntityId : tab.Id;
            string goc = null;
            var ctx = new JsonObject();
            if (!string.IsNullOrEmpty(tab.WebUrl) && tab.WebUrl.StartsWith("https://teams.microsoft.com/l/entity/", StringComparison.OrdinalIgnoreCase))
            {
                int hoi = tab.WebUrl.IndexOf('?');
                goc = hoi >= 0 ? tab.WebUrl.Substring(0, hoi) : tab.WebUrl;
                if (hoi >= 0)
                {
                    Match m = Regex.Match(tab.WebUrl.Substring(hoi + 1), @"(?:^|&)context=([^&]+)", RegexOptions.IgnoreCase);
                    if (m.Success)
                    {
                        try { if (JsonLite.Parse(Uri.UnescapeDataString(m.Groups[1].Value)) is JsonObject cu) ctx = cu; }
                        catch (Exception) { }
                    }
                }
            }
            else if (!string.IsNullOrEmpty(entityId))
                goc = "https://teams.microsoft.com/l/entity/2a527703-1f6f-4559-a332-d8a7d288cd88/" + Uri.EscapeDataString(entityId);
            if (string.IsNullOrEmpty(goc)) return urlDon;

            ctx.Set("subEntityId", itemId);
            if (!string.IsNullOrEmpty(kenhId) && string.IsNullOrEmpty(ctx.GetString("channelId")))
                ctx.Set("channelId", kenhId);
            string ctxJson = "{" + string.Join(",", ctx.Items.Where(kv => kv.Value != null)
                .Select(kv => JsonLite.Serialize(kv.Key).Trim() + ":" + JsonLite.Serialize(kv.Value).Trim())) + "}";
            string web = !string.IsNullOrEmpty(urlDon) ? urlDon : (tab.ListUrl ?? "");
            string nhan = !string.IsNullOrEmpty(title) ? title : (tab.Ten ?? "");
            return goc + "?webUrl=" + Uri.EscapeDataString(web)
                       + "&label=" + Uri.EscapeDataString(nhan)
                       + "&context=" + Uri.EscapeDataString(ctxJson);
        }

        public static List<DonTeams> DocDon(string json, List<CotList> cots, CotChinh chinh, Func<string, string> tenNguoi)
        {
            var kq = new List<DonTeams>();
            foreach (JsonObject it in Mang(JsonLite.Parse(json), "value").OfType<JsonObject>())
            {
                var f = it.Get("fields") as JsonObject;
                if (f == null) continue;
                string Gt(string ten) { CotList c = cots.FirstOrDefault(x => x.Ten == ten); return c == null ? "" : GiaTri(f, c, tenNguoi); }

                var d = new DonTeams
                {
                    Id = it.GetString("id"),
                    ETag = it.GetString("eTag"),
                    WebUrl = UrlMoDon(it.GetString("webUrl")),
                    HoiThoaiMeta = f.Items.FirstOrDefault(kv => kv.Key.StartsWith("teamsConversationMetadata", StringComparison.Ordinal)).Value as string ?? "",
                    HoiThoaiCot = f.Items.FirstOrDefault(kv => kv.Key.StartsWith("teamsConversationMetadata", StringComparison.Ordinal)).Key ?? "",
                    CoTep = Equals(f.Get("Attachments"), true),
                    Title = f.GetString("Title") ?? "",
                    TrangThai = Gt(chinh.TrangThai),
                    StatusJp = Gt(chinh.StatusJp),
                    TrienKhai = Gt(chinh.TrienKhai),
                    Check = Gt(chinh.Check),
                    Han = chinh.Han == null ? null : DocNgay(f.GetString(chinh.Han)),
                };
                d.DaXong = d.TrangThai.Split(',').Any(x => BoDau(x) == "da hoan thanh" || BoDau(x) == "stop")
                        || d.StatusJp.Split(',').Any(x => x.Trim() == "完了" || x.Trim() == "キャンセル");
                foreach (CotList c in cots)
                {
                    object tho = f.Get(c.Ten) ?? (c.Loai == "personOrGroup" ? f.Get(c.Ten + "LookupId") : null);
                    if (c.SuaDuoc && tho != null) d.Tho[c.Ten] = tho;
                    string g = GiaTri(f, c, tenNguoi);
                    if (g.Length > 0) d.TatCa.Add(new KeyValuePair<string, string>(c.TieuDe, g));
                }
                kq.Add(d);
            }
            return kq;
        }

        public sealed class ThoList
        {
            public string Cot = "";
            public List<string> Nguoi = new List<string>(), Dong = new List<string>();
        }

        public static List<string> IdNguoiCan(ThoList t)
        {
            var cotNguoi = new HashSet<string>(DocCot(t.Cot).Where(c => c.Loai == "personOrGroup").Select(c => c.Ten + "LookupId"));
            var kq = new HashSet<string>();
            foreach (string trang in t.Dong)
                foreach (JsonObject it in Mang(JsonLite.Parse(trang), "value").OfType<JsonObject>())
                    foreach (var kv in (it.Get("fields") as JsonObject)?.Items ?? new List<KeyValuePair<string, object>>())
                    {
                        if (!cotNguoi.Contains(kv.Key)) continue;
                        if (kv.Value is List<object> ds) foreach (object x in ds) { if (x != null) kq.Add(x.ToString()); }
                        else if (kv.Value != null) kq.Add(kv.Value.ToString());
                    }
            return kq.OrderBy(x => x, StringComparer.Ordinal).ToList();
        }

        public static List<DonTeams> DocToanBo(ThoList t)
        {
            var cots = DocCot(t.Cot);
            var chinh = KhopCot(cots);
            var nguoi = new Dictionary<string, string>();
            foreach (string trang in t.Nguoi)
                foreach (var kv in DocNguoi(trang)) nguoi[kv.Key] = kv.Value;
            var kq = new List<DonTeams>();
            foreach (string trang in t.Dong)
                kq.AddRange(DocDon(trang, cots, chinh, id => id != null && nguoi.TryGetValue(id, out string ten) ? ten : "#" + id));
            return kq;
        }

        public static Dictionary<string, string> DocNguoi(string json)
        {
            var kq = new Dictionary<string, string>();
            foreach (JsonObject it in Mang(JsonLite.Parse(json), "value").OfType<JsonObject>())
            {
                string ten = (it.Get("fields") as JsonObject)?.GetString("Title");
                if (it.GetString("id") != null && ten != null) kq[it.GetString("id")] = ten;
            }
            return kq;
        }

        public static string BoHtml(string html)
        {
            if (string.IsNullOrEmpty(html)) return "";
            string s = Regex.Replace(html, @"<(br|/p|/div)\s*/?>", "\n", RegexOptions.IgnoreCase);
            s = Regex.Replace(s, "<[^>]+>", "");
            s = WebUtility.HtmlDecode(s).Replace('\u00A0', ' ');
            s = Regex.Replace(s, @"[ \t ]+", " ");
            s = Regex.Replace(s, @"\s*\n\s*", "\n");
            return s.Trim();
        }

        public static (string Access, string Refresh, int HetSau) DocToken(string json)
        {
            var o = JsonLite.Parse(json) as JsonObject;
            int.TryParse(o?.Get("expires_in")?.ToString(), out int het);
            return (o?.GetString("access_token"), o?.GetString("refresh_token"), het);
        }

        private static readonly HashSet<string> ScopeHeThong = new HashSet<string>(StringComparer.OrdinalIgnoreCase)
        {
            "offline_access", "openid", "profile", "email",
        };

        public static string DocScopeToken(string json)
        {
            try { return (JsonLite.Parse(json ?? "") as JsonObject)?.GetString("scope") ?? ""; }
            catch (Exception) { return ""; }
        }

        public static List<string> ThieuQuyen(string scopeTraVe, string scopeYeuCau)
        {
            var thieu = new List<string>();
            if (string.IsNullOrWhiteSpace(scopeTraVe) || string.IsNullOrWhiteSpace(scopeYeuCau)) return thieu;
            var daCap = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            foreach (string raw in scopeTraVe.Split(new[] { ' ', '\t', '\r', '\n' }, StringSplitOptions.RemoveEmptyEntries))
            {
                daCap.Add(raw);
                int slash = raw.LastIndexOf('/');
                if (slash >= 0 && slash < raw.Length - 1) daCap.Add(raw.Substring(slash + 1));
            }
            foreach (string raw in scopeYeuCau.Split(new[] { ' ', '\t', '\r', '\n' }, StringSplitOptions.RemoveEmptyEntries))
            {
                if (ScopeHeThong.Contains(raw) || raw.StartsWith("http://", StringComparison.OrdinalIgnoreCase) || raw.StartsWith("https://", StringComparison.OrdinalIgnoreCase))
                    continue;
                if (!daCap.Contains(raw)) thieu.Add(raw);
            }
            return thieu;
        }

        public static string DocLoiGraph(string text, string reasonPhrase = null)
        {
            string kq = null;
            try
            {
                if (JsonLite.Parse(text ?? "") is JsonObject o && o.Get("error") is JsonObject e)
                {
                    string code = (e.GetString("code") ?? "").Trim();
                    string msg = (e.GetString("message") ?? "").Trim();
                    string inner = ((e.Get("innerError") as JsonObject)?.GetString("message") ?? "").Trim();
                    var parts = new List<string>();
                    if (code.Length > 0 && (msg.Length == 0 || msg.IndexOf(code, StringComparison.OrdinalIgnoreCase) < 0))
                        parts.Add("[" + code + "]");
                    if (msg.Length > 0) parts.Add(msg);
                    if (inner.Length > 0 && (msg.Length == 0 || msg.IndexOf(inner, StringComparison.OrdinalIgnoreCase) < 0))
                        parts.Add(inner);
                    if (parts.Count > 0) kq = string.Join(" ", parts);
                }
            }
            catch (Exception) { }
            if (string.IsNullOrWhiteSpace(kq)) kq = string.IsNullOrWhiteSpace(text) ? (reasonPhrase ?? "") : text.Trim();
            if (kq.Length > 400) kq = kq.Substring(0, 400) + "…";
            return kq;
        }
    }
}
