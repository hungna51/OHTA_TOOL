use ohta_teams_core::dang_lam::{ten_khop, SAU_TOI_DA, TITLE_TOI_THIEU};
use ohta_teams_core::parse_graph::bo_dau;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};

pub const LOAI_TEP_BAN_VE: &str = "ban_ve";
pub const LOAI_TEP_3D: &str = "3d";
pub const LOAI_TEP_DON_HANG: &str = "don_hang";
pub const LOAI_TEP_KHAC: &str = "khac";
pub const LOAI_TEP_TAT_CA: &[&str] = &[
    LOAI_TEP_BAN_VE,
    LOAI_TEP_3D,
    LOAI_TEP_DON_HANG,
    LOAI_TEP_KHAC,
];

pub const LOAI_DON_MOI: &str = "moi";
pub const LOAI_DON_CAN_LIEN_LAC: &str = "can_lien_lac";
pub const LOAI_DON_REPEAT: &str = "repeat";
pub const LOAI_DON_NUA_REPEAT: &str = "nua_repeat";
pub const LOAI_DON_TAT_CA: &[&str] = &[
    LOAI_DON_MOI,
    LOAI_DON_CAN_LIEN_LAC,
    LOAI_DON_REPEAT,
    LOAI_DON_NUA_REPEAT,
];

pub const THU_MUC_AI: &str = "ai";
pub const THU_MUC_GOC_TEP: &str = "goc";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TepDon {
    #[serde(default)]
    pub ten: String,
    #[serde(default = "default_nguon")]
    pub nguon: String,
    #[serde(default = "default_loai_tep")]
    pub loai: String,
    #[serde(default)]
    pub ma_bam: String,
}

fn default_nguon() -> String {
    "don".into()
}
fn default_loai_tep() -> String {
    LOAI_TEP_BAN_VE.into()
}

impl Default for TepDon {
    fn default() -> Self {
        Self {
            ten: String::new(),
            nguon: "don".into(),
            loai: LOAI_TEP_BAN_VE.into(),
            ma_bam: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TiepNhan {
    #[serde(default = "default_loai_don")]
    pub loai_don: String,
    #[serde(default)]
    pub cong_ty: String,
    #[serde(default)]
    pub ban_nhap_bango: String,
    #[serde(default)]
    pub cong_ty_cot: String,
    #[serde(default)]
    pub cong_ty_gia: String,
    /// Chữ ở cột 注意 (Chú Ý) của đơn trên Teams.
    #[serde(default)]
    pub chu_y: String,
    #[serde(default)]
    pub tep: Vec<TepDon>,
}

fn default_loai_don() -> String {
    LOAI_DON_MOI.into()
}

impl Default for TiepNhan {
    fn default() -> Self {
        Self {
            loai_don: LOAI_DON_MOI.into(),
            cong_ty: String::new(),
            ban_nhap_bango: String::new(),
            cong_ty_cot: String::new(),
            cong_ty_gia: String::new(),
            chu_y: String::new(),
            tep: Vec::new(),
        }
    }
}

fn co_tu_khoa(da_bo_dau: &str, khoa: &[&str]) -> bool {
    khoa.iter().any(|k| da_bo_dau.contains(&bo_dau(k)))
}

/// Xếp loại tệp theo đuôi + tên (tương đương `PhongTiepNhan.XepLoai`).
pub fn xep_loai(ten: &str) -> &'static str {
    let p = Path::new(ten);
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e.to_lowercase()))
        .unwrap_or_default();
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let t = bo_dau(stem);
    match ext.as_str() {
        ".dwg" | ".dxf" => LOAI_TEP_BAN_VE,
        ".step" | ".stp" | ".igs" | ".iges" | ".sldprt" => LOAI_TEP_3D,
        ".jpg" | ".jpeg" | ".png" | ".bmp" | ".msg" | ".eml" => LOAI_TEP_DON_HANG,
        ".pdf" => {
            if co_tu_khoa(
                &t,
                &[
                    "注文",
                    "発注",
                    "見積",
                    "依頼",
                    "mail",
                    "メール",
                    "order",
                    "don hang",
                    "bao gia",
                ],
            ) {
                LOAI_TEP_DON_HANG
            } else {
                LOAI_TEP_BAN_VE
            }
        }
        _ => LOAI_TEP_KHAC,
    }
}

pub fn doan_loai_don(cot: &[(String, String)]) -> &'static str {
    let joined = cot
        .iter()
        .map(|(_, v)| v.as_str())
        .collect::<Vec<_>>()
        .join(" | ");
    let s = bo_dau(&joined);
    let rep = co_tu_khoa(&s, &["repeat", "リピート"]);
    if rep && co_tu_khoa(&s, &["moi", "new", "一部", "mot phan"]) {
        return LOAI_DON_NUA_REPEAT;
    }
    if rep {
        return LOAI_DON_REPEAT;
    }
    if co_tu_khoa(
        &s,
        &["pitchi", "pitch", "ピッチ", "kakumaru", "角丸", "ensui", "円錐"],
    ) {
        LOAI_DON_CAN_LIEN_LAC
    } else {
        LOAI_DON_MOI
    }
}

pub fn doan_cong_ty(cot: &[(String, String)], dong_cong_ty: &[String]) -> String {
    let joined = cot
        .iter()
        .map(|(_, v)| v.as_str())
        .collect::<Vec<_>>()
        .join(" | ");
    let s = bo_dau(&joined);
    for dong in dong_cong_ty {
        let d = dong.trim();
        if d.is_empty() || d.starts_with('#') {
            continue;
        }
        let p: Vec<&str> = d.split('|').collect();
        let ten = if p.len() > 1 { p[1].trim() } else { p[0].trim() };
        for khoa in p[0].split(',') {
            let k = bo_dau(khoa);
            if k.chars().count() >= 2 && s.contains(&k) {
                return ten.to_string();
            }
        }
    }
    String::new()
}

pub fn cot_cong_ty(cot: &[(String, String)]) -> String {
    cot.iter()
        .find(|(k, _)| bo_dau(k) == "cong ty")
        .map(|(_, v)| v.trim().to_string())
        .unwrap_or_default()
}

/// Công ty tính giá của đơn: cột `Công ty (cấp 1)`; chưa ghi → "".
pub fn cot_cong_ty_cap1(cot: &[(String, String)]) -> String {
    cot.iter()
        .find(|(k, _)| bo_dau(k) == "cong ty (cap 1)")
        .map(|(_, v)| v.trim().to_string())
        .unwrap_or_default()
}

/// Chữ ở cột 注意 (Chú Ý) của đơn; nhiều cột khớp thì ghép, không có → "".
pub fn cot_chu_y(cot: &[(String, String)]) -> String {
    cot.iter()
        .filter(|(k, _)| k.contains("注意") || bo_dau(k).contains("chu y"))
        .map(|(_, v)| v.trim())
        .filter(|v| !v.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Đoạn 注意 ghép vào đầu vào của mọi lượt gọi AI; trống → "".
pub fn khoi_chu_y(chu_y: &str) -> String {
    if chu_y.trim().is_empty() {
        return String::new();
    }
    format!(
        "\n\nCHÚ Ý CỦA ĐƠN (cột 注意 trên Teams — người giao đơn ghi, bắt buộc xét, áp vào mọi tấm liên quan):\n{}\n\
         Ý nào không tự làm được từ bản vẽ (vd 参考 + mã đơn = tham khảo đơn khác) hoặc trái bản vẽ → thêm vào van_de nếu kết quả có ô đó và câu ấy chưa có; không bịa nội dung đơn tham khảo.",
        chu_y.trim()
    )
}

pub fn dung_sau_tiep_nhan(loai_don: &str) -> bool {
    loai_don == LOAI_DON_REPEAT
}

pub fn thu_tu_bango(tep: &[TepDon]) -> Vec<TepDon> {
    let mut ds: Vec<TepDon> = tep
        .iter()
        .filter(|t| {
            t.ten.to_lowercase().ends_with(".pdf")
                && (t.loai == LOAI_TEP_DON_HANG || t.loai == LOAI_TEP_BAN_VE)
        })
        .cloned()
        .collect();
    ds.sort_by(|a, b| {
        let ga = if a.loai == LOAI_TEP_DON_HANG { 0 } else { 1 };
        let gb = if b.loai == LOAI_TEP_DON_HANG { 0 } else { 1 };
        ga.cmp(&gb)
            .then_with(|| a.ten.to_lowercase().cmp(&b.ten.to_lowercase()))
    });
    ds
}

pub fn ten_an_toan(s: &str) -> String {
    let bad: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
    s.trim()
        .chars()
        .filter(|c| !c.is_control() && !bad.contains(c))
        .collect()
}

pub fn ten_bango(title: &str) -> String {
    format!("{}-番号.PDF", ten_an_toan(title))
}

/// Tìm thư mục của đơn dưới gốc `<= 3` cấp (khớp `ten_khop`), chưa có thì `<goc>\<Title>`.
pub fn thu_muc_don(goc: &str, title: &str) -> Option<PathBuf> {
    if goc.trim().is_empty() || bo_dau(title).chars().count() < TITLE_TOI_THIEU {
        return None;
    }
    let root = Path::new(goc);
    if root.is_dir() {
        let mut muc_nay = vec![root.to_path_buf()];
        for _ in 0..SAU_TOI_DA {
            if muc_nay.is_empty() {
                break;
            }
            let mut con = Vec::new();
            for m in muc_nay {
                let Ok(rd) = std::fs::read_dir(&m) else { continue; };
                let mut dirs: Vec<PathBuf> = rd
                    .filter_map(|e| e.ok().map(|x| x.path()))
                    .filter(|p| p.is_dir())
                    .collect();
                dirs.sort_by_key(|p| p.as_os_str().len());
                for d in dirs {
                    if let Some(name) = d.file_name().and_then(|n| n.to_str()) {
                        if ten_khop(name, title) {
                            return Some(d);
                        }
                    }
                    con.push(d);
                }
            }
            muc_nay = con;
        }
    }
    Some(root.join(ten_an_toan(title)))
}

/// SHA-256 (hex) của một chuỗi chữ.
pub fn ma_bam_chu(s: &str) -> String {
    Sha256::digest(s.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

pub fn ma_bam_file(file: &Path) -> Result<String, String> {
    let mut f = std::fs::File::open(file)
        .map_err(|e| format!("Không mở được {} để băm SHA-256: {e}", file.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

pub fn ghi_tiep_nhan(tn: &TiepNhan) -> Result<String, String> {
    serde_json::to_string(tn).map_err(|e| e.to_string())
}

pub fn doc_tiep_nhan(json_str: &str) -> Option<TiepNhan> {
    let mut tn: TiepNhan = serde_json::from_str(json_str).ok()?;
    if !LOAI_DON_TAT_CA.contains(&tn.loai_don.as_str()) {
        tn.loai_don = LOAI_DON_MOI.into();
    }
    for t in &mut tn.tep {
        if !LOAI_TEP_TAT_CA.contains(&t.loai.as_str()) {
            t.loai = LOAI_TEP_KHAC.into();
        }
    }
    Some(tn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cong_ty_cap_1_khac_cot_cong_ty() {
        let c = |k: &str, v: &str| (k.to_string(), v.to_string());
        let cot = vec![c("CÔNG TY", "GURO"), c("Công ty (cấp 2)", "B"), c("Công ty (cấp 1)", " A ")];
        assert_eq!(cot_cong_ty_cap1(&cot), "A");
        assert_eq!(cot_cong_ty(&cot), "GURO");
        assert_eq!(cot_cong_ty_cap1(&cot[..2]), "");
    }

    #[test]
    fn chu_y_cua_don() {
        let cot = |k: &str, v: &str| vec![("Công ty".to_string(), "x".to_string()), (k.to_string(), v.to_string())];
        assert_eq!(cot_chu_y(&cot("注意 (Chú Ý)", " 参考130852-1 ")), "参考130852-1");
        assert_eq!(cot_chu_y(&cot("Chú ý", "a")), "a");
        assert_eq!(cot_chu_y(&cot("担当者", "a")), "");
        assert_eq!(khoi_chu_y(" "), "");
        assert!(khoi_chu_y("参考130852-1").contains("参考130852-1"));
        let tn = TiepNhan { chu_y: "参考130852-1".into(), ..Default::default() };
        assert_eq!(doc_tiep_nhan(&ghi_tiep_nhan(&tn).unwrap()).unwrap(), tn);
        assert_eq!(doc_tiep_nhan("{}").unwrap().chu_y, ""); // tiep_nhan.json cũ
    }

    #[test]
    fn xep_loai_va_thu_tu_bango() {
        assert_eq!(xep_loai("注文書123.pdf"), LOAI_TEP_DON_HANG);
        assert_eq!(xep_loai("A-1_drawing.PDF"), LOAI_TEP_BAN_VE);
        assert_eq!(xep_loai("model.stp"), LOAI_TEP_3D);

        let ds = vec![
            TepDon {
                ten: "z_ve.pdf".into(),
                loai: LOAI_TEP_BAN_VE.into(),
                ..Default::default()
            },
            TepDon {
                ten: "b_don.pdf".into(),
                loai: LOAI_TEP_DON_HANG.into(),
                ..Default::default()
            },
            TepDon {
                ten: "a_khac.dxf".into(),
                loai: LOAI_TEP_BAN_VE.into(),
                ..Default::default()
            },
        ];
        let bango = thu_tu_bango(&ds);
        assert_eq!(bango.len(), 2);
        assert_eq!(bango[0].ten, "b_don.pdf");
        assert_eq!(bango[1].ten, "z_ve.pdf");

        let tn = TiepNhan {
            loai_don: LOAI_DON_NUA_REPEAT.into(),
            tep: ds,
            ..Default::default()
        };
        let rt = doc_tiep_nhan(&ghi_tiep_nhan(&tn).unwrap()).unwrap();
        assert_eq!(rt, tn);
    }
}
