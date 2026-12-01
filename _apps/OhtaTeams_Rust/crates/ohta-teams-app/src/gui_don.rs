//! Gửi đơn (gửi check / gửi hoàn thành): lập kế hoạch để xem trước rồi gửi. Dùng chung cho hộp gửi đơn và dòng lệnh.

use crate::cs_cli::chon_tag;
use ohta_teams_ai::intake::ten_an_toan;
use ohta_teams_ai::{ai_don, tin_chuoi_don};
use ohta_teams_core::chat::{doc_hoi_thoai, ten_tep_khong_trung};
use ohta_teams_core::config::TabDaChon;
use ohta_teams_core::edit_order::danh_ba;
use ohta_teams_core::gui_don::{con_cau_hoi, dang_stop, dem_tam, doc_phu_trach, la_guro, nguoi_hoan_thanh, tinh_hoan_thanh, trang_thai, DemTam};
use ohta_teams_core::moc_don::{cap_nhat_moc_don, sua_cot_don, tinh_moc_don, GUI_CHECK};
use ohta_teams_core::parse_graph::{doc_don, khop_cot};
use ohta_teams_core::{CotList, DonTeams, GraphClient, HoiThoai, NguoiTag};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Loai {
    Check,
    HoanThanh,
}

#[derive(Clone, PartialEq)]
pub struct KeHoach {
    pub loai: Loai,
    pub tm: PathBuf,
    pub tab: TabDaChon,
    pub cots: Vec<CotList>,
    pub ds: Vec<DonTeams>,
    pub don: DonTeams,
    pub tag: Vec<String>,
    pub noi_dung: String,
    /// Tên gói sẽ đính (đã tránh trùng với tệp đang có trên đơn).
    pub goi: String,
    /// (tên trong của cột, "cột: cũ → mới")
    pub cot: Vec<(String, String)>,
    /// Lý do chưa gửi được.
    pub chan: Option<String>,
    /// Đơn còn Câu hỏi - xác nhận: phải xác nhận đã được trả lời mới gửi hoàn thành.
    pub can_xac_nhan: bool,
}

/// Gói AI gửi check (trước CAP) chưa đủ / CSV cũ → lý do. `cty`: Công ty (cấp 1) của đơn, trống thì không đòi CSV.
/// GURO và repeat hoàn toàn theo luật `kiem_tep`. Người tự gửi trong app không qua đây.
pub fn kiem_check(tm: &Path, ma: &str, guro: bool, cty: &str) -> Option<String> {
    if guro || ohta_teams_ai::tham_khao::repeat_het(tm) {
        return kiem_tep(tm, ma, guro);
    }
    if let Some(l) = crate::don_tham_khao::chan_gui(tm, ma) {
        return Some(l);
    }
    let ten = ten_an_toan(ma);
    let thieu = |t: String, cach: &str| (!tm.join(&t).is_file()).then(|| format!("Thiếu {t}. {cach} rồi gửi."));
    if let Some(l) = thieu(format!("{ten}-s.dxf"), "Vẽ (lamdon redraw)").or_else(|| thieu(format!("{ten}-番号.pdf"), "Tạo phiếu bango")) {
        return Some(l);
    }
    if ohta_teams_ai::tham_khao::co_repeat(tm) {
        if let Some(l) = thieu(format!("{ten}.pdf"), "Tạo tệp repeat (lamdon ref-build)") {
            return Some(l);
        }
    }
    let csv = format!("{ten}.csv");
    if !tm.join(&csv).is_file() {
        return (!cty.trim().is_empty()).then(|| format!("Thiếu {csv}. Xuất CSV (lamdon cap-csv … \"{}\" --no-file-a --no-pdf) rồi gửi.", cty.trim()));
    }
    let luc = |p: PathBuf| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    match (luc(ai_don::file_s(tm, ma)), luc(tm.join(&csv))) {
        (Some(s), Some(c)) if s > c => Some(format!("{ten}-s.dxf mới hơn {csv}. Xuất CSV lại rồi gửi.")),
        _ => None,
    }
}

/// Tệp đơn chưa đủ / chưa khớp để gửi hoàn thành → lý do.
pub fn kiem_tep(tm: &Path, ma: &str, guro: bool) -> Option<String> {
    if let Some(l) = crate::don_tham_khao::chan_gui(tm, ma) {
        return Some(l);
    }
    if ohta_teams_ai::tham_khao::repeat_het(tm) {
        return None;
    }
    let ten = ten_an_toan(ma);
    let thieu = |t: String| (!tm.join(&t).is_file()).then(|| format!("Thiếu {t}. CAP lại rồi gửi."));
    if let Some(l) = thieu(format!("{ten}.csv")) {
        return Some(l);
    }
    if guro {
        // đơn GURO không có file A; PDF in từ GRO mang ngày trong tên
        let co_pdf = tin_chuoi_don::tep_dong_goi(tm).iter().any(|f| {
            let n = f.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            n.ends_with(".pdf") && n.starts_with(&ten.to_lowercase()) && !n.contains("番号")
        });
        return (!co_pdf).then(|| format!("Gói gửi chưa có PDF của đơn ({ten}….pdf; tên có \" (\" không được đóng gói)."));
    }
    let a = format!("{ten}-A.dxf");
    if let Some(l) = thieu(a.clone()).or_else(|| thieu(format!("{ten}.pdf"))) {
        return Some(l);
    }
    let luc = |p: PathBuf| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    match (luc(ai_don::file_s(tm, ma)), luc(tm.join(&a))) {
        (Some(s), Some(a_luc)) if s > a_luc => Some(format!("{ten}-s.dxf mới hơn {a}. CAP lại rồi gửi.")),
        _ => None,
    }
}

fn dem_csv(tm: &Path, ma: &str) -> Option<DemTam> {
    std::fs::read(tm.join(format!("{}.csv", ten_an_toan(ma)))).ok().map(|b| dem_tam(&b))
}

/// Tin gửi check theo mau_tin_don.txt.
pub fn tin_check(g: &Path, tm: &Path, ma: &str, nhan_ai: &str) -> String {
    let mau = std::fs::read_to_string(g.join("_apps").join("OhtaTeams").join("data").join("mau_tin_don.txt"))
        .unwrap_or_else(|_| tin_chuoi_don::MAU_MAC_DINH.to_string());
    let sua_tay = tin_chuoi_don::s_da_sua_tay(&ai_don::file_s(tm, ma), &tm.join("ai").join("gom_s.moc"));
    // đơn repeat hoàn toàn không vẽ gì: bỏ dòng nói về -s.dxf
    let mau = if ohta_teams_ai::tham_khao::repeat_het(tm) { mau.lines().filter(|l| !l.contains("-s.dxf")).collect::<Vec<_>>().join("\n") } else { mau };
    let chu = tin_chuoi_don::ghep(&mau, ma, nhan_ai, sua_tay, ai_don::doc_chi_tiet(tm).as_ref());
    format!("{chu}\n{}", ohta_teams_ai::tham_khao::tin(tm)).trim().to_string()
}

/// Cột gửi check sẽ đổi khi người tag đầu là `ten`.
pub fn cot_check(cots: &[CotList], d: &DonTeams, ten: &str) -> Vec<(String, String)> {
    let ma = (!ten.is_empty() && d.check.trim() != ten).then_some("?");
    let (doi, bao) = tinh_moc_don(cots, d, GUI_CHECK, ma, Some(ten));
    doi.iter()
        .filter_map(|(c, _)| bao.iter().find(|b| b.starts_with(&format!("{}:", c.tieu_de))).map(|b| (c.ten.clone(), b.clone())))
        .collect()
}

/// Chuỗi đơn ở kênh đơn; chưa có thì mở trao đổi mới và gắn vào đơn (không bao giờ dùng chuỗi ở kênh nhận đơn).
pub fn chuoi_don(tab: &TabDaChon, d: &DonTeams) -> Option<HoiThoai> {
    doc_hoi_thoai(&d.hoi_thoai_meta).into_iter().find(|h| h.channel_id == tab.kenh_id)
}

pub async fn nhom_gui(gc: &GraphClient, tab: &TabDaChon, chuoi: Option<&HoiThoai>) -> Result<(String, String), String> {
    if let Some(c) = chuoi.filter(|c| !c.team_internal_id.is_empty()) {
        if let Some(n) = gc.nhom_cua_internal(&c.team_internal_id).await.map_err(|e| e.to_string())? {
            return Ok(n);
        }
    }
    Ok((tab.nhom_id.clone(), tab.nhom_ten.clone()))
}

pub fn ghep_tag(tags: &[NguoiTag], chu: &str) -> String {
    if tags.is_empty() {
        return chu.to_string();
    }
    format!("{}\n{chu}", tags.iter().map(|n| format!("@{}", n.ten)).collect::<Vec<_>>().join(" "))
}

#[allow(clippy::too_many_arguments)]
pub async fn gui_chuoi(
    gc: &GraphClient,
    tab: &TabDaChon,
    cots: &[CotList],
    ds: &[DonTeams],
    d: &DonTeams,
    noi_dung: &str,
    tags: &[NguoiTag],
    tep: &[PathBuf],
) -> Result<String, String> {
    let chuoi = chuoi_don(tab, d);
    let nhom = nhom_gui(gc, tab, chuoi.as_ref()).await?;
    if let Some(c) = &chuoi {
        gc.tra_loi(&nhom.0, c, noi_dung, tags, &[], tep, &d.title).await.map_err(|e| e.to_string())?;
        return Ok(format!("Đã gửi lên chuỗi đơn {}.", d.title));
    }
    let kenh = HoiThoai { conv_id: String::new(), channel_id: tab.kenh_id.clone(), team_internal_id: String::new() };
    let tab_don = gc.tab_don(&tab.nhom_id, &tab.kenh_id, &tab.tab_ten, Some(&tab.list_url)).await.ok().flatten();
    let ten_nguoi: HashMap<String, String> = danh_ba(ds, cots).into_iter().collect();
    let (_, tb, _) = gc
        .tao_chuoi_cho_don(tab, tab_don.as_ref(), d, ds, &kenh, &nhom.0, &nhom.1, noi_dung, tags, &[], tep, cots, &ten_nguoi)
        .await
        .map_err(|e| e.to_string())?;
    Ok(tb)
}

pub async fn chuan_bi(gc: &GraphClient, g: &Path, ma: &str, loai: Loai, tm: &Path) -> Result<KeHoach, String> {
    let (tab, cots, ds, don) = crate::cs_cli::tim_don(gc, ma).await?;
    let ma = don.title.trim().to_string();
    let tt = trang_thai(&cots, &don);
    // người tự gửi check: không chặn vì tệp (gói có tệp nào gửi tệp đó)
    let chan = if dang_stop(&tt) {
        Some("Đơn đang STOP, không gửi được.".into())
    } else if loai == Loai::HoanThanh {
        kiem_tep(tm, &ma, la_guro(&cots, &don))
    } else {
        None
    };
    let zip = format!("{}.zip", ten_an_toan(&ma));
    let (tag, noi_dung, goi, cot) = match loai {
        Loai::Check => {
            let tag: Vec<String> = don.check.split(',').map(str::trim).filter(|s| !s.is_empty() && !s.starts_with('#')).map(String::from).collect();
            let cot = cot_check(&cots, &don, tag.first().map(String::as_str).unwrap_or(""));
            (tag, tin_check(g, tm, &ma, ""), zip, cot)
        }
        Loai::HoanThanh => {
            let tag = nguoi_hoan_thanh(&doc_phu_trach(gc.thu_muc_teams())?, &cots, &don);
            let goi = ten_tep_khong_trung(&zip, &ten_tep_don(gc, &tab, &don).await?);
            let (doi, bao) = tinh_hoan_thanh(&cots, &don, dem_csv(tm, &ma), chrono::Local::now());
            let cot = doi.into_iter().map(|(c, _)| c.ten).zip(bao).collect();
            (tag, format!("Em gửi dữ liệu hoàn thành đơn {ma}, tệp {goi} ở phần đính kèm của đơn."), goi, cot)
        }
    };
    let can_xac_nhan = loai == Loai::HoanThanh && con_cau_hoi(&tt);
    Ok(KeHoach { loai, tm: tm.to_path_buf(), tab, cots, ds, don, tag, noi_dung, goi, cot, chan, can_xac_nhan })
}

async fn ten_tep_don(gc: &GraphClient, tab: &TabDaChon, d: &DonTeams) -> Result<Vec<String>, String> {
    let t = gc.tep_cua_don(&tab.list_url, &tab.list_id, &d.id).await.map_err(|e| format!("Không đọc được tệp đính kèm của đơn: {e}"))?;
    Ok(t.into_iter().map(|x| x.ten).collect())
}

async fn tai_lai(gc: &GraphClient, k: &KeHoach) -> Result<Option<DonTeams>, String> {
    let js = gc.tai_mot_don(&k.tab.site_id, &k.tab.list_id, &k.don.id).await.map_err(|e| e.to_string())?;
    Ok(doc_don(&js, &k.cots, &khop_cot(&k.cots), &|id| format!("#{id}")).into_iter().next())
}

/// Gửi thật theo kế hoạch đã xem. `chi` = tên trong các cột được đổi. `da_dinh` giữ tên gói đã đính để bấm gửi lại
/// sau lỗi không đính thêm lần nữa. Lỗi đổi cột không làm hỏng lần gửi, chỉ báo trong kết quả.
pub async fn gui(gc: &GraphClient, k: &KeHoach, ten_tag: &[String], noi_dung: &str, chi: &[String], da_tra_loi: bool, da_dinh: &mut Option<String>) -> Result<Vec<String>, String> {
    if ten_tag.is_empty() {
        return Err("Chọn ít nhất một người tag.".into());
    }
    if noi_dung.trim().is_empty() {
        return Err("Nhập nội dung tin.".into());
    }
    let ma = k.don.title.trim();
    // đơn và tệp có thể đã đổi từ lúc mở hộp
    let d = tai_lai(gc, k).await?.ok_or("Không tải lại được đơn.")?;
    let tt = trang_thai(&k.cots, &d);
    if dang_stop(&tt) {
        return Err("Đơn đang STOP, không gửi được.".into());
    }
    if k.loai == Loai::HoanThanh && con_cau_hoi(&tt) && !da_tra_loi {
        return Err("Đơn còn Câu hỏi - xác nhận: xác nhận câu hỏi đã được trả lời rồi gửi.".into());
    }
    let guro = la_guro(&k.cots, &d);
    if k.loai == Loai::HoanThanh {
        if let Some(l) = kiem_tep(&k.tm, ma, guro) {
            return Err(l);
        }
    }
    let (_, _, db) = gc.nguoi_cong_ty_va_site(&k.tab.list_url).await.map_err(|e| e.to_string())?;
    let tags = chon_tag(&db, ten_tag)?;
    // chuỗi trao đổi lấy từ đơn lúc mở hộp (bản tải lại không bảo đảm có cột ẩn chứa chuỗi)
    let mut don = DonTeams { etag: d.etag.clone(), ..k.don.clone() };
    let mut bao = Vec::new();
    let kq_cot = match k.loai {
        Loai::Check => {
            let zip = tin_chuoi_don::dong_goi_tep(&k.tm, ma, &tin_chuoi_don::tep_gui_check(&k.tm, ma, guro))?;
            bao.push(gui_chuoi(gc, &k.tab, &k.cots, &k.ds, &don, &ghep_tag(&tags, noi_dung), &tags, &[zip]).await?);
            cap_nhat_moc_don(gc, &k.tab, &d.id, GUI_CHECK, Some(&tags[0].ten), false, Some(chi)).await
        }
        Loai::HoanThanh => {
            let ten = match da_dinh {
                Some(t) => t.clone(),
                None => {
                    let zip = tin_chuoi_don::dong_goi(&k.tm, ma)?;
                    let co = ten_tep_don(gc, &k.tab, &d).await?;
                    let t = gc.them_tep_don(&k.tab.list_url, &k.tab.list_id, &d.id, &zip, &co).await.map_err(|e| format!("Chưa đính được gói vào đơn, chưa gửi tin: {e}"))?;
                    *da_dinh = Some(t.ten.clone());
                    t.ten
                }
            };
            bao.push(format!("Đã đính {ten} vào đơn {ma}."));
            // đính tệp làm đổi phiên bản dòng đơn
            if let Some(x) = tai_lai(gc, k).await? {
                don.etag = x.etag;
            }
            let chu = if ten == k.goi { noi_dung.to_string() } else { noi_dung.replace(&k.goi, &ten) };
            bao.push(
                gui_chuoi(gc, &k.tab, &k.cots, &k.ds, &don, &ghep_tag(&tags, &chu), &tags, &[])
                    .await
                    .map_err(|e| format!("Đã đính {ten} vào đơn nhưng CHƯA gửi được tin: {e}"))?,
            );
            let dem = dem_csv(&k.tm, ma);
            sua_cot_don(gc, &k.tab, &d.id, false, Some(chi), &HashMap::new(), |c, x| Ok(tinh_hoan_thanh(c, x, dem, chrono::Local::now()))).await
        }
    };
    match kq_cot {
        Ok(v) => bao.extend(v.into_iter().map(|b| format!("Cột đơn — {b}"))),
        Err(e) => bao.push(format!("⚠ Đã gửi nhưng không cập nhật được cột đơn: {e}")),
    }
    Ok(bao)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    #[test]
    fn chan_ai_gui_check() {
        let tm = std::env::temp_dir().join(format!("ohta_gui_check_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tm);
        std::fs::create_dir_all(&tm).unwrap();
        let k = |cty: &str| kiem_check(&tm, "999999", false, cty);
        assert!(k("A").unwrap().contains("999999-s.dxf"));
        ghi(&tm, "999999-s.dxf", 10);
        assert!(k("A").unwrap().contains("999999-番号.pdf"));
        ghi(&tm, "999999-番号.PDF", 0);
        assert!(k("A").unwrap().contains("999999.csv"));
        assert_eq!(k("  "), None); // đơn chưa ghi công ty: không đòi CSV
        ghi(&tm, "999999.csv", 5);
        assert!(k("").unwrap().contains("mới hơn")); // CSV cũ hơn -s thì chặn dù không ghi công ty
        ghi(&tm, "999999.csv", 20);
        assert_eq!(k("A"), None); // không cần file A, PDF
        assert_eq!(kiem_check(&tm, "999999", true, "A"), kiem_tep(&tm, "999999", true)); // GURO giữ luật cũ

        // repeat một phần: thêm -rp.csv khớp quyết định và PDF tấm repeat
        use ohta_teams_ai::tham_khao::{csv_rp, ghi as ghi_tk, TamSo, ThamKhao, MOI, REPEAT};
        let t = |q: &str| TamSo { quyet: q.into(), chon: "X-1".into(), q: "1".into(), ..Default::default() };
        ghi_tk(&tm, &ThamKhao { tam: vec![t(REPEAT), t(MOI)], ..Default::default() }).unwrap();
        ai_don::ghi_chi_tiet_don(&tm, &Default::default()).unwrap();
        assert!(k("A").unwrap().contains("999999-rp.csv"));
        std::fs::write(tm.join("999999-rp.csv"), csv_rp(&[("X-1".into(), 1, vec![0])])).unwrap();
        assert!(k("A").unwrap().contains("999999.pdf"));
        ghi(&tm, "999999.pdf", 0);
        assert_eq!(k("A"), None);
        std::fs::remove_dir_all(&tm).unwrap();
    }

    fn ghi(tm: &Path, ten: &str, giay: u64) {
        std::fs::write(tm.join(ten), b"x").unwrap();
        let f = std::fs::File::options().write(true).open(tm.join(ten)).unwrap();
        f.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000 + giay)).unwrap();
    }

    #[test]
    fn chan_khi_thieu_hoac_cu() {
        let tm = std::env::temp_dir().join(format!("ohta_gui_don_{}", std::process::id()));
        std::fs::create_dir_all(&tm).unwrap();
        assert!(kiem_tep(&tm, "999999", false).unwrap().contains("999999.csv"));
        ghi(&tm, "999999.csv", 0);
        // GURO: không cần file A, cần PDF nằm trong gói
        ghi(&tm, "999999-番号.pdf", 0);
        ghi(&tm, "999999-20261127 (1).pdf", 0);
        assert!(kiem_tep(&tm, "999999", true).is_some());
        ghi(&tm, "999999-20261127.pdf", 0);
        assert_eq!(kiem_tep(&tm, "999999", true), None);
        // đơn thường
        assert!(kiem_tep(&tm, "999999", false).unwrap().contains("-A.dxf"));
        ghi(&tm, "999999-A.dxf", 10);
        assert!(kiem_tep(&tm, "999999", false).unwrap().contains("999999.pdf"));
        ghi(&tm, "999999.pdf", 10);
        ghi(&tm, "999999-s.dxf", 5);
        assert_eq!(kiem_tep(&tm, "999999", false), None);
        ghi(&tm, "999999-s.dxf", 20);
        assert!(kiem_tep(&tm, "999999", false).unwrap().contains("mới hơn"));
        std::fs::remove_dir_all(&tm).unwrap();
    }
}
