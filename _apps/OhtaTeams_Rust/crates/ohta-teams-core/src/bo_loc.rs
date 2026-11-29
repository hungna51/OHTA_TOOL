//! Bộ lọc kiểu Microsoft Teams cho một danh sách: mỗi cột tích chọn giá trị (khớp bất kỳ giá trị nào),
//! cột ngày lọc theo khoảng; giữa các cột phải khớp tất cả. Mỗi danh sách một bộ lọc, lưu trên máy ở
//! %LOCALAPPDATA%\OHTA_TOOL\teams\bo_loc.json dạng {"<list_id>": BoLoc}.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::models::{CotList, DonTeams};
use crate::table_rules::tach_nhan;

/// Giá trị đặc biệt trong cột người: người đang đăng nhập.
pub const TOI: &str = "@Tôi";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BoLoc {
    /// tên cột → các giá trị đã tích ("" = ô trống)
    #[serde(default)]
    pub chon: BTreeMap<String, Vec<String>>,
    /// tên cột ngày → (từ, đến) dạng yyyy-mm-dd, chuỗi rỗng = không giới hạn đầu đó
    #[serde(default)]
    pub ngay: BTreeMap<String, (String, String)>,
}

impl BoLoc {
    /// Số cột đang lọc.
    pub fn so_cot(&self) -> usize {
        self.chon.values().filter(|v| !v.is_empty()).count()
            + self.ngay.values().filter(|(a, b)| !a.is_empty() || !b.is_empty()).count()
    }

    pub fn khop(&self, d: &DonTeams, cots: &[CotList], toi: &str) -> bool {
        for (ten, chon) in &self.chon {
            if chon.is_empty() {
                continue;
            }
            let Some(c) = cots.iter().find(|c| &c.ten == ten) else { continue };
            let gt = gia_tri(d, c);
            let khop = chon.iter().any(|x| {
                if x == TOI {
                    !toi.is_empty() && gt.iter().any(|g| g == toi)
                } else if x.is_empty() {
                    gt.is_empty()
                } else {
                    gt.contains(x)
                }
            });
            if !khop {
                return false;
            }
        }
        for (ten, (tu, den)) in &self.ngay {
            if tu.is_empty() && den.is_empty() {
                continue;
            }
            let Some(c) = cots.iter().find(|c| &c.ten == ten) else { continue };
            let Some(n) = ngay_cua(d, c) else { return false };
            let tu = NaiveDate::parse_from_str(tu, "%Y-%m-%d").ok();
            let den = NaiveDate::parse_from_str(den, "%Y-%m-%d").ok();
            if tu.is_some_and(|t| n < t) || den.is_some_and(|t| n > t) {
                return false;
            }
        }
        true
    }
}

fn o(d: &DonTeams, c: &CotList) -> String {
    let s = if c.ten == "Title" { d.title.as_str() } else { d.gia_tri_cot(&c.tieu_de) };
    s.replace('\n', " ").trim().to_string()
}

/// Các giá trị để tích của một ô: cột người / lựa chọn tách theo ", ", cột khác là cả ô. Ô trống → rỗng.
pub fn gia_tri(d: &DonTeams, c: &CotList) -> Vec<String> {
    let s = o(d, c);
    if s.is_empty() {
        Vec::new()
    } else if c.loai == "personOrGroup" || c.loai == "choice" {
        tach_nhan(&s)
    } else {
        vec![s]
    }
}

/// Ngày của ô cột ngày (dạng hiển thị "dd/MM/yyyy[ HH:mm]").
pub fn ngay_cua(d: &DonTeams, c: &CotList) -> Option<NaiveDate> {
    let s = o(d, c);
    NaiveDate::parse_from_str(s.split_whitespace().next()?, "%d/%m/%Y").ok()
}

/// Đếm số dòng theo từng giá trị của cột (nhiều nhất trước, rồi theo chữ). "" = ô trống.
pub fn dem(ds: &[&DonTeams], c: &CotList) -> Vec<(String, usize)> {
    let mut m: BTreeMap<String, usize> = BTreeMap::new();
    for d in ds {
        let v = gia_tri(d, c);
        if v.is_empty() {
            *m.entry(String::new()).or_insert(0) += 1;
        }
        for x in v {
            *m.entry(x).or_insert(0) += 1;
        }
    }
    let mut v: Vec<(String, usize)> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

fn tep() -> Option<std::path::PathBuf> {
    crate::config::thu_muc_local_teams().map(|d| d.join("bo_loc.json"))
}

fn doc_het() -> BTreeMap<String, BoLoc> {
    tep().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

/// Bộ lọc đã lưu của danh sách.
pub fn doc(list_id: &str) -> BoLoc {
    doc_het().remove(list_id).unwrap_or_default()
}

/// Lưu bộ lọc của danh sách (ghi tạm rồi đổi tên để không hỏng tệp).
pub fn ghi(list_id: &str, b: &BoLoc) -> Result<(), String> {
    let f = tep().ok_or("Không có LOCALAPPDATA")?;
    let mut het = doc_het();
    if b.so_cot() == 0 {
        het.remove(list_id);
    } else {
        het.insert(list_id.to_string(), b.clone());
    }
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let tam = f.with_extension("json.tmp");
    std::fs::write(&tam, serde_json::to_string_pretty(&het).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tam, &f).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cot(ten: &str, loai: &str) -> CotList {
        CotList { ten: ten.into(), tieu_de: ten.into(), loai: loai.into(), ..Default::default() }
    }

    fn don(tt: &str, nguoi: &str, han: &str) -> DonTeams {
        DonTeams {
            title: "A1".into(),
            tat_ca: vec![("TT".into(), tt.into()), ("NTK".into(), nguoi.into()), ("Han".into(), han.into())],
            ..Default::default()
        }
    }

    #[test]
    fn loc_theo_cot_va_ngay() {
        let cots = vec![cot("TT", "choice"), cot("NTK", "personOrGroup"), cot("Han", "dateTime")];
        let a = don("Đang check, Hỏi giá", "An, Bình", "21/11/2026");
        let b = don("Chưa triển khai", "", "");
        let mut l = BoLoc::default();
        assert!(l.khop(&a, &cots, "An") && l.khop(&b, &cots, "An"));
        // trong 1 cột: bất kỳ giá trị nào
        l.chon.insert("TT".into(), vec!["Hỏi giá".into(), "Xong".into()]);
        assert!(l.khop(&a, &cots, "An") && !l.khop(&b, &cots, "An"));
        // giữa các cột: tất cả
        l.chon.insert("NTK".into(), vec![TOI.into()]);
        assert!(l.khop(&a, &cots, "An") && !l.khop(&a, &cots, "Cường"));
        // ô trống
        let mut t = BoLoc::default();
        t.chon.insert("NTK".into(), vec![String::new()]);
        assert!(!t.khop(&a, &cots, "") && t.khop(&b, &cots, ""));
        // khoảng ngày; ô không có ngày thì không khớp
        let mut n = BoLoc::default();
        n.ngay.insert("Han".into(), ("2026-11-20".into(), "2026-11-21".into()));
        assert!(n.khop(&a, &cots, "") && !n.khop(&b, &cots, ""));
        n.ngay.insert("Han".into(), ("2026-11-22".into(), String::new()));
        assert!(!n.khop(&a, &cots, ""));
        assert_eq!(l.so_cot(), 2);
    }

    #[test]
    fn dem_gia_tri() {
        let c = cot("TT", "choice");
        let a = don("X, Y", "", "");
        let b = don("Y", "", "");
        let e = don("", "", "");
        assert_eq!(dem(&[&a, &b, &e], &c), vec![("Y".into(), 2), (String::new(), 1), ("X".into(), 1)]);
    }
}
