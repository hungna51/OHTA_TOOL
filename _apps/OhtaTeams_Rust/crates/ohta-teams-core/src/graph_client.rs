use crate::chat::{
    body_mo_dau, body_mo_dau_the, body_tin_kem_tep, body_tra_loi, doc_hoi_thoai, doc_nguoi_tag,
    doc_tep, doc_tin, gan_mentions, html_mo_dau, ma_share, tag_html, tao_dinh_kem_the_adaptive,
    ten_tep_khong_trung, ten_tep_sharepoint, them_hoi_thoai, thu_muc_tep_don, url_tai_tep,
    url_them_tep,
};
use crate::config::{self, MaTeams};
use crate::dpapi;
use crate::edit_order::{doc_nguoi_cong_ty, doc_nguoi_site};
use crate::forward::{
    body_chuyen, da_chuyen, dau_chuyen, doc_tin_kenh, guid_tu_etag, hoat_dong_cuoi, html_chuyen,
    loai_anh, nguoi_can_tag, thu_muc_tep_chuyen,
};
use crate::models::{
    AnhChuyen, DonTeams, HoiThoai, LoiTeams, NguoiTag, TabTeams, TepChuyen, TepDinhKem, ThoList,
    TinNhan,
};
use crate::parse_graph::{
    doc_cot, doc_danh_sach, doc_don, doc_loi_graph, doc_scope_token, doc_tab, doc_toan_bo,
    doc_token, id_nguoi_can, khop_cot, tach_site, thieu_quyen, tim_list_id, tim_list_nguoi,
    trang_sau, url_mo_don, url_teams_mo_don,
};
use chrono::{DateTime, Duration as ChronoDur, Local, Utc};
use reqwest::{Client, Method, StatusCode};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tokio::sync::{Mutex, Semaphore};

const GRAPH_BASE: &str = "https://graph.microsoft.com/v1.0";
const SCOPE_CHINH: &str =
    "offline_access User.Read Team.ReadBasic.All Channel.ReadBasic.All TeamsTab.Read.All Sites.Read.All";
pub const SCOPE_GHI: &str = "offline_access Sites.ReadWrite.All";
pub const SCOPE_CHAT_DOC: &str = "offline_access ChannelMessage.Read.All";
pub const SCOPE_CHAT_GUI: &str = "offline_access ChannelMessage.Send";
pub const SCOPE_TEP_KENH: &str = "offline_access Channel.ReadBasic.All Sites.ReadWrite.All";
pub const SCOPE_DANH_BA: &str = "offline_access User.ReadBasic.All";

fn scope_sharepoint(host: &str) -> String {
    format!("offline_access https://{host}/AllSites.Read")
}

fn scope_sharepoint_ghi(host: &str) -> String {
    format!("offline_access https://{host}/AllSites.Write")
}

#[derive(Debug, Clone)]
pub struct ThietBiDangNhap {
    pub ma_nguoi_dung: String,
    pub url: String,
    pub ma_thiet_bi: String,
    pub chu_ky: u64,
}

#[derive(Default)]
struct CachePhien {
    access: Option<(String, DateTime<Utc>)>,
    token_phu: HashMap<String, (String, DateTime<Utc>)>,
    nhom_theo_internal: Option<HashMap<String, (String, String)>>,
    internal_theo_nhom: HashMap<String, String>,
    tab_don: HashMap<String, TabTeams>,
}

pub fn http_client_builder() -> reqwest::ClientBuilder {
    let mut builder = Client::builder();
    let mut seen = std::collections::HashSet::new();
    for var in ["SSL_CERT_FILE", "CURL_CA_BUNDLE"] {
        let Some(path) = std::env::var_os(var) else {
            continue;
        };
        if path.is_empty() || !seen.insert(path.clone()) {
            continue;
        }
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        let begin = "-----BEGIN CERTIFICATE-----";
        let end = "-----END CERTIFICATE-----";
        let mut rest = text.as_ref();
        let mut added = false;
        while let Some(i) = rest.find(begin) {
            let from = &rest[i..];
            let Some(j) = from.find(end) else {
                break;
            };
            let pem_end = j + end.len();
            if let Ok(cert) = reqwest::Certificate::from_pem(from[..pem_end].as_bytes()) {
                builder = builder.add_root_certificate(cert);
                added = true;
            }
            rest = &from[pem_end..];
        }
        if !added {
            if let Ok(cert) = reqwest::Certificate::from_pem(&bytes) {
                builder = builder.add_root_certificate(cert);
            }
        }
    }
    builder
}

#[derive(Clone)]
pub struct GraphClient {
    http: Client,
    thu_muc_teams: PathBuf,
    cache: Arc<Mutex<CachePhien>>,
}

impl GraphClient {
    pub fn new(thu_muc_teams: PathBuf) -> Result<Self, LoiTeams> {
        let http = http_client_builder()
            .gzip(true)
            .deflate(true)
            .timeout(Duration::from_secs(120))
            .build()
            .map_err(|e| LoiTeams::ThongThuong(format!("Không tạo được HTTP client: {e}")))?;
        Ok(Self {
            http,
            thu_muc_teams,
            cache: Arc::new(Mutex::new(CachePhien::default())),
        })
    }

    pub fn thu_muc_teams(&self) -> &Path {
        &self.thu_muc_teams
    }

    pub fn ma_teams(&self) -> MaTeams {
        config::doc_ma_tu_thu_muc(&self.thu_muc_teams)
    }

    pub fn da_co_dang_nhap() -> bool {
        config::file_token_bin().map(|p| p.is_file()).unwrap_or(false)
    }

    pub fn doc_refresh() -> Option<String> {
        let path = config::file_token_bin()?;
        let cipher = std::fs::read(path).ok()?;
        let plain = dpapi::unprotect_current_user(&cipher).ok()?;
        String::from_utf8(plain).ok().filter(|s| !s.is_empty())
    }

    pub fn ghi_refresh(refresh: &str) -> Result<(), LoiTeams> {
        if refresh.is_empty() {
            return Ok(());
        }
        let path = config::file_token_bin()
            .ok_or_else(|| LoiTeams::ThongThuong("Không xác định được LOCALAPPDATA".into()))?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| LoiTeams::ThongThuong(e.to_string()))?;
        }
        let enc = dpapi::protect_current_user(refresh.as_bytes()).map_err(LoiTeams::ThongThuong)?;
        std::fs::write(path, enc).map_err(|e| LoiTeams::ThongThuong(e.to_string()))
    }

    pub async fn dang_xuat(&self) {
        let mut c = self.cache.lock().await;
        c.access = None;
        c.token_phu.clear();
        c.nhom_theo_internal = None;
        c.internal_theo_nhom.clear();
        c.tab_don.clear();
        if let Some(p) = config::file_token_bin() {
            let _ = std::fs::remove_file(p);
        }
        Self::xoa_tam();
    }

    fn kiem_cai_dat(&self) -> Result<MaTeams, LoiTeams> {
        let m = self.ma_teams();
        if m.tenant_id.is_empty() || m.client_id.is_empty() {
            return Err(LoiTeams::ThongThuong(format!(
                "Chưa có Tenant ID / Client ID — chép teams.json vào {} hoặc nhập trong ⚙.",
                self.thu_muc_teams.join("data").display()
            )));
        }
        Ok(m)
    }

    fn url_dang_nhap(tenant: &str, duoi: &str) -> String {
        format!(
            "https://login.microsoftonline.com/{}/oauth2/v2.0/{duoi}",
            urlencoding::encode(tenant)
        )
    }

    async fn post_form(&self, url: &str, form: &[(&str, &str)]) -> Result<(bool, String), LoiTeams> {
        let res = self
            .http
            .post(url)
            .form(form)
            .send()
            .await
            .map_err(|e| LoiTeams::ThongThuong(format!("Lỗi mạng OAuth: {e}")))?;
        let ok = res.status().is_success();
        let text = res.text().await.unwrap_or_default();
        Ok((ok, text))
    }

    fn loi_oauth(json: &str) -> String {
        if let Ok(v) = serde_json::from_str::<Value>(json) {
            if let Some(s) = v.get("error_description").or_else(|| v.get("error")).and_then(|x| x.as_str()) {
                return s.to_string();
            }
        }
        json.to_string()
    }

    pub async fn bat_dau_dang_nhap(&self) -> Result<ThietBiDangNhap, LoiTeams> {
        let m = self.kiem_cai_dat()?;
        let url = Self::url_dang_nhap(&m.tenant_id, "devicecode");
        let (ok, json) = self
            .post_form(&url, &[("client_id", &m.client_id), ("scope", SCOPE_CHINH)])
            .await?;
        if !ok {
            return Err(LoiTeams::ThongThuong(Self::loi_oauth(&json)));
        }
        let v: Value = serde_json::from_str(&json).map_err(|e| LoiTeams::ThongThuong(e.to_string()))?;
        let chu_ky = v
            .get("interval")
            .and_then(|x| x.as_u64().or_else(|| x.as_str()?.parse().ok()))
            .unwrap_or(5)
            .max(5);
        Ok(ThietBiDangNhap {
            ma_nguoi_dung: v.get("user_code").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            url: v.get("verification_uri").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            ma_thiet_bi: v.get("device_code").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            chu_ky,
        })
    }

    pub async fn cho_dang_nhap(&self, ma_thiet_bi: &str, mut chu_ky: u64) -> Result<(), LoiTeams> {
        let m = self.kiem_cai_dat()?;
        let url = Self::url_dang_nhap(&m.tenant_id, "token");
        loop {
            tokio::time::sleep(Duration::from_secs(chu_ky)).await;
            let (ok, json) = self
                .post_form(
                    &url,
                    &[
                        ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                        ("client_id", &m.client_id),
                        ("device_code", ma_thiet_bi),
                    ],
                )
                .await?;
            if ok {
                return self.nhan_token(&json).await;
            }
            let err = serde_json::from_str::<Value>(&json)
                .ok()
                .and_then(|v| v.get("error")?.as_str().map(String::from))
                .unwrap_or_default();
            if err == "authorization_pending" {
                continue;
            }
            if err == "slow_down" {
                chu_ky += 5;
                continue;
            }
            return Err(LoiTeams::ThongThuong(Self::loi_oauth(&json)));
        }
    }

    async fn nhan_token(&self, json: &str) -> Result<(), LoiTeams> {
        let (acc, ref_t, het) = doc_token(json);
        let exp = Utc::now() + ChronoDur::seconds((het as i64 - 120).max(60));
        self.cache.lock().await.access = Some((acc, exp));
        Self::ghi_refresh(&ref_t)?;
        Ok(())
    }

    async fn lay_access(&self) -> Result<String, LoiTeams> {
        {
            let c = self.cache.lock().await;
            if let Some((ref acc, het)) = c.access {
                if Utc::now() < het {
                    return Ok(acc.clone());
                }
            }
        }
        let m = self.kiem_cai_dat()?;
        let refresh = Self::doc_refresh()
            .ok_or_else(|| LoiTeams::ThongThuong("Chưa đăng nhập Microsoft 365 — bấm Đăng nhập.".into()))?;
        let url = Self::url_dang_nhap(&m.tenant_id, "token");
        let (ok, json) = self
            .post_form(
                &url,
                &[
                    ("grant_type", "refresh_token"),
                    ("client_id", &m.client_id),
                    ("refresh_token", &refresh),
                    ("scope", SCOPE_CHINH),
                ],
            )
            .await?;
        if !ok {
            self.dang_xuat().await;
            return Err(LoiTeams::ThongThuong(format!(
                "Phiên đăng nhập hết hạn, bấm Đăng nhập lại. ({})",
                Self::loi_oauth(&json)
            )));
        }
        self.nhan_token(&json).await?;
        let c = self.cache.lock().await;
        Ok(c.access.as_ref().map(|x| x.0.clone()).unwrap_or_default())
    }

    fn mo_ta_quyen(scope: &str) -> String {
        match scope {
            SCOPE_GHI => "sửa đơn (Microsoft Graph · Sites.ReadWrite.All)".into(),
            SCOPE_CHAT_DOC => "đọc chat kèm đơn (Microsoft Graph · ChannelMessage.Read.All)".into(),
            SCOPE_CHAT_GUI => "gửi chat lên kênh (Microsoft Graph · ChannelMessage.Send)".into(),
            SCOPE_TEP_KENH => "chép tệp lên kênh (Microsoft Graph · Channel.ReadBasic.All, Sites.ReadWrite.All)".into(),
            SCOPE_DANH_BA => "đọc danh bạ công ty (Microsoft Graph · User.ReadBasic.All)".into(),
            s if s.to_ascii_lowercase().ends_with("/allsites.write") => {
                "ghi tệp đính kèm / thêm người của site (SharePoint · AllSites.Write)".into()
            }
            _ => "tệp đính kèm (SharePoint · AllSites.Read)".into(),
        }
    }

    async fn lay_access_phu(&self, scope: &str) -> Result<String, LoiTeams> {
        {
            let c = self.cache.lock().await;
            if let Some((ref acc, het)) = c.token_phu.get(scope) {
                if Utc::now() < *het {
                    return Ok(acc.clone());
                }
            }
        }
        let m = self.kiem_cai_dat()?;
        let refresh = Self::doc_refresh()
            .ok_or_else(|| LoiTeams::ThongThuong("Chưa đăng nhập Microsoft 365 — bấm Đăng nhập.".into()))?;
        let url = Self::url_dang_nhap(&m.tenant_id, "token");
        let (ok, json) = self
            .post_form(
                &url,
                &[
                    ("grant_type", "refresh_token"),
                    ("client_id", &m.client_id),
                    ("refresh_token", &refresh),
                    ("scope", scope),
                ],
            )
            .await?;
        if !ok {
            return Err(LoiTeams::ThongThuong(format!(
                "Chưa có quyền {}. Admin Microsoft 365 cần cấp quyền Delegated và Grant admin consent.\n({})",
                Self::mo_ta_quyen(scope),
                Self::loi_oauth(&json)
            )));
        }
        let thieu = thieu_quyen(&doc_scope_token(&json), scope);
        if !thieu.is_empty() {
            return Err(LoiTeams::ThongThuong(format!(
                "Tài khoản chưa được cấp quyền {}. Admin cần Grant admin consent, rồi Đăng xuất và Đăng nhập lại.",
                thieu.join(", ")
            )));
        }
        let (acc, ref_t, het) = doc_token(&json);
        let exp = Utc::now() + ChronoDur::seconds((het as i64 - 120).max(60));
        self.cache.lock().await.token_phu.insert(scope.to_string(), (acc.clone(), exp));
        Self::ghi_refresh(&ref_t)?;
        Ok(acc)
    }

    async fn gui(
        &self,
        method: Method,
        url: &str,
        body: Option<&str>,
        scope: Option<&str>,
        if_match: Option<&str>,
        accept: Option<&str>,
        byte_body: Option<&[u8]>,
    ) -> Result<reqwest::Response, LoiTeams> {
        let full_url = if url.starts_with("http") {
            url.to_string()
        } else {
            format!("{GRAPH_BASE}{url}")
        };

        let mut last_res = None;
        for lan in 0..2 {
            let co_cache_phu = if let Some(sc) = scope {
                self.cache.lock().await.token_phu.contains_key(sc)
            } else {
                false
            };
            let token = match scope {
                Some(sc) => self.lay_access_phu(sc).await?,
                None => self.lay_access().await?,
            };
            let mut req = self.http.request(method.clone(), &full_url).bearer_auth(token);
            if let Some(acc) = accept {
                req = req.header("Accept", acc);
            }
            if let Some(im) = if_match.filter(|s| !s.is_empty()) {
                let quoted = if im.starts_with('"') {
                    im.to_string()
                } else {
                    format!("\"{im}\"")
                };
                req = req.header("If-Match", quoted);
            }
            if let Some(b) = body {
                req = req
                    .header("Content-Type", "application/json; charset=utf-8")
                    .body(b.to_string());
            } else if let Some(bytes) = byte_body {
                req = req.body(bytes.to_vec());
            }
            let res = req
                .send()
                .await
                .map_err(|e| LoiTeams::ThongThuong(format!("Lỗi kết nối Graph: {e}")))?;
            let status = res.status();
            if lan == 0 && co_cache_phu && (status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN) {
                if let Some(sc) = scope {
                    self.cache.lock().await.token_phu.remove(sc);
                }
                continue;
            }
            last_res = Some(res);
            break;
        }
        let res = last_res.ok_or_else(|| LoiTeams::ThongThuong("Không nhận được phản hồi Graph".into()))?;
        if res.status() == StatusCode::PRECONDITION_FAILED {
            return Err(LoiTeams::DonDaDoi(
                "Đơn vừa được người khác sửa trên Teams. Đã tải lại — kiểm tra bản mới trước khi lưu.".into(),
            ));
        }
        if !res.status().is_success() {
            let status = res.status().as_u16();
            let reason = res.status().canonical_reason().unwrap_or("");
            let text = res.text().await.unwrap_or_default();
            let loi = doc_loi_graph(&text, reason);
            let them = if status == 403 && scope == Some(SCOPE_CHAT_GUI) {
                "\nKiểm tra: (1) tài khoản đã là thành viên kênh này, (2) ứng dụng OHTA TOOL có quyền ChannelMessage.Send — thử Đăng xuất rồi Đăng nhập lại."
            } else {
                ""
            };
            return Err(LoiTeams::ThongThuong(format!("Graph {status}: {loi}{them}")));
        }
        Ok(res)
    }

    async fn get_json(&self, url: &str, scope: Option<&str>, accept: Option<&str>) -> Result<String, LoiTeams> {
        let res = self.gui(Method::GET, url, None, scope, None, accept, None).await?;
        res.text().await.map_err(|e| LoiTeams::ThongThuong(e.to_string()))
    }

    fn web_cua_list(list_url: &str) -> Result<(String, String), LoiTeams> {
        let (host, duong) = tach_site(list_url).map_err(LoiTeams::ThongThuong)?;
        let path = if duong.is_empty() {
            String::new()
        } else {
            format!(
                "/{}",
                duong
                    .split('/')
                    .filter(|s| !s.is_empty())
                    .map(|s| urlencoding::encode(s).into_owned())
                    .collect::<Vec<_>>()
                    .join("/")
            )
        };
        Ok((host.clone(), format!("https://{host}{path}")))
    }

    pub async fn toi(&self) -> Result<(String, String), LoiTeams> {
        let js = self.get_json("/me?$select=id,displayName", None, None).await?;
        let v: Value = serde_json::from_str(&js).map_err(|e| LoiTeams::ThongThuong(e.to_string()))?;
        Ok((
            v.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            v.get("displayName").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        ))
    }

    pub async fn nhom(&self) -> Result<Vec<(String, String)>, LoiTeams> {
        Ok(doc_danh_sach(&self.get_json("/me/joinedTeams?$select=id,displayName", None, None).await?))
    }

    pub async fn kenh_cua_nhom(&self, nhom_id: &str) -> Result<Vec<(String, String)>, LoiTeams> {
        let url = format!("/teams/{nhom_id}/channels?$select=id,displayName");
        Ok(doc_danh_sach(&self.get_json(&url, None, None).await?))
    }

    pub async fn tab_cua_kenh(&self, nhom_id: &str, kenh_id: &str) -> Result<Vec<TabTeams>, LoiTeams> {
        let url = format!("/teams/{nhom_id}/channels/{}/tabs", urlencoding::encode(kenh_id));
        let ds = doc_tab(&self.get_json(&url, None, None).await?);
        let mut c = self.cache.lock().await;
        for t in &ds {
            if !t.ten.is_empty() {
                c.tab_don.insert(format!("{nhom_id}|{kenh_id}|{}", t.ten), t.clone());
            }
        }
        Ok(ds)
    }

    pub async fn tab_don(&self, nhom_id: &str, kenh_id: &str, ten_tab: &str, list_url: Option<&str>) -> Result<Option<TabTeams>, LoiTeams> {
        let khoa = format!("{nhom_id}|{kenh_id}|{ten_tab}");
        if let Some(t) = self.cache.lock().await.tab_don.get(&khoa).cloned() {
            return Ok(Some(t));
        }
        let ds = self.tab_cua_kenh(nhom_id, kenh_id).await?;
        let tab = ds
            .iter()
            .find(|t| t.ten == ten_tab)
            .or_else(|| {
                let lu = list_url?;
                ds.iter().find(|t| t.list_url.as_deref().map(|x| x.eq_ignore_ascii_case(lu)).unwrap_or(false))
            })
            .cloned();
        if let Some(ref t) = tab {
            self.cache.lock().await.tab_don.insert(khoa, t.clone());
        }
        Ok(tab)
    }

    pub async fn mo_list(&self, list_url: &str) -> Result<(String, String), LoiTeams> {
        let (host, duong) = tach_site(list_url).map_err(LoiTeams::ThongThuong)?;
        let site_path = if duong.is_empty() {
            String::new()
        } else {
            format!(
                ":{}:",
                duong
                    .split('/')
                    .map(|s| urlencoding::encode(s).into_owned())
                    .collect::<Vec<_>>()
                    .join("/")
            )
        };
        let js_site = self.get_json(&format!("/sites/{host}{site_path}?$select=id"), None, None).await?;
        let site_id = serde_json::from_str::<Value>(&js_site)
            .ok()
            .and_then(|v| v.get("id")?.as_str().map(String::from))
            .ok_or_else(|| LoiTeams::ThongThuong("Không đọc được siteId".into()))?;
        let js_lists = self.get_json(&format!("/sites/{site_id}/lists?$select=id,displayName,webUrl&$top=999"), None, None).await?;
        let list_id = tim_list_id(&js_lists, list_url)
            .ok_or_else(|| LoiTeams::ThongThuong(format!("Không tìm thấy danh sách {list_url}")))?;
        Ok((site_id, list_id))
    }

    async fn tai_trang(&self, mut url: Option<String>, so_trang: usize) -> Result<Vec<String>, LoiTeams> {
        let mut kq = Vec::new();
        while let Some(u) = url {
            if kq.len() >= so_trang {
                break;
            }
            let json = self.get_json(&u, None, None).await?;
            url = trang_sau(&json);
            kq.push(json);
        }
        Ok(kq)
    }

    async fn tim_list_nguoi(&self, site_id: &str) -> Option<String> {
        let js = self
            .get_json(&format!("/sites/{site_id}/lists?$select=id,webUrl,system&$top=999"), None, None)
            .await
            .ok()?;
        tim_list_nguoi(&js)
    }

    async fn tai_nguoi(&self, site_id: &str, uil_id: Option<&str>, ids: Vec<String>) -> Vec<String> {
        let Some(uil) = uil_id else {
            return Vec::new();
        };
        if ids.is_empty() {
            return Vec::new();
        }
        let sem = Arc::new(Semaphore::new(8));
        let mut handles = Vec::with_capacity(ids.len());
        for id in ids {
            let sem = Arc::clone(&sem);
            let me = self.clone();
            let sid = site_id.to_string();
            let uid = uil.to_string();
            handles.push(tokio::spawn(async move {
                let _permit = sem.acquire().await.ok()?;
                let url = format!(
                    "/sites/{sid}/lists/{uid}/items/{}?$select=id&$expand=fields($select=Title)",
                    urlencoding::encode(&id)
                );
                me.get_json(&url, None, None).await.ok()
            }));
        }
        let mut items = Vec::new();
        for h in handles {
            if let Ok(Some(js)) = h.await {
                items.push(js);
            }
        }
        vec![format!("{{\"value\":[{}]}}", items.join(","))]
    }

    pub async fn tai_list(&self, site_id: &str, list_id: &str) -> Result<ThoList, LoiTeams> {
        let u_cot = format!("/sites/{site_id}/lists/{list_id}/columns");
        let f_cot = self.get_json(&u_cot, None, None);
        let f_uil = self.tim_list_nguoi(site_id);
        let f_dong = self.tai_trang(
            Some(format!("/sites/{site_id}/lists/{list_id}/items?$expand=fields&$top=5000")),
            10,
        );
        let (cot_res, uil_id, dong_res) = tokio::join!(f_cot, f_uil, f_dong);
        let mut t = ThoList {
            cot: cot_res?,
            nguoi: Vec::new(),
            dong: dong_res?,
        };
        let ids = id_nguoi_can(&t);
        t.nguoi = self.tai_nguoi(site_id, uil_id.as_deref(), ids).await;
        Self::ghi_tam(list_id, &t);
        Ok(t)
    }

    fn thu_muc_tam(list_id: &str) -> Option<PathBuf> {
        config::thu_muc_local_teams().map(|p| p.join("tam").join(list_id))
    }

    fn ghi_tam(list_id: &str, t: &ThoList) {
        let Some(d) = Self::thu_muc_tam(list_id) else {
            return;
        };
        let _ = std::fs::remove_dir_all(&d);
        if std::fs::create_dir_all(&d).is_err() {
            return;
        }
        let _ = std::fs::write(d.join("cot.json"), &t.cot);
        for (i, n) in t.nguoi.iter().enumerate() {
            let _ = std::fs::write(d.join(format!("nguoi{i}.json")), n);
        }
        for (i, dn) in t.dong.iter().enumerate() {
            let _ = std::fs::write(d.join(format!("dong{i}.json")), dn);
        }
    }

    pub fn doc_tam(list_id: &str) -> Option<(ThoList, DateTime<Local>)> {
        let d = Self::thu_muc_tam(list_id)?;
        let f_cot = d.join("cot.json");
        let meta = std::fs::metadata(&f_cot).ok()?;
        let modified: SystemTime = meta.modified().ok()?;
        let luc: DateTime<Local> = modified.into();
        let cot = std::fs::read_to_string(&f_cot).ok()?;
        let doc_series = |prefix: &str| -> Vec<String> {
            (0..50)
                .map(|i| d.join(format!("{prefix}{i}.json")))
                .take_while(|p| p.is_file())
                .filter_map(|p| std::fs::read_to_string(p).ok())
                .collect()
        };
        Some((
            ThoList {
                cot,
                nguoi: doc_series("nguoi"),
                dong: doc_series("dong"),
            },
            luc,
        ))
    }

    pub fn xoa_tam() {
        if let Some(p) = config::thu_muc_local_teams().map(|x| x.join("tam")) {
            let _ = std::fs::remove_dir_all(p);
        }
    }

    pub async fn delta_list(&self, site_id: &str, list_id: &str, moc: Option<&str>) -> Result<(Vec<String>, String), LoiTeams> {
        let mut url = Some(
            moc.map(str::to_string)
                .unwrap_or_else(|| format!("/sites/{site_id}/lists/{list_id}/items/delta?token=latest")),
        );
        let mut trang = Vec::new();
        while let Some(u) = url {
            let js = self.get_json(&u, None, None).await?;
            let v: Value = serde_json::from_str(&js).map_err(|e| LoiTeams::ThongThuong(e.to_string()))?;
            if let Some(d) = v.get("@odata.deltaLink").and_then(Value::as_str) {
                trang.push(js);
                return Ok((trang, d.to_string()));
            }
            url = trang_sau(&js);
            trang.push(js);
            if trang.len() > 50 {
                break;
            }
        }
        Err(LoiTeams::ThongThuong("Teams không trả mốc thay đổi (deltaLink)".into()))
    }

    pub async fn tai_mot_don(&self, site_id: &str, list_id: &str, item_id: &str) -> Result<String, LoiTeams> {
        let url = format!(
            "/sites/{site_id}/lists/{list_id}/items/{}?$expand=fields",
            urlencoding::encode(item_id)
        );
        let item_json = self.get_json(&url, None, None).await?;
        Ok(format!("{{\"value\":[{item_json}]}}"))
    }

    pub async fn sua_don(
        &self,
        site_id: &str,
        list_id: &str,
        item_id: &str,
        etag: &str,
        body: &str,
    ) -> Result<(), LoiTeams> {
        let url = format!(
            "/sites/{site_id}/lists/{list_id}/items/{}/fields",
            urlencoding::encode(item_id)
        );
        self.gui(Method::PATCH, &url, Some(body), Some(SCOPE_GHI), Some(etag), None, None)
            .await?;
        Ok(())
    }

    pub async fn tep_cua_don(&self, list_url: &str, list_id: &str, item_id: &str) -> Result<Vec<TepDinhKem>, LoiTeams> {
        let (host, web) = Self::web_cua_list(list_url)?;
        let url = format!(
            "{web}/_api/web/lists(guid'{list_id}')/items({})/AttachmentFiles",
            urlencoding::encode(item_id)
        );
        let js = self
            .get_json(&url, Some(&scope_sharepoint(&host)), Some("application/json;odata=nometadata"))
            .await?;
        Ok(doc_tep(&js))
    }

    pub async fn tai_tep(&self, list_url: &str, item_id: &str, tep: &TepDinhKem, out_dir: Option<&Path>) -> Result<PathBuf, LoiTeams> {
        let (host, web) = Self::web_cua_list(list_url)?;
        let url = url_tai_tep(&web, &tep.duong_dan);
        let thu_muc = out_dir
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::temp_dir().join("OHTA_TOOL").join("teams").join("tep").join(item_id));
        std::fs::create_dir_all(&thu_muc).map_err(|e| LoiTeams::ThongThuong(e.to_string()))?;
        let res = self.gui(Method::GET, &url, None, Some(&scope_sharepoint(&host)), None, None, None).await?;
        let bytes = res.bytes().await.map_err(|e| LoiTeams::ThongThuong(e.to_string()))?;
        Self::ghi_tep_tam(&thu_muc, &tep.ten, &bytes)
    }

    pub async fn them_tep_don(
        &self,
        list_url: &str,
        list_id: &str,
        item_id: &str,
        duong_dan_may: &Path,
        ten_da_co: &[String],
    ) -> Result<TepDinhKem, LoiTeams> {
        let noi_dung = std::fs::read(duong_dan_may).map_err(|e| LoiTeams::ThongThuong(e.to_string()))?;
        if noi_dung.is_empty() {
            return Err(LoiTeams::ThongThuong(format!(
                "Tệp rỗng (0 byte), SharePoint không nhận: {}",
                duong_dan_may.file_name().and_then(|s| s.to_str()).unwrap_or("")
            )));
        }
        let (host, web) = Self::web_cua_list(list_url)?;
        let raw_name = duong_dan_may.file_name().and_then(|s| s.to_str()).unwrap_or("tep");
        let ten = ten_tep_khong_trung(raw_name, ten_da_co);
        let url = url_them_tep(&web, list_id, item_id, &ten);
        let res = self
            .gui(
                Method::POST,
                &url,
                None,
                Some(&scope_sharepoint_ghi(&host)),
                None,
                Some("application/json;odata=nometadata"),
                Some(&noi_dung),
            )
            .await?;
        let js = res.text().await.unwrap_or_default();
        let v: Option<Value> = serde_json::from_str(&js).ok();
        Ok(TepDinhKem {
            ten: v.as_ref().and_then(|x| x.get("FileName")).and_then(|x| x.as_str()).unwrap_or(&ten).to_string(),
            duong_dan: v.as_ref().and_then(|x| x.get("ServerRelativeUrl")).and_then(|x| x.as_str()).unwrap_or("").to_string(),
        })
    }

    fn ghi_tep_tam(thu_muc: &Path, ten: &str, noi_dung: &[u8]) -> Result<PathBuf, LoiTeams> {
        let invalid = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
        let sach: String = ten.chars().filter(|c| !invalid.contains(c) && (*c as u32) >= 32).collect();
        let mut f = thu_muc.join(&sach);
        let stem = Path::new(&sach).file_stem().and_then(|s| s.to_str()).unwrap_or("tep");
        let ext = Path::new(&sach).extension().and_then(|s| s.to_str()).map(|e| format!(".{e}")).unwrap_or_default();
        for i in 2..50 {
            match std::fs::write(&f, noi_dung) {
                Ok(_) => return Ok(f),
                Err(_) => f = thu_muc.join(format!("{stem} ({i}){ext}")),
            }
        }
        Err(LoiTeams::ThongThuong(format!("Không ghi được tệp tạm {}", sach)))
    }

    pub async fn nguoi_cong_ty_va_site(
        &self,
        list_url: &str,
    ) -> Result<(Vec<(String, String)>, Vec<(String, String)>, Vec<NguoiTag>), LoiTeams> {
        let (host, web) = Self::web_cua_list(list_url)?;
        let sc_sp = scope_sharepoint(&host);
        let u_site = format!("{web}/_api/web/siteusers?$select=Id,Email,PrincipalType&$filter=PrincipalType eq 1&$top=5000");
        let f1 = self.get_json("/users?$select=id,displayName,userPrincipalName,mail,accountEnabled&$top=999", Some(SCOPE_DANH_BA), None);
        let f2 = self.get_json(&u_site, Some(&sc_sp), Some("application/json;odata=nometadata"));
        let (js_ct, js_site) = tokio::join!(f1, f2);
        let js_ct = js_ct?;
        let js_site = js_site?;
        Ok((doc_nguoi_cong_ty(&js_ct), doc_nguoi_site(&js_site), doc_nguoi_tag(&js_ct)))
    }

    pub async fn ma_nguoi(&self, list_url: &str, email: &str) -> Result<String, LoiTeams> {
        let (host, web) = Self::web_cua_list(list_url)?;
        let body = json!({ "logonName": format!("i:0#.f|membership|{email}") }).to_string();
        let res = self
            .gui(
                Method::POST,
                &format!("{web}/_api/web/ensureuser"),
                Some(&body),
                Some(&scope_sharepoint_ghi(&host)),
                None,
                Some("application/json;odata=nometadata"),
                None,
            )
            .await?;
        let js = res.text().await.unwrap_or_default();
        serde_json::from_str::<Value>(&js)
            .ok()
            .and_then(|v| {
                v.get("Id").and_then(|x| {
                    x.as_i64().map(|n| n.to_string()).or_else(|| x.as_str().map(String::from))
                })
            })
            .ok_or_else(|| LoiTeams::ThongThuong(format!("SharePoint không trả mã người cho {email}")))
    }

    pub async fn internal_cua_nhom(&self, nhom_id: &str) -> Option<String> {
        if nhom_id.is_empty() {
            return None;
        }
        if let Some(cached) = self.cache.lock().await.internal_theo_nhom.get(nhom_id).cloned() {
            return Some(cached);
        }
        let js = self.get_json(&format!("/teams/{nhom_id}?$select=internalId"), None, None).await.ok()?;
        let iid = serde_json::from_str::<Value>(&js).ok()?.get("internalId")?.as_str()?.to_string();
        if !iid.is_empty() {
            self.cache.lock().await.internal_theo_nhom.insert(nhom_id.to_string(), iid.clone());
            Some(iid)
        } else {
            None
        }
    }

    pub async fn nhom_cua_internal(&self, internal_id: &str) -> Result<Option<(String, String)>, LoiTeams> {
        if let Some(ref map) = self.cache.lock().await.nhom_theo_internal {
            return Ok(map.get(internal_id).cloned());
        }
        let nhom = self.nhom().await?;
        let mut bang = HashMap::new();
        let mut internals = HashMap::new();
        for (id, ten) in nhom {
            if let Ok(js) = self.get_json(&format!("/teams/{id}?$select=internalId"), None, None).await {
                if let Some(iid) = serde_json::from_str::<Value>(&js).ok().and_then(|v| v.get("internalId")?.as_str().map(String::from)) {
                    if !iid.is_empty() {
                        bang.insert(iid.clone(), (id.clone(), ten));
                        internals.insert(id, iid);
                    }
                }
            }
        }
        let found = bang.get(internal_id).cloned();
        let mut c = self.cache.lock().await;
        c.internal_theo_nhom.extend(internals);
        if !bang.is_empty() {
            c.nhom_theo_internal = Some(bang);
        }
        Ok(found)
    }

    pub async fn tai_chuoi(&self, h: &HoiThoai) -> Result<Option<(String, String, Vec<TinNhan>)>, LoiTeams> {
        let Some((nhom_id, nhom_ten)) = self.nhom_cua_internal(&h.team_internal_id).await? else {
            return Ok(None);
        };
        let goc = format!(
            "/teams/{nhom_id}/channels/{}/messages/{}",
            urlencoding::encode(&h.channel_id),
            urlencoding::encode(&h.conv_id)
        );
        let f_goc = self.get_json(&goc, Some(SCOPE_CHAT_DOC), None);
        let u_rep = format!("{goc}/replies?$top=50");
        let f_rep = self.get_json(&u_rep, Some(SCOPE_CHAT_DOC), None);
        let (r_goc, r_rep) = tokio::join!(f_goc, f_rep);
        let mut tin = doc_tin(&r_goc?);
        tin.extend(doc_tin(&r_rep?));
        Ok(Some((nhom_ten, nhom_id, tin)))
    }

    pub async fn tai_anh_chat(&self, url: &str) -> Result<Vec<u8>, LoiTeams> {
        let res = self.gui(Method::GET, url, None, Some(SCOPE_CHAT_DOC), None, None, None).await?;
        res.bytes().await.map(|b| b.to_vec()).map_err(|e| LoiTeams::ThongThuong(e.to_string()))
    }

    pub async fn byte_tep_chat(&self, tep: &TepDinhKem) -> Result<Vec<u8>, LoiTeams> {
        let url = format!("/shares/{}/driveItem/content", ma_share(&tep.duong_dan));
        let res = self.gui(Method::GET, &url, None, Some(SCOPE_GHI), None, None, None).await?;
        res.bytes().await.map(|b| b.to_vec()).map_err(|e| LoiTeams::ThongThuong(e.to_string()))
    }

    pub async fn tai_tep_chat(&self, tep: &TepDinhKem) -> Result<PathBuf, LoiTeams> {
        let thu_muc = std::env::temp_dir().join("OHTA_TOOL").join("teams").join("chat");
        std::fs::create_dir_all(&thu_muc).map_err(|e| LoiTeams::ThongThuong(e.to_string()))?;
        let bytes = self.byte_tep_chat(tep).await?;
        Self::ghi_tep_tam(&thu_muc, &tep.ten, &bytes)
    }

    pub async fn tin_kenh_tu_moc(&self, nhom_id: &str, channel_id: &str, moc: chrono::NaiveDateTime) -> Result<Vec<TinNhan>, LoiTeams> {
        let mut kq = Vec::new();
        let mut url = Some(format!(
            "/teams/{nhom_id}/channels/{}/messages?$top=50&$expand=replies",
            urlencoding::encode(channel_id)
        ));
        for _ in 0..20 {
            let Some(u) = url else { break; };
            let js = self.get_json(&u, Some(SCOPE_CHAT_DOC), None).await?;
            let tin = doc_tin_kenh(&js);
            let mut groups: HashMap<&str, Vec<&TinNhan>> = HashMap::new();
            for t in &tin {
                groups.entry(t.goc_id.as_str()).or_default().push(t);
            }
            let het = groups
                .into_values()
                .any(|g| hoat_dong_cuoi(&g).map(|d| d < moc).unwrap_or(true));
            kq.extend(tin);
            url = if het { None } else { trang_sau(&js) };
        }
        Ok(kq)
    }

    pub async fn tim_chuoi_don_search(&self, tieu_de: &str) -> Vec<HoiThoai> {
        let td = tieu_de.trim();
        if td.is_empty() {
            return Vec::new();
        }
        let body = json!({
            "requests": [{
                "entityTypes": ["chatMessage"],
                "query": { "queryString": td },
                "from": 0,
                "size": 25
            }]
        })
        .to_string();
        let Ok(res) = self.gui(Method::POST, "/search/query", Some(&body), Some(SCOPE_CHAT_DOC), None, None, None).await else {
            return Vec::new();
        };
        let Ok(js) = res.text().await else { return Vec::new(); };
        let Ok(v) = serde_json::from_str::<Value>(&js) else { return Vec::new(); };
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let hits = v
            .get("value")
            .and_then(|x| x.as_array())
            .and_then(|a| a.first())
            .and_then(|r| r.get("hitsContainers"))
            .and_then(|x| x.as_array())
            .and_then(|a| a.first())
            .and_then(|c| c.get("hits"))
            .and_then(|x| x.as_array());
        for h in hits.into_iter().flatten() {
            let Some(res) = h.get("resource") else { continue; };
            let ci = res.get("channelIdentity");
            let cid = ci.and_then(|c| c.get("channelId")).and_then(|x| x.as_str()).unwrap_or("");
            let tid = ci.and_then(|c| c.get("teamId")).and_then(|x| x.as_str()).unwrap_or("");
            if cid.is_empty() || tid.is_empty() {
                continue;
            }
            let subj = res.get("subject").and_then(|x| x.as_str()).unwrap_or("").trim();
            let khop_subj = subj.eq_ignore_ascii_case(td)
                || subj
                    .strip_prefix("Re:")
                    .or_else(|| subj.strip_prefix("RE:"))
                    .map(|s| s.trim().eq_ignore_ascii_case(td))
                    == Some(true);
            if !khop_subj {
                continue;
            }
            let goc_id = res
                .get("replyToId")
                .and_then(|x| x.as_str())
                .filter(|s| !s.is_empty())
                .or_else(|| res.get("id").and_then(|x| x.as_str()))
                .unwrap_or("");
            if goc_id.is_empty() || !seen.insert(format!("{cid}|{goc_id}")) {
                continue;
            }
            if let Some(team_internal_id) = self.internal_cua_nhom(tid).await {
                out.push(HoiThoai {
                    conv_id: goc_id.to_string(),
                    channel_id: cid.to_string(),
                    team_internal_id,
                });
            }
        }
        out
    }

    pub async fn tim_chuoi_don_trong_kenh(
        &self,
        nhom_id: &str,
        channel_id: &str,
        tieu_de: &str,
        don_id: &str,
    ) -> Vec<HoiThoai> {
        let td = tieu_de.trim();
        if nhom_id.is_empty() || channel_id.is_empty() || td.is_empty() {
            return Vec::new();
        }
        let Some(team_internal_id) = self.internal_cua_nhom(nhom_id).await else {
            return Vec::new();
        };
        let mut url = Some(format!(
            "/teams/{nhom_id}/channels/{}/messages?$top=50",
            urlencoding::encode(channel_id)
        ));
        let sub1 = format!("subEntityId={don_id}");
        let sub2 = format!("subEntityId%22%3A%22{don_id}%22");
        for _ in 0..5 {
            let Some(u) = url else { break; };
            let Ok(js) = self.get_json(&u, Some(SCOPE_CHAT_DOC), None).await else { break; };
            let Ok(v) = serde_json::from_str::<Value>(&js) else { break; };
            for m in v.get("value").and_then(|x| x.as_array()).into_iter().flatten() {
                let id = m.get("id").and_then(|x| x.as_str()).unwrap_or("");
                if id.is_empty() {
                    continue;
                }
                let subj = m.get("subject").and_then(|x| x.as_str()).unwrap_or("").trim();
                let khop_subj = subj.eq_ignore_ascii_case(td)
                    || subj
                        .strip_prefix("Re:")
                        .or_else(|| subj.strip_prefix("RE:"))
                        .map(|s| s.trim().eq_ignore_ascii_case(td))
                        == Some(true);
                let khop_att = !don_id.is_empty()
                    && m.get("attachments")
                        .and_then(|x| x.as_array())
                        .into_iter()
                        .flatten()
                        .any(|a| {
                            let c = a.get("content").and_then(|x| x.as_str()).unwrap_or("");
                            let cu = a.get("contentUrl").and_then(|x| x.as_str()).unwrap_or("");
                            c.contains(&sub1) || c.contains(&sub2) || cu.contains(&sub1) || cu.contains(&sub2)
                        });
                if khop_subj || khop_att {
                    return vec![HoiThoai {
                        conv_id: id.to_string(),
                        channel_id: channel_id.to_string(),
                        team_internal_id,
                    }];
                }
            }
            url = trang_sau(&js);
        }
        Vec::new()
    }

    pub async fn hoi_thoai_don(&self, d: &DonTeams, nhom_id: &str, channel_id: &str) -> Vec<HoiThoai> {
        let da_co = doc_hoi_thoai(&d.hoi_thoai_meta);
        if !da_co.is_empty() {
            return da_co;
        }
        let s = self.tim_chuoi_don_search(&d.title).await;
        if !s.is_empty() {
            return s;
        }
        self.tim_chuoi_don_trong_kenh(nhom_id, channel_id, &d.title, &d.id).await
    }

    pub async fn dang_tra_loi(&self, nhom_id: &str, h: &HoiThoai, body: &str) -> Result<(), LoiTeams> {
        let url = format!(
            "/teams/{nhom_id}/channels/{}/messages/{}/replies",
            urlencoding::encode(&h.channel_id),
            urlencoding::encode(&h.conv_id)
        );
        self.gui(Method::POST, &url, Some(body), Some(SCOPE_CHAT_GUI), None, None, None).await?;
        Ok(())
    }

    pub async fn chep_tep_sang_kenh(
        &self,
        nhom_id: &str,
        channel_id: &str,
        thu_muc: &str,
        ten: &str,
        noi_dung: &[u8],
    ) -> Result<TepChuyen, LoiTeams> {
        let ten = ten_tep_sharepoint(ten);
        let goc_js = self
            .get_json(
                &format!("/teams/{nhom_id}/channels/{}/filesFolder", urlencoding::encode(channel_id)),
                Some(SCOPE_TEP_KENH),
                None,
            )
            .await?;
        let goc: Value = serde_json::from_str(&goc_js).map_err(|e| LoiTeams::ThongThuong(e.to_string()))?;
        let drive_id = goc["parentReference"]["driveId"].as_str().unwrap_or("");
        let item_id = goc["id"].as_str().unwrap_or("");
        let duong = format!("{thu_muc}/{ten}")
            .split('/')
            .map(|s| urlencoding::encode(s).into_owned())
            .collect::<Vec<_>>()
            .join("/");
        let check_url = format!("/drives/{drive_id}/items/{item_id}:/{duong}?$select=name,size,webUrl,eTag");
        if let Ok(cu_js) = self.get_json(&check_url, Some(SCOPE_GHI), None).await {
            if let Ok(cu) = serde_json::from_str::<Value>(&cu_js) {
                if cu["size"].as_u64() == Some(noi_dung.len() as u64) {
                    return Ok(TepChuyen {
                        ten: cu["name"].as_str().unwrap_or(&ten).to_string(),
                        url: cu["webUrl"].as_str().unwrap_or("").to_string(),
                        id: guid_tu_etag(cu["eTag"].as_str().unwrap_or("")).unwrap_or_default(),
                    });
                }
            }
        }
        let put_url = format!("/drives/{drive_id}/items/{item_id}:/{duong}:/content?@microsoft.graph.conflictBehavior=rename");
        let res = self
            .gui(Method::PUT, &put_url, None, Some(SCOPE_GHI), None, None, Some(noi_dung))
            .await?;
        let o: Value = serde_json::from_str(&res.text().await.unwrap_or_default())
            .map_err(|e| LoiTeams::ThongThuong(e.to_string()))?;
        Ok(TepChuyen {
            ten: o["name"].as_str().unwrap_or(&ten).to_string(),
            url: o["webUrl"].as_str().unwrap_or("").to_string(),
            id: guid_tu_etag(o["eTag"].as_str().unwrap_or("")).unwrap_or_default(),
        })
    }

    async fn chuan_bi_dinh_kem_chat(
        &self,
        nhom_id: &str,
        channel_id: &str,
        title_don: &str,
        anh_dan: &[Vec<u8>],
        tep_may: &[PathBuf],
    ) -> Result<(Vec<AnhChuyen>, Vec<TepChuyen>), LoiTeams> {
        let mut anh = Vec::new();
        for b in anh_dan {
            if b.is_empty() {
                continue;
            }
            anh.push(AnhChuyen {
                tam_id: (anh.len() + 1).to_string(),
                loai_noi_dung: loai_anh(b),
                byte: b.clone(),
            });
        }
        let mut tep = Vec::new();
        if !tep_may.is_empty() {
            let thu_muc = thu_muc_tep_don(title_don);
            for f in tep_may {
                if !f.is_file() {
                    continue;
                }
                let ten = f.file_name().and_then(|s| s.to_str()).unwrap_or("tep");
                let bytes = std::fs::read(f).map_err(|e| LoiTeams::ThongThuong(e.to_string()))?;
                tep.push(self.chep_tep_sang_kenh(nhom_id, channel_id, &thu_muc, ten, &bytes).await?);
            }
        }
        Ok((anh, tep))
    }

    fn la_loi_thu_lai_the(msg: &str) -> bool {
        ["Graph 400", "Graph 403", "Graph 422", "Graph 500", "Graph 502"]
            .iter()
            .any(|p| msg.starts_with(p))
    }

    pub async fn tao_hoi_thoai(
        &self,
        nhom_id: &str,
        channel_id: &str,
        chu: &str,
        title: &str,
        web_url: &str,
        tags: &[NguoiTag],
        anh_dan: &[Vec<u8>],
        tep_may: &[PathBuf],
    ) -> Result<(String, String, String), LoiTeams> {
        let url = format!("/teams/{nhom_id}/channels/{}/messages", urlencoding::encode(channel_id));
        let co_dinh_kem = !anh_dan.is_empty() || !tep_may.is_empty();
        let mut loi = Vec::new();

        if co_dinh_kem {
            let (anh, tep) = self.chuan_bi_dinh_kem_chat(nhom_id, channel_id, title, anh_dan, tep_may).await?;
            let the = tao_dinh_kem_the_adaptive(title, web_url, &uuid::Uuid::new_v4().to_string());
            let b_the = body_tin_kem_tep(chu, tags, &anh, &tep, None, Some(&the));
            match self.gui(Method::POST, &url, Some(&b_the), Some(SCOPE_CHAT_GUI), None, None, None).await {
                Ok(res) => {
                    let id = serde_json::from_str::<Value>(&res.text().await.unwrap_or_default())
                        .ok()
                        .and_then(|v| v.get("id")?.as_str().map(String::from))
                        .ok_or_else(|| LoiTeams::ThongThuong("Teams không trả id tin vừa tạo.".into()))?;
                    return Ok((id, "the".into(), String::new()));
                }
                Err(e) if Self::la_loi_thu_lai_the(e.msg()) => loi.push(format!("thẻ Adaptive: {e}")),
                Err(e) => return Err(e),
            }
            let url_don = url_mo_don(web_url);
            let dau_ve = if url_don.is_empty() {
                format!("<p><b>Về đơn {}</b></p>", crate::chat::html_tra_loi(title))
            } else {
                format!(
                    "<p><b>Về đơn <a href=\"{}\">{}</a></b></p>",
                    url_don.replace('"', "%22"),
                    crate::chat::html_tra_loi(title)
                )
            };
            let b_link = body_tin_kem_tep(chu, tags, &anh, &tep, Some(&dau_ve), None);
            let res = self.gui(Method::POST, &url, Some(&b_link), Some(SCOPE_CHAT_GUI), None, None, None).await?;
            let id = serde_json::from_str::<Value>(&res.text().await.unwrap_or_default())
                .ok()
                .and_then(|v| v.get("id")?.as_str().map(String::from))
                .ok_or_else(|| LoiTeams::ThongThuong("Teams không trả id tin vừa tạo.".into()))?;
            return Ok((id, String::new(), loi.join("; ")));
        }

        let (html_tag, mentions) = tag_html(chu, tags);
        let html_chu = format!("<p>{html_tag}</p>");
        let b_the = gan_mentions(
            &body_mo_dau_the(&html_chu, title, web_url, &uuid::Uuid::new_v4().to_string()),
            &mentions,
        );
        match self.gui(Method::POST, &url, Some(&b_the), Some(SCOPE_CHAT_GUI), None, None, None).await {
            Ok(res) => {
                let id = serde_json::from_str::<Value>(&res.text().await.unwrap_or_default())
                    .ok()
                    .and_then(|v| v.get("id")?.as_str().map(String::from))
                    .ok_or_else(|| LoiTeams::ThongThuong("Teams không trả id tin vừa tạo.".into()))?;
                return Ok((id, "the".into(), String::new()));
            }
            Err(e) if Self::la_loi_thu_lai_the(e.msg()) => loi.push(format!("thẻ Adaptive: {e}")),
            Err(e) => return Err(e),
        }
        let b_link = gan_mentions(
            &body_mo_dau(&html_mo_dau(title, web_url, chu, Some(&html_tag)), None, title),
            &mentions,
        );
        let res = self.gui(Method::POST, &url, Some(&b_link), Some(SCOPE_CHAT_GUI), None, None, None).await?;
        let id = serde_json::from_str::<Value>(&res.text().await.unwrap_or_default())
            .ok()
            .and_then(|v| v.get("id")?.as_str().map(String::from))
            .ok_or_else(|| LoiTeams::ThongThuong("Teams không trả id tin vừa tạo.".into()))?;
        Ok((id, String::new(), loi.join("; ")))
    }

    pub async fn tra_loi(
        &self,
        nhom_id: &str,
        h: &HoiThoai,
        chu: &str,
        tags: &[NguoiTag],
        anh_dan: &[Vec<u8>],
        tep_may: &[PathBuf],
        title_don: &str,
    ) -> Result<(), LoiTeams> {
        let body = if !anh_dan.is_empty() || !tep_may.is_empty() {
            let (anh, tep) = self
                .chuan_bi_dinh_kem_chat(nhom_id, &h.channel_id, title_don, anh_dan, tep_may)
                .await?;
            body_tin_kem_tep(chu, tags, &anh, &tep, None, None)
        } else {
            body_tra_loi(chu, tags)
        };
        self.dang_tra_loi(nhom_id, h, &body).await
    }

    pub async fn tao_chuoi_cho_don(
        &self,
        tab_cfg: &config::TabDaChon,
        tab_don: Option<&TabTeams>,
        don: &DonTeams,
        don_list: &[DonTeams],
        kenh: &HoiThoai,
        nhom_id: &str,
        nhom_ten: &str,
        chu: &str,
        tags: &[NguoiTag],
        anh_dan: &[Vec<u8>],
        tep_may: &[PathBuf],
        cots: &[crate::models::CotList],
        ten_nguoi: &HashMap<String, String>,
    ) -> Result<(HoiThoai, String, DonTeams), LoiTeams> {
        let cot_meta = if !don.hoi_thoai_cot.is_empty() {
            Some(don.hoi_thoai_cot.clone())
        } else {
            don_list.iter().find(|x| !x.hoi_thoai_cot.is_empty()).map(|x| x.hoi_thoai_cot.clone())
        };
        let url_mo = url_teams_mo_don(tab_don, Some(&tab_cfg.kenh_id), &don.id, &don.web_url, Some(&don.title));
        let (conv, kieu, loi_the) = self
            .tao_hoi_thoai(nhom_id, &kenh.channel_id, chu, &don.title, &url_mo, tags, anh_dan, tep_may)
            .await?;
        let internal = if !kenh.team_internal_id.is_empty() {
            kenh.team_internal_id.clone()
        } else {
            self.internal_cua_nhom(nhom_id).await.unwrap_or_default()
        };
        let chuoi = HoiThoai {
            conv_id: conv,
            channel_id: kenh.channel_id.clone(),
            team_internal_id: internal.clone(),
        };
        let mut thong_bao = format!(
            "Đã tạo trao đổi trong nhóm {nhom_ten}{}.{}",
            match kieu.as_str() {
                "the" => format!(" (kèm thẻ 📋 Về: {})", don.title),
                _ => " (tin có link tới đơn)".into(),
            },
            if loi_the.is_empty() {
                String::new()
            } else {
                format!("\nTeams không nhận: {loi_the}")
            }
        );

        let mut moi = don.clone();
        let mut da_ghi = false;
        if let Some(cot_m) = cot_meta {
            if moi.etag.is_empty() {
                if let Ok(js) = self.tai_mot_don(&tab_cfg.site_id, &tab_cfg.list_id, &don.id).await {
                    if let Some(d2) = doc_don(&js, cots, &khop_cot(cots), &|id| ten_nguoi.get(id).cloned().unwrap_or_else(|| format!("#{id}"))).into_iter().next() {
                        moi = d2;
                    }
                }
            }
            for lan in 0..2 {
                let body = json!({ cot_m.clone(): them_hoi_thoai(&moi.hoi_thoai_meta, &chuoi) }).to_string();
                match self.sua_don(&tab_cfg.site_id, &tab_cfg.list_id, &don.id, &moi.etag, &body).await {
                    Ok(_) => {
                        da_ghi = true;
                        break;
                    }
                    Err(LoiTeams::DonDaDoi(_)) if lan == 0 => {
                        if let Ok(js) = self.tai_mot_don(&tab_cfg.site_id, &tab_cfg.list_id, &don.id).await {
                            if let Some(d2) = doc_don(&js, cots, &khop_cot(cots), &|id| ten_nguoi.get(id).cloned().unwrap_or_else(|| format!("#{id}"))).into_iter().next() {
                                moi = d2;
                            }
                        }
                    }
                    Err(e) => {
                        thong_bao.push_str(&format!("\n⚠ Đã gửi tin lên kênh nhưng chưa gắn được vào cột chat của đơn: {e}"));
                        break;
                    }
                }
            }
        } else {
            thong_bao.push_str(" Chưa gắn được vào đơn (danh sách chưa có cột chat ẩn) — xem trong kênh.");
        }

        if !da_ghi {
            if !internal.is_empty() {
                moi.hoi_thoai_meta = them_hoi_thoai(&moi.hoi_thoai_meta, &chuoi);
            }
            return Ok((chuoi, thong_bao, moi));
        }

        if let Ok(js) = self.tai_mot_don(&tab_cfg.site_id, &tab_cfg.list_id, &don.id).await {
            if let Some(mut d2) = doc_don(&js, cots, &khop_cot(cots), &|id| ten_nguoi.get(id).cloned().unwrap_or_else(|| format!("#{id}"))).into_iter().next() {
                d2.web_url = url_teams_mo_don(tab_don, Some(&tab_cfg.kenh_id), &d2.id, &d2.web_url, Some(&d2.title));
                return Ok((chuoi, thong_bao, d2));
            }
        }
        Ok((chuoi, thong_bao, moi))
    }

    pub async fn chuyen_tin_don(
        &self,
        tab_cfg: &config::TabDaChon,
        tab_don: Option<&TabTeams>,
        don: &DonTeams,
        don_list: &[DonTeams],
        tin: &[TinNhan],
        nhom_nguon_ten: &str,
        kenh_dich: &HoiThoai,
        nhom_dich_id: &str,
        nhom_dich_ten: &str,
        cots: &[crate::models::CotList],
        nguoi_tag: &[NguoiTag],
        ten_nguoi: &HashMap<String, String>,
    ) -> Result<usize, LoiTeams> {
        let mut chuoi_dich = doc_hoi_thoai(&don.hoi_thoai_meta)
            .into_iter()
            .find(|h| h.channel_id == kenh_dich.channel_id && h.team_internal_id == kenh_dich.team_internal_id);
        let mut d_cur = don.clone();
        if chuoi_dich.is_none() {
            let (moi, _, sau) = self
                .tao_chuoi_cho_don(
                    tab_cfg,
                    tab_don,
                    don,
                    don_list,
                    kenh_dich,
                    nhom_dich_id,
                    nhom_dich_ten,
                    &format!("Trao đổi chuyển tiếp từ {nhom_nguon_ten}"),
                    &[],
                    &[],
                    &[],
                    cots,
                    ten_nguoi,
                )
                .await?;
            chuoi_dich = Some(moi);
            d_cur = sau;
        }
        let chuoi_dich = chuoi_dich.unwrap();
        let da_co = self.tai_chuoi(&chuoi_dich).await?.map(|x| x.2).unwrap_or_default();
        let tag = nguoi_can_tag(&d_cur, cots, nguoi_tag);
        let mut sap_xep: Vec<&TinNhan> = tin.iter().collect();
        sap_xep.sort_by_key(|t| t.luc);

        let mut so = 0;
        for t in sap_xep {
            if da_chuyen(&da_co, nhom_nguon_ten, t) {
                continue;
            }
            let mut anh = Vec::new();
            for (i, url) in t.anh.iter().enumerate() {
                let b = self.tai_anh_chat(url).await?;
                anh.push(AnhChuyen {
                    tam_id: (i + 1).to_string(),
                    loai_noi_dung: loai_anh(&b),
                    byte: b,
                });
            }
            let mut tep = Vec::new();
            let tm = thu_muc_tep_chuyen(nhom_nguon_ten, &d_cur.title);
            for f in &t.tep {
                let bytes = self.byte_tep_chat(f).await?;
                tep.push(
                    self.chep_tep_sang_kenh(nhom_dich_id, &kenh_dich.channel_id, &tm, &f.ten, &bytes)
                        .await?,
                );
            }
            let body = body_chuyen(
                &dau_chuyen(nhom_nguon_ten, t),
                &html_chuyen(&t.html, &t.anh),
                &anh,
                &tep,
                &tag,
            );
            self.dang_tra_loi(nhom_dich_id, &chuoi_dich, &body).await?;
            so += 1;
        }
        Ok(so)
    }

    pub fn tao_toan_bo_voi_url(
        &self,
        tho: &ThoList,
        tab_don: Option<&TabTeams>,
        kenh_id: &str,
    ) -> (Vec<crate::models::CotList>, Vec<DonTeams>) {
        let cots = doc_cot(&tho.cot);
        let mut ds = doc_toan_bo(tho);
        for d in &mut ds {
            d.web_url = url_teams_mo_don(tab_don, Some(kenh_id), &d.id, &d.web_url, Some(&d.title));
        }
        (cots, ds)
    }
}
