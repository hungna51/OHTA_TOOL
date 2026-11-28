use crate::config;
use crate::models::DonTeams;
use crate::parse_graph::bo_dau;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const SAU_TOI_DA: usize = 3;
pub const TITLE_TOI_THIEU: usize = 3;

/// Dữ liệu đọc/ghi chung `%LOCALAPPDATA%\OHTA_TOOL\teams\dang_lam.json` với tab CAD (`DangLamControl`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DangLam {
    #[serde(default)]
    pub luc: String,
    #[serde(default)]
    pub thu_muc_goc: String,
    #[serde(default)]
    pub don_chon: String,
    #[serde(default)]
    pub don: Vec<DonDangLam>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DonDangLam {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub han: String,
    #[serde(default)]
    pub trang_thai: String,
    #[serde(default)]
    pub status_jp: String,
    #[serde(default)]
    pub trien_khai: String,
    #[serde(default)]
    pub check: String,
    #[serde(default)]
    pub da_xong: bool,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub cot: Vec<[String; 2]>,
}

pub fn file_dang_lam_mac_dinh() -> Option<PathBuf> {
    config::thu_muc_local_teams().map(|p| p.join("dang_lam.json"))
}

pub fn doc_dang_lam(json: &str) -> Result<DangLam, serde_json::Error> {
    serde_json::from_str(json)
}

pub fn chon_ghi(tat_ca: &[DonTeams], don_chon: &str) -> Vec<DonDangLam> {
    tat_ca
        .iter()
        .filter(|d| !d.da_xong || (!don_chon.is_empty() && d.id == don_chon))
        .map(|d| DonDangLam {
            id: d.id.clone(),
            title: d.title.clone(),
            han: d.han.map(|h| h.format("%Y-%m-%d").to_string()).unwrap_or_default(),
            trang_thai: d.trang_thai.clone(),
            status_jp: d.status_jp.clone(),
            trien_khai: d.trien_khai.clone(),
            check: d.check.clone(),
            da_xong: d.da_xong,
            url: d.web_url.clone(),
            cot: d.tat_ca.iter().map(|(k, v)| [k.clone(), v.clone()]).collect(),
        })
        .collect()
}

pub fn ghi_dang_lam_json(dl: &DangLam) -> Result<String, serde_json::Error> {
    serde_json::to_string(dl)
}

/// Ghi nguyên tử ra `%LOCALAPPDATA%\OHTA_TOOL\teams\dang_lam.json` để tab Teams trên CAD tự cập nhật.
pub fn ghi_dang_lam_tu_don(tat_ca: &[DonTeams]) -> Result<(), String> {
    let f = file_dang_lam_mac_dinh().ok_or("Không xác định được thư mục LOCALAPPDATA")?;
    if let Some(parent) = f.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let dl = DangLam {
        luc: Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
        thu_muc_goc: config::thu_muc_goc(),
        don_chon: config::don_chon(),
        don: chon_ghi(tat_ca, &config::don_chon()),
    };
    let json = ghi_dang_lam_json(&dl).map_err(|e| e.to_string())?;
    let tam = f.with_extension("json.tmp");
    std::fs::write(&tam, json.as_bytes()).map_err(|e| e.to_string())?;
    std::fs::rename(&tam, &f).map_err(|e| e.to_string())
}

pub fn ten_khop(ten_thu_muc: &str, title: &str) -> bool {
    let t = bo_dau(title);
    t.chars().count() >= TITLE_TOI_THIEU && bo_dau(ten_thu_muc).contains(&t)
}

pub fn khop_ban_ve<'a>(ban_ve: &str, dl: &'a DangLam) -> Option<&'a DonDangLam> {
    if ban_ve.trim().is_empty() || dl.thu_muc_goc.trim().is_empty() {
        return None;
    }
    let goc = format!("{}\\", dl.thu_muc_goc.replace('/', "\\").trim_end_matches('\\'));
    let f = ban_ve.replace('/', "\\");
    if f.len() <= goc.len() || !f[..goc.len()].eq_ignore_ascii_case(&goc) {
        return None;
    }
    let phan: Vec<&str> = f[goc.len()..].split('\\').collect();
    if phan.len() <= 1 {
        return None;
    }
    let thu_muc: Vec<&str> = phan[..phan.len() - 1].iter().copied().take(SAU_TOI_DA).collect();
    dl.don
        .iter()
        .filter(|d| thu_muc.iter().any(|t| ten_khop(t, &d.title)))
        .max_by_key(|d| bo_dau(&d.title).chars().count())
}

pub fn dau_van_tay_danh_sach(ds: &[DonDangLam]) -> String {
    ds.iter()
        .map(|d| {
            format!(
                "{}|{}|{}|{}|{}|{}|{}",
                d.id, d.title, d.trang_thai, d.status_jp, d.han, d.trien_khai, d.check
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_dung_dang_lam_json_chuan_c_sharp() {
        let json = r#"{
            "luc": "2026-11-28T09:00:00",
            "thu_muc_goc": "C:\\Work\\Don",
            "don_chon": "15",
            "don": [
                {
                    "id": "15",
                    "title": "130819",
                    "han": "2026-11-30",
                    "trang_thai": "Đang triển khai",
                    "status_jp": "",
                    "trien_khai": "An",
                    "check": "Binh",
                    "da_xong": false,
                    "url": "https://teams.microsoft.com/l/entity/...",
                    "cot": [["Title", "130819"], ["Công ty", "ABC"]]
                }
            ]
        }"#;
        let dl = doc_dang_lam(json).unwrap();
        assert_eq!(dl.luc, "2026-11-28T09:00:00");
        assert_eq!(dl.don_chon, "15");
        assert_eq!(dl.don.len(), 1);
        assert_eq!(dl.don[0].title, "130819");
        assert_eq!(dl.don[0].cot[1], ["Công ty".to_string(), "ABC".to_string()]);
        assert_eq!(khop_ban_ve(r"C:\Work\Don\130819_ABC\ban_ve.dwg", &dl).map(|d| d.id.as_str()), Some("15"));
    }
}
