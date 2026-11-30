//! `orders assign`: giao đơn — chỉ đổi cột Người triển khai / Người check. Trợ lý trong app được chạy lệnh này
//! không cần bấm Thực hiện (người dùng yêu cầu 30/11), nên lệnh không nhận cột nào khác.

use ohta_teams_core::config::{nhan_vien_an, TabDaChon};
use ohta_teams_core::edit_order::{gia_tri_form, giong_nhau, GiaTriSua, CHUA_CO_MA};
use ohta_teams_core::gui_don::trang_thai;
use ohta_teams_core::moc_don::sua_cot_don;
use ohta_teams_core::parse_graph::{bo_dau, khop_cot};
use ohta_teams_core::{biet_danh, DonTeams, GraphClient};
use serde_json::{json, Value};
use std::collections::HashMap;

/// Đúng một người: cả tên / biệt danh → phần cuối tên (tên gọi, "Khắc Chiến") → phần bất kỳ trong tên, theo từ trọn vẹn. Nhiều người → lỗi kèm danh sách.
pub fn tim_nguoi(ten: &str, cong_ty: &[String], biet_danh: impl Fn(&str) -> String) -> Result<String, String> {
    let q = bo_dau(ten.trim().trim_start_matches('@'));
    if q.is_empty() {
        return Err("Tên người trống.".into());
    }
    let bac: [&dyn Fn(&str) -> bool; 3] = [
        &|t| bo_dau(t) == q || bo_dau(&biet_danh(t)) == q,
        &|t| bo_dau(t).ends_with(&format!(" {q}")),
        &|t| format!(" {} ", bo_dau(t)).contains(&format!(" {q} ")),
    ];
    for khop in bac {
        let mut ds: Vec<&String> = cong_ty.iter().filter(|t| khop(t)).collect();
        ds.sort();
        ds.dedup();
        match ds.len() {
            0 => continue,
            1 => return Ok(ds[0].clone()),
            n => return Err(format!("\"{ten}\" khớp {n} người: {} — hỏi người dùng chọn ai.", ds.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "))),
        }
    }
    Err(format!("Không thấy nhân viên tên \"{ten}\"."))
}

pub async fn chay(gc: &GraphClient, tab: &TabDaChon, don: &[DonTeams], trien_khai: Option<&str>, check: Option<&str>, thu: bool) -> Result<(Value, String), String> {
    if trien_khai.is_none() && check.is_none() {
        return Err("Thiếu người được giao: --do <người triển khai> và / hoặc --check <người check>.".into());
    }
    let (cong_ty, site, _) = gc.nguoi_cong_ty_va_site(&tab.list_url).await.map_err(|e| e.to_string())?;
    let an = nhan_vien_an();
    let ten_ds: Vec<String> = cong_ty.iter().map(|x| x.0.clone()).filter(|t| !an.contains(t)).collect();
    // tra đủ mọi tên trước khi ghi đơn nào
    let mut giao: [Option<(String, String)>; 2] = [None, None]; // (mã, tên)
    for (o, t) in giao.iter_mut().zip([trien_khai, check]) {
        let Some(t) = t else { continue };
        let ten = tim_nguoi(t, &ten_ds, biet_danh::cua)?;
        let mail: Vec<&String> = cong_ty.iter().filter(|x| x.0 == ten).map(|x| &x.1).collect();
        let [mail] = mail[..] else { return Err(format!("Có {} tài khoản cùng tên {ten}.", mail.len())) };
        let ma = match site.iter().find(|x| x.1.eq_ignore_ascii_case(mail)) {
            Some(x) => x.0.clone(),
            None if thu => format!("{CHUA_CO_MA}{mail}"),
            None => gc.ma_nguoi(&tab.list_url, mail).await.map_err(|e| e.to_string())?,
        };
        *o = Some((ma, ten));
    }
    let mut ten_theo_ma: HashMap<String, String> = HashMap::new();
    for (id, mail) in &site {
        if let Some(x) = cong_ty.iter().find(|x| x.1.eq_ignore_ascii_case(mail)) {
            ten_theo_ma.insert(id.clone(), x.0.clone());
        }
    }
    let (mut kq, mut dong, mut loi) = (Vec::new(), Vec::new(), 0);
    for d in don {
        let r = sua_cot_don(gc, tab, &d.id, thu, None, &ten_theo_ma, |cots, x| {
            if trang_thai(cots, x).iter().any(|t| matches!(bo_dau(t).as_str(), "stop" | "da hoan thanh")) {
                return Err(format!("đơn đang {}, không giao.", trang_thai(cots, x).join(", ")));
            }
            let c = khop_cot(cots);
            let (mut doi, mut bao) = (Vec::new(), Vec::new());
            for (g, ten_cot, cu) in [(&giao[0], &c.trien_khai, &x.trien_khai), (&giao[1], &c.check, &x.check)] {
                let Some((ma, ten)) = g else { continue };
                let cot = cots.iter().find(|k| Some(&k.ten) == ten_cot.as_ref()).ok_or("Danh sách đơn thiếu cột người triển khai / check.")?;
                let moi = GiaTriSua::Nguoi(vec![ma.clone()]);
                if !giong_nhau(&gia_tri_form(cot, x.tho.get(&cot.ten)), &moi) {
                    bao.push(format!("{}: {} → {ten}", cot.tieu_de, if cu.trim().is_empty() { "(trống)" } else { cu.trim() }));
                    doi.push((cot.clone(), moi));
                }
            }
            Ok((doi, bao))
        })
        .await;
        match r {
            Ok(b) => {
                let chu = if b.is_empty() { "đã đúng, không đổi".into() } else { b.join("; ") };
                dong.push(format!("{}{}: {chu}", if thu { "[THỬ] " } else { "" }, d.title));
                kq.push(json!({ "don": d.title, "ok": true, "doi": b }));
            }
            Err(e) => {
                loi += 1;
                dong.push(format!("{}: LỖI {e}", d.title));
                kq.push(json!({ "don": d.title, "ok": false, "loi": e }));
            }
        }
    }
    if loi > 0 {
        return Err(dong.join("\n"));
    }
    Ok((json!({ "thu": thu, "ket_qua": kq }), dong.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tra_ten() {
        let ds: Vec<String> = ["Trần Văn Bình", "Lê Bình An", "Ngô Thị Cúc", "Phan Cúc", "ドウ・テスト"].map(String::from).into();
        let bd = |t: &str| if t == "ドウ・テスト" { "Độ".to_string() } else { String::new() };
        assert_eq!(tim_nguoi("bình", &ds, bd).unwrap(), "Trần Văn Bình"); // tên gọi thắng tên đệm
        assert_eq!(tim_nguoi("@Lê Bình An", &ds, bd).unwrap(), "Lê Bình An");
        assert_eq!(tim_nguoi("văn bình", &ds, bd).unwrap(), "Trần Văn Bình");
        assert_eq!(tim_nguoi("lê bình", &ds, bd).unwrap(), "Lê Bình An");
        assert_eq!(tim_nguoi("độ", &ds, bd).unwrap(), "ドウ・テスト");
        assert!(tim_nguoi("Cúc", &ds, bd).unwrap_err().contains("2 người"));
        assert!(tim_nguoi("Dũng", &ds, bd).is_err() && tim_nguoi(" ", &ds, bd).is_err());
    }
}
