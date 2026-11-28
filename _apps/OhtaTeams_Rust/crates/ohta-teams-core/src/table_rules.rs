use crate::models::{CotList, DonTeams};
use crate::parse_graph::bo_dau;
use chrono::{Local, NaiveDate};
use std::collections::{BTreeMap, HashSet};

pub const PHAN_NHAT: &str = "OHTA COMPANY";
pub const PHAN_VIET: &str = "OFT BY OHTA";

pub const LOC_TAT_CA: &str = "";
pub const LOC_QUA_HAN: &str = "qua_han";
pub const LOC_CAU_HOI: &str = "cau_hoi";
pub const LOC_DANG_CHECK: &str = "dang_check";
pub const LOC_DANG_TK: &str = "dang_tk";
pub const LOC_KHAC: &str = "khac";

pub fn mau_dong(d: &DonTeams, hom_nay: NaiveDate) -> Option<&'static str> {
    if d.da_xong {
        return None;
    }
    if let Some(h) = d.han {
        if h.date_naive() < hom_nay {
            return Some("hong");
        }
    }
    let tt = bo_dau(&d.trang_thai);
    if tt.contains("cau hoi") {
        return Some("do");
    }
    if tt.contains("dang check") {
        return Some("vang");
    }
    if tt.contains("dang trien khai") {
        return Some("xanh");
    }
    None
}

pub fn mau_trang_thai(gia_tri: &str) -> Option<(&'static str, &'static str)> {
    match bo_dau(gia_tri).as_str() {
        "chua trien khai" => Some(("#C9C9C9", "#2B2B2B")),
        "dang trien khai" => Some(("#74B9F2", "#1B1B1B")),
        "cau hoi - xac nhan" => Some(("#F0908E", "#1B1B1B")),
        "dang check" => Some(("#E2C18A", "#1B1B1B")),
        "dang sua" => Some(("#A8262E", "#FFFFFF")),
        "lien lac" => Some(("#12C9A8", "#1B1B1B")),
        "da hoan thanh" => Some(("#8EE38A", "#1B1B1B")),
        "da nhap gia" => Some(("#8A3B88", "#FFFFFF")),
        "du lieu sua doi" => Some(("#7C8DF2", "#1B1B1B")),
        "stop" => Some(("#B1262B", "#FFFFFF")),
        _ => None,
    }
}

pub fn mau_nhan(gia_tri: &str, so_mau: usize) -> usize {
    let mut h: i32 = 17;
    for ch in gia_tri.encode_utf16() {
        h = h.wrapping_mul(31).wrapping_add(ch as i32);
    }
    ((h & i32::MAX) as usize) % so_mau.max(1)
}

const THU_TU_VIEW: &[&str] = &[
    "title",
    "nguoi trien khai",
    "nguoi check 1",
    "加工",
    "trang thai",
    "han hoan thanh",
    "切断スタート",
    "納期",
    "担当者",
    "loai don",
    "phan loai",
    "cong ty",
    "注意",
];

pub fn cot_mac_dinh(cots: &[CotList], don: &[DonTeams], toi_da: usize) -> Vec<String> {
    let co_gia_tri: HashSet<&str> = don
        .iter()
        .flat_map(|d| d.tat_ca.iter().map(|(k, _)| k.as_str()))
        .collect();
    let mut kq: Vec<&CotList> = Vec::new();
    for k in THU_TU_VIEW {
        if let Some(c) = cots.iter().find(|x| {
            !kq.iter().any(|y| y.ten == x.ten)
                && if x.ten == "Title" {
                    *k == "title"
                } else {
                    bo_dau(&x.tieu_de).contains(k)
                }
        }) {
            kq.push(c);
        }
    }
    for c in cots {
        if !kq.iter().any(|y| y.ten == c.ten) && co_gia_tri.contains(c.tieu_de.as_str()) {
            kq.push(c);
        }
    }
    kq.into_iter().take(toi_da).map(|c| c.ten.clone()).collect()
}

pub fn nhom_theo_han<'a>(don: &[&'a DonTeams]) -> Vec<(Option<NaiveDate>, Vec<&'a DonTeams>)> {
    let mut map: BTreeMap<Option<NaiveDate>, Vec<&'a DonTeams>> = BTreeMap::new();
    for &d in don {
        let key = d.han.map(|h| h.date_naive());
        map.entry(key).or_default().push(d);
    }
    map.into_iter()
        .map(|(k, mut v)| {
            v.sort_by(|a, b| a.title.cmp(&b.title));
            (k, v)
        })
        .collect()
}

pub fn phan_form(c: &CotList) -> &'static str {
    if c.ten == "Title"
        || c.tieu_de
            .chars()
            .any(|ch| ('\u{3040}'..='\u{30FF}').contains(&ch) || ('\u{4E00}'..='\u{9FFF}').contains(&ch))
    {
        PHAN_NHAT
    } else {
        PHAN_VIET
    }
}

pub fn khop_tim(d: &DonTeams, tu_khoa: &str) -> bool {
    let norm_kw = bo_dau(tu_khoa);
    let tu: Vec<&str> = norm_kw.split_whitespace().collect();
    if tu.is_empty() {
        return true;
    }
    let mut gop = d.title.clone();
    for (_, val) in &d.tat_ca {
        gop.push('\n');
        gop.push_str(val);
    }
    let chu = bo_dau(&gop);
    tu.iter().all(|w| chu.contains(w))
}

pub fn doi_cho(cot: &[String], tu: &str, den: &str) -> Option<Vec<String>> {
    let a = cot.iter().position(|x| x == tu)?;
    let b = cot.iter().position(|x| x == den)?;
    if a == b {
        return None;
    }
    let mut kq = cot.to_vec();
    let item = kq.remove(a);
    kq.insert(b, item);
    Some(kq)
}

pub fn tach_nhan(gia_tri: &str) -> Vec<String> {
    gia_tri
        .split(", ")
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(String::from)
        .collect()
}

pub fn nhom_nhanh(d: &DonTeams, hom_nay: NaiveDate) -> &'static str {
    if d.da_xong {
        return "xong";
    }
    match mau_dong(d, hom_nay) {
        Some("hong") => LOC_QUA_HAN,
        Some("do") => LOC_CAU_HOI,
        Some("vang") => LOC_DANG_CHECK,
        Some("xanh") => LOC_DANG_TK,
        _ => LOC_KHAC,
    }
}

pub fn khop_loc_nhanh(d: &DonTeams, ma_loc: &str, hom_nay: NaiveDate) -> bool {
    ma_loc.is_empty() || nhom_nhanh(d, hom_nay) == ma_loc
}

pub fn dau_van_tay_danh_sach(ds: &[DonTeams]) -> String {
    ds.iter()
        .map(|d| {
            let han_str = d.han.map(|h| h.timestamp().to_string()).unwrap_or_default();
            format!(
                "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                d.id,
                d.etag,
                if d.co_tep { "1" } else { "0" },
                d.hoi_thoai_meta,
                d.title,
                d.trang_thai,
                d.status_jp,
                han_str,
                d.trien_khai,
                d.check
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn hom_nay_local() -> NaiveDate {
    Local::now().date_naive()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kiem_nhom_va_loc_nhanh() {
        let hom_nay = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();
        let d_ch = DonTeams {
            trang_thai: "Câu hỏi - xác nhận".into(),
            ..Default::default()
        };
        assert_eq!(nhom_nhanh(&d_ch, hom_nay), LOC_CAU_HOI);
        assert!(khop_loc_nhanh(&d_ch, LOC_CAU_HOI, hom_nay));
        assert!(!khop_loc_nhanh(&d_ch, LOC_QUA_HAN, hom_nay));
    }

    #[test]
    fn kiem_doi_cho_cot() {
        let v = vec!["A".into(), "B".into(), "C".into()];
        assert_eq!(doi_cho(&v, "A", "C").unwrap(), vec!["B", "C", "A"]);
        assert!(doi_cho(&v, "A", "A").is_none());
    }
}
