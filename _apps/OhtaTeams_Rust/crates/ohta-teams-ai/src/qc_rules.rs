use crate::ai_schema::{
    body_claude, khoi, kieu, mang, obj, parse_claude_envelope, pdf_khoi, TokenUsage,
};
use crate::corner_cutout::{doc_goc, doc_khoet};
use crate::plate_spec::TamAi;
use crate::unfold::doc_chu_td;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

pub const MUC_DO: &str = "do";
pub const MUC_VANG: &str = "vang";
pub const MUC_INFO: &str = "info";

pub const NHOM_TU_XU_LY: &str = "tu_xu_ly";
pub const NHOM_NOI_BO: &str = "noi_bo";
pub const NHOM_KHACH: &str = "khach";

pub const TT_CHUA_XONG: &str = "";
pub const TT_XONG: &str = "xong";
pub const TT_BO_QUA: &str = "bo_qua";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VanDe {
    #[serde(default)]
    pub ma: String,
    #[serde(default = "default_muc")]
    pub muc: String,
    #[serde(default = "default_nhom")]
    pub nhom: String,
    #[serde(default)]
    pub tam: String,
    #[serde(default)]
    pub muc_qc: String,
    #[serde(default)]
    pub noi_dung: String,
    #[serde(default)]
    pub cau_hoi_jp: String,
    #[serde(default)]
    pub lien_lac: bool,
    #[serde(default = "default_nguon")]
    pub nguon: String,
    #[serde(default)]
    pub trang_thai: String,
    #[serde(default)]
    pub ly_do: String,
    #[serde(default)]
    pub tra_loi: String,
    #[serde(default)]
    pub da_gui: bool,
}

fn default_muc() -> String {
    MUC_VANG.into()
}
fn default_nhom() -> String {
    NHOM_NOI_BO.into()
}
fn default_nguon() -> String {
    "luat".into()
}

impl Default for VanDe {
    fn default() -> Self {
        Self {
            ma: String::new(),
            muc: MUC_VANG.into(),
            nhom: NHOM_NOI_BO.into(),
            tam: String::new(),
            muc_qc: String::new(),
            noi_dung: String::new(),
            cau_hoi_jp: String::new(),
            lien_lac: false,
            nguon: "luat".into(),
            trang_thai: TT_CHUA_XONG.into(),
            ly_do: String::new(),
            tra_loi: String::new(),
            da_gui: false,
        }
    }
}

impl VanDe {
    pub fn con_mo(&self) -> bool {
        self.trang_thai == TT_CHUA_XONG
    }

    pub fn bieu_tuong(&self) -> &'static str {
        match self.muc.as_str() {
            MUC_DO => "🔴",
            MUC_VANG => "🟡",
            _ => "ℹ",
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "ma": self.ma,
            "muc": self.muc,
            "nhom": self.nhom,
            "tam": self.tam,
            "muc_qc": self.muc_qc,
            "noi_dung": self.noi_dung,
            "cau_hoi_jp": self.cau_hoi_jp,
            "lien_lac": self.lien_lac,
            "nguon": self.nguon,
            "trang_thai": self.trang_thai,
            "ly_do": self.ly_do,
            "tra_loi": self.tra_loi,
            "da_gui": self.da_gui,
        })
    }

    pub fn from_map(x: &Map<String, Value>) -> Self {
        let s = |k: &str, d: &str| -> String {
            x.get(k)
                .and_then(|v| v.as_str())
                .map(String::from)
                .unwrap_or_else(|| d.into())
        };
        Self {
            ma: s("ma", ""),
            muc: s("muc", MUC_VANG),
            nhom: s("nhom", NHOM_NOI_BO),
            tam: s("tam", ""),
            muc_qc: s("muc_qc", ""),
            noi_dung: s("noi_dung", ""),
            cau_hoi_jp: s("cau_hoi_jp", ""),
            lien_lac: x.get("lien_lac").and_then(|v| v.as_bool()).unwrap_or(false),
            nguon: s("nguon", "luat"),
            trang_thai: s("trang_thai", ""),
            ly_do: s("ly_do", ""),
            tra_loi: s("tra_loi", ""),
            da_gui: x.get("da_gui").and_then(|v| v.as_bool()).unwrap_or(false),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KiemTra {
    #[serde(default)]
    pub van_de: Vec<VanDe>,
    #[serde(default)]
    pub tu_xac_nhan: String,
    #[serde(default)]
    pub xac_nhan: String,
    #[serde(default)]
    pub luc: String,
    #[serde(default)]
    pub token_vao: i64,
    #[serde(default)]
    pub token_ra: i64,
    #[serde(default)]
    pub tien: f64,
}

impl KiemTra {
    pub fn do_con_mo(&self) -> usize {
        self.van_de
            .iter()
            .filter(|v| v.muc == MUC_DO && v.con_mo())
            .count()
    }
}

pub fn ghi_kiem_tra(kt: &KiemTra) -> Result<String, String> {
    let o = json!({
        "tu_xac_nhan": kt.tu_xac_nhan,
        "xac_nhan": kt.xac_nhan,
        "luc": kt.luc,
        "token_vao": kt.token_vao,
        "token_ra": kt.token_ra,
        "tien": kt.tien,
        "van_de": kt.van_de.iter().map(VanDe::to_json).collect::<Vec<_>>(),
    });
    serde_json::to_string(&o).map_err(|e| e.to_string())
}

pub fn doc_kiem_tra(json_str: &str) -> Option<KiemTra> {
    let o = serde_json::from_str::<Value>(json_str).ok()?.as_object()?.clone();
    let s = |k: &str| -> String { o.get(k).and_then(|v| v.as_str()).unwrap_or("").into() };
    let van_de = o
        .get("van_de")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_object())
                .map(VanDe::from_map)
                .collect()
        })
        .unwrap_or_default();
    Some(KiemTra {
        tu_xac_nhan: s("tu_xac_nhan"),
        xac_nhan: s("xac_nhan"),
        luc: s("luc"),
        token_vao: o.get("token_vao").and_then(|v| v.as_i64()).unwrap_or(0),
        token_ra: o.get("token_ra").and_then(|v| v.as_i64()).unwrap_or(0),
        tien: o.get("tien").and_then(|v| v.as_f64()).unwrap_or(0.0),
        van_de,
    })
}

pub fn so(s: &str) -> Option<f64> {
    let chu: String = s.trim().replace(',', ".");
    let a = chu.find(|c: char| c.is_ascii_digit())?;
    let mut b = a;
    for (offset, ch) in chu[a..].char_indices() {
        if ch.is_ascii_digit() || ch == '.' {
            b = a + offset + ch.len_utf8();
        } else {
            break;
        }
    }
    chu[a..b].parse::<f64>().ok()
}

fn so_obj(v: Option<&Value>) -> Option<f64> {
    match v? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => so(s),
        _ => None,
    }
}

fn f2(d: f64) -> String {
    crate::unfold::f2(d)
}

#[derive(Debug, Clone, Default)]
pub struct DongTvMin {
    pub mat: String,
    pub t: f64,
    pub v: f64,
    pub lmin: f64,
}

pub fn doc_tv(csv: &str) -> Vec<DongTvMin> {
    let mut ds = Vec::new();
    let dong: Vec<&str> = csv
        .trim_start_matches('\u{feff}')
        .split('\n')
        .map(|l| l.trim_end_matches('\r'))
        .collect();
    if dong.len() < 2 {
        return ds;
    }
    let tieu_de: Vec<&str> = dong[0].split(',').collect();
    let idx = |name: &str| tieu_de.iter().position(|&h| h == name);
    let (Some(cm), Some(ct), Some(cv), Some(cl)) =
        (idx("Mat"), idx("T"), idx("V"), idx("L_saitei"))
    else {
        return ds;
    };
    let req_len = [cm, ct, cv, cl].into_iter().max().unwrap_or(0);
    for s in &dong[1..] {
        let o: Vec<&str> = s.split(',').collect();
        if o.len() <= req_len {
            continue;
        }
        if let (Some(t), Some(v), Some(lmin)) = (so(o[ct]), so(o[cv]), so(o[cl])) {
            ds.push(DongTvMin {
                mat: o[cm].trim().to_string(),
                t,
                v,
                lmin,
            });
        }
    }
    ds
}

pub fn lmin_rows(tv: &[DongTvMin], mat: &str, t: f64) -> Vec<DongTvMin> {
    let mut rows: Vec<DongTvMin> = tv
        .iter()
        .filter(|r| r.mat.eq_ignore_ascii_case(mat) && (r.t - t).abs() < 0.01)
        .cloned()
        .collect();
    rows.sort_by(|a, b| a.v.partial_cmp(&b.v).unwrap_or(std::cmp::Ordering::Equal));
    rows
}

pub fn loai_tv(m: &str, mat: &str, catalog_csv: &str, tv: &[DongTvMin]) -> Option<String> {
    let m_trim = m.trim();
    let mut loai: Option<String> = None;
    for line in catalog_csv
        .trim_start_matches('\u{feff}')
        .split('\n')
        .map(|l| l.trim_end_matches('\r'))
        .skip(1)
    {
        let o: Vec<&str> = line.split(',').collect();
        if o.len() > 1 && o[0].trim().eq_ignore_ascii_case(m_trim) {
            loai = Some(o[1].trim().to_string());
            break;
        }
    }
    let u = m_trim.to_uppercase();
    let base = match loai.filter(|l| !l.is_empty()) {
        Some(l) => l,
        None => {
            if u.starts_with("SUS") {
                "SUS".into()
            } else if u.starts_with("HT590") {
                "HT590A".into()
            } else if u.starts_with("AL")
                || u.contains("アルミ")
                || (u.len() > 1 && u.starts_with('A') && u.as_bytes()[1].is_ascii_digit())
            {
                "AL".into()
            } else if u.starts_with("BON") || u.contains("ボンデ") {
                "BON".into()
            } else if u.starts_with('S') || u.contains("ムキ") {
                "SS".into()
            } else {
                return None;
            }
        }
    };
    let chu = format!("{m} {mat}").to_uppercase();
    if chu.contains('縞') || chu.contains("SIMA") || chu.contains("シマ") {
        let sima = format!("{base} SIMA Ngoài");
        if tv.iter().any(|r| r.mat.eq_ignore_ascii_case(&sima)) {
            return Some(sima);
        }
    }
    Some(base)
}

#[derive(Debug, Clone, Default)]
pub struct DongCatalog {
    pub m: String,
    pub z: String,
    pub t: Vec<f64>,
}

pub fn doc_catalog(catalog_csv: &str) -> Vec<DongCatalog> {
    let mut ds = Vec::new();
    for line in catalog_csv
        .trim_start_matches('\u{feff}')
        .split('\n')
        .map(|l| l.trim_end_matches('\r'))
        .skip(1)
    {
        let o: Vec<&str> = line.split(',').collect();
        if o.len() < 3 || o[0].trim().is_empty() {
            continue;
        }
        let ts = if o.len() > 3 {
            o[3].split_whitespace().filter_map(so).collect()
        } else {
            Vec::new()
        };
        ds.push(DongCatalog {
            m: o[0].trim().into(),
            z: o[2].trim().into(),
            t: ts,
        });
    }
    ds
}

fn gon_m(m: &str) -> String {
    m.to_uppercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

pub fn vat_lieu(
    m: &str,
    t: &str,
    catalog_csv: &str,
) -> (Option<String>, Option<String>, bool, Option<String>) {
    let cat = doc_catalog(catalog_csv);
    if cat.is_empty() || m.trim().is_empty() {
        return (None, None, false, None);
    }
    let g = gon_m(m);
    if let Some(dung) = cat.iter().find(|c| gon_m(&c.m) == g) {
        return (Some(dung.m.clone()), Some(dung.z.clone()), false, None);
    }
    let day = so(t);
    let mut ung: Vec<&DongCatalog> = cat.iter().filter(|c| gon_m(&c.m).starts_with(&g)).collect();
    if let Some(d) = day {
        ung.retain(|c| c.t.is_empty() || c.t.iter().any(|x| (*x - d).abs() < 0.01));
    }
    if ung.len() > 1 {
        let no1 = format!("{g}NO.1");
        let b2 = format!("{g}2B");
        let thuong: Vec<&DongCatalog> = ung
            .iter()
            .copied()
            .filter(|c| {
                let cm = gon_m(&c.m);
                cm == no1 || cm == b2
            })
            .collect();
        let suf = if day.unwrap_or(0.0) >= 3.0 { "NO.1" } else { "2B" };
        if let Some(chon) = thuong
            .iter()
            .find(|c| gon_m(&c.m).ends_with(suf))
            .copied()
            .or_else(|| if thuong.len() == 1 { Some(thuong[0]) } else { None })
        {
            return (Some(chon.m.clone()), Some(chon.z.clone()), true, None);
        }
        return (
            None,
            None,
            false,
            Some(format!(
                "M={m} khớp nhiều dòng bảng Fname ({})",
                ung.iter().map(|c| c.m.as_str()).collect::<Vec<_>>().join(", ")
            )),
        );
    }
    if ung.len() == 1 {
        return (Some(ung[0].m.clone()), Some(ung[0].z.clone()), true, None);
    }
    (
        None,
        None,
        false,
        Some(format!(
            "M={m}{} không có trong bảng Fname (catalog)",
            day.map(|d| format!(" t{}", f2(d))).unwrap_or_default()
        )),
    )
}

pub fn chuan_hoa_vat_lieu(tam: &mut [TamAi], catalog_csv: &str) -> usize {
    let mut doi = 0usize;
    for t in tam.iter_mut().filter(|x| x.moi) {
        let (Some(m), Some(z), doan, _) = vat_lieu(&t.m, &t.t, catalog_csv) else { continue; };
        let mut khac = false;
        if t.m != m {
            t.m = m;
            khac = true;
        }
        if t.z != z {
            t.z = z;
            khac = true;
        }
        if doan {
            t.da_sua.remove("M");
            t.khong_chac.insert("M".into());
        }
        if khac || doan {
            doi += 1;
        }
    }
    doi
}

pub fn bang_vat_lieu_cho_ai(catalog_csv: &str) -> String {
    let cat = doc_catalog(catalog_csv);
    if cat.is_empty() {
        return String::new();
    }
    let lines: Vec<String> = cat
        .into_iter()
        .map(|c| {
            let t_part = if c.t.is_empty() {
                String::new()
            } else {
                format!(
                    " (t {})",
                    c.t.iter().map(|d| f2(*d)).collect::<Vec<_>>().join(" ")
                )
            };
            format!("- M={} → Z={}{t_part}", c.m, c.z)
        })
        .collect();
    format!(
        "BẢNG VẬT LIỆU CHUẨN (tab Fname — M và Z phải đúng một dòng ở đây; bản vẽ ghi thiếu bề mặt thì chọn dòng hợp độ dày và thêm \"M\" vào khong_chac):\n{}",
        lines.join("\n")
    )
}

/// Ø lỗ nhỏ nhất mở được (QC A-1-4, bảng "Tiêu chuẩn mở lỗ - TruLaser3060 12kw"); t lẻ lấy cột dày kế trên.
/// None = độ dày ngoài bảng (ô trống) — không mở lỗ bằng laser được.
pub fn lo_toi_thieu(loai: Option<&str>, m: &str, t: f64) -> Option<f64> {
    const COT_T: &[f64] = &[1.0, 1.2, 1.5, 1.6, 2.0, 2.3, 3.0, 3.2, 4.0, 4.5, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 12.0, 14.0, 15.0, 16.0, 19.0, 20.0, 22.0, 25.0, 30.0, 35.0, 40.0, 50.0];
    const SS: &[f64] = &[0.5, 0.6, 0.8, 0.8, 1.0, 1.1, 1.2, 1.5, 1.8, 2.0, 2.2, 2.4, 3.0, 3.0, 3.5, 3.5, 4.0, 4.6, 5.0, 5.6, 8.7, 10.0, 11.0, 12.0, 13.0];
    const SUS: &[f64] = &[0.5, 0.8, 0.8, 0.8, 1.0, 1.2, 1.5, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 5.0, 5.0, 5.0, 20.0];
    const AL: &[f64] = &[1.0, 1.0, 1.2, 1.2, 1.5, 1.7, 2.0, 2.5, 2.5, 3.5, 3.5, 4.0, 5.0, 5.0, 7.0, 7.0, 8.0, 9.3, 10.0, 11.0, 12.0, 15.0, 20.0, 20.0, 20.0];
    const CU: &[f64] = &[0.5, 0.5, 0.6, 0.6, 0.8, 1.0, 1.2, 2.0, 2.0, 2.2, 2.2, 2.4, 3.2, 3.2, 4.0, 4.0, 5.0];
    let u = format!("{} {}", loai.unwrap_or(""), m).to_uppercase();
    let hang = if u.contains("SUS") {
        SUS
    } else if u.starts_with("AL") || u.contains(" AL") || u.contains("アルミ") || u.contains(" A5") || u.contains(" A1") {
        AL
    } else if u.starts_with("CU") || u.contains(" CU") || u.contains(" C1") || u.contains('銅') || u.contains("真鍮") {
        CU
    } else {
        SS
    };
    let i = COT_T.iter().position(|&c| t <= c + 1e-6)?;
    hang.get(i).copied()
}

pub fn taro(loai: Option<&str>, m_co: &str, t: f64) -> Option<char> {
    const COT_SS: &[f64] = &[2.3, 3.2, 4.5, 6.0, 9.0, 12.0, 16.0, 19.0, 22.0, 25.0];
    const COT_SUS: &[f64] = &[4.0, 5.0, 6.0, 8.0, 9.0, 10.0, 12.0, 18.0, 25.0];
    let l = loai?;
    let sus = l.to_uppercase().starts_with("SUS");
    let ss = l.to_uppercase().starts_with("SS");
    if !sus && !ss {
        return None;
    }
    let stripped = m_co.trim().trim_start_matches(['M', 'm']);
    let co = format!(
        "M{}",
        stripped
            .split(['x', 'X', '×', '-'])
            .next()
            .unwrap_or("")
            .trim()
    );
    let ma: &str = if sus {
        match co.as_str() {
            "M1" | "M1.2" | "M1.4" | "M1.7" | "M2" | "M2.3" | "M2.6" => "xxggggggg",
            "M3" | "M3.5" | "M4" | "M4.5" | "M5" | "M5.5" => "xxxgggggg",
            "M6" | "M7" => "xxxccccgg",
            "M8" | "M9" => "xxxcccccg",
            "M10" | "M12" | "M14" | "M16" | "M18" | "M20" | "M22" | "M24" | "M27" => "xxxcccccc",
            _ => return None,
        }
    } else {
        match co.as_str() {
            "M1" | "M1.2" | "M1.4" | "M1.7" | "M2" | "M2.3" | "M2.6" => "xxxxggggg",
            "M3" | "M3.5" | "M4" | "M4.5" | "M5" | "M5.5" | "M6" => "xxxxxgggg",
            "M7" | "M8" | "M9" => "xxxxxxggg",
            "M10" | "M12" | "M14" | "M16" | "M18" | "M20" | "M22" | "M24" | "M27" => "xxxxxxccc",
            _ => return None,
        }
    };
    let cot = if sus { COT_SUS } else { COT_SS };
    for (i, ch) in ma.chars().enumerate() {
        if i < cot.len() && t <= cot[i] + 0.001 {
            return Some(ch);
        }
    }
    Some('g')
}

pub fn ten_tam(t: &TamAi) -> String {
    if !t.so_ban_ve.is_empty() {
        if t.ten.is_empty() {
            t.so_ban_ve.clone()
        } else {
            format!("{} {}", t.so_ban_ve, t.ten)
        }
    } else if !t.ten.is_empty() {
        t.ten.clone()
    } else {
        t.tep.clone()
    }
}

pub fn canh_tu_td(t: &TamAi) -> Vec<Value> {
    let mut ds = Vec::new();
    for chu in [&t.td_x, &t.td_y] {
        let Ok(td) = doc_chu_td(chu) else { continue; };
        for (i, u) in td.uon.iter().enumerate() {
            let mut dai = Vec::new();
            if let Some(&d0) = td.doan.get(i) {
                dai.push(json!(d0));
            }
            if let Some(&d1) = td.doan.get(i + 1) {
                dai.push(json!(d1));
            }
            ds.push(json!({
                "dai_ngoai": dai,
                "goc": u.goc,
                "r_trong": u.r,
                "kieu": u.kieu,
            }));
        }
    }
    ds
}

fn ds_json(json_str: &str) -> Vec<Value> {
    serde_json::from_str::<Value>(json_str)
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
}

fn kich_thuoc_lon(kt: &str) -> f64 {
    kt.split(['x', 'X', '×', '*'])
        .filter_map(so)
        .fold(0.0, f64::max)
}

pub fn luat(tam: &[&TamAi], tv: &[DongTvMin], catalog_csv: &str) -> Vec<VanDe> {
    let mut ra = Vec::new();
    for &t in tam.iter().filter(|x| x.moi) {
        let ten = ten_tam(t);
        let khoa = t.khoa();
        let mut them = |ma: &str, muc: &str, nhom: &str, qc: &str, nd: String, lien_lac: bool| {
            ra.push(VanDe {
                ma: format!("luat|{khoa}|{ma}"),
                muc: muc.into(),
                nhom: nhom.into(),
                tam: ten.clone(),
                muc_qc: qc.into(),
                noi_dung: nd,
                lien_lac,
                ..Default::default()
            });
        };

        let mut chua_chac: Vec<&str> = t
            .khong_chac
            .iter()
            .filter(|k| !t.da_sua.contains(*k))
            .map(String::as_str)
            .collect();
        chua_chac.sort_unstable();
        if !chua_chac.is_empty() {
            them(
                "khong_chac",
                MUC_VANG,
                NHOM_NOI_BO,
                "",
                format!(
                    "AI chưa chắc ô: {} — đối chiếu lại bản vẽ (✎ Sửa thông số của tấm).",
                    chua_chac.join(", ")
                ),
                false,
            );
        }

        for (chu, huong) in [(&t.td_x, "X"), (&t.td_y, "Y")] {
            if !chu.trim().is_empty() {
                if let Err(loi_td) = doc_chu_td(chu) {
                    them(
                        &format!("td_sai_{huong}"),
                        MUC_DO,
                        NHOM_TU_XU_LY,
                        "",
                        format!("Tiết diện {huong} viết sai: {loi_td} — ✎ Sửa thông số → Tiết diện {huong}."),
                        false,
                    );
                }
            }
        }

        let lo = ds_json(&t.lo_json);
        let lo_thieu = lo
            .iter()
            .filter(|l| {
                !l.get("vi_tri")
                    .and_then(|v| v.as_array())
                    .is_some_and(|a| !a.is_empty())
            })
            .count();
        if !t.kieu_td.is_empty() && t.kieu_td != "lam_tay" && lo_thieu > 0 {
            them(
                "lo_thieu_vi_tri",
                MUC_VANG,
                NHOM_TU_XU_LY,
                "",
                format!("{lo_thieu} nhóm lỗ chưa có vị trí — ✎ Sửa thông số → Lỗ (vi_tri x, y từ góc trái dưới hình trải phẳng)."),
                false,
            );
        }

        if let Err(loi_goc) = doc_goc(&t.goc) {
            them(
                "goc_sai",
                MUC_DO,
                NHOM_TU_XU_LY,
                "",
                format!("Ô Góc viết sai: {loi_goc} — ✎ Sửa thông số → Góc."),
                false,
            );
        }
        if let Err(loi_khoet) = doc_khoet(&t.khoet) {
            them(
                "khoet_sai",
                MUC_DO,
                NHOM_TU_XU_LY,
                "",
                format!("Ô Khoét viết sai: {loi_khoet} — ✎ Sửa thông số → Khoét."),
                false,
            );
        }
        let mo_ta_thuong = format!("{} {}", t.mo_ta, t.ghi_chu_vi).to_lowercase();
        if !t.kieu_td.is_empty()
            && (mo_ta_thuong.contains("vát góc") || mo_ta_thuong.contains("bo góc"))
            && t.goc.trim().is_empty()
        {
            them(
                "thieu_goc",
                MUC_VANG,
                NHOM_TU_XU_LY,
                "",
                "Mô tả có vát / bo góc nhưng ô Góc trống — ✎ Sửa thông số → Góc (vd trai_duoi C10; xem số đỉnh trên sơ đồ đỉnh).".into(),
                false,
            );
        }
        if t.bien_dang == crate::unfold::CHUA_CO_MAU && t.kieu_td != "lam_tay" {
            them(
                "chua_co_mau",
                MUC_VANG,
                NHOM_TU_XU_LY,
                "",
                "Thư viện chưa có mẫu vẽ cho hình này — bấm ✨ AI đề xuất mẫu vẽ (hoặc ✎ chọn mẫu).".into(),
                false,
            );
        }
        if !t.kieu_td.is_empty()
            && t.kieu_td != "lam_tay"
            && t.td_x.trim().is_empty()
            && t.td_y.trim().is_empty()
        {
            them(
                "thieu_td",
                MUC_VANG,
                NHOM_TU_XU_LY,
                "",
                "Chưa có tiết diện — ✎ Sửa thông số → Tiết diện X / Y để trải phẳng.".into(),
                false,
            );
        }

        let t_val = so(&t.t);
        let q_val = so(&t.q);
        if t_val.is_none_or(|v| v <= 0.0) {
            them(
                "thieu_t",
                MUC_DO,
                NHOM_KHACH,
                "II.1",
                "Bản vẽ không ghi / không đọc được độ dày T.".into(),
                false,
            );
        }
        if q_val.is_none_or(|v| v <= 0.0) {
            them(
                "thieu_q",
                MUC_DO,
                NHOM_KHACH,
                "",
                "Bản vẽ không ghi / không đọc được số lượng Q.".into(),
                false,
            );
        }
        if t.m.trim().is_empty() {
            them(
                "thieu_m",
                MUC_DO,
                NHOM_KHACH,
                "II.1",
                "Bản vẽ không ghi vật liệu.".into(),
                false,
            );
        } else if let (_, _, _, Some(loi_vl)) = vat_lieu(&t.m, &t.t, catalog_csv) {
            them(
                "m_ngoai_bang",
                MUC_DO,
                NHOM_NOI_BO,
                "C-1",
                format!("{loi_vl} — ✎ Sửa thông số → M (tên đúng như tab Fname), F-name lấy Z theo M."),
                false,
            );
        }

        let loai = loai_tv(&t.m, &t.mat, catalog_csv, tv);
        let canh = if !t.kieu_td.is_empty() {
            canh_tu_td(t)
        } else {
            ds_json(&t.canh_json)
        };
        let co_be = !canh.is_empty();

        if let Some(td) = t_val {
            if td > 16.0 && co_be {
                them(
                    "pl16",
                    MUC_VANG,
                    NHOM_NOI_BO,
                    "B-1",
                    format!("Tấm bẻ PL{} > 16 — xác nhận lại với xưởng.", f2(td)),
                    false,
                );
            }
            if loai.as_deref() == Some("SS") && (td - 3.2).abs() < 0.01 {
                them(
                    "ss32",
                    MUC_VANG,
                    NHOM_NOI_BO,
                    "C-1",
                    format!("SS t3.2: SPHC hay SS400 — xác nhận vật liệu (M={}).", t.m),
                    false,
                );
            }
            if loai.as_deref() == Some("SUS") && td < 0.5 {
                them(
                    "sus05",
                    MUC_VANG,
                    NHOM_NOI_BO,
                    "C-1",
                    format!("SUS t{} < 0.5 — xác nhận lại.", f2(td)),
                    false,
                );
            }
            if td < 3.2 && co_be && kich_thuoc_lon(&t.kich_thuoc) > 2400.0 {
                them(
                    "mong_dai",
                    MUC_VANG,
                    NHOM_NOI_BO,
                    "B-1",
                    format!(
                        "Tấm mỏng < PL3.2 có bẻ, kích thước {} > 2400 — xác nhận chiều dài đường bẻ với xưởng.",
                        t.kich_thuoc
                    ),
                    false,
                );
            }
        }

        let lm = match (t_val, loai.as_deref()) {
            (Some(t2), Some(l)) => lmin_rows(tv, l, t2),
            _ => Vec::new(),
        };
        if co_be && t_val.is_some() && lm.is_empty() {
            them(
                "khong_tv",
                MUC_VANG,
                NHOM_NOI_BO,
                "B-2-1",
                format!(
                    "Không có {} t{} trong bảng TV — tra V / Lmin tay (bẻ thử?).",
                    loai.as_deref().unwrap_or(&t.m),
                    t.t
                ),
                false,
            );
        }
        let nho = lm.first();
        let lon = lm.last();

        for (i, c) in canh.iter().enumerate() {
            let kieu_b = c.get("kieu").and_then(|v| v.as_str()).unwrap_or("");
            let goc = so_obj(c.get("goc")).unwrap_or(90.0);
            let r = so_obj(c.get("r_trong")).unwrap_or(0.0);
            let cho = format!("chỗ bẻ {}", i + 1);
            if kieu_b == "cuon" {
                if let Some(tc) = t_val {
                    if r <= 0.0 {
                        them(
                            "cuon_r",
                            MUC_VANG,
                            NHOM_NOI_BO,
                            "C-2",
                            format!("{cho}: cuộn nhưng không đọc được R — xác nhận bán kính."),
                            false,
                        );
                    } else {
                        let r_ngoai = r + tc;
                        let r_min = if tc <= 3.2 { 100.0 } else { 120.0 };
                        if r_ngoai <= 300.0 {
                            if tc > 10.0 {
                                them(
                                    &format!("cuon_{cho}"),
                                    MUC_VANG,
                                    NHOM_NOI_BO,
                                    "C-2",
                                    format!("{cho}: cuộn t{} R ngoài {} ≤ 300 — máy nhỏ chỉ tới t10, xác nhận máy.", f2(tc), f2(r_ngoai)),
                                    false,
                                );
                            } else if r_ngoai < r_min {
                                them(
                                    &format!("cuon_{cho}"),
                                    MUC_VANG,
                                    NHOM_TU_XU_LY,
                                    "C-2, B-3",
                                    format!("{cho}: R ngoài {} < {} — không cuộn được, ấn pitchi (làm tay).", f2(r_ngoai), f2(r_min)),
                                    false,
                                );
                            }
                        }
                    }
                }
                continue;
            }
            if r > 0.0 && goc > 45.0 && kieu_b != "pitchi" {
                if (r % 5.0).abs() < 0.001 && r < 50.0 {
                    them(
                        &format!("r_{i}"),
                        MUC_INFO,
                        NHOM_TU_XU_LY,
                        "B-2-4",
                        format!("{cho}: R{} góc {}° → ấn 1 lần (O = 0.45 × T thực).", f2(r), f2(goc)),
                        false,
                    );
                } else {
                    them(
                        &format!("r_{i}"),
                        MUC_VANG,
                        NHOM_TU_XU_LY,
                        "B-3",
                        format!("{cho}: R{} không thuộc ấn 1 lần (bội 5, < 50) → cuộn nếu đủ điều kiện, không thì ấn pitchi (làm tay SolidWorks).", f2(r)),
                        false,
                    );
                }
            }
            if let (Some(n_row), Some(l_row), Some(dai)) = (nho, lon, c.get("dai_ngoai").and_then(|v| v.as_array())) {
                if let Some(ngan) = dai.iter().filter_map(|x| so_obj(Some(x))).filter(|&x| x > 0.0).reduce(f64::min) {
                    if ngan < n_row.lmin {
                        them(
                            &format!("canh_{i}"),
                            MUC_DO,
                            NHOM_KHACH,
                            "B-2-1",
                            format!("{cho}: cạnh {} mm ngắn hơn Lmin nhỏ nhất (V{} Lmin {}) — không bẻ được, hỏi khách thêm phần thừa / đổi kích thước.", f2(ngan), f2(n_row.v), f2(n_row.lmin)),
                            true,
                        );
                    } else if ngan < l_row.lmin {
                        let ds_v = lm
                            .iter()
                            .filter(|x| x.lmin <= ngan)
                            .map(|x| format!("V{} Lmin {}", f2(x.v), f2(x.lmin)))
                            .collect::<Vec<_>>()
                            .join(", ");
                        them(
                            &format!("canh_{i}"),
                            MUC_VANG,
                            NHOM_TU_XU_LY,
                            "B-2-1",
                            format!("{cho}: cạnh {} mm — chỉ dùng V có Lmin ≤ {} ({ds_v}).", f2(ngan), f2(ngan)),
                            false,
                        );
                    }
                }
            }
        }

        if co_be && !lo.is_empty() && lo.iter().all(|x| x.get("cach_duong_be").is_none()) {
            them(
                "thieu_cach",
                MUC_VANG,
                NHOM_NOI_BO,
                "B-6-1",
                "Bảng tấm chưa có khoảng cách lỗ – đường bẻ (đọc bằng bản cũ) — phòng 1 ↻ Đọc lại tất cả để kiểm lỗ gần đường bẻ.".into(),
                false,
            );
        }
        for (i, l) in lo.iter().enumerate() {
            let d = so_obj(l.get("d")).unwrap_or(0.0);
            let taro_s = l.get("taro").and_then(|v| v.as_str()).unwrap_or("").trim();
            let qty = so_obj(l.get("so_luong")).unwrap_or(1.0);
            let nhan = format!(
                "{} ×{}",
                if taro_s.is_empty() { format!("Ø{}", f2(d)) } else { taro_s.to_string() },
                f2(qty)
            );
            if co_be {
                if let (Some(n_row), Some(l_row), Some(cach)) = (nho, lon, so_obj(l.get("cach_duong_be"))) {
                    if cach >= 0.0 {
                        if cach < n_row.lmin {
                            them(
                                &format!("lo_be_{i}"),
                                MUC_DO,
                                NHOM_KHACH,
                                "B-6-1",
                                format!("Lỗ {nhan} cách đường bẻ {} mm < Lmin {} (V{}) — lỗ biến dạng sau bẻ: rạch slit, báo khách.", f2(cach), f2(n_row.lmin), f2(n_row.v)),
                                true,
                            );
                        } else if cach < l_row.lmin {
                            them(
                                &format!("lo_be_{i}"),
                                MUC_VANG,
                                NHOM_TU_XU_LY,
                                "B-6-1",
                                format!("Lỗ {nhan} cách đường bẻ {} mm — biến dạng nếu dùng V có Lmin > {}; chọn V nhỏ hoặc rạch slit.", f2(cach), f2(cach)),
                                false,
                            );
                        }
                    }
                }
            }
            if !taro_s.is_empty() {
                if let Some(tt) = t_val {
                    match taro(loai.as_deref(), taro_s, tt) {
                        None => them(
                            &format!("taro_{i}"),
                            MUC_VANG,
                            NHOM_NOI_BO,
                            "E-1-2",
                            format!("Taro {taro_s} trên {} t{}: không có trong bảng taro — xác nhận khả năng gia công.", t.m, t.t),
                            false,
                        ),
                        Some('c') => them(
                            &format!("taro_{i}"),
                            MUC_INFO,
                            NHOM_TU_XU_LY,
                            "E-1-2",
                            format!("Taro {taro_s} t{} → máy cố định.", t.t),
                            false,
                        ),
                        Some('g') => them(
                            &format!("taro_{i}"),
                            MUC_VANG,
                            NHOM_NOI_BO,
                            "E-1-2",
                            format!("Taro {taro_s} t{} ô xám bảng taro — xác nhận lại với xưởng.", t.t),
                            false,
                        ),
                        _ => {}
                    }
                }
            } else if d > 0.0 {
                if let Some(t3) = t_val {
                    let toi_thieu = lo_toi_thieu(loai.as_deref(), &t.m, t3);
                    if toi_thieu.map_or(true, |m| d < m) {
                        them(
                            &format!("lo_nho_{i}"),
                            MUC_VANG,
                            NHOM_NOI_BO,
                            "A-1-4",
                            match toi_thieu {
                                Some(m) => format!("Lỗ Ø{} < Ø tối thiểu {} (TruLaser3060 12kw, {} t{}) — không mở được, xác nhận quản lý / bên Nhật.", f2(d), f2(m), t.m, t.t),
                                None => format!("Lỗ Ø{} trên {} t{}: ngoài bảng mở lỗ TruLaser3060 — xác nhận quản lý / bên Nhật.", f2(d), t.m, t.t),
                            },
                            false,
                        );
                    }
                }
            }
        }
    }
    if tv.is_empty() {
        ra.insert(
            0,
            VanDe {
                ma: "luat||khong_bang_tv".into(),
                muc: MUC_VANG.into(),
                nhom: NHOM_NOI_BO.into(),
                noi_dung: "Không đọc được 01_Fname\\data\\trav_90.csv — bỏ qua luật Lmin.".into(),
                ..Default::default()
            },
        );
    }
    ra
}

pub fn gop_van_de(cu: &[VanDe], mut moi: Vec<VanDe>) -> Vec<VanDe> {
    let mut theo_ma: HashMap<&str, &VanDe> = HashMap::new();
    for v in cu {
        theo_ma.entry(v.ma.as_str()).or_insert(v);
    }
    for v in &mut moi {
        if let Some(c) = theo_ma.get(v.ma.as_str()) {
            v.trang_thai = c.trang_thai.clone();
            v.ly_do = c.ly_do.clone();
            v.da_gui = c.da_gui;
            v.tra_loi = c.tra_loi.clone();
            if v.cau_hoi_jp.is_empty() {
                v.cau_hoi_jp = c.cau_hoi_jp.clone();
            }
        }
    }
    moi
}

pub fn ma_ai(tep: &str, tam: &str, noi_dung: &str) -> String {
    let nd: String = noi_dung
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .take(60)
        .collect();
    format!("ai|{}|{}|{}", tep.to_lowercase(), tam.to_lowercase(), nd)
}

pub fn ban_nhap(title: &str, van_de: &[VanDe], lien_lac: bool) -> String {
    let ds: Vec<&VanDe> = van_de
        .iter()
        .filter(|v| v.nhom == NHOM_KHACH && v.con_mo() && v.lien_lac == lien_lac)
        .collect();
    if ds.is_empty() {
        return String::new();
    }
    let mut out = format!(
        "{}{title}\n",
        if lien_lac { "【連絡します】" } else { "【お問い合わせ】" }
    );
    for (i, v) in ds.iter().enumerate() {
        out.push_str(&format!("{}. ", i + 1));
        if !v.tam.is_empty() {
            out.push_str(&format!("[{}] ", v.tam));
        }
        out.push_str(&v.noi_dung);
        out.push('\n');
    }
    out.trim_end_matches('\n').to_string()
}

pub fn cau_hoi_noi_bo(title: &str, van_de: &[VanDe]) -> String {
    let ds: Vec<&VanDe> = van_de
        .iter()
        .filter(|v| v.nhom == NHOM_NOI_BO && v.con_mo())
        .collect();
    if ds.is_empty() {
        return String::new();
    }
    let lines: Vec<String> = ds
        .iter()
        .enumerate()
        .map(|(i, v)| {
            format!(
                "{}. {} {}{}",
                i + 1,
                v.bieu_tuong(),
                if v.tam.is_empty() {
                    String::new()
                } else {
                    format!("[{}] ", v.tam)
                },
                v.noi_dung
            )
        })
        .collect();
    format!("Đơn {title} — cần xác nhận:\n{}", lines.join("\n"))
}

pub const MAX_TOKENS_KT: u32 = 16000;

pub const LOI_DAN_KT: &str = r#"Bạn là kỹ sư kiểm tra dữ liệu triển khai kim loại tấm của OHTA (phòng Kiểm tra). Đầu vào: bản vẽ khách (PDF hoặc tóm tắt DXF), bảng tấm phòng Đọc bản vẽ đã được người dùng xác nhận, và các vấn đề luật tự động đã tìm.
Tìm THÊM các vấn đề luật chưa bắt, theo QUY CHUẨN ở khối sau — chỉ vấn đề có thật trên bản vẽ này, không bịa, không lặp lại vấn đề luật đã có.
Mỗi vấn đề: tam, muc (do / vang / info), nhom (tu_xu_ly / noi_bo / khach), muc_qc, lien_lac, noi_dung (~20 từ tiếng Việt)."#;

pub const LOI_DAN_KT_CHU: &str = r#"Bạn là kỹ sư kiểm tra dữ liệu triển khai kim loại tấm của OHTA (phòng Kiểm tra). LẦN NÀY KHÔNG CÓ BẢN VẼ — chỉ có bảng tấm (đã qua người sửa), các vấn đề đã tìm và câu trả lời của khách / quản lý.
Tìm vấn đề MỚI phát sinh từ câu trả lời hoặc từ số liệu bảng tấm, theo QUY CHUẨN ở khối sau.
KHÔNG lặp vấn đề đã có, không hỏi lại ý đã được trả lời, không đoán nội dung bản vẽ. Không có gì mới → van_de rỗng."#;

pub fn schema_van_de() -> Value {
    let s = kieu("string");
    obj(&[
        ("tam", s.clone()),
        ("muc", s.clone()),
        ("nhom", s.clone()),
        ("muc_qc", s.clone()),
        ("noi_dung", s),
        ("lien_lac", kieu("boolean")),
    ])
}

fn mot<'a>(v: &str, mac_dinh: &'a str, hop_le: &[&'a str]) -> &'a str {
    hop_le.iter().copied().find(|&x| x == v).unwrap_or(mac_dinh)
}

pub fn doc_ds_van_de(ds: &[Value], ten_tep: &str, nguon: &str) -> Vec<VanDe> {
    let mut kq = Vec::new();
    for x in ds.iter().filter_map(|v| v.as_object()) {
        let tam = x.get("tam").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let noi_dung = x.get("noi_dung").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if noi_dung.trim().is_empty() {
            continue;
        }
        let muc = mot(
            x.get("muc").and_then(|v| v.as_str()).unwrap_or(""),
            MUC_VANG,
            &[MUC_DO, MUC_VANG, MUC_INFO],
        );
        let nhom = mot(
            x.get("nhom").and_then(|v| v.as_str()).unwrap_or(""),
            NHOM_NOI_BO,
            &[NHOM_TU_XU_LY, NHOM_NOI_BO, NHOM_KHACH],
        );
        kq.push(VanDe {
            ma: ma_ai(ten_tep, &tam, &noi_dung),
            tam,
            noi_dung,
            nguon: nguon.into(),
            muc: muc.into(),
            nhom: nhom.into(),
            muc_qc: x.get("muc_qc").and_then(|v| v.as_str()).unwrap_or("").into(),
            lien_lac: x.get("lien_lac").and_then(|v| v.as_bool()).unwrap_or(false),
            ..Default::default()
        });
    }
    kq
}

pub fn dau_vao_kt(
    ten_tep: &str,
    cong_ty: &str,
    tam: &[&TamAi],
    luat_ds: &[VanDe],
    da_tra_loi: &[VanDe],
) -> String {
    let mut sb = format!(
        "Tệp: {ten_tep}\nCông ty đặc biệt: {}\n\nBảng tấm (đã xác nhận):\n",
        if cong_ty.trim().is_empty() { "(không)" } else { cong_ty }
    );
    for t in tam {
        sb.push_str(&format!(
            "- {}: M={} Z={} T={} Q={} mặt={} kích thước={} dung sai={} bẻ={} lỗ={} ghi chú={}",
            ten_tam(t), t.m, t.z, t.t, t.q, t.mat, t.kich_thuoc, t.dung_sai, t.canh_json, t.lo_json, t.ghi_chu_jp
        ));
        if !t.kieu_td.is_empty() {
            sb.push_str(&format!(" tiết diện {} X=[{}] Y=[{}]", t.kieu_td, t.td_x, t.td_y));
        }
        sb.push('\n');
    }
    sb.push_str("\nVấn đề luật đã tìm:\n");
    if luat_ds.is_empty() {
        sb.push_str("(không có)\n");
    } else {
        for v in luat_ds {
            sb.push_str(&format!("- ma={} | {} | {} | {}\n", v.ma, v.nhom, v.tam, v.noi_dung));
        }
    }
    let tl: Vec<&VanDe> = da_tra_loi.iter().filter(|v| !v.tra_loi.trim().is_empty()).collect();
    if !tl.is_empty() {
        sb.push_str("\nĐã có câu trả lời (khách / quản lý / người triển khai) — coi là dữ liệu đúng, KHÔNG hỏi lại các ý này:\n");
        for v in tl {
            sb.push_str(&format!("- {} | hỏi: {} | trả lời: {}\n", v.tam, v.noi_dung, v.tra_loi.trim()));
        }
    }
    sb
}

pub fn body_kt(
    model: &str,
    quy_chuan: &str,
    pdf_b64: Option<&str>,
    dau_vao: &str,
    tom_tat_dxf: Option<&str>,
    loi_dan: Option<&str>,
) -> String {
    let mut nd = Vec::new();
    if let Some(b64) = pdf_b64.filter(|s| !s.is_empty()) {
        nd.push(pdf_khoi(b64));
    }
    let chu = match tom_tat_dxf.filter(|s| !s.is_empty()) {
        Some(d) => format!("{dau_vao}\n\n{d}"),
        None => dau_vao.to_string(),
    };
    nd.push(khoi(&chu, false));
    body_claude(
        model,
        MAX_TOKENS_KT,
        vec![(loi_dan.unwrap_or(LOI_DAN_KT), false), (quy_chuan, true)],
        nd,
        obj(&[("van_de", mang(schema_van_de()))]),
    )
}

#[derive(Debug, Clone, Default)]
pub struct PhanHoiKt {
    pub van_de: Vec<VanDe>,
    pub usage: TokenUsage,
    pub loi: Option<String>,
}

pub fn doc_phan_hoi_kt(json_str: &str, ten_tep: &str) -> PhanHoiKt {
    let (res, usage) = parse_claude_envelope(json_str);
    let mut kq = PhanHoiKt {
        usage,
        ..Default::default()
    };
    match res {
        Ok(nd) => {
            if let Some(ds) = nd.get("van_de").and_then(|v| v.as_array()) {
                kq.van_de = doc_ds_van_de(ds, ten_tep, "ai");
            } else {
                kq.loi = Some("Phản hồi AI không đúng mẫu".into());
            }
        }
        Err(e) => kq.loi = Some(e),
    }
    kq
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kiem_taro_va_vat_lieu_va_luat() {
        assert_eq!(taro(Some("SS"), "M6", 3.2), Some('x'));
        assert_eq!(taro(Some("SUS"), "M10", 6.0), Some('x'));
        assert_eq!(taro(Some("SUS"), "M6", 6.0), Some('x'));
        assert_eq!(taro(Some("SUS"), "M6", 8.0), Some('c'));
        assert_eq!(taro(Some("SS"), "M1", 10.0), Some('g'));

        let cat = "M,Loai,Z,T_list\nSS400,SS,SS400,3.2 4.5 6.0\nSUS304 2B,SUS,SUS304,0.8 1.0 1.5 2.0\nSUS304 No.1,SUS,SUS304,3.0 4.0 6.0\n";
        let (m, z, doan, _) = vat_lieu("SUS304", "1.5", cat);
        assert_eq!(m.as_deref(), Some("SUS304 2B"));
        assert_eq!(z.as_deref(), Some("SUS304"));
        assert!(doan);

        let t_sai = TamAi {
            so_ban_ve: "S".into(),
            m: "SS400".into(),
            t: "3.2".into(),
            q: "1".into(),
            kieu_td: "be".into(),
            td_x: "50 b90".into(),
            ..Default::default()
        };
        let ds = luat(&[&t_sai], &[], cat);
        assert!(ds.iter().any(|v| v.ma.ends_with("|td_sai_X") && v.muc == MUC_DO));
    }

    #[test]
    fn lo_toi_thieu_bang_trulaser() {
        assert_eq!(lo_toi_thieu(Some("SS"), "SS400", 6.0), Some(2.4));
        assert_eq!(lo_toi_thieu(Some("SUS"), "SUS304", 50.0), Some(20.0));
        assert_eq!(lo_toi_thieu(Some("AL"), "A5052", 3.0), Some(2.0));
        assert_eq!(lo_toi_thieu(None, "CU", 12.0), Some(5.0));
        assert_eq!(lo_toi_thieu(Some("SS"), "SS400", 5.5), Some(2.4));
        assert_eq!(lo_toi_thieu(Some("SS"), "SS400", 40.0), None);
    }
}
