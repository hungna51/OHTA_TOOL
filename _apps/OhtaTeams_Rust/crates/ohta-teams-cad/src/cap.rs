//! Luồng quét + xuất CSV của CSVTOOL (`CsvTabViewModel.QuetCad` → `SauQuet` → `LuuData` → `XuatTuDong`) trên CadCraft:
//! quét toàn bản vẽ S, ghép với số đã nhập trong data\<đơn>-data.csv, ghi lại data và <đơn>.csv khi không còn tấm lỗi.
//! Giá: `tinh_gia` (tuỳ chọn) chạy trước khi ghi, như TinhGiaSauQuet; không có thì giữ giá đang có.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::csv_hinh::{self, ThongTinTam};
use crate::csv_khung::{self, KhungTho};
use crate::csv_xuat::{self, GiaDon, KieuSapXep, Tam};

#[derive(Debug, Clone)]
pub struct CaiDat {
    pub lop_khung: String,
    pub lop_dim: String,
    pub lop_tapu: String,
    pub sap_xep: KieuSapXep,
    /// CaiDat.CheDoTinh trên máy; -gia.json của đơn có CheDoTinh thì ưu tiên
    pub che_do_tinh: i32,
    pub dung_sai: f64,
    pub buoc_spline: f64,
}

impl Default for CaiDat {
    fn default() -> Self {
        Self {
            lop_khung: csv_khung::LOP_KHUNG_MAC_DINH.into(),
            lop_dim: csv_khung::LOP_DIM_MAC_DINH.into(),
            lop_tapu: csv_hinh::LOP_TAPU_MAC_DINH.into(),
            sap_xep: KieuSapXep::TraiSangPhai,
            che_do_tinh: 0,
            dung_sai: csv_hinh::DUNG_SAI_KHE_HO,
            buoc_spline: csv_hinh::BUOC_SPLINE,
        }
    }
}

/// Một khung trên bản vẽ sau khi ghép (DongTam của C#).
#[derive(Debug, Clone)]
pub struct DongTam {
    pub ten: Option<String>,
    pub tam: Option<Tam>,
    /// Lỗi chặn xuất (hình học + F-name + vát / pitchi + tên trùng), mỗi lỗi 1 dòng
    pub loi: Option<String>,
    pub bo_qua: bool,
    pub canh_bao: Vec<String>,
    pub dong_fname: Vec<String>,
}

#[derive(Debug, Default, serde::Serialize)]
pub struct KetQua {
    pub so_tam: usize,
    pub data: Option<PathBuf>,
    pub csv: Option<PathBuf>,
    pub loi: Vec<String>,
    pub canh_bao: Vec<String>,
    pub trang_thai: String,
}

fn noi(a: Option<String>, b: Option<String>) -> Option<String> {
    match (a, b) {
        (None, b) => b,
        (a, None) => a,
        (Some(a), Some(b)) => Some(format!("{a}\n{b}")),
    }
}

/// Quét toàn bản vẽ S và ghép thông tin tấm (QuetCad + SauQuet, không ghi file).
pub fn quet(dxf: &Path, cd: &CaiDat, cu: &HashMap<String, ThongTinTam>, gia: &GiaDon, khong_can_z: &dyn Fn(&str) -> bool) -> Result<Vec<DongTam>, String> {
    let d = crate::doc(dxf)?;
    let (khung, dimzin) = csv_khung::quet(&d, &csv_khung::tat_ca_khung(&d, &cd.lop_khung));
    if !khung.iter().any(|k| csv_khung::co_fname(k) && !csv_khung::la_khung_chu_thich(k)) {
        return Err("Bản vẽ không có khung tấm.".into());
    }
    let che_do = gia.che_do_tinh.unwrap_or(cd.che_do_tinh);
    let mot_n: Vec<KhungTho> = khung.iter().filter(|k| csv_khung::so_dong_n(k) == 1).cloned().collect();
    let (hinh, chu_quanh, dan) = csv_hinh::doc_hinh(&d, &mot_n, &cd.lop_khung, &cd.lop_tapu, cd.buoc_spline);
    let mut quet: HashMap<u64, ThongTinTam> = HashMap::new();
    let mut loi_hinh: HashMap<u64, String> = HashMap::new();
    let mut canh_bao: HashMap<u64, Vec<String>> = HashMap::new();
    for h in &hinh {
        let r = csv_hinh::chay(h, &chu_quanh, &dan, cd.dung_sai, che_do);
        if let Some(t) = r.tam {
            quet.insert(h.handle_khung, t);
        }
        if !r.loi.is_empty() {
            loi_hinh.insert(h.handle_khung, r.loi.join("\n"));
        }
        canh_bao.insert(h.handle_khung, r.canh_bao);
    }

    let mut loi_ds = Vec::new();
    let mut tot: Vec<(Tam, DongTam)> = Vec::new();
    for k in khung.iter().filter(|k| csv_khung::co_fname(k)) {
        let dong_fname = csv_khung::dong_fname(k);
        if csv_khung::la_khung_chu_thich(k) {
            loi_ds.push(DongTam { ten: None, tam: None, loi: Some("Bỏ qua: khung chú thích, không tính vào CSV.".into()), bo_qua: true, canh_bao: vec![], dong_fname });
            continue;
        }
        let cb = canh_bao.remove(&k.handle).unwrap_or_default();
        let lh = loi_hinh.get(&k.handle).cloned();
        let ten = dong_fname.iter().find(|d| d.starts_with("N=") && d.len() > 2).map(|d| d[2..].to_string());
        // PhanTichKhung.Ghep
        let r = csv_khung::doc_fname_dim(k, &cd.lop_dim, dimzin).and_then(|t| {
            let da_co = cu.get(&t.n);
            let tt = match quet.get(&k.handle) {
                Some(moi) => csv_xuat::giu_gia_tri_nhap_tay(moi.clone(), da_co),
                None => da_co.cloned().ok_or_else(|| csv_xuat::LOI_CHUA_CO_THONG_TIN.to_string())?,
            };
            Ok(Tam { khung: t, tt })
        });
        match r {
            Ok(mut tam) => {
                // GiaDon.GiuSuaTay: chế độ tính chọn riêng được giữ
                if let (Some(g), Some(c)) = (gia.tam.get(&tam.khung.n), cu.get(&tam.khung.n)) {
                    if quet.contains_key(&k.handle) && g.che_do_rieng {
                        tam.tt.che_do_tinh = c.che_do_tinh.clone();
                    }
                }
                if let Some(h) = hinh.iter().find(|h| h.handle_khung == k.handle).filter(|_| quet.contains_key(&k.handle)) {
                    let be = csv_hinh::be_tu_fname(&dong_fname);
                    let (x, y, t) = (tam.khung.x.clone(), tam.khung.y.clone(), tam.khung.t.clone());
                    csv_hinh::them_cuon_tu_hinh(&mut tam.tt, &x, &y, &t, h, &be);
                }
                tot.push((tam.clone(), DongTam { ten: Some(tam.khung.n.clone()), tam: Some(tam), loi: lh, bo_qua: false, canh_bao: cb, dong_fname }));
            }
            Err(e) => {
                let khac = if lh.is_some() && e == csv_xuat::LOI_CHUA_CO_THONG_TIN { None } else { Some(e) };
                loi_ds.push(DongTam { ten, tam: None, loi: noi(lh, khac), bo_qua: false, canh_bao: cb, dong_fname });
            }
        }
    }
    // thẻ lỗi trước, rồi tấm đã sắp xếp (_tatCa của C#)
    let theo_handle: HashMap<u64, DongTam> = tot.iter().map(|(t, d)| (t.khung.handle_khung, d.clone())).collect();
    let mut ds = loi_ds;
    ds.extend(csv_xuat::sap_xep(tot.into_iter().map(|x| x.0).collect(), cd.sap_xep).into_iter().map(|t| theo_handle[&t.khung.handle_khung].clone()));

    // DanhGiaLai: tên trùng → F-name → vát / pitchi
    let mut dem: HashMap<String, usize> = HashMap::new();
    for t in ds.iter().filter_map(|d| d.tam.as_ref()) {
        *dem.entry(t.khung.n.clone()).or_default() += 1;
    }
    for d in ds.iter_mut() {
        let Some(t) = &d.tam else { continue };
        let khac = if dem[&t.khung.n] > 1 {
            Some(format!("Tên tấm trùng: {}", t.khung.n))
        } else {
            csv_xuat::kiem_tra_dong_fname(&d.dong_fname, khong_can_z).or_else(|| csv_xuat::kiem_tra(&t.tt))
        };
        d.loi = noi(d.loi.take(), khac);
    }
    Ok(ds)
}

/// Quét + ghi data CSV + (không còn tấm lỗi) <đơn>.csv. `tinh_gia` (nếu có) tính lại giá các tấm trước khi ghi.
pub fn xuat_csv(
    dxf: &Path,
    cd: &CaiDat,
    khong_can_z: &dyn Fn(&str) -> bool,
    tinh_gia: Option<&dyn Fn(&mut [Tam], &GiaDon) -> Vec<String>>,
) -> Result<KetQua, String> {
    let tm = dxf.parent().ok_or("Không có thư mục bản vẽ")?.to_path_buf();
    let ma = csv_khung::ma_don(&dxf.file_name().unwrap_or_default().to_string_lossy());
    let (f_data, f_cuoi) = (csv_xuat::duong_data(&tm, &ma), csv_xuat::duong_cuoi(&tm, &ma));
    let gia = GiaDon::doc_file(&csv_xuat::duong_gia(&tm, &ma))?;
    let cu = if f_data.is_file() {
        let s = std::fs::read_to_string(&f_data).map_err(|e| format!("Không đọc được {}: {e}", f_data.display()))?;
        csv_xuat::doc_data(&s, Some(&gia))
    } else {
        HashMap::new()
    };
    let mut ds = quet(dxf, cd, &cu, &gia, khong_can_z)?;
    let mut kq = KetQua::default();
    for d in &ds {
        let ten = d.ten.clone().unwrap_or_else(|| "?".into());
        if let Some(l) = d.loi.as_ref().filter(|_| !d.bo_qua) {
            kq.loi.extend(l.lines().map(|x| format!("{ten}: {x}")));
        }
        kq.canh_bao.extend(d.canh_bao.iter().map(|x| format!("{ten}: {x}")));
    }
    if let Some(t) = csv_xuat::ten_trung(ds.iter().filter_map(|d| d.tam.as_ref())) {
        kq.trang_thai = format!("Tên tấm trùng \"{t}\". Sửa N rồi quét lại.");
        return Ok(kq);
    }
    let mut tam: Vec<Tam> = ds.iter_mut().filter_map(|d| d.tam.take()).collect();
    kq.so_tam = tam.len();
    if tam.is_empty() {
        kq.trang_thai = "Không có tấm đọc được. Giữ nguyên file data.".into();
        return Ok(kq);
    }
    if let Some(f) = tinh_gia {
        kq.canh_bao.extend(f(&mut tam, &gia));
    }
    // file data sắp mất dòng: giữ 1 bản để lấy lại số đã nhập nếu quét nhầm
    let con: std::collections::HashSet<&str> = tam.iter().map(|t| t.khung.n.as_str()).collect();
    if cu.keys().any(|n| !con.contains(n.as_str())) {
        std::fs::copy(&f_data, csv_xuat::duong_data_truoc_quet(&tm, &ma)).map_err(|e| format!("Không sao lưu được file data, chưa ghi: {e}"))?;
    }
    csv_xuat::ghi_cac_file(&tm, &[(f_data.clone(), csv_xuat::noi_dung_data(&tam))])?;
    kq.data = Some(f_data);
    if !kq.loi.is_empty() {
        kq.trang_thai = format!("Chưa cập nhật {ma}.csv: còn {} lỗi.", kq.loi.len());
        return Ok(kq);
    }
    csv_xuat::ghi_cac_file(&tm, &[(f_cuoi.clone(), csv_xuat::noi_dung_cuoi(&ma, &tam))])?;
    kq.trang_thai = format!("Đã cập nhật {ma}.csv ({} tấm).", tam.len());
    kq.csv = Some(f_cuoi);
    Ok(kq)
}
