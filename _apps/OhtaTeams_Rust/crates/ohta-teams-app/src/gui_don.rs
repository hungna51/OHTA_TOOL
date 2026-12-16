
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
    pub goi: String,
    pub cot: Vec<(String, String)>,
    pub chan: Option<String>,
    pub can_xac_nhan: bool,
    /// Gửi hoàn thành đơn thường: file thiếu (tự làm) và file cũ hơn -s.dxf (hỏi chạy lại / giữ nguyên).
    pub cap: crate::tu_cap::PhanTich,
}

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

pub fn kiem_tep(tm: &Path, ma: &str, guro: bool) -> Option<String> {
    if let Some(l) = crate::don_tham_khao::chan_gui(tm, ma) {
        return Some(l);
    }
    if ohta_teams_ai::tham_khao::repeat_het(tm) {
        return None;
    }
    if !guro {
        return None; // đơn thường: thiếu / cũ file CSV, A, PDF do tự CAP lo (tu_cap), kiểm lại bằng kiem_sau_cap
    }
    let ten = ten_an_toan(ma);
    if !tm.join(format!("{ten}.csv")).is_file() {
        return Some(format!("Thiếu {ten}.csv. CAP lại rồi gửi."));
    }
    let co_pdf = tin_chuoi_don::tep_dong_goi(tm).iter().any(|f| {
        let n = f.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        n.ends_with(".pdf") && n.starts_with(&ten.to_lowercase()) && !n.contains("番号")
    });
    (!co_pdf).then(|| format!("Gói gửi chưa có PDF của đơn ({ten}….pdf; tên có \" (\" không được đóng gói)."))
}

/// Đơn thường sau khi tự CAP: đủ CSV, A.dxf, PDF mới được gửi.
pub fn kiem_sau_cap(tm: &Path, ma: &str) -> Option<String> {
    let ten = ten_an_toan(ma);
    [format!("{ten}.csv"), format!("{ten}-A.dxf"), format!("{ten}.pdf")].into_iter().find(|t| !tm.join(t).is_file()).map(|t| format!("Thiếu {t} sau khi CAP. CAP lại rồi gửi."))
}

/// Chạy tu_cap::chay ở luồng nền, đẩy nhãn từng bước về `tien_do` (luồng giao diện).
pub async fn chay_cap_nen(tm: &Path, y: crate::tu_cap::YeuCau, tien_do: &mut dyn FnMut(&str)) -> Result<Vec<String>, String> {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    let tm = tm.to_path_buf();
    let h = tokio::task::spawn_blocking(move || crate::tu_cap::chay(&tm, y, &mut |s| drop(tx.send(s.to_string()))));
    while let Some(m) = rx.recv().await {
        tien_do(&m);
    }
    h.await.map_err(|e| format!("CAP dừng giữa chừng: {e}"))?
}

fn dem_csv(tm: &Path, ma: &str) -> Option<DemTam> {
    std::fs::read(tm.join(format!("{}.csv", ten_an_toan(ma)))).ok().map(|b| dem_tam(&b))
}

pub fn tin_check(g: &Path, tm: &Path, ma: &str, nhan_ai: &str) -> String {
    let mau = std::fs::read_to_string(g.join("_apps").join("OhtaTeams").join("data").join("mau_tin_don.txt"))
        .unwrap_or_else(|_| tin_chuoi_don::MAU_MAC_DINH.to_string());
    let sua_tay = tin_chuoi_don::s_da_sua_tay(&ai_don::file_s(tm, ma), &tm.join("ai").join("gom_s.moc"));
    let mau = if ohta_teams_ai::tham_khao::repeat_het(tm) { mau.lines().filter(|l| !l.contains("-s.dxf")).collect::<Vec<_>>().join("\n") } else { mau };
    let chu = tin_chuoi_don::ghep(&mau, ma, nhan_ai, sua_tay, ai_don::doc_chi_tiet(tm).as_ref());
    format!("{chu}\n{}", ohta_teams_ai::tham_khao::tin(tm)).trim().to_string()
}

pub fn cot_check(cots: &[CotList], d: &DonTeams, ten: &str) -> Vec<(String, String)> {
    let ma = (!ten.is_empty() && d.check.trim() != ten).then_some("?");
    let (doi, bao) = tinh_moc_don(cots, d, GUI_CHECK, ma, Some(ten));
    doi.iter()
        .filter_map(|(c, _)| bao.iter().find(|b| b.starts_with(&format!("{}:", c.tieu_de))).map(|b| (c.ten.clone(), b.clone())))
        .collect()
}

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
    anh: &[Vec<u8>],
    tep: &[PathBuf],
) -> Result<String, String> {
    let chuoi = chuoi_don(tab, d);
    let nhom = nhom_gui(gc, tab, chuoi.as_ref()).await?;
    if let Some(c) = &chuoi {
        gc.tra_loi(&nhom.0, c, noi_dung, tags, anh, tep, &d.title).await.map_err(|e| e.to_string())?;
        return Ok(format!("Đã gửi lên chuỗi đơn {}.", d.title));
    }
    let kenh = HoiThoai { conv_id: String::new(), channel_id: tab.kenh_id.clone(), team_internal_id: String::new() };
    let tab_don = gc.tab_don(&tab.nhom_id, &tab.kenh_id, &tab.tab_ten, Some(&tab.list_url)).await.ok().flatten();
    let ten_nguoi: HashMap<String, String> = danh_ba(ds, cots).into_iter().collect();
    let (_, tb, _) = gc
        .tao_chuoi_cho_don(tab, tab_don.as_ref(), d, ds, &kenh, &nhom.0, &nhom.1, noi_dung, tags, anh, tep, cots, &ten_nguoi)
        .await
        .map_err(|e| e.to_string())?;
    Ok(tb)
}

pub async fn chuan_bi(gc: &GraphClient, g: &Path, ma: &str, loai: Loai, tm: &Path) -> Result<KeHoach, String> {
    let (tab, cots, ds, don) = crate::cs_cli::tim_don(gc, ma).await?;
    lap_ke_hoach(gc, g, tab, cots, ds, don, loai, tm).await
}

fn ten_tu_danh_ba(danh_ba: &[(String, String)], id: &str) -> String {
    danh_ba
        .iter()
        .find(|(k, _)| k == id)
        .map(|(_, v)| v.clone())
        .unwrap_or_else(|| format!("#{id}"))
}

pub async fn chuan_bi_nhanh(
    gc: &GraphClient,
    g: &Path,
    ma: &str,
    loai: Loai,
    tm: &Path,
    san: Option<(TabDaChon, Vec<CotList>, Vec<DonTeams>, DonTeams)>,
    danh_ba: &[(String, String)],
) -> Result<KeHoach, String> {
    if let Some((tab, cots, ds, don_cu)) = san {
        if let Ok(js) = gc.tai_mot_don(&tab.site_id, &tab.list_id, &don_cu.id).await {
            if let Some(mut don_moi) = doc_don(&js, &cots, &khop_cot(&cots), &|id| ten_tu_danh_ba(danh_ba, id)).into_iter().next() {
                if don_moi.web_url.is_empty() {
                    don_moi.web_url = don_cu.web_url;
                }
                if don_moi.check.starts_with('#') && !don_cu.check.is_empty() {
                    don_moi.check = don_cu.check;
                }
                return lap_ke_hoach(gc, g, tab, cots, ds, don_moi, loai, tm).await;
            }
        }
    }
    chuan_bi(gc, g, ma, loai, tm).await
}

async fn lap_ke_hoach(
    gc: &GraphClient,
    g: &Path,
    tab: TabDaChon,
    cots: Vec<CotList>,
    ds: Vec<DonTeams>,
    don: DonTeams,
    loai: Loai,
    tm: &Path,
) -> Result<KeHoach, String> {
    let ma = don.title.trim().to_string();
    let tt = trang_thai(&cots, &don);
    let guro = la_guro(&cots, &don);
    let chan = if dang_stop(&tt) {
        Some("Đơn đang STOP, không gửi được.".into())
    } else if loai == Loai::HoanThanh {
        kiem_tep(tm, &ma, guro)
    } else {
        None
    };
    let cap = if loai == Loai::HoanThanh && chan.is_none() && !guro && !ohta_teams_ai::tham_khao::repeat_het(tm) { crate::tu_cap::phan_tich(tm, &ma) } else { Default::default() };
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
    Ok(KeHoach { loai, tm: tm.to_path_buf(), tab, cots, ds, don, tag, noi_dung, goi, cot, chan, can_xac_nhan, cap })
}

async fn ten_tep_don(gc: &GraphClient, tab: &TabDaChon, d: &DonTeams) -> Result<Vec<String>, String> {
    let t = gc.tep_cua_don(&tab.list_url, &tab.list_id, &d.id).await.map_err(|e| format!("Không đọc được tệp đính kèm của đơn: {e}"))?;
    Ok(t.into_iter().map(|x| x.ten).collect())
}

async fn tai_lai(gc: &GraphClient, k: &KeHoach) -> Result<Option<DonTeams>, String> {
    let js = gc.tai_mot_don(&k.tab.site_id, &k.tab.list_id, &k.don.id).await.map_err(|e| e.to_string())?;
    Ok(doc_don(&js, &k.cots, &khop_cot(&k.cots), &|id| format!("#{id}")).into_iter().next())
}

/// `chay_lai`: trả lời câu hỏi "file S mới hơn" (None = chưa trả lời; bắt buộc khi có file cũ).
/// `tien_do`: nhận nhãn từng bước (Chờ…, CAP, Gộp repeat, Zip, Gửi).
#[allow(clippy::too_many_arguments)]
pub async fn gui(
    gc: &GraphClient,
    k: &KeHoach,
    ten_tag: &[String],
    noi_dung: &str,
    chi: &[String],
    da_tra_loi: bool,
    chay_lai: Option<bool>,
    da_dinh: &mut Option<String>,
    tien_do: &mut dyn FnMut(&str),
) -> Result<Vec<String>, String> {
    if ten_tag.is_empty() {
        return Err("Chọn ít nhất một người tag.".into());
    }
    if noi_dung.trim().is_empty() {
        return Err("Nhập nội dung tin.".into());
    }
    let ma = k.don.title.trim();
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
    let mut bao = Vec::new();
    if k.loai == Loai::HoanThanh && !guro && !ohta_teams_ai::tham_khao::repeat_het(&k.tm) {
        let pt = crate::tu_cap::phan_tich(&k.tm, ma);
        if pt.cu.any() && chay_lai.is_none() {
            return Err(format!("{}-s.dxf mới hơn {}: chọn chạy lại hoặc giữ nguyên.", ten_an_toan(ma), pt.cu.ten_tep(ma)));
        }
        let y = pt.thieu.hop(if chay_lai == Some(true) { pt.cu } else { Default::default() });
        if y.any() {
            let ds = y.ten_tep(ma);
            bao.extend(chay_cap_nen(&k.tm, y, tien_do).await?);
            bao.push(format!("Đã CAP: {ds}."));
        }
        if let Some(l) = kiem_sau_cap(&k.tm, ma) {
            return Err(l);
        }
    }
    let mut don = DonTeams { etag: d.etag.clone(), ..k.don.clone() };
    let kq_cot = match k.loai {
        Loai::Check => {
            tien_do("Zip");
            let zip = tin_chuoi_don::dong_goi_tep(&k.tm, ma, &tin_chuoi_don::tep_gui_check(&k.tm, ma, guro))?;
            bao.push(gui_chuoi(gc, &k.tab, &k.cots, &k.ds, &don, &ghep_tag(&tags, noi_dung), &tags, &[], &[zip]).await?);
            cap_nhat_moc_don(gc, &k.tab, &d.id, GUI_CHECK, Some(&tags[0].ten), false, Some(chi)).await
        }
        Loai::HoanThanh => {
            let ten = match da_dinh {
                Some(t) => t.clone(),
                None => {
                    tien_do("Zip");
                    let zip = tin_chuoi_don::dong_goi(&k.tm, ma)?;
                    let co = ten_tep_don(gc, &k.tab, &d).await?;
                    let t = gc.them_tep_don(&k.tab.list_url, &k.tab.list_id, &d.id, &zip, &co).await.map_err(|e| format!("Chưa đính được gói vào đơn, chưa gửi tin: {e}"))?;
                    *da_dinh = Some(t.ten.clone());
                    t.ten
                }
            };
            bao.push(format!("Đã đính {ten} vào đơn {ma}."));
            tien_do("Gửi");
            if let Some(x) = tai_lai(gc, k).await? {
                don.etag = x.etag;
            }
            let chu = if ten == k.goi { noi_dung.to_string() } else { noi_dung.replace(&k.goi, &ten) };
            bao.push(
                gui_chuoi(gc, &k.tab, &k.cots, &k.ds, &don, &ghep_tag(&tags, &chu), &tags, &[], &[])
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
        assert_eq!(k("  "), None);
        ghi(&tm, "999999.csv", 5);
        assert!(k("").unwrap().contains("mới hơn"));
        ghi(&tm, "999999.csv", 20);
        assert_eq!(k("A"), None);
        assert_eq!(kiem_check(&tm, "999999", true, "A"), kiem_tep(&tm, "999999", true));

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
        // đơn Guro: vẫn chặn cứng khi thiếu CSV / PDF
        assert!(kiem_tep(&tm, "999999", true).unwrap().contains("999999.csv"));
        ghi(&tm, "999999.csv", 0);
        ghi(&tm, "999999-番号.pdf", 0);
        ghi(&tm, "999999-20261127 (1).pdf", 0);
        assert!(kiem_tep(&tm, "999999", true).is_some());
        ghi(&tm, "999999-20261127.pdf", 0);
        assert_eq!(kiem_tep(&tm, "999999", true), None);
        // đơn thường: thiếu / cũ do tự CAP lo, kiem_tep không chặn; kiem_sau_cap kiểm lại sau khi CAP
        assert_eq!(kiem_tep(&tm, "999999", false), None);
        assert!(kiem_sau_cap(&tm, "999999").unwrap().contains("-A.dxf"));
        ghi(&tm, "999999-A.dxf", 10);
        assert!(kiem_sau_cap(&tm, "999999").unwrap().contains("999999.pdf"));
        ghi(&tm, "999999.pdf", 10);
        assert_eq!(kiem_sau_cap(&tm, "999999"), None);
        std::fs::remove_dir_all(&tm).unwrap();
    }
}
