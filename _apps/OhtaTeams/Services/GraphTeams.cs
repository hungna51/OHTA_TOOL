using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Net.Http.Headers;
using System.Security.Cryptography;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.Win32;
using OhtaTool.Plugin.Core;
using TeamsTool.Core;

namespace TeamsTool.Services
{
    /// <summary>
    /// Cài đặt tab Teams. Tenant/Client ID: file 06_Teams\data\teams.json (gitignore, admin gửi riêng từng máy).
    /// Tab Lists đã chọn lần trước: HKCU\Software\OFT_Lisp\OhtaTool\Teams (riêng từng máy).
    /// </summary>
    public static class CaiDatTeams
    {
        private const string Khoa = @"Software\OFT_Lisp\OhtaTool\Teams";

        /// <summary>Thư mục 06_Teams, TeamsOhtaTab gán khi tạo tab.</summary>
        public static string ThuMucModule = "";

        public static string FileMa => Path.Combine(ThuMucModule, "data", "teams.json");
        public static bool CoFileMa => File.Exists(FileMa);

        private static (string Tenant, string Client) DocFileMa()
        {
            try { return CoFileMa ? PhanTichTeams.DocMa(File.ReadAllText(FileMa)) : ("", ""); }
            catch (Exception) { return ("", ""); } // file hỏng = như chưa có, tab nhắc nhập lại
        }

        public static void GhiMa(string tenant, string client)
        {
            Directory.CreateDirectory(Path.GetDirectoryName(FileMa));
            File.WriteAllText(FileMa, PhanTichTeams.GhiMa(tenant, client), new UTF8Encoding(false));
        }

        public static string Doc(string ten, string macDinh = "")
        {
            using (RegistryKey k = Registry.CurrentUser.OpenSubKey(Khoa))
                return k?.GetValue(ten) as string ?? macDinh;
        }

        public static void Ghi(string ten, string giaTri)
        {
            using (RegistryKey k = Registry.CurrentUser.CreateSubKey(Khoa))
                k.SetValue(ten, giaTri ?? "");
        }

        public static string TenantId => DocFileMa().Tenant;
        public static string ClientId => DocFileMa().Client;

        /// <summary>Tab Lists đã chọn lần trước: nhómId, tên nhóm, kênhId, tên kênh, tên tab, siteId, listId, URL list (mỗi dòng một giá trị).</summary>
        public static string[] TabChon()
        {
            string[] p = Doc("tab_chon").Split('\n');
            return p.Length == 8 ? p : null;
        }

        public static void GhiTabChon(params string[] giaTri) => Ghi("tab_chon", string.Join("\n", giaTri));

        /// <summary>Thư mục chứa các thư mục đơn (⚙ của OhtaTeams) — CAD dùng để khớp bản vẽ ↔ đơn.</summary>
        public static string ThuMucGoc
        {
            get => Doc("thu_muc_goc");
            set => Ghi("thu_muc_goc", value);
        }

        /// <summary>Tên người ẩn khỏi ô chọn người / lọc Nhân viên (⚙ → Danh sách nhân viên): công ty khách, Administrator…</summary>
        public static HashSet<string> NhanVienAn
        {
            get => new HashSet<string>(Doc("nv_an").Split('\n').Where(x => x.Length > 0));
            set => Ghi("nv_an", string.Join("\n", value));
        }

        /// <summary>Máy này tự chuyển tiếp chat kênh nguồn (OHTA-受注) → kênh có tab đơn (OHTA-日本). Mặc định tắt.</summary>
        public static bool TuChuyenTiep
        {
            get => Doc("ct_bat") == "1";
            set
            {
                Ghi("ct_bat", value ? "1" : "0");
                if (value && MocChuyen == null) MocChuyen = DateTime.Today; // bật lần đầu: chỉ chuyển tin từ 0 giờ hôm nay
            }
        }

        /// <summary>Chỉ chuyển tin gửi sau mốc này (giờ máy); sau mỗi lần quét xong dời tới lúc quét. null = chưa bật lần nào.</summary>
        public static DateTime? MocChuyen
        {
            get => DateTime.TryParse(Doc("ct_moc"), System.Globalization.CultureInfo.InvariantCulture, System.Globalization.DateTimeStyles.RoundtripKind, out DateTime d) ? d : (DateTime?)null;
            set => Ghi("ct_moc", value?.ToString("o", System.Globalization.CultureInfo.InvariantCulture) ?? "");
        }

        /// <summary>Kết quả lần chuyển tiếp gần nhất (hiện ở ⚙): "11/11 08:05 — 3 tin" hoặc lỗi.</summary>
        public static string KetQuaChuyen
        {
            get => Doc("ct_kq");
            set => Ghi("ct_kq", value);
        }

        /// <summary>Id đơn người dùng bấm 📌 Đang làm ("" = chưa chọn).</summary>
        public static string DonChon
        {
            get => Doc("don_chon");
            set => Ghi("don_chon", value);
        }

        /// <summary>Tự động cập nhật danh sách đơn, tệp đính kèm và hội thoại Teams ở nền. Mặc định bật.</summary>
        public static bool TuLamMoi
        {
            get => Doc("tu_lam_moi", "1") != "0";
            set => Ghi("tu_lam_moi", value ? "1" : "0");
        }

        /// <summary>Chu kỳ tự cập nhật nền (giây, mặc định 30s, giới hạn 15..300s).</summary>
        public static int ChuKyLamMoiGiay
        {
            get => int.TryParse(Doc("chu_ky_lam_moi", "30"), out int s) ? Math.Max(15, Math.Min(300, s)) : 30;
            set => Ghi("chu_ky_lam_moi", Math.Max(15, Math.Min(300, value)).ToString());
        }

        public static string FileDangLam => PhanTichDangLam.FileMacDinh;

        /// <summary>Ghi dang_lam.json: ghi file tạm rồi thay, CAD không bao giờ đọc phải file ghi dở.</summary>
        public static void GhiDangLam(IEnumerable<DonTeams> tatCa)
        {
            string chon = DonChon;
            string json = PhanTichDangLam.Ghi(new DangLam
            {
                Luc = DateTime.Now,
                ThuMucGoc = ThuMucGoc,
                DonChon = chon,
                Don = PhanTichDangLam.ChonGhi(tatCa, chon),
            });
            string f = FileDangLam, tam = f + ".tmp";
            Directory.CreateDirectory(Path.GetDirectoryName(f));
            File.WriteAllText(tam, json, new UTF8Encoding(false));
            if (File.Exists(f)) File.Replace(tam, f, null);
            else File.Move(tam, f);
        }
    }

    /// <summary>Đơn đã bị người khác sửa sau lúc tải (Graph 412) — phải tải lại rồi sửa.</summary>
    public sealed class DonDaDoiException : Exception
    {
        public DonDaDoiException() : base("Đơn vừa được người khác sửa trên Teams. Đã tải lại — mở lại đơn rồi sửa tiếp.") { }
    }

    /// <summary>
    /// Đăng nhập Microsoft 365 bằng mã thiết bị (device code) + gọi Microsoft Graph bằng HttpClient thẳng
    /// (không NuGet, như ADR 0006). Refresh token mã hoá DPAPI theo tài khoản Windows ở
    /// %LOCALAPPDATA%\OHTA_TOOL\teams\token.bin — không nằm trong thư mục OHTA (repo public, OneDrive).
    /// </summary>
    public static class GraphTeams
    {
        private const string Scope =
            "offline_access User.Read Team.ReadBasic.All Channel.ReadBasic.All TeamsTab.Read.All Sites.Read.All";
        private const string Graph = "https://graph.microsoft.com/v1.0";

        private static readonly HttpClient Http = TaoHttp();
        private static string _access;
        private static DateTime _hetHan = DateTime.MinValue;

        private static HttpClient TaoHttp()
        {
#if ZWCAD
            ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
#endif
            // gzip: danh sách ~9 MB JSON tải nhanh gần gấp đôi (đo 11/2026)
            var hd = new HttpClientHandler { AutomaticDecompression = DecompressionMethods.GZip | DecompressionMethods.Deflate };
            return new HttpClient(hd) { Timeout = TimeSpan.FromSeconds(120) };
        }

        private static string FileToken => Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "OHTA_TOOL", "teams", "token.bin");

        private static string UrlDangNhap(string duoi) =>
            "https://login.microsoftonline.com/" + Uri.EscapeDataString(CaiDatTeams.TenantId) + "/oauth2/v2.0/" + duoi;

        public static bool DaCoDangNhap => File.Exists(FileToken);

        private static string DocRefresh()
        {
            try
            {
                return File.Exists(FileToken)
                    ? Encoding.UTF8.GetString(ProtectedData.Unprotect(File.ReadAllBytes(FileToken), null, DataProtectionScope.CurrentUser))
                    : null;
            }
            catch { return null; }
        }

        private static void GhiRefresh(string refresh)
        {
            if (string.IsNullOrEmpty(refresh)) return;
            Directory.CreateDirectory(Path.GetDirectoryName(FileToken));
            File.WriteAllBytes(FileToken, ProtectedData.Protect(Encoding.UTF8.GetBytes(refresh), null, DataProtectionScope.CurrentUser));
        }

        public static void DangXuat()
        {
            _access = null;
            _tokenPhu.Clear();
            _nhomTheoInternal = null;
            _internalTheoNhom.Clear();
            try { File.Delete(FileToken); } catch { }
            XoaTam(); // dữ liệu đơn lưu tạm theo phiên, đăng xuất thì xoá
        }

        private static async Task<(bool Ok, string Json)> PostForm(string url, Dictionary<string, string> form, CancellationToken ct)
        {
            using (var content = new FormUrlEncodedContent(form))
            using (HttpResponseMessage res = await Http.PostAsync(url, content, ct))
                return (res.IsSuccessStatusCode, await res.Content.ReadAsStringAsync());
        }

        private static string LoiOAuth(string json)
        {
            var o = SafeParse(json);
            return o?.GetString("error_description") ?? o?.GetString("error") ?? json;
        }

        private static JsonObject SafeParse(string json)
        {
            try { return JsonLite.Parse(json) as JsonObject; } catch { return null; }
        }

        private static void KiemCaiDat()
        {
            if (CaiDatTeams.TenantId.Length == 0 || CaiDatTeams.ClientId.Length == 0)
                throw new InvalidOperationException("Chưa có Tenant ID / Client ID — chép teams.json vào " + Path.GetDirectoryName(CaiDatTeams.FileMa) + " hoặc nhập trong ⚙.");
        }

        /// <summary>Bước 1: xin mã. Trả mã để người dùng nhập ở trang verification_uri.</summary>
        public static async Task<(string MaNguoiDung, string Url, string MaThietBi, int ChuKy)> BatDauDangNhap(CancellationToken ct)
        {
            KiemCaiDat();
            var (ok, json) = await PostForm(UrlDangNhap("devicecode"),
                new Dictionary<string, string> { ["client_id"] = CaiDatTeams.ClientId, ["scope"] = Scope }, ct);
            if (!ok) throw new InvalidOperationException(LoiOAuth(json));
            var o = (JsonObject)JsonLite.Parse(json);
            int.TryParse(o.Get("interval")?.ToString(), out int chuKy);
            return (o.GetString("user_code"), o.GetString("verification_uri"), o.GetString("device_code"), Math.Max(chuKy, 5));
        }

        /// <summary>Bước 2: chờ người dùng nhập mã xong (tối đa ~15 phút, huỷ bằng ct).</summary>
        public static async Task ChoDangNhap(string maThietBi, int chuKy, CancellationToken ct)
        {
            var form = new Dictionary<string, string>
            {
                ["grant_type"] = "urn:ietf:params:oauth:grant-type:device_code",
                ["client_id"] = CaiDatTeams.ClientId,
                ["device_code"] = maThietBi,
            };
            while (true)
            {
                await Task.Delay(TimeSpan.FromSeconds(chuKy), ct);
                var (ok, json) = await PostForm(UrlDangNhap("token"), form, ct);
                if (ok) { NhanToken(json); return; }
                string loi = SafeParse(json)?.GetString("error");
                if (loi == "authorization_pending") continue;
                if (loi == "slow_down") { chuKy += 5; continue; }
                throw new InvalidOperationException(LoiOAuth(json));
            }
        }

        private static void NhanToken(string json)
        {
            var t = PhanTichTeams.DocToken(json);
            _access = t.Access;
            _hetHan = DateTime.UtcNow.AddSeconds(Math.Max(t.HetSau - 120, 60));
            GhiRefresh(t.Refresh);
        }

        private static async Task<string> LayAccess(CancellationToken ct)
        {
            if (_access != null && DateTime.UtcNow < _hetHan) return _access;
            KiemCaiDat();
            string refresh = DocRefresh();
            if (refresh == null) throw new InvalidOperationException("Chưa đăng nhập Microsoft 365 — bấm Đăng nhập.");
            var (ok, json) = await PostForm(UrlDangNhap("token"), new Dictionary<string, string>
            {
                ["grant_type"] = "refresh_token",
                ["client_id"] = CaiDatTeams.ClientId,
                ["refresh_token"] = refresh,
                ["scope"] = Scope,
            }, ct);
            if (!ok)
            {
                DangXuat();
                throw new InvalidOperationException("Phiên đăng nhập hết hạn, bấm Đăng nhập lại. (" + LoiOAuth(json) + ")");
            }
            NhanToken(json);
            return _access;
        }

        // Quyền thêm xin riêng từng nhóm, chỉ khi dùng tới: admin chưa cấp quyền nào thì chỉ tính năng đó báo lỗi, phần xem vẫn chạy
        private const string ScopeGhi = "offline_access Sites.ReadWrite.All";                          // sửa đơn
        private const string ScopeChatDoc = "offline_access ChannelMessage.Read.All";                  // đọc chuỗi chat kèm đơn
        private const string ScopeChatGui = "offline_access ChannelMessage.Send";                      // gửi tin / tạo trao đổi trong kênh
        private const string ScopeTepKenh = "offline_access Channel.ReadBasic.All Sites.ReadWrite.All"; // đọc thư mục Files kênh + chép tệp
        private static string ScopeSharePoint(string host) => "offline_access https://" + host + "/AllSites.Read"; // tệp đính kèm, người của site (SharePoint REST)
        private static string ScopeSharePointGhi(string host) => "offline_access https://" + host + "/AllSites.Write"; // xin mã người (ensureuser)
        private const string ScopeDanhBa = "offline_access User.ReadBasic.All";                                       // danh bạ công ty

        private static readonly Dictionary<string, (string Access, DateTime Het)> _tokenPhu = new Dictionary<string, (string, DateTime)>();

        private static readonly Dictionary<string, string> TenQuyen = new Dictionary<string, string>
        {
            [ScopeGhi] = "sửa đơn (Microsoft Graph · Sites.ReadWrite.All)",
            [ScopeChatDoc] = "đọc chat kèm đơn (Microsoft Graph · ChannelMessage.Read.All)",
            [ScopeChatGui] = "gửi chat lên kênh (Microsoft Graph · ChannelMessage.Send)",
            [ScopeTepKenh] = "chép tệp lên kênh (Microsoft Graph · Channel.ReadBasic.All, Sites.ReadWrite.All)",
            [ScopeDanhBa] = "đọc danh bạ công ty (Microsoft Graph · User.ReadBasic.All)",
        };

        private static async Task<string> LayAccessPhu(string scope, CancellationToken ct)
        {
            if (_tokenPhu.TryGetValue(scope, out var tk) && DateTime.UtcNow < tk.Het) return tk.Access;
            KiemCaiDat();
            string refresh = DocRefresh();
            if (refresh == null) throw new InvalidOperationException("Chưa đăng nhập Microsoft 365 — bấm Đăng nhập.");
            var (ok, json) = await PostForm(UrlDangNhap("token"), new Dictionary<string, string>
            {
                ["grant_type"] = "refresh_token",
                ["client_id"] = CaiDatTeams.ClientId,
                ["refresh_token"] = refresh,
                ["scope"] = scope,
            }, ct);
            if (!ok) // không đăng xuất: thường là admin chưa cấp quyền này
            {
                string moTa = TenQuyen.TryGetValue(scope, out string ten) ? ten
                    : scope.EndsWith("/AllSites.Write", StringComparison.OrdinalIgnoreCase) ? "ghi tệp đính kèm / thêm người của site (SharePoint · AllSites.Write)"
                    : "tệp đính kèm (SharePoint · AllSites.Read)";
                throw new InvalidOperationException("Chưa có quyền " + moTa
                    + ". Admin Microsoft 365 cần thêm quyền Delegated này cho ứng dụng OHTA TOOL và bấm Grant admin consent, rồi thử lại.\n(" + LoiOAuth(json) + ")");
            }
            List<string> thieu = PhanTichTeams.ThieuQuyen(PhanTichTeams.DocScopeToken(json), scope);
            if (thieu.Count > 0)
                throw new InvalidOperationException(
                    "Tài khoản chưa được cấp quyền " + string.Join(", ", thieu)
                    + ". Admin Microsoft 365 cần thêm quyền Delegated này cho ứng dụng OHTA TOOL → bấm Grant admin consent, rồi trong OhtaTeams bấm ⚙ → Đăng xuất và Đăng nhập lại.");
            var t = PhanTichTeams.DocToken(json);
            _tokenPhu[scope] = (t.Access, DateTime.UtcNow.AddSeconds(Math.Max(t.HetSau - 120, 60)));
            GhiRefresh(t.Refresh);
            return t.Access;
        }

        /// <summary>scope = null: quyền đọc lúc đăng nhập; khác: quyền thêm (ScopeGhi / ScopeChatDoc / ScopeChatGui / SharePoint).</summary>
        private static async Task<HttpResponseMessage> Gui(HttpMethod method, string url, string body, CancellationToken ct, string scope = null, string ifMatch = null,
                                                           string accept = null, byte[] byteBody = null)
        {
            HttpResponseMessage res = null;
            for (int lan = 0; lan < 2; lan++)
            {
                bool coCachePhu = scope != null && _tokenPhu.ContainsKey(scope);
                var req = new HttpRequestMessage(method, url.StartsWith("http") ? url : Graph + url);
                req.Headers.Authorization = new AuthenticationHeaderValue("Bearer", scope != null ? await LayAccessPhu(scope, ct) : await LayAccess(ct));
                if (accept != null) req.Headers.TryAddWithoutValidation("Accept", accept);
                if (!string.IsNullOrEmpty(ifMatch)) req.Headers.TryAddWithoutValidation("If-Match", ifMatch.StartsWith("\"") ? ifMatch : "\"" + ifMatch + "\"");
                if (body != null) req.Content = new StringContent(body, new UTF8Encoding(false), "application/json");
                if (byteBody != null) req.Content = new ByteArrayContent(byteBody); // tải tệp lên (chép tệp chat sang kênh khác)
                res = await Http.SendAsync(req, HttpCompletionOption.ResponseHeadersRead, ct);
                int code = (int)res.StatusCode;
                if (lan == 0 && coCachePhu && (code == 401 || code == 403))
                {
                    _tokenPhu.Remove(scope);
                    res.Dispose();
                    res = null;
                    continue;
                }
                break;
            }
            if ((int)res.StatusCode == 412) { res.Dispose(); throw new DonDaDoiException(); }
            if (!res.IsSuccessStatusCode)
            {
                int status = (int)res.StatusCode;
                string reason = res.ReasonPhrase;
                string text = await res.Content.ReadAsStringAsync();
                res.Dispose();
                string loi = PhanTichTeams.DocLoiGraph(text, reason);
                string them = status == 403 && scope == ScopeChatGui
                    ? "\nKiểm tra: (1) tài khoản đã là thành viên kênh này, (2) ứng dụng OHTA TOOL có quyền Delegated ChannelMessage.Send (Grant admin consent) — thử ⚙ → Đăng xuất rồi Đăng nhập lại."
                    : "";
                throw new InvalidOperationException("Graph " + status + ": " + loi + them);
            }
            return res;
        }

        private static async Task<string> GetJson(string url, CancellationToken ct, string scope = null, string accept = null)
        {
            using (HttpResponseMessage res = await Gui(HttpMethod.Get, url, null, ct, scope, accept: accept))
                return await res.Content.ReadAsStringAsync();
        }

        // ---------- Tệp đính kèm (SharePoint REST — Graph v1.0 không có) ----------

        /// <summary>(host, URL web của site) từ URL danh sách …/Lists/….</summary>
        private static (string Host, string Web) WebCuaList(string listUrl)
        {
            var (host, duong) = PhanTichTeams.TachSite(listUrl);
            return (host, "https://" + host + (duong.Length > 0 ? "/" + string.Join("/", duong.Split('/').Select(Uri.EscapeDataString)) : ""));
        }

        public static async Task<List<TepDinhKem>> TepCuaDon(string listUrl, string listId, string itemId, CancellationToken ct)
        {
            var (host, web) = WebCuaList(listUrl);
            string json = await GetJson(web + "/_api/web/lists(guid'" + listId + "')/items(" + Uri.EscapeDataString(itemId) + ")/AttachmentFiles",
                                        ct, ScopeSharePoint(host), "application/json;odata=nometadata");
            return TraoDoi.DocTep(json);
        }

        /// <summary>Tải tệp về %TEMP%\OHTA_TOOL\teams\tep\&lt;itemId&gt;\ (ghi đè bản cũ), trả đường dẫn để mở.</summary>
        public static async Task<string> TaiTep(string listUrl, string itemId, TepDinhKem tep, CancellationToken ct)
        {
            var (host, web) = WebCuaList(listUrl);
            string url = TraoDoi.UrlTaiTep(web, tep.DuongDan);
            string thuMuc = Path.Combine(Path.GetTempPath(), "OHTA_TOOL", "teams", "tep", itemId);
            Directory.CreateDirectory(thuMuc);
            using (HttpResponseMessage res = await Gui(HttpMethod.Get, url, null, ct, ScopeSharePoint(host)))
                return GhiTepTam(thuMuc, tep.Ten, await res.Content.ReadAsByteArrayAsync());
        }

        /// <summary>Tải tệp từ máy đính kèm trực tiếp vào dòng Lists (SharePoint REST AttachmentFiles/add, quyền AllSites.Write).</summary>
        public static async Task<TepDinhKem> ThemTepDon(string listUrl, string listId, string itemId, string duongDanMay, IEnumerable<string> tenDaCo, CancellationToken ct)
        {
            byte[] noiDung = File.ReadAllBytes(duongDanMay);
            if (noiDung.Length == 0)
                throw new InvalidOperationException("Tệp rỗng (0 byte), SharePoint không nhận: " + Path.GetFileName(duongDanMay));
            var (host, web) = WebCuaList(listUrl);
            string ten = TraoDoi.TenTepKhongTrung(Path.GetFileName(duongDanMay), tenDaCo);
            string url = TraoDoi.UrlThemTep(web, listId, itemId, ten);
            using (HttpResponseMessage res = await Gui(HttpMethod.Post, url, null, ct, ScopeSharePointGhi(host),
                                                       accept: "application/json;odata=nometadata", byteBody: noiDung))
            {
                var o = SafeParse(await res.Content.ReadAsStringAsync());
                return new TepDinhKem { Ten = o?.GetString("FileName") ?? ten, DuongDan = o?.GetString("ServerRelativeUrl") ?? "" };
            }
        }

        /// <summary>
        /// Ghi tệp tải về vào thư mục tạm. Bản cũ đang mở ở trình xem (PDF viewer khoá file) → ghi sang "tên (2).pdf", "tên (3).pdf"…
        /// thay vì báo lỗi "being used by another process".
        /// </summary>
        private static string GhiTepTam(string thuMuc, string ten, byte[] noiDung)
        {
            ten = string.Concat(ten.Split(Path.GetInvalidFileNameChars()));
            string f = Path.Combine(thuMuc, ten);
            for (int i = 2; ; i++)
            {
                try { File.WriteAllBytes(f, noiDung); return f; }
                catch (IOException) when (i < 50)
                {
                    f = Path.Combine(thuMuc, Path.GetFileNameWithoutExtension(ten) + " (" + i + ")" + Path.GetExtension(ten));
                }
            }
        }

        // ---------- Danh bạ nhân viên (giao đơn) ----------

        /// <summary>
        /// Người trong công ty (Graph /users, tài khoản đang bật) + người của site có sẵn mã (siteusers) — để SuaDon.GopDanhBa ghép.
        /// Công ty nhỏ (~42 người) nên tải hết 1 lần.
        /// </summary>
        public static async Task<(List<KeyValuePair<string, string>> CongTy, List<KeyValuePair<string, string>> Site, List<NguoiTag> Tag)> NguoiCongTyVaSite(string listUrl, CancellationToken ct)
        {
            var (host, web) = WebCuaList(listUrl);
            Task<string> congTy = GetJson("/users?$select=id,displayName,userPrincipalName,mail,accountEnabled&$top=999", ct, ScopeDanhBa);
            Task<string> site = GetJson(web + "/_api/web/siteusers?$select=Id,Email,PrincipalType&$filter=PrincipalType eq 1&$top=5000",
                                        ct, ScopeSharePoint(host), "application/json;odata=nometadata");
            string jsCongTy = await congTy;
            return (TeamsTool.Core.SuaDon.DocNguoiCongTy(jsCongTy), TeamsTool.Core.SuaDon.DocNguoiSite(await site), TraoDoi.DocNguoiTag(jsCongTy));
        }

        /// <summary>
        /// Mã người (LookupId) trên site cho một email: người chưa từng vào site thì SharePoint thêm vào danh sách người của site
        /// (ensureuser — đúng việc Lists làm khi chọn người trong ô người).
        /// </summary>
        public static async Task<string> MaNguoi(string listUrl, string email, CancellationToken ct)
        {
            var (host, web) = WebCuaList(listUrl);
            var o = new JsonObject();
            o.Set("logonName", "i:0#.f|membership|" + email);
            using (HttpResponseMessage res = await Gui(HttpMethod.Post, web + "/_api/web/ensureuser", JsonLite.Serialize(o), ct, ScopeSharePointGhi(host),
                                                       accept: "application/json;odata=nometadata"))
            {
                string id = (JsonLite.Parse(await res.Content.ReadAsStringAsync()) as JsonObject)?.Get("Id")?.ToString();
                return !string.IsNullOrEmpty(id) ? id : throw new InvalidOperationException("SharePoint không trả mã người cho " + email);
            }
        }

        // ---------- Chat kèm đơn (tin nhắn kênh Teams) ----------

        private static Dictionary<string, (string Id, string Ten)> _nhomTheoInternal; // "19:…@thread.tacv2" → (id nhóm, tên)
        private static readonly Dictionary<string, string> _internalTheoNhom = new Dictionary<string, string>(); // id nhóm → internalId

        /// <summary>Lấy internalId của nhóm từ nhomId (remembered trong phiên).</summary>
        public static async Task<string> InternalCuaNhom(string nhomId, CancellationToken ct)
        {
            if (string.IsNullOrEmpty(nhomId)) return null;
            if (_internalTheoNhom.TryGetValue(nhomId, out string cached)) return cached;
            try
            {
                string iid = (JsonLite.Parse(await GetJson("/teams/" + nhomId + "?$select=internalId", ct)) as JsonObject)?.GetString("internalId");
                if (!string.IsNullOrEmpty(iid)) _internalTheoNhom[nhomId] = iid;
                return iid;
            }
            catch (InvalidOperationException) { return null; }
        }

        /// <summary>Metadata chat ghi nhóm bằng internalId → tra id nhóm (Graph cần id) qua các nhóm đã tham gia; nhớ cả phiên.</summary>
        public static async Task<(string Id, string Ten)?> NhomCuaInternal(string internalId, CancellationToken ct)
        {
            if (_nhomTheoInternal == null)
            {
                var bang = new Dictionary<string, (string, string)>();
                var nhom = await Nhom(ct);
                var viec = nhom.Select(async n =>
                {
                    try { return (n, (JsonLite.Parse(await GetJson("/teams/" + n.Key + "?$select=internalId", ct)) as JsonObject)?.GetString("internalId")); }
                    catch (InvalidOperationException) { return (n, (string)null); }
                }).ToList();
                foreach (var (n, iid) in await Task.WhenAll(viec))
                    if (!string.IsNullOrEmpty(iid))
                    {
                        bang[iid] = (n.Key, n.Value);
                        _internalTheoNhom[n.Key] = iid;
                    }
                if (bang.Count > 0) _nhomTheoInternal = bang;
                return bang.TryGetValue(internalId, out var found) ? found : ((string, string)?)null;
            }
            return _nhomTheoInternal.TryGetValue(internalId, out var g) ? g : ((string, string)?)null;
        }

        /// <summary>Một chuỗi chat: tên nhóm, id nhóm (để trả lời), tin gốc + các trả lời (cũ trước). Nhóm không tham gia → null.</summary>
        public static async Task<(string NhomTen, string NhomId, List<TinNhan> Tin)?> TaiChuoi(HoiThoai h, CancellationToken ct)
        {
            var nhom = await NhomCuaInternal(h.TeamInternalId, ct);
            if (nhom == null) return null;
            string goc = "/teams/" + nhom.Value.Id + "/channels/" + Uri.EscapeDataString(h.ChannelId) + "/messages/" + Uri.EscapeDataString(h.ConvId);
            Task<string> tGoc = GetJson(goc, ct, ScopeChatDoc);
            Task<string> tTraLoi = GetJson(goc + "/replies?$top=50", ct, ScopeChatDoc);
            var tin = TraoDoi.DocTin(await tGoc);
            tin.AddRange(TraoDoi.DocTin(await tTraLoi));
            return (nhom.Value.Ten, nhom.Value.Id, tin);
        }

        /// <summary>Ảnh dán trong tin (URL hostedContents của Graph) → byte, dùng quyền đọc chat.</summary>
        public static async Task<byte[]> TaiAnhChat(string url, CancellationToken ct)
        {
            using (HttpResponseMessage res = await Gui(HttpMethod.Get, url, null, ct, ScopeChatDoc))
                return await res.Content.ReadAsByteArrayAsync();
        }

        /// <summary>
        /// Tệp gửi kèm trong chat (URL SharePoint của thư mục Files kênh) → tải qua Graph /shares (quyền Sites.ReadWrite.All)
        /// về %TEMP%\OHTA_TOOL\teams\chat\, trả đường dẫn để mở.
        /// </summary>
        public static async Task<string> TaiTepChat(TepDinhKem tep, CancellationToken ct)
        {
            string thuMuc = Path.Combine(Path.GetTempPath(), "OHTA_TOOL", "teams", "chat");
            Directory.CreateDirectory(thuMuc);
            return GhiTepTam(thuMuc, tep.Ten, await ByteTepChat(tep, ct));
        }

        /// <summary>Nội dung tệp gửi kèm trong chat (Graph /shares, quyền Sites.ReadWrite.All).</summary>
        public static async Task<byte[]> ByteTepChat(TepDinhKem tep, CancellationToken ct)
        {
            using (HttpResponseMessage res = await Gui(HttpMethod.Get, "/shares/" + TraoDoi.MaShare(tep.DuongDan) + "/driveItem/content", null, ct, ScopeGhi))
                return await res.Content.ReadAsByteArrayAsync();
        }

        // ---------- Chuyển tiếp chat sang kênh khác ----------

        /// <summary>
        /// Tin của kênh từ mốc tới nay (tin gốc + trả lời, phẳng ra). Graph xếp chuỗi theo hoạt động mới nhất (mới trước)
        /// nên đọc từng trang tới khi gặp chuỗi cũ hơn mốc thì dừng (tối đa 20 trang × 50 chuỗi).
        /// </summary>
        public static async Task<List<TinNhan>> TinKenhTuMoc(string nhomId, string channelId, DateTime moc, CancellationToken ct)
        {
            var kq = new List<TinNhan>();
            string url = "/teams/" + nhomId + "/channels/" + Uri.EscapeDataString(channelId) + "/messages?$top=50&$expand=replies";
            for (int trang = 0; trang < 20 && url != null; trang++)
            {
                string json = await GetJson(url, ct, ScopeChatDoc);
                List<TinNhan> tin = ChuyenTiep.DocTinKenh(json);
                kq.AddRange(tin);
                bool het = tin.GroupBy(t => t.GocId).Any(g => (ChuyenTiep.HoatDongCuoi(g) ?? DateTime.MinValue) < moc);
                url = het ? null : PhanTichTeams.TrangSau(json);
            }
            return kq;
        }

        /// <summary>Đăng một tin (body JSON dựng sẵn: chữ + ảnh hostedContents + tệp) làm trả lời trong chuỗi.</summary>
        public static async Task DangTraLoi(string nhomId, HoiThoai h, string body, CancellationToken ct)
        {
            string url = "/teams/" + nhomId + "/channels/" + Uri.EscapeDataString(h.ChannelId) + "/messages/" + Uri.EscapeDataString(h.ConvId) + "/replies";
            using (await Gui(HttpMethod.Post, url, body, ct, ScopeChatGui)) { }
        }

        /// <summary>
        /// Chép tệp vào thư mục Files của kênh: &lt;thư mục kênh&gt;/&lt;thuMuc&gt;/&lt;ten&gt; (trùng tên thì SharePoint tự thêm số) → (tên, link) để đính kèm.
        /// shortcut: tải lên một lần (Graph nhận tới 250 MB); tệp lớn hơn cần phiên tải lên (createUploadSession).
        /// </summary>
        public static async Task<TepChuyen> ChepTepSangKenh(string nhomId, string channelId, string thuMuc, string ten, byte[] noiDung, CancellationToken ct)
        {
            ten = TraoDoi.TenTepSharePoint(ten);
            var goc = (JsonObject)JsonLite.Parse(await GetJson("/teams/" + nhomId + "/channels/" + Uri.EscapeDataString(channelId) + "/filesFolder", ct, ScopeTepKenh));
            string driveId = (goc.Get("parentReference") as JsonObject)?.GetString("driveId"), itemId = goc.GetString("id");
            string duong = string.Join("/", (thuMuc + "/" + ten).Split('/').Select(Uri.EscapeDataString));
            // đã có tệp cùng tên + cùng dung lượng (lần chuyển trước lỗi sau khi chép) → dùng lại, không tạo bản "tên 1"
            try
            {
                var cu = (JsonObject)JsonLite.Parse(await GetJson("/drives/" + driveId + "/items/" + itemId + ":/" + duong + "?$select=name,size,webUrl,eTag", ct, ScopeGhi));
                if (cu.Get("size")?.ToString() == noiDung.Length.ToString())
                    return new TepChuyen { Ten = cu.GetString("name") ?? ten, Url = cu.GetString("webUrl"), Id = ChuyenTiep.GuidTuETag(cu.GetString("eTag")) };
            }
            catch (InvalidOperationException) { } // chưa có (404) → tải lên
            using (HttpResponseMessage res = await Gui(HttpMethod.Put, "/drives/" + driveId + "/items/" + itemId + ":/" + duong + ":/content?@microsoft.graph.conflictBehavior=rename",
                                                       null, ct, ScopeGhi, byteBody: noiDung))
            {
                var o = (JsonObject)JsonLite.Parse(await res.Content.ReadAsStringAsync());
                return new TepChuyen { Ten = o.GetString("name") ?? ten, Url = o.GetString("webUrl"), Id = ChuyenTiep.GuidTuETag(o.GetString("eTag")) };
            }
        }

        private static readonly Dictionary<string, string> _idTab = new Dictionary<string, string>(); // "nhóm|kênh|tên tab" → id tab
        private static readonly Dictionary<string, TabTeams> _tabDon = new Dictionary<string, TabTeams>(); // "nhóm|kênh|tên tab" → tab Lists

        /// <summary>Id tab Lists (theo tên) trong kênh — để gắn thẻ "Về: &lt;đơn&gt;" vào tin mở trao đổi. Không thấy → null.</summary>
        public static async Task<string> IdTabDon(string nhomId, string kenhId, string tenTab, CancellationToken ct) =>
            (await TabDon(nhomId, kenhId, tenTab, null, ct))?.Id;

        /// <summary>Tab Lists (theo tên hoặc URL danh sách) trong kênh — để lấy id và dựng deep link mở thẳng đơn trong ứng dụng Teams. Không thấy → null.</summary>
        public static async Task<TabTeams> TabDon(string nhomId, string kenhId, string tenTab, string listUrl, CancellationToken ct)
        {
            string khoa = nhomId + "|" + kenhId + "|" + tenTab;
            if (_tabDon.TryGetValue(khoa, out TabTeams daCo)) return daCo;
            List<TabTeams> ds = await TabCuaKenh(nhomId, kenhId, ct);
            TabTeams tab = ds.FirstOrDefault(t => t.Ten == tenTab)
                        ?? (!string.IsNullOrEmpty(listUrl) ? ds.FirstOrDefault(t => string.Equals(t.ListUrl, listUrl, StringComparison.OrdinalIgnoreCase)) : null);
            if (tab != null) { _tabDon[khoa] = tab; if (tab.Id != null) _idTab[khoa] = tab.Id; }
            return tab;
        }

        private static bool LaLoiThuLaiThe(string msg)
        {
            if (string.IsNullOrEmpty(msg)) return false;
            return msg.StartsWith("Graph 400", StringComparison.Ordinal)
                || msg.StartsWith("Graph 403", StringComparison.Ordinal)
                || msg.StartsWith("Graph 422", StringComparison.Ordinal)
                || msg.StartsWith("Graph 500", StringComparison.Ordinal)
                || msg.StartsWith("Graph 502", StringComparison.Ordinal);
        }

        private static async Task<(List<AnhChuyen> Anh, List<TepChuyen> Tep)> ChuanBiDinhKemChat(
            string nhomId, string channelId, string titleDon, IList<byte[]> anhDan, IList<string> tepMay, Action<string> bao, CancellationToken ct)
        {
            var anh = new List<AnhChuyen>();
            if (anhDan != null)
                for (int i = 0; i < anhDan.Count; i++)
                {
                    byte[] b = anhDan[i];
                    if (b == null || b.Length == 0) continue;
                    anh.Add(new AnhChuyen { TamId = (anh.Count + 1).ToString(), Byte = b, LoaiNoiDung = ChuyenTiep.LoaiAnh(b) });
                }
            var tep = new List<TepChuyen>();
            if (tepMay != null && tepMay.Count > 0)
            {
                string thuMuc = TraoDoi.ThuMucTepDon(titleDon);
                for (int i = 0; i < tepMay.Count; i++)
                {
                    string f = tepMay[i];
                    if (string.IsNullOrEmpty(f) || !File.Exists(f)) continue;
                    string ten = Path.GetFileName(f);
                    bao?.Invoke("Đang tải tệp lên kênh (" + (i + 1) + "/" + tepMay.Count + "): " + ten + "…");
                    byte[] bytes = File.ReadAllBytes(f);
                    tep.Add(await ChepTepSangKenh(nhomId, channelId, thuMuc, ten, bytes, ct));
                }
            }
            return (anh, tep);
        }

        /// <summary>
        /// Mở chuỗi chat mới trong kênh → (id tin = conversationId để gắn vào đơn, có thẻ hay không).
        /// Thử kèm thẻ "Về: &lt;đơn&gt;" (Adaptive Card); Graph không nhận thì gửi lại không thẻ,
        /// dòng đầu là "Về đơn …" có link (bị từ chối thì Teams không tạo tin, không có tin thừa).
        /// Có thể đính kèm ảnh dán + tệp từ máy (upload một lần trước khi gửi).
        /// </summary>
        /// <returns>Id tin; Kieu = "lists" (thẻ gốc của Lists) / "the" (thẻ Adaptive Card) / "" (tin có link); Loi = lỗi Graph của các lần bị từ chối.</returns>
        public static async Task<(string Id, string Kieu, string Loi)> TaoHoiThoai(string nhomId, string channelId, string chu, string title, string webUrl, string tabId, CancellationToken ct,
                                                                                   IEnumerable<NguoiTag> tags = null, IList<byte[]> anhDan = null, IList<string> tepMay = null, Action<string> bao = null)
        {
            string url = "/teams/" + nhomId + "/channels/" + Uri.EscapeDataString(channelId) + "/messages";
            async Task<string> Dang(string body)
            {
                using (HttpResponseMessage res = await Gui(HttpMethod.Post, url, body, ct, ScopeChatGui))
                {
                    string id = (JsonLite.Parse(await res.Content.ReadAsStringAsync()) as JsonObject)?.GetString("id");
                    return !string.IsNullOrEmpty(id) ? id : throw new InvalidOperationException("Teams không trả id tin vừa tạo.");
                }
            }
            bool coDinhKem = (anhDan != null && anhDan.Count > 0) || (tepMay != null && tepMay.Count > 0);
            var loi = new List<string>();
            if (coDinhKem)
            {
                var (anh, tep) = await ChuanBiDinhKemChat(nhomId, channelId, title, anhDan, tepMay, bao, ct);
                bao?.Invoke("Đang gửi tin mở trao đổi lên Teams…");
                try
                {
                    var the = TraoDoi.TaoDinhKemTheAdaptive(title, webUrl, Guid.NewGuid().ToString("D"));
                    return (await Dang(TraoDoi.BodyTinKemTep(chu, tags, anh, tep, theAdaptive: the)), "the", "");
                }
                catch (InvalidOperationException ex) when (LaLoiThuLaiThe(ex.Message)) { loi.Add("thẻ Adaptive: " + ex.Message); }
                string urlDon = PhanTichTeams.UrlMoDon(webUrl);
                string dauVe = "<p>" + (string.IsNullOrEmpty(urlDon)
                    ? "<b>Về đơn " + TraoDoi.HtmlTraLoi(title) + "</b>"
                    : "<b>Về đơn <a href=\"" + urlDon.Replace("\"", "%22") + "\">" + TraoDoi.HtmlTraLoi(title) + "</a></b>") + "</p>";
                return (await Dang(TraoDoi.BodyTinKemTep(chu, tags, anh, tep, dauHtml: dauVe)), "", string.Join("; ", loi));
            }
            var (htmlTag, mentions) = TraoDoi.TagHtml(chu, tags); // "@Tên" người đã chọn → tag thật của Teams
            string htmlChu = "<p>" + htmlTag + "</p>";
            // Không gửi tabReference qua Graph: Graph nhận (201) nhưng không gắn được ngữ cảnh mục đơn của Lists nên Teams ẩn trắng thẻ.
            // Gửi thẳng thẻ Adaptive Card "📋 Về: <đơn>" có nút bấm mở đơn; nếu Graph từ chối thì lùi về tin có link HTML.
            try { return (await Dang(TraoDoi.GanMentions(TraoDoi.BodyMoDauThe(htmlChu, title, webUrl, Guid.NewGuid().ToString("D")), mentions)), "the", ""); }
            catch (InvalidOperationException ex) when (LaLoiThuLaiThe(ex.Message)) { loi.Add("thẻ Adaptive: " + ex.Message); }
            return (await Dang(TraoDoi.GanMentions(TraoDoi.BodyMoDau(TraoDoi.HtmlMoDau(title, webUrl, chu, htmlTag), null, title), mentions)), "", string.Join("; ", loi));
        }

        /// <summary>Gửi một tin trả lời vào chuỗi chat của đơn (hỗ trợ tag @, ảnh dán và tệp đính kèm).</summary>
        public static async Task TraLoi(string nhomId, HoiThoai h, string chu, CancellationToken ct, IEnumerable<NguoiTag> tags = null,
                                        IList<byte[]> anhDan = null, IList<string> tepMay = null, string titleDon = null, Action<string> bao = null)
        {
            string body;
            if ((anhDan != null && anhDan.Count > 0) || (tepMay != null && tepMay.Count > 0))
            {
                var (anh, tep) = await ChuanBiDinhKemChat(nhomId, h.ChannelId, titleDon, anhDan, tepMay, bao, ct);
                bao?.Invoke("Đang gửi trả lời lên Teams…");
                body = TraoDoi.BodyTinKemTep(chu, tags, anh, tep);
            }
            else body = TraoDoi.BodyTraLoi(chu, tags);
            string url = "/teams/" + nhomId + "/channels/" + Uri.EscapeDataString(h.ChannelId) + "/messages/" + Uri.EscapeDataString(h.ConvId) + "/replies";
            using (await Gui(HttpMethod.Post, url, body, ct, ScopeChatGui)) { }
        }

        /// <summary>(id, tên hiển thị) của người đang đăng nhập.</summary>
        public static async Task<(string Id, string Ten)> Toi(CancellationToken ct)
        {
            var o = (JsonObject)JsonLite.Parse(await GetJson("/me?$select=id,displayName", ct));
            return (o.GetString("id"), o.GetString("displayName"));
        }

        public static async Task<List<KeyValuePair<string, string>>> Nhom(CancellationToken ct) =>
            PhanTichTeams.DocDanhSach(await GetJson("/me/joinedTeams?$select=id,displayName", ct));

        public static async Task<List<KeyValuePair<string, string>>> KenhCuaNhom(string nhomId, CancellationToken ct) =>
            PhanTichTeams.DocDanhSach(await GetJson("/teams/" + nhomId + "/channels?$select=id,displayName", ct));

        public static async Task<List<TabTeams>> TabCuaKenh(string nhomId, string kenhId, CancellationToken ct)
        {
            List<TabTeams> ds = PhanTichTeams.DocTab(await GetJson("/teams/" + nhomId + "/channels/" + Uri.EscapeDataString(kenhId) + "/tabs", ct));
            foreach (TabTeams t in ds)
                if (!string.IsNullOrEmpty(t.Ten))
                {
                    string khoa = nhomId + "|" + kenhId + "|" + t.Ten;
                    _tabDon[khoa] = t;
                    if (t.Id != null) _idTab[khoa] = t.Id;
                }
            return ds;
        }

        /// <summary>URL danh sách của tab → (siteId, listId).</summary>
        public static async Task<(string SiteId, string ListId)> MoList(string listUrl, CancellationToken ct)
        {
            var (host, duong) = PhanTichTeams.TachSite(listUrl);
            string url = "/sites/" + host + (duong.Length > 0 ? ":" + string.Join("/", Array.ConvertAll(duong.Split('/'), Uri.EscapeDataString)) + ":" : "") + "?$select=id";
            string siteId = ((JsonObject)JsonLite.Parse(await GetJson(url, ct))).GetString("id");
            string listId = PhanTichTeams.TimListId(await GetJson("/sites/" + siteId + "/lists?$select=id,displayName,webUrl&$top=999", ct), listUrl);
            if (listId == null) throw new InvalidOperationException("Không tìm thấy danh sách " + listUrl);
            return (siteId, listId);
        }

        /// <summary>
        /// Ghi các cột đổi của một đơn (body từ SuaDon.Body). eTag: phiên bản lúc mở form —
        /// người khác đã sửa đơn trong lúc đó thì Graph trả 412 → DonDaDoiException, không ghi đè.
        /// </summary>
        public static async Task SuaDon(string siteId, string listId, string itemId, string eTag, string body, CancellationToken ct)
        {
            string url = "/sites/" + siteId + "/lists/" + listId + "/items/" + Uri.EscapeDataString(itemId) + "/fields";
            using (await Gui(new HttpMethod("PATCH"), url, body, ct, ScopeGhi, eTag)) { }
        }

        /// <summary>Một đơn (sau khi sửa) dạng một trang {"value":[item]} để PhanTichTeams.DocDon đọc như danh sách.</summary>
        public static async Task<string> TaiMotDon(string siteId, string listId, string itemId, CancellationToken ct) =>
            "{\"value\":[" + await GetJson("/sites/" + siteId + "/lists/" + listId + "/items/" + Uri.EscapeDataString(itemId) + "?$expand=fields", ct) + "]}";

        /// <summary>Tải hết các trang theo @odata.nextLink (tối đa soTrang trang).</summary>
        private static async Task<List<string>> TaiTrang(string url, int soTrang, CancellationToken ct)
        {
            var kq = new List<string>();
            while (url != null && kq.Count < soTrang)
            {
                string json = await GetJson(url, ct);
                kq.Add(json);
                url = PhanTichTeams.TrangSau(json);
            }
            return kq;
        }

        /// <summary>Id User Information List của site (danh sách hệ thống: gọi theo tên bị 404, phải lấy id qua $select=system). Lỗi = null.</summary>
        private static async Task<string> TimListNguoi(string siteId, CancellationToken ct)
        {
            try { return PhanTichTeams.TimListNguoi(await GetJson("/sites/" + siteId + "/lists?$select=id,webUrl,system&$top=999", ct)); }
            catch (InvalidOperationException) { return null; }
        }

        /// <summary>Tra tên các LookupId cần (song song tối đa 8). Trả 1 trang dạng {"value":[...]} cho DocNguoi; người đã xoá bị bỏ qua (hiện "#id").</summary>
        private static async Task<List<string>> TaiNguoi(string siteId, string uilId, List<string> ids, CancellationToken ct)
        {
            if (uilId == null || ids.Count == 0) return new List<string>();
            using (var gioiHan = new SemaphoreSlim(8))
            {
                var viec = ids.Select(async id =>
                {
                    await gioiHan.WaitAsync(ct);
                    try { return await GetJson("/sites/" + siteId + "/lists/" + uilId + "/items/" + Uri.EscapeDataString(id) + "?$select=id&$expand=fields($select=Title)", ct); }
                    catch (InvalidOperationException) { return null; }
                    finally { gioiHan.Release(); }
                }).ToList();
                string[] kq = await Task.WhenAll(viec);
                return new List<string> { "{\"value\":[" + string.Join(",", kq.Where(x => x != null)) + "]}" };
            }
        }

        /// <summary>
        /// Tải thô cả danh sách: cột, người, dòng chạy song song; $top=5000 = thường 1 lần gọi (đo: 9 s → ~4 s).
        /// Xong thì ghi bộ nhớ tạm để lần sau hiện ngay.
        /// </summary>
        // shortcut: tải hết các dòng rồi lọc trên máy (tối đa 10 trang x 5000); danh sách lớn hơn thì lọc $filter trên cột có index
        public static async Task<PhanTichTeams.ThoList> TaiList(string siteId, string listId, CancellationToken ct)
        {
            Task<string> cot = GetJson("/sites/" + siteId + "/lists/" + listId + "/columns", ct);
            Task<string> uil = TimListNguoi(siteId, ct);
            Task<List<string>> dong = TaiTrang("/sites/" + siteId + "/lists/" + listId + "/items?$expand=fields&$top=5000", 10, ct);
            var t = new PhanTichTeams.ThoList { Cot = await cot, Dong = await dong };
            List<string> ids = await Task.Run(() => PhanTichTeams.IdNguoiCan(t));
            t.Nguoi = await TaiNguoi(siteId, await uil, ids, ct);
            GhiTam(listId, t);
            return t;
        }

        // ---------- Bộ nhớ tạm: %LOCALAPPDATA%\OHTA_TOOL\teams\tam\<listId>\ (ngoài OneDrive / repo) ----------

        private static string ThuMucTam(string listId) => Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "OHTA_TOOL", "teams", "tam", listId); // listId là GUID

        private static void GhiTam(string listId, PhanTichTeams.ThoList t)
        {
            try
            {
                string d = ThuMucTam(listId);
                if (Directory.Exists(d)) Directory.Delete(d, true);
                Directory.CreateDirectory(d);
                var utf8 = new UTF8Encoding(false);
                File.WriteAllText(Path.Combine(d, "cot.json"), t.Cot, utf8);
                for (int i = 0; i < t.Nguoi.Count; i++) File.WriteAllText(Path.Combine(d, "nguoi" + i + ".json"), t.Nguoi[i], utf8);
                for (int i = 0; i < t.Dong.Count; i++) File.WriteAllText(Path.Combine(d, "dong" + i + ".json"), t.Dong[i], utf8);
            }
            catch (Exception) { } // bộ nhớ tạm hỏng chỉ làm lần sau tải chậm, không chặn
        }

        /// <summary>Danh sách tải lần trước (null = chưa có). Kèm giờ tải.</summary>
        public static (PhanTichTeams.ThoList Tho, DateTime Luc)? DocTam(string listId)
        {
            try
            {
                string d = ThuMucTam(listId), fCot = Path.Combine(d, "cot.json");
                if (!File.Exists(fCot)) return null;
                List<string> Doc(string tien) => Enumerable.Range(0, 50).Select(i => Path.Combine(d, tien + i + ".json"))
                                                          .TakeWhile(File.Exists).Select(File.ReadAllText).ToList();
                return (new PhanTichTeams.ThoList { Cot = File.ReadAllText(fCot), Nguoi = Doc("nguoi"), Dong = Doc("dong") }, File.GetLastWriteTime(fCot));
            }
            catch (Exception) { return null; }
        }

        public static void XoaTam()
        {
            try { Directory.Delete(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "OHTA_TOOL", "teams", "tam"), true); }
            catch (Exception) { }
        }
    }
}
