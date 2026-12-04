use ohta_teams_core::dpapi::unprotect_current_user_with_entropy;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;
use unicode_normalization::UnicodeNormalization;

pub const MUOI_BANG_GIA: &[u8] = b"OHTA-CSV-BANGGIA";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DongBangGia {
    #[serde(rename = "VatLieu")]
    pub vat_lieu: String,
    #[serde(rename = "DoDay")]
    pub do_day: f64,
    #[serde(rename = "DonGia")]
    pub don_gia: f64,
    #[serde(rename = "GiaUon")]
    pub gia_uon: f64,
    #[serde(rename = "GiaCat")]
    pub gia_cat: f64,
    #[serde(rename = "GiaMoLo")]
    pub gia_mo_lo: f64,
    #[serde(rename = "GiaTappu")]
    pub gia_tappu: f64,
    #[serde(rename = "GiaVat")]
    pub gia_vat: f64,
    #[serde(rename = "TyTrong")]
    pub ty_trong: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CongTyDacBiet {
    #[serde(rename = "DonGiaTamDon")]
    pub don_gia_tam_don: f64,
    #[serde(rename = "DonGiaTamGiaCong")]
    pub don_gia_tam_gia_cong: f64,
    #[serde(rename = "SoSanhGiaThuong")]
    pub so_sanh_gia_thuong: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct BangGia {
    #[serde(rename = "CapNhat")]
    pub cap_nhat: Value,
    #[serde(rename = "Dong")]
    pub dong: Vec<DongBangGia>,
    #[serde(rename = "CongTyUuDai")]
    pub cong_ty_uu_dai: HashMap<String, bool>,
    #[serde(rename = "TenNhat")]
    pub ten_nhat: HashMap<String, String>,
    #[serde(rename = "DacBiet")]
    pub dac_biet: HashMap<String, CongTyDacBiet>,
    #[serde(rename = "HeSoVL")]
    pub he_so_vl: HashMap<String, f64>,
    #[serde(rename = "HeSoGiaCong")]
    pub he_so_gia_cong: HashMap<String, f64>,
    #[serde(rename = "PitchiTrongLuong")]
    pub pitchi_trong_luong: Vec<f64>,
    #[serde(rename = "PitchiChieuDai")]
    pub pitchi_chieu_dai: Vec<f64>,
    #[serde(rename = "HeSoCuon")]
    pub he_so_cuon: Vec<f64>,
    #[serde(rename = "GiaToiThieu")]
    pub gia_toi_thieu: f64,
    #[serde(rename = "BuToiDa")]
    pub bu_toi_da: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MucCongTy {
    pub ten: String,
    pub tieng_nhat: String,
    pub uu_dai: bool,
    pub dac_biet: Option<CongTyDacBiet>,
}

impl MucCongTy {
    pub fn co_tieng_nhat(&self) -> bool {
        !self.tieng_nhat.is_empty()
    }

    pub fn la_dac_biet(&self) -> bool {
        self.dac_biet.is_some()
    }

    pub fn nhan_tam_don(&self) -> String {
        match &self.dac_biet {
            None => String::new(),
            Some(db) => format!("Tấm đơn: ¥{}/kg", fmt_num(db.don_gia_tam_don)),
        }
    }

    pub fn nhan_tam_be(&self) -> String {
        match &self.dac_biet {
            None => String::new(),
            Some(db) => format!("Tấm bẻ: ¥{}/kg", fmt_num(db.don_gia_tam_gia_cong)),
        }
    }
}

fn fmt_num(d: f64) -> String {
    let s = format!("{d:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn file_dem_bang_gia() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|p| p.join("OHTA_TOOL").join("csv_bang_gia.bin"))
}

pub fn chuan_ten_cong_ty(s: &str) -> String {
    static RX: OnceLock<Regex> = OnceLock::new();
    let rx = RX.get_or_init(|| {
        Regex::new(r"株式会社|有限会社|合同会社|\(株\)|\(有\)|\(同\)|御中|様$|[\s・,.\-_'’]").unwrap()
    });
    let norm: String = s.nfkc().collect::<String>();
    rx.replace_all(norm.trim(), "").to_lowercase()
}

pub fn ds_cong_ty(bg: &BangGia) -> Vec<MucCongTy> {
    let mut keys: Vec<String> = bg.cong_ty_uu_dai.keys().cloned().collect();
    keys.sort_by_key(|a| a.to_lowercase());
    keys.into_iter()
        .map(|ten| MucCongTy {
            tieng_nhat: bg
                .ten_nhat
                .get(&ten)
                .map(|x| x.trim().to_string())
                .unwrap_or_default(),
            uu_dai: bg.cong_ty_uu_dai.get(&ten).copied().unwrap_or(false),
            dac_biet: bg.dac_biet.get(&ten).cloned(),
            ten,
        })
        .collect()
}

fn khop_cong_ty(ten: &str, q: &str) -> bool {
    !ten.is_empty() && (ten.contains(q) || (ten.chars().count() >= 2 && q.contains(ten)))
}

pub fn loc_cong_ty(ds: &[MucCongTy], tim: &str) -> Vec<MucCongTy> {
    let q = chuan_ten_cong_ty(tim);
    if q.is_empty() {
        return ds.to_vec();
    }
    let mut exact = Vec::new();
    let mut partial = Vec::new();
    for m in ds {
        let ct = chuan_ten_cong_ty(&m.ten);
        let cn = chuan_ten_cong_ty(&m.tieng_nhat);
        if ct == q || cn == q {
            exact.push(m.clone());
        } else if khop_cong_ty(&ct, &q) || khop_cong_ty(&cn, &q) {
            partial.push(m.clone());
        }
    }
    exact.extend(partial);
    exact
}

pub fn tim_dung_cong_ty(ds: &[MucCongTy], tim: &str) -> Option<MucCongTy> {
    let q = chuan_ten_cong_ty(tim);
    if q.is_empty() {
        return None;
    }
    let kq = loc_cong_ty(ds, tim);
    kq.iter()
        .find(|m| chuan_ten_cong_ty(&m.ten) == q || chuan_ten_cong_ty(&m.tieng_nhat) == q)
        .cloned()
        .or_else(|| if kq.len() == 1 { Some(kq[0].clone()) } else { None })
}

#[derive(Default)]
struct CacheGia {
    mtime: Option<SystemTime>,
    ds: Vec<MucCongTy>,
}

pub fn ds_cong_ty_gia() -> Vec<MucCongTy> {
    static CACHE: OnceLock<Mutex<CacheGia>> = OnceLock::new();
    let Some(path) = file_dem_bang_gia() else {
        return Vec::new();
    };
    if !path.is_file() {
        return Vec::new();
    }
    let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    let lock = CACHE.get_or_init(|| Mutex::new(CacheGia::default()));
    if let Ok(guard) = lock.lock() {
        if guard.mtime == mtime && guard.mtime.is_some() {
            return guard.ds.clone();
        }
    }

    let parsed = (|| -> Option<Vec<MucCongTy>> {
        let cipher = std::fs::read(&path).ok()?;
        let plain = unprotect_current_user_with_entropy(&cipher, Some(MUOI_BANG_GIA)).ok()?;
        let bg: BangGia = serde_json::from_slice(&plain).ok()?;
        Some(ds_cong_ty(&bg))
    })()
    .unwrap_or_default();

    if let Ok(mut guard) = lock.lock() {
        guard.mtime = mtime;
        guard.ds = parsed.clone();
    }
    parsed
}

pub fn goi_y_cong_ty_gia(tim: &str) -> Vec<MucCongTy> {
    let ds = ds_cong_ty_gia();
    if tim.trim().is_empty() {
        ds
    } else {
        loc_cong_ty(&ds, tim)
    }
}

fn cau_cong_ty_moi(ten: &str) -> String {
    format!("Công ty \"{}\" chưa có (hoặc trùng nhiều tên) trong database giá — thêm vào database rồi mới xuất được CSV.", ten.trim())
}

/// Công ty cấp 1 không tính giá: CSV giá = 0 cho mọi tấm, trả câu lý do (người dùng chốt 04/12/2026, đơn 131613).
pub fn ly_do_khong_tinh_gia(cong_ty: &str) -> Option<String> {
    let q = chuan_ten_cong_ty(cong_ty);
    (q.contains("タダノ") || q.contains("tadano"))
        .then(|| format!("Công ty {} (タダノ) không tính giá: giá CSV mọi tấm = 0.", cong_ty.trim()))
}

pub fn canh_bao_cong_ty_moi(ds: &[MucCongTy], tim: &str) -> Option<String> {
    (!tim.trim().is_empty() && !ds.is_empty() && ly_do_khong_tinh_gia(tim).is_none() && tim_dung_cong_ty(ds, tim).is_none()).then(|| cau_cong_ty_moi(tim))
}

pub fn chan_cong_ty_moi<'a>(ten: impl Iterator<Item = &'a String>, ten_nhat: &std::collections::BTreeMap<String, String>, tim: &str) -> Result<(), String> {
    let mut ten = ten.peekable();
    if tim.trim().is_empty() || ly_do_khong_tinh_gia(tim).is_some() || ten.peek().is_none() || ten_goc_cong_ty(ten, ten_nhat, tim).is_some() {
        return Ok(());
    }
    Err(cau_cong_ty_moi(tim))
}

pub fn ten_goc_cong_ty<'a>(ten: impl Iterator<Item = &'a String>, ten_nhat: &std::collections::BTreeMap<String, String>, tim: &str) -> Option<String> {
    let ds: Vec<MucCongTy> = ten
        .map(|t| MucCongTy { ten: t.clone(), tieng_nhat: ten_nhat.get(t).map(|x| x.trim().to_string()).unwrap_or_default(), ..Default::default() })
        .collect();
    tim_dung_cong_ty(&ds, tim).map(|m| m.ten)
}

#[cfg(test)]
mod tests_ten_goc {
    use super::*;

    #[test]
    fn cong_ty_moi_thi_bao_va_chan() {
        let ds = vec![MucCongTy { ten: "HANWA".into(), tieng_nhat: "阪和興業".into(), ..Default::default() }];
        assert!(canh_bao_cong_ty_moi(&ds, "阪和興業株式会社").is_none());
        assert!(canh_bao_cong_ty_moi(&ds, "XYZ").unwrap().contains("XYZ"));
        assert!(canh_bao_cong_ty_moi(&ds, "  ").is_none());
        assert!(canh_bao_cong_ty_moi(&ds, "ﾀﾀﾞﾉﾏﾆｭﾌｧｸチャﾘﾝｸﾞ").is_none());
        assert!(ly_do_khong_tinh_gia("株式会社タダノマニュファクチャリング").is_some());
        assert!(ly_do_khong_tinh_gia("TADANO").is_some());
        assert!(ly_do_khong_tinh_gia("HANWA").is_none());
        assert!(canh_bao_cong_ty_moi(&[], "XYZ").is_none());

        let ten = vec!["HANWA".to_string()];
        let nhat = std::collections::BTreeMap::new();
        assert!(chan_cong_ty_moi(ten.iter(), &nhat, "hanwa").is_ok());
        assert!(chan_cong_ty_moi(ten.iter(), &nhat, "").is_ok());
        assert!(chan_cong_ty_moi(ten.iter(), &nhat, "XYZ").unwrap_err().contains("XYZ"));
        assert!(chan_cong_ty_moi([].into_iter(), &nhat, "XYZ").is_ok());
    }

    #[test]
    fn ten_nhat_ra_ten_goc_bang_gia() {
        let ten: Vec<String> = ["Sankyo Machinery Industry", "HANWA", "HANWA 2"].map(String::from).to_vec();
        let nhat = [("Sankyo Machinery Industry", "株式会社三共機械工業"), ("HANWA", "阪和興業")].map(|(a, b)| (a.to_string(), b.to_string())).into();
        let goc = |q: &str| ten_goc_cong_ty(ten.iter(), &nhat, q);
        for q in ["三共機械工業", "㈱三共機械工業 御中", "sankyo machinery industry"] {
            assert_eq!(goc(q).as_deref(), Some("Sankyo Machinery Industry"), "{q}");
        }
        assert_eq!(goc("阪和興業株式会社 大阪支店").as_deref(), Some("HANWA"));
        assert_eq!(goc("hanwa").as_deref(), Some("HANWA"));
        assert_eq!(goc("han"), None);
        assert_eq!(goc("XYZ"), None);
        assert_eq!(goc(""), None);
    }
}
