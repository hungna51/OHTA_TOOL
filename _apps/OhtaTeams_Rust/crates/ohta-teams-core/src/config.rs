use chrono::{DateTime, Local, TimeZone};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
use winreg::RegKey;

const KHOA_REG: &str = r"Software\OFT_Lisp\OhtaTool\Teams";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaTeams {
    #[serde(rename = "tenantId", default)]
    pub tenant_id: String,
    #[serde(rename = "clientId", default)]
    pub client_id: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabDaChon {
    pub nhom_id: String,
    pub nhom_ten: String,
    pub kenh_id: String,
    pub kenh_ten: String,
    pub tab_ten: String,
    pub site_id: String,
    pub list_id: String,
    pub list_url: String,
}

/// Đi ngược từ thư mục exe / làm việc lên tới khi gặp thư mục con `06_Teams` (giống Program.TimThuMucTeams bên C#).
pub fn tim_thu_muc_teams(bat_dau: &Path) -> Option<PathBuf> {
    let mut cur = Some(bat_dau);
    while let Some(dir) = cur {
        let candidate = dir.join("06_Teams");
        if candidate.is_dir() {
            return Some(candidate);
        }
        cur = dir.parent();
    }
    None
}

pub fn file_teams_json(thu_muc_teams: &Path) -> PathBuf {
    thu_muc_teams.join("data").join("teams.json")
}

pub fn thu_muc_local_teams() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|p| p.join("OHTA_TOOL").join("teams"))
}

pub fn file_token_bin() -> Option<PathBuf> {
    thu_muc_local_teams().map(|p| p.join("token.bin"))
}

pub fn doc_ma_teams(json: &str) -> Result<MaTeams, serde_json::Error> {
    let mut m: MaTeams = serde_json::from_str(json)?;
    m.tenant_id = m.tenant_id.trim().to_string();
    m.client_id = m.client_id.trim().to_string();
    Ok(m)
}

pub fn ghi_ma_teams(tenant_id: &str, client_id: &str) -> Result<String, serde_json::Error> {
    let m = MaTeams {
        tenant_id: tenant_id.trim().to_string(),
        client_id: client_id.trim().to_string(),
    };
    serde_json::to_string(&m)
}

pub fn doc_ma_tu_thu_muc(thu_muc_teams: &Path) -> MaTeams {
    std::fs::read_to_string(file_teams_json(thu_muc_teams))
        .ok()
        .and_then(|s| doc_ma_teams(&s).ok())
        .unwrap_or_default()
}

pub fn ghi_ma_vao_thu_muc(thu_muc_teams: &Path, tenant_id: &str, client_id: &str) -> Result<(), String> {
    let path = file_teams_json(thu_muc_teams);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = ghi_ma_teams(tenant_id, client_id).map_err(|e| e.to_string())?;
    std::fs::write(path, json.as_bytes()).map_err(|e| e.to_string())
}

pub fn doc_reg(ten: &str, mac_dinh: &str) -> String {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    match hkcu.open_subkey_with_flags(KHOA_REG, KEY_READ) {
        Ok(k) => k.get_value::<String, _>(ten).unwrap_or_else(|_| mac_dinh.to_string()),
        Err(_) => mac_dinh.to_string(),
    }
}

pub fn ghi_reg(ten: &str, gia_tri: &str) {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok((k, _)) = hkcu.create_subkey_with_flags(KHOA_REG, KEY_WRITE) {
        let _ = k.set_value(ten, &gia_tri);
    }
}

pub fn tab_chon() -> Option<TabDaChon> {
    doc_tab(&doc_reg("tab_chon", ""))
}

fn doc_tab(raw: &str) -> Option<TabDaChon> {
    let p: Vec<&str> = raw.split('\n').collect();
    if p.len() != 8 {
        return None;
    }
    Some(TabDaChon {
        nhom_id: p[0].to_string(),
        nhom_ten: p[1].to_string(),
        kenh_id: p[2].to_string(),
        kenh_ten: p[3].to_string(),
        tab_ten: p[4].to_string(),
        site_id: p[5].to_string(),
        list_id: p[6].to_string(),
        list_url: p[7].to_string(),
    })
}

pub fn ghi_tab_chon(t: &TabDaChon) {
    ghi_reg("tab_chon", &chuoi_tab(t));
}

fn chuoi_tab(t: &TabDaChon) -> String {
    [
        t.nhom_id.as_str(),
        t.nhom_ten.as_str(),
        t.kenh_id.as_str(),
        t.kenh_ten.as_str(),
        t.tab_ten.as_str(),
        t.site_id.as_str(),
        t.list_id.as_str(),
        t.list_url.as_str(),
    ]
    .join("\n")
}

/// Số ô danh sách (ô 0 = danh sách đơn, là "tab đã chọn" cũ mà CLI / skill làm đơn dùng; ô 1 = danh sách báo giá).
pub const SO_O_DS: usize = 2;

/// Khoá registry riêng cho ô `o`: ô 0 giữ tên cũ (tương thích), ô khác thêm hậu tố.
fn khoa_o(goc: &str, o: usize) -> String {
    if o == 0 { goc.to_string() } else { format!("{goc}_o{}", o + 1) }
}

/// Danh sách ở ô `o` và tên ngắn (mặc định tên tab).
pub fn o_danh_sach(o: usize) -> Option<(TabDaChon, String)> {
    let t = if o == 0 { tab_chon() } else { doc_tab(&doc_reg(&khoa_o("tab_chon", o), "")) }?;
    let ten = doc_reg(&khoa_o("ds_ten", o), "");
    let ten = if ten.trim().is_empty() { t.tab_ten.clone() } else { ten };
    Some((t, ten))
}

/// Ghi / bỏ danh sách ở ô `o` (ô 0 không bỏ được: CLI cần nó).
pub fn ghi_o_danh_sach(o: usize, t: Option<&TabDaChon>) {
    match (o, t) {
        (0, Some(t)) => ghi_tab_chon(t),
        (0, None) => {}
        (_, t) => ghi_reg(&khoa_o("tab_chon", o), &t.map(chuoi_tab).unwrap_or_default()),
    }
}

pub fn ghi_ten_o(o: usize, ten: &str) {
    ghi_reg(&khoa_o("ds_ten", o), ten.trim());
}

/// Ô đang xem (nhớ qua lần mở app).
pub fn o_dang_xem() -> usize {
    doc_reg("ds_xem", "0").parse::<usize>().unwrap_or(0).min(SO_O_DS - 1)
}

pub fn set_o_dang_xem(o: usize) {
    ghi_reg("ds_xem", &o.to_string());
}

/// Bật thông báo cho danh sách ở ô `o` (mặc định bật).
pub fn thong_bao_o(o: usize) -> bool {
    doc_reg(&khoa_o("tb_bat", o), "1") != "0"
}

pub fn set_thong_bao_o(o: usize, v: bool) {
    ghi_reg(&khoa_o("tb_bat", o), if v { "1" } else { "0" });
}

pub fn thu_muc_goc() -> String {
    doc_reg("thu_muc_goc", "")
}

/// Thư mục đơn hoàn thành (kho, chỉ đọc), nhiều đường dẫn cách nhau ";".
pub fn thu_muc_hoan_thanh() -> String {
    doc_reg("thu_muc_hoan_thanh", "")
}

pub fn set_thu_muc_hoan_thanh(v: &str) {
    ghi_reg("thu_muc_hoan_thanh", v);
}

pub fn ds_thu_muc_hoan_thanh() -> Vec<std::path::PathBuf> {
    thu_muc_hoan_thanh().split(';').map(|s| s.trim().trim_matches('"')).filter(|s| !s.is_empty()).map(Into::into).collect()
}

pub fn set_thu_muc_goc(v: &str) {
    ghi_reg("thu_muc_goc", v);
}

pub fn don_chon() -> String {
    doc_reg("don_chon", "")
}

pub fn set_don_chon(v: &str) {
    ghi_reg("don_chon", v);
}

pub fn nhan_vien_an() -> HashSet<String> {
    doc_reg("nv_an", "")
        .split('\n')
        .filter(|x| !x.is_empty())
        .map(String::from)
        .collect()
}

pub fn set_nhan_vien_an(ds: &HashSet<String>) {
    let mut v: Vec<&str> = ds.iter().map(String::as_str).collect();
    v.sort_unstable();
    ghi_reg("nv_an", &v.join("\n"));
}

pub fn tu_lam_moi() -> bool {
    doc_reg("tu_lam_moi", "1") != "0"
}

pub fn set_tu_lam_moi(v: bool) {
    ghi_reg("tu_lam_moi", if v { "1" } else { "0" });
}

pub fn chu_ky_lam_moi_giay() -> u64 {
    doc_reg("chu_ky_lam_moi", "30")
        .parse::<u64>()
        .unwrap_or(30)
        .clamp(15, 300)
}

pub fn set_chu_ky_lam_moi_giay(s: u64) {
    ghi_reg("chu_ky_lam_moi", &s.clamp(15, 300).to_string());
}

pub fn an_o_trong() -> bool {
    doc_reg("an_o_trong", "") == "1"
}

pub fn set_an_o_trong(v: bool) {
    ghi_reg("an_o_trong", if v { "1" } else { "" });
}

pub fn tu_chuyen_tiep(o: usize) -> bool {
    doc_reg(&khoa_o("ct_bat", o), "0") == "1"
}

pub fn set_tu_chuyen_tiep(o: usize, v: bool) {
    ghi_reg(&khoa_o("ct_bat", o), if v { "1" } else { "0" });
    if v && moc_chuyen(o).is_none() {
        let today = Local::now().date_naive().and_hms_opt(0, 0, 0).unwrap();
        if let Some(dt) = Local.from_local_datetime(&today).single() {
            set_moc_chuyen(o, Some(dt));
        }
    }
}

pub fn moc_chuyen(o: usize) -> Option<DateTime<Local>> {
    let s = doc_reg(&khoa_o("ct_moc", o), "");
    if s.is_empty() {
        return None;
    }
    DateTime::parse_from_rfc3339(&s)
        .ok()
        .map(|dt| dt.with_timezone(&Local))
}

pub fn set_moc_chuyen(o: usize, v: Option<DateTime<Local>>) {
    let s = v.map(|d| d.to_rfc3339()).unwrap_or_default();
    ghi_reg(&khoa_o("ct_moc", o), &s);
}

pub fn ket_qua_chuyen(o: usize) -> String {
    doc_reg(&khoa_o("ct_kq", o), "")
}

pub fn set_ket_qua_chuyen(o: usize, v: &str) {
    ghi_reg(&khoa_o("ct_kq", o), v);
}

pub fn cot_hien_saved(list_id: &str) -> Vec<String> {
    doc_reg(&format!("cot_hien_{list_id}"), "")
        .split('\n')
        .filter(|x| !x.is_empty())
        .map(String::from)
        .collect()
}

pub fn set_cot_hien_saved(list_id: &str, cots: &[String]) {
    ghi_reg(&format!("cot_hien_{list_id}"), &cots.join("\n"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_va_ghi_teams_json_cat_khoang_trang() {
        let json = r#"{ "tenantId": "  t-123  ", "clientId": " c-456 " }"#;
        let m = doc_ma_teams(json).unwrap();
        assert_eq!(m.tenant_id, "t-123");
        assert_eq!(m.client_id, "c-456");

        let out = ghi_ma_teams(" t-123 ", " c-456 ").unwrap();
        let m2 = doc_ma_teams(&out).unwrap();
        assert_eq!(m, m2);
    }

    #[test]
    fn tim_thu_muc_teams_tu_thuc_te_workspace() {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let found = tim_thu_muc_teams(manifest_dir);
        assert!(found.is_some(), "Phai tim thay 06_Teams khi di nguoc tu CARGO_MANIFEST_DIR");
    }
}
