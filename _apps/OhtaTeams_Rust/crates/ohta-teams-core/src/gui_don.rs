//! Gửi đơn: người phụ trách được tag, đếm tấm theo CSV, cột đổi khi gửi hoàn thành.
//! Bảng người phụ trách dùng chung mọi máy ở 06_Teams\data\nguoi_phu_trach.json — tên người thật, không lên git.

use crate::edit_order::{gia_tri_form, giong_nhau, GiaTriSua};
use crate::models::{CotList, DonTeams};
use crate::parse_graph::{bo_dau, khop_cot};
use chrono::{DateTime, Local, TimeZone};
use std::collections::BTreeMap;
use std::path::Path;

/// Khoá của dòng "Công ty GURO" trong bảng (các khoá khác là lựa chọn của cột 担当者).
pub const KHOA_GURO: &str = "@GURO";
pub const COT_SO_LUONG: &str = "SỐ LƯỢNG BẢN VẼ";
pub const COT_TAM_DON: &str = "GURO - TẤM ĐƠN";
pub const COT_TAM_GC: &str = "GURO - TẤM GIA CÔNG";
pub const COT_NGAY_HT: &str = "Dữ liệu hoàn thành";

pub type BangPhuTrach = BTreeMap<String, Vec<String>>;

pub fn doc_phu_trach(thu_muc_teams: &Path) -> Result<BangPhuTrach, String> {
    let f = thu_muc_teams.join("data").join("nguoi_phu_trach.json");
    match std::fs::read_to_string(&f) {
        Ok(s) => serde_json::from_str(&s).map_err(|e| format!("{} hỏng: {e}", f.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BangPhuTrach::new()),
        Err(e) => Err(format!("{}: {e}", f.display())),
    }
}

pub fn ghi_phu_trach(thu_muc_teams: &Path, b: &BangPhuTrach) -> Result<(), String> {
    crate::lich::ghi_json(thu_muc_teams.join("data").join("nguoi_phu_trach.json"), b)
}

pub fn cot_phu_trach(cots: &[CotList]) -> Option<&CotList> {
    cots.iter().find(|c| c.tieu_de.starts_with("担当者"))
}

fn chu_cot(c: Option<&CotList>, d: &DonTeams) -> String {
    c.and_then(|x| d.tho.get(&x.ten)).and_then(|v| v.as_str()).unwrap_or("").trim().to_string()
}

pub fn la_guro(cots: &[CotList], d: &DonTeams) -> bool {
    chu_cot(cots.iter().find(|c| c.tieu_de == "CÔNG TY"), d).eq_ignore_ascii_case("GURO")
}

/// Người tag khi gửi hoàn thành: theo 担当者, đơn GURO cộng thêm dòng GURO; ai trùng chỉ một lần.
pub fn nguoi_hoan_thanh(b: &BangPhuTrach, cots: &[CotList], d: &DonTeams) -> Vec<String> {
    let guro = if la_guro(cots, d) { b.get(KHOA_GURO) } else { None };
    let mut ra: Vec<String> = Vec::new();
    for n in b.get(&chu_cot(cot_phu_trach(cots), d)).into_iter().chain(guro).flatten() {
        if !ra.contains(n) {
            ra.push(n.clone());
        }
    }
    ra
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DemTam {
    pub tam_don: usize,
    pub gia_cong: usize,
}

impl DemTam {
    pub fn tong(&self) -> usize {
        self.tam_don + self.gia_cong
    }
}

/// Đếm dòng tấm của `<mã>.csv`: cột 6 có mã gia công → tấm gia công. CSV Guro không có dòng tiêu đề nên nhận
/// tiêu đề bằng cột số lượng không phải số.
/// shortcut: không đọc ô có dấu ngoặc kép, hai loại CSV của OHTA không dùng.
pub fn dem_tam(csv: &[u8]) -> DemTam {
    let mut k = DemTam::default();
    for (i, dong) in String::from_utf8_lossy(csv).trim_start_matches('\u{feff}').lines().enumerate() {
        let o: Vec<&str> = dong.split(',').map(str::trim).collect();
        if o[0].is_empty() || (i == 0 && !o.get(1).is_some_and(|q| q.parse::<f64>().is_ok())) {
            continue;
        }
        if o.get(5).is_some_and(|g| !g.is_empty()) {
            k.gia_cong += 1;
        } else {
            k.tam_don += 1;
        }
    }
    k
}

pub fn trang_thai(cots: &[CotList], d: &DonTeams) -> Vec<String> {
    let ten = khop_cot(cots).trang_thai;
    match cots.iter().find(|c| Some(&c.ten) == ten.as_ref()).map(|c| gia_tri_form(c, d.tho.get(&c.ten))) {
        Some(GiaTriSua::NhieuChu(v)) => v,
        Some(GiaTriSua::Chu(s)) if !s.trim().is_empty() => vec![s],
        _ => Vec::new(),
    }
}

pub fn dang_stop(tt: &[String]) -> bool {
    tt.iter().any(|x| bo_dau(x) == "stop")
}

pub fn con_cau_hoi(tt: &[String]) -> bool {
    tt.iter().any(|x| bo_dau(x) == "cau hoi - xac nhan")
}

fn hien(v: &GiaTriSua) -> String {
    let s = match v {
        GiaTriSua::Chu(s) => s.trim().to_string(),
        GiaTriSua::So(Some(n)) => n.to_string(),
        GiaTriSua::Ngay(Some(d)) => d.format("%d/%m/%Y").to_string(),
        GiaTriSua::NhieuChu(v) => v.join(", "),
        _ => String::new(),
    };
    if s.is_empty() {
        "(trống)".into()
    } else {
        s
    }
}

/// Cột đổi khi gửi hoàn thành (bỏ qua cột đã đúng) và dòng "cột: cũ → mới" cùng thứ tự.
pub fn tinh_hoan_thanh(cots: &[CotList], d: &DonTeams, dem: Option<DemTam>, ngay: DateTime<Local>) -> (Vec<(CotList, GiaTriSua)>, Vec<String>) {
    let mut muon: Vec<(&CotList, GiaTriSua)> = Vec::new();
    let cot = |t: &str| cots.iter().find(|c| c.tieu_de == t);
    let ten_tt = khop_cot(cots).trang_thai;
    if let Some(c) = cots.iter().find(|c| Some(&c.ten) == ten_tt.as_ref()) {
        if let Some(xong) = c.lua_chon.iter().find(|x| bo_dau(x) == "da hoan thanh") {
            if c.chon_nhieu {
                let bo = ["chua trien khai", "dang trien khai", "dang check", "dang sua"];
                let mut moi: Vec<String> = trang_thai(cots, d).into_iter().filter(|x| !bo.contains(&bo_dau(x).as_str())).collect();
                if !moi.contains(xong) {
                    moi.push(xong.clone());
                }
                muon.push((c, GiaTriSua::NhieuChu(moi)));
            } else {
                muon.push((c, GiaTriSua::Chu(xong.clone())));
            }
        }
    }
    if let Some(c) = cot(COT_NGAY_HT) {
        let nua_dem = ngay.date_naive().and_hms_opt(0, 0, 0).and_then(|t| Local.from_local_datetime(&t).earliest());
        muon.push((c, GiaTriSua::Ngay(nua_dem)));
    }
    if let Some(k) = dem {
        let mut so = vec![(COT_SO_LUONG, k.tong())];
        if la_guro(cots, d) {
            so.extend([(COT_TAM_DON, k.tam_don), (COT_TAM_GC, k.gia_cong)]);
        }
        muon.extend(so.into_iter().filter_map(|(t, n)| Some((cot(t)?, GiaTriSua::So(Some(n as f64))))));
    }
    muon.into_iter()
        .filter_map(|(c, moi)| {
            let cu = gia_tri_form(c, d.tho.get(&c.ten));
            (!giong_nhau(&cu, &moi)).then(|| {
                let b = format!("{}: {} → {}", c.tieu_de, hien(&cu), hien(&moi));
                ((c.clone(), moi), b)
            })
        })
        .unzip()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn cot(ten: &str, tieu_de: &str, loai: &str, lc: &[&str], nhieu: bool) -> CotList {
        CotList { ten: ten.into(), tieu_de: tieu_de.into(), loai: loai.into(), lua_chon: lc.iter().map(|s| s.to_string()).collect(), chon_nhieu: nhieu, ..Default::default() }
    }

    fn cots() -> Vec<CotList> {
        vec![
            cot("tt", "TRẠNG THÁI", "choice", &["Đang check", "Câu hỏi - xác nhận", "Đã hoàn thành", "STOP"], true),
            cot("pt", "担当者 (Phụ Trách)", "choice", &["A", "B"], false),
            cot("ct", "CÔNG TY", "choice", &["GURO", "OTK"], false),
            cot("ng", COT_NGAY_HT, "dateTime", &[], false),
            cot("hoa", COT_SO_LUONG, "number", &[], false),
            cot("thuong", "Số lượng bản vẽ", "number", &[], false),
            cot("td", COT_TAM_DON, "number", &[], false),
            cot("gc", COT_TAM_GC, "number", &[], false),
        ]
    }

    fn don(cty: &str, tt: &[&str]) -> DonTeams {
        let mut d = DonTeams::default();
        d.tho.insert("tt".into(), json!(tt));
        d.tho.insert("pt".into(), json!("A"));
        d.tho.insert("ct".into(), json!(cty));
        d
    }

    #[test]
    fn dem_hai_loai_csv() {
        let co_tieu_de = "\u{feff}エクスポート用,数量,材質,板厚,noと安全,曲げ,X\r\n1-1,5,SUS,6.0,1-,,88\r\n1-2,5,SUS,6.0,1-,r,9\r\n\r\n";
        assert_eq!(dem_tam(co_tieu_de.as_bytes()), DemTam { tam_don: 1, gia_cong: 1 });
        // Guro: không tiêu đề, dòng đầu cũng là tấm; tấm đơn có thể chỉ 5 cột
        assert_eq!(dem_tam(b"2-1,1,SS400,6,2-,m\r\n2-2,2,SS400,6,2-\r\n2-3,2,SS400,6,2-,\r\n"), DemTam { tam_don: 2, gia_cong: 1 });
        assert_eq!(dem_tam(b""), DemTam::default());
    }

    #[test]
    fn tag_guro_cong_them_khong_trung() {
        let b: BangPhuTrach = [("A".to_string(), vec!["X".to_string()]), (KHOA_GURO.to_string(), vec!["Y".to_string(), "X".to_string()])].into();
        assert_eq!(nguoi_hoan_thanh(&b, &cots(), &don("OTK", &[])), ["X"]);
        assert_eq!(nguoi_hoan_thanh(&b, &cots(), &don("GURO", &[])), ["X", "Y"]);
        assert!(nguoi_hoan_thanh(&BangPhuTrach::new(), &cots(), &don("OTK", &[])).is_empty());
    }

    #[test]
    fn cot_hoan_thanh() {
        let ngay = Local.with_ymd_and_hms(2026, 11, 30, 9, 15, 0).unwrap();
        let dem = Some(DemTam { tam_don: 76, gia_cong: 9 });
        let (doi, bao) = tinh_hoan_thanh(&cots(), &don("GURO", &["Đang check", "Câu hỏi - xác nhận"]), dem, ngay);
        let lay = |t: &str| doi.iter().find(|(c, _)| c.ten == t).map(|(_, v)| hien(v));
        assert_eq!(lay("tt").unwrap(), "Câu hỏi - xác nhận, Đã hoàn thành");
        assert_eq!(lay("ng").unwrap(), "30/11/2026");
        assert_eq!((lay("hoa"), lay("td"), lay("gc")), (Some("85".into()), Some("76".into()), Some("9".into())));
        assert_eq!(lay("thuong"), None); // cột trùng tên chữ thường: không đụng
        assert_eq!(doi.len(), bao.len());
        // không phải GURO: không ghi tấm đơn / gia công; cột đã đúng thì bỏ qua
        let mut d = don("OTK", &["Đã hoàn thành"]);
        d.tho.insert("hoa".into(), json!(85.0));
        let (doi, _) = tinh_hoan_thanh(&cots(), &d, dem, ngay);
        assert_eq!(doi.iter().map(|(c, _)| c.ten.as_str()).collect::<Vec<_>>(), ["ng"]);
    }

    #[test]
    fn stop_va_cau_hoi() {
        assert!(dang_stop(&trang_thai(&cots(), &don("OTK", &["STOP"]))));
        let tt = trang_thai(&cots(), &don("OTK", &["Đang check", "Câu hỏi - xác nhận"]));
        assert!(con_cau_hoi(&tt) && !dang_stop(&tt));
    }
}
