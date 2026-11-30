use crate::config::TabDaChon;
use crate::edit_order::{body_sua_don, gia_tri_form, GiaTriSua, CHUA_CO_MA};
use crate::graph_client::GraphClient;
use crate::models::{CotList, DonTeams, LoiTeams};
use crate::parse_graph::{bo_dau, doc_cot, doc_don, khop_cot};
use std::collections::HashMap;

pub const BAT_DAU: &str = "bat_dau";
pub const GUI_CHECK: &str = "gui_check";
pub const DANG_TRIEN_KHAI: &str = "Đang triển khai";
pub const DANG_CHECK: &str = "Đang check";

fn hien_tt(ds: &[String]) -> String {
    if ds.is_empty() {
        "(trống)".to_string()
    } else {
        ds.join(", ")
    }
}

/// Tính thay đổi cột đơn theo mốc làm đơn (`bat_dau` hoặc `gui_check`), đồng bộ 1:1 với `MocDon.Tinh` bên C#.
pub fn tinh_moc_don(
    cots: &[CotList],
    d: &DonTeams,
    moc: &str,
    ma_nguoi: Option<&str>,
    ten_nguoi: Option<&str>,
) -> (Vec<(CotList, GiaTriSua)>, Vec<String>) {
    let mut doi: Vec<(CotList, GiaTriSua)> = Vec::new();
    let mut bao: Vec<String> = Vec::new();
    let chinh = khop_cot(cots);
    let tim_cot = |ten: Option<&str>| -> Option<&CotList> {
        ten.and_then(|t| cots.iter().find(|c| c.ten == t))
    };

    if let Some(ma) = ma_nguoi {
        let cn = tim_cot(if moc == BAT_DAU {
            chinh.trien_khai.as_deref()
        } else {
            chinh.check.as_deref()
        });
        match cn {
            None => bao.push(format!(
                "Danh sách đơn không có cột {}.",
                if moc == BAT_DAU {
                    "Người triển khai"
                } else {
                    "Người check"
                }
            )),
            Some(c) => {
                let cu = match gia_tri_form(c, d.tho.get(&c.ten)) {
                    GiaTriSua::Nguoi(v) => v,
                    _ => Vec::new(),
                };
                if !(cu.len() == 1 && cu[0] == ma) {
                    let ten_cu = if moc == BAT_DAU {
                        d.trien_khai.trim()
                    } else {
                        d.check.trim()
                    };
                    doi.push((c.clone(), GiaTriSua::Nguoi(vec![ma.to_string()])));
                    bao.push(format!(
                        "{}: {} → {}",
                        c.tieu_de,
                        if ten_cu.is_empty() { "(trống)" } else { ten_cu },
                        ten_nguoi.unwrap_or(ma)
                    ));
                }
            }
        }
    }

    let Some(ct) = tim_cot(chinh.trang_thai.as_deref()) else {
        bao.push("Danh sách đơn không có cột Trạng thái.".to_string());
        return (doi, bao);
    };
    let cu_tt: Vec<String> = match gia_tri_form(ct, d.tho.get(&ct.ten)) {
        GiaTriSua::NhieuChu(ds) => ds,
        GiaTriSua::Chu(s) if !s.trim().is_empty() => vec![s.trim().to_string()],
        _ => Vec::new(),
    };
    let dich = if moc == BAT_DAU {
        DANG_TRIEN_KHAI
    } else {
        DANG_CHECK
    };
    let dich_fold = bo_dau(dich);
    let chon = if ct.lua_chon.is_empty() {
        Some(dich.to_string())
    } else {
        ct.lua_chon
            .iter()
            .find(|x| bo_dau(x) == dich_fold)
            .cloned()
    };

    let Some(chon_val) = chon else {
        bao.push(format!(
            "{}: không có lựa chọn \"{}\" — không đổi.",
            ct.tieu_de, dich
        ));
        return (doi, bao);
    };

    if cu_tt
        .iter()
        .any(|x| matches!(bo_dau(x).as_str(), "da hoan thanh" | "stop"))
    {
        bao.push(format!(
            "{} đang {} — không đổi.",
            ct.tieu_de,
            hien_tt(&cu_tt)
        ));
        return (doi, bao);
    }

    let bo = |x: &str| -> bool {
        let f = bo_dau(x);
        f == "chua trien khai" || (moc == GUI_CHECK && f == bo_dau(DANG_TRIEN_KHAI))
    };
    let mut moi: Vec<String> = if ct.chon_nhieu {
        cu_tt.iter().filter(|x| !bo(x)).cloned().collect()
    } else {
        Vec::new()
    };
    if !moi.contains(&chon_val) {
        moi.push(chon_val.clone());
    }
    let giong = moi.len() == cu_tt.len() && moi.iter().all(|x| cu_tt.contains(x));
    if !giong {
        let gia_tri = if ct.chon_nhieu {
            GiaTriSua::NhieuChu(moi.clone())
        } else {
            GiaTriSua::Chu(chon_val)
        };
        doi.push((ct.clone(), gia_tri));
        bao.push(format!(
            "{}: {} → {}",
            ct.tieu_de,
            hien_tt(&cu_tt),
            hien_tt(&moi)
        ));
    }
    (doi, bao)
}

/// Cập nhật cột đơn theo mốc lên SharePoint Lists, có tự thử lại 1 lần nếu xung đột `ETag`.
/// `chi`: chỉ đổi các cột (tên trong) người dùng để tích; None = mọi cột.
/// `ten_nguoi = None`: dùng người đang đăng nhập; `Some("")`: không đổi cột người.
pub async fn cap_nhat_moc_don(
    gc: &GraphClient,
    tab: &TabDaChon,
    item_id: &str,
    moc: &str,
    ten_nguoi: Option<&str>,
    thu: bool,
    chi: Option<&[String]>,
) -> Result<Vec<String>, String> {
    let (cong_ty, site, _) = gc
        .nguoi_cong_ty_va_site(&tab.list_url)
        .await
        .map_err(|e| e.to_string())?;
    let mut ten_theo_email: HashMap<String, String> = HashMap::new();
    for (ten, email) in &cong_ty {
        ten_theo_email.insert(email.to_lowercase(), ten.clone());
    }
    let mut ten_theo_ma: HashMap<String, String> = HashMap::new();
    for (id, email) in &site {
        if let Some(ten) = ten_theo_email.get(&email.to_lowercase()) {
            ten_theo_ma.insert(id.clone(), ten.clone());
        }
    }

    let (mut ma, mut ten) = (None::<String>, None::<String>);
    if ten_nguoi != Some("") {
        let target_name = match ten_nguoi {
            Some(t) => t.to_string(),
            None => gc.toi().await.map_err(|e| e.to_string())?.1,
        };
        let target_fold = bo_dau(&target_name);
        let ds: Vec<&(String, String)> = cong_ty
            .iter()
            .filter(|(k, _)| bo_dau(k) == target_fold)
            .collect();
        if ds.len() != 1 {
            return Err(format!(
                "Tên \"{target_name}\" khớp {} người trong công ty (cần đúng 1).",
                ds.len()
            ));
        }
        let found_name = ds[0].0.clone();
        let email = &ds[0].1;
        let site_id = site
            .iter()
            .find(|(_, m)| m.eq_ignore_ascii_case(email))
            .map(|(id, _)| id.clone());
        let resolved_id = match site_id {
            Some(id) => id,
            None if thu => format!("{CHUA_CO_MA}{email}"),
            None => gc
                .ma_nguoi(&tab.list_url, email)
                .await
                .map_err(|e| e.to_string())?,
        };
        ma = Some(resolved_id);
        ten = Some(found_name);
    }

    sua_cot_don(gc, tab, item_id, thu, chi, &ten_theo_ma, |cots, d| Ok(tinh_moc_don(cots, d, moc, ma.as_deref(), ten.as_deref()))).await
}

/// Tải đơn mới nhất, tính cột đổi bằng `tinh`, ghi lên Lists (thử lại 1 lần nếu xung đột `ETag`). Trả các dòng cũ → mới.
pub async fn sua_cot_don(
    gc: &GraphClient,
    tab: &TabDaChon,
    item_id: &str,
    thu: bool,
    chi: Option<&[String]>,
    ten_theo_ma: &HashMap<String, String>,
    tinh: impl Fn(&[CotList], &DonTeams) -> Result<(Vec<(CotList, GiaTriSua)>, Vec<String>), String>,
) -> Result<Vec<String>, String> {
    let cot_json = match GraphClient::doc_tam(&tab.list_id) {
        Some((tho, _)) if !tho.cot.is_empty() => tho.cot,
        _ => gc
            .tai_list(&tab.site_id, &tab.list_id)
            .await
            .map_err(|e| e.to_string())?
            .cot,
    };
    let cots = doc_cot(&cot_json);
    let chinh = khop_cot(&cots);

    for lan in 0..=1 {
        let js = gc
            .tai_mot_don(&tab.site_id, &tab.list_id, item_id)
            .await
            .map_err(|e| e.to_string())?;
        let d = doc_don(&js, &cots, &chinh, &|id| {
            ten_theo_ma
                .get(id)
                .cloned()
                .unwrap_or_else(|| format!("#{id}"))
        })
        .into_iter()
        .next()
        .ok_or_else(|| format!("Không tải được đơn {item_id}."))?;

        let (mut doi, mut bao) = tinh(&cots, &d)?;
        if let Some(chi) = chi {
            doi.retain(|(c, _)| chi.contains(&c.ten));
            bao.retain(|b| doi.iter().any(|(c, _)| b.starts_with(&format!("{}:", c.tieu_de))));
        }
        if thu || doi.is_empty() {
            return Ok(bao);
        }
        let refs: Vec<(&CotList, &GiaTriSua)> = doi.iter().map(|(c, v)| (c, v)).collect();
        let body = body_sua_don(&refs);
        match gc
            .sua_don(&tab.site_id, &tab.list_id, &d.id, &d.etag, &body)
            .await
        {
            Ok(()) => return Ok(bao),
            Err(LoiTeams::DonDaDoi(_)) if lan == 0 => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_cots() -> Vec<CotList> {
        vec![
            CotList {
                ten: "NguoiTK".into(),
                tieu_de: "Người triển khai".into(),
                loai: "personOrGroup".into(),
                ..Default::default()
            },
            CotList {
                ten: "NguoiCheck".into(),
                tieu_de: "Người check 1".into(),
                loai: "personOrGroup".into(),
                ..Default::default()
            },
            CotList {
                ten: "TrangThai".into(),
                tieu_de: "Trạng thái".into(),
                loai: "choice".into(),
                chon_nhieu: true,
                lua_chon: vec![
                    "Chưa triển khai".into(),
                    "Đang triển khai".into(),
                    "Đang check".into(),
                    "Đã hoàn thành".into(),
                ],
                ..Default::default()
            },
        ]
    }

    #[test]
    fn moc_don_bat_dau_va_gui_check() {
        let cots = sample_cots();
        let mut don = DonTeams {
            id: "100".into(),
            title: "130819".into(),
            ..Default::default()
        };
        don.tho
            .insert("TrangThai".into(), json!(["Chưa triển khai", "Câu hỏi - xác nhận"]));

        let (doi, bao) = tinh_moc_don(&cots, &don, BAT_DAU, Some("12"), Some("Nguyễn A Hùng"));
        assert_eq!(doi.len(), 2);
        assert!(bao[0].contains("Nguyễn A Hùng"));
        assert!(bao[1].contains("Đang triển khai"));
        let tt_bat_dau = match &doi[1].1 {
            GiaTriSua::NhieuChu(v) => v.clone(),
            _ => panic!("expected NhieuChu"),
        };
        assert_eq!(tt_bat_dau, vec!["Câu hỏi - xác nhận", "Đang triển khai"]);

        // Mốc gui_check bỏ Đang triển khai, thêm Đang check
        don.tho
            .insert("TrangThai".into(), json!(["Đang triển khai", "Câu hỏi - xác nhận"]));
        let (doi2, _) = tinh_moc_don(&cots, &don, GUI_CHECK, Some("13"), Some("Lê Gia Vinh"));
        let tt_moi = match &doi2[1].1 {
            GiaTriSua::NhieuChu(v) => v.clone(),
            _ => panic!("expected NhieuChu"),
        };
        assert_eq!(tt_moi, vec!["Câu hỏi - xác nhận", "Đang check"]);

        // Đơn đã hoàn thành -> không đổi trạng thái
        don.tho
            .insert("TrangThai".into(), json!(["Đã hoàn thành"]));
        let (doi3, bao3) = tinh_moc_don(&cots, &don, GUI_CHECK, None, None);
        assert!(doi3.is_empty());
        assert!(bao3[0].contains("không đổi"));
    }
}
