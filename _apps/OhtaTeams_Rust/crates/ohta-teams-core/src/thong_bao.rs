//! Thông báo đơn: đọc phần thay đổi (delta) của danh sách, so đơn cũ/mới để biết cần báo gì,
//! và tìm đơn của mình sắp đến hạn. Chỉ là logic thuần — giao diện tự hiện chuông / thông báo Windows.

use chrono::{DateTime, Duration, Local, NaiveDate};
use serde_json::Value;

use crate::models::DonTeams;

#[derive(Debug, Clone, PartialEq)]
pub struct ThongBao {
    pub don_id: String,
    pub don: String,
    pub noi_dung: String,
    pub luc: DateTime<Local>,
    pub da_doc: bool,
    /// ô danh sách của đơn (0 = danh sách đơn, 1 = danh sách báo giá)
    pub o: usize,
    /// tên ngắn của danh sách để ghi đằng trước; rỗng khi chỉ có một danh sách
    pub ds_ten: String,
}

/// Các trang delta → (mã đơn đã đổi/thêm, mã đơn đã xoá), không trùng.
pub fn doc_delta(trang: &[String]) -> (Vec<String>, Vec<String>) {
    let (mut doi, mut xoa) = (Vec::<String>::new(), Vec::<String>::new());
    for t in trang {
        let Ok(v) = serde_json::from_str::<Value>(t) else { continue };
        for it in v["value"].as_array().into_iter().flatten() {
            let Some(id) = it["id"].as_str() else { continue };
            let ds = if it.get("@removed").is_some() || it.get("deleted").is_some() { &mut xoa } else { &mut doi };
            if !ds.iter().any(|x| x == id) {
                ds.push(id.to_string());
            }
        }
    }
    doi.retain(|x| !xoa.contains(x));
    (doi, xoa)
}

/// Những điều cần báo khi đơn đổi từ `cu` (None = đơn mới) sang `moi`, nhìn từ người dùng `toi`.
pub fn so_sanh(cu: Option<&DonTeams>, moi: &DonTeams, toi: &str) -> Vec<String> {
    let cua_toi = moi.cua_toi(toi);
    let Some(cu) = cu else {
        return vec![if cua_toi { "Đơn mới — giao cho bạn".into() } else { "Đơn mới".into() }];
    };
    let mut v = Vec::new();
    if !cua_toi {
        return v;
    }
    if !cu.cua_toi(toi) {
        v.push("Bạn vừa được giao đơn này".into());
    }
    if cu.trang_thai != moi.trang_thai {
        v.push(format!("Trạng thái: {} → {}", or_trong(&cu.trang_thai), or_trong(&moi.trang_thai)));
    }
    if cu.han != moi.han {
        v.push(match moi.han {
            Some(h) => format!("Đổi hạn: {}", h.format("%d/%m/%Y")),
            None => "Đã bỏ hạn".into(),
        });
    }
    v
}

fn or_trong(s: &str) -> &str {
    if s.trim().is_empty() { "(trống)" } else { s }
}

/// Đơn của `toi` chưa xong, đến hạn hôm nay hoặc ngày mai → (mã đơn, tên đơn, lời nhắc).
pub fn can_nhac_han(ds: &[DonTeams], toi: &str, hom_nay: NaiveDate) -> Vec<(String, String, String)> {
    let mai = hom_nay + Duration::days(1);
    ds.iter()
        .filter(|d| d.cua_toi(toi) && !d.da_xong)
        .filter_map(|d| {
            let n = d.han?.date_naive();
            let loi = if n == hom_nay {
                "Đến hạn hôm nay"
            } else if n == mai {
                "Đến hạn ngày mai"
            } else {
                return None;
            };
            Some((d.id.clone(), d.title.clone(), loi.to_string()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn don(id: &str, tt: &str, tk: &str) -> DonTeams {
        DonTeams { id: id.into(), title: format!("Đơn {id}"), trang_thai: tt.into(), trien_khai: tk.into(), ..Default::default() }
    }

    #[test]
    fn delta_doi_va_xoa() {
        let t = r#"{"value":[{"id":"1"},{"id":"2","@removed":{"reason":"deleted"}},{"id":"1"},{"id":"3","deleted":{"state":"deleted"}}]}"#;
        assert_eq!(doc_delta(&[t.to_string()]), (vec!["1".to_string()], vec!["2".to_string(), "3".to_string()]));
    }

    #[test]
    fn so_sanh_cac_truong_hop() {
        assert_eq!(so_sanh(None, &don("1", "", "An"), "An"), vec!["Đơn mới — giao cho bạn"]);
        assert_eq!(so_sanh(None, &don("1", "", "Binh"), "An"), vec!["Đơn mới"]);
        // đơn của người khác đổi: không báo
        assert!(so_sanh(Some(&don("1", "A", "Binh")), &don("1", "B", "Binh"), "An").is_empty());
        assert_eq!(so_sanh(Some(&don("1", "A", "Binh")), &don("1", "A", "Binh, An"), "An"), vec!["Bạn vừa được giao đơn này"]);
        assert_eq!(so_sanh(Some(&don("1", "A", "An")), &don("1", "B", "An"), "An"), vec!["Trạng thái: A → B"]);
        assert!(so_sanh(Some(&don("1", "A", "An")), &don("1", "A", "An"), "An").is_empty());
    }

    #[test]
    fn nhac_han_hom_nay_ngay_mai() {
        let hom_nay = NaiveDate::from_ymd_opt(2026, 11, 29).unwrap();
        let han = |d: u32| Some(Local.with_ymd_and_hms(2026, 11, d, 12, 0, 0).unwrap());
        let mut a = don("1", "", "An");
        a.han = han(29);
        let mut b = don("2", "", "An");
        b.han = han(30);
        let mut c = don("3", "", "An");
        c.han = han(29);
        c.da_xong = true;
        let mut e = don("4", "", "Binh");
        e.han = han(29);
        let kq: Vec<String> = can_nhac_han(&[a, b, c, e], "An", hom_nay).into_iter().map(|x| x.2).collect();
        assert_eq!(kq, vec!["Đến hạn hôm nay", "Đến hạn ngày mai"]);
    }
}
