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
    /// Tạo <đơn>-A.dxf sau khi quét (khi không còn lỗi / cảnh báo ngoài giá); nét ケガキ / スリット ngoài hình chính là lỗi
    pub tao_file_a: bool,
    /// In <đơn>.pdf (mỗi tấm 1 trang A3, ô 材料寸法チェック) khi không còn lỗi / cảnh báo ngoài giá
    pub in_pdf: bool,
    /// Bảng nét ohta_mau (giữ màu, như OHTA_XUAT_DON chạy tự động); không thì in đen (như gro.ctb)
    pub pdf_mau: bool,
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
            tao_file_a: false,
            in_pdf: false,
            pdf_mau: true,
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
    /// Phần file A cần: handle + hộp khung, biên ngoài / lỗ (khi hình không lỗi), hộp cụm F-name
    pub handle: u64,
    pub khung_hop: (f64, f64, f64, f64),
    pub bien_ngoai: Option<Vec<(f64, f64)>>,
    pub lo: Vec<Vec<(f64, f64)>>,
    pub fname_hop: Option<(f64, f64, f64, f64)>,
}

#[derive(Debug, Default, serde::Serialize)]
pub struct KetQua {
    pub so_tam: usize,
    pub data: Option<PathBuf>,
    pub csv: Option<PathBuf>,
    pub file_a: Option<PathBuf>,
    /// Giờ sửa (ticks UTC kiểu .NET) của file A lúc ghi; khác đi tức là đã bị sửa tay (như moc_a của C#)
    pub moc_a: i64,
    pub pdf: Option<PathBuf>,
    pub moc_pdf: i64,
    pub loi: Vec<String>,
    /// Cảnh báo hình / bẻ / Tapu: chặn tạo file A như C#
    pub canh_bao: Vec<String>,
    /// Cảnh báo giá: không chặn file A
    pub canh_bao_gia: Vec<String>,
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
pub fn quet(dxf: &Path, cd: &CaiDat, cu: &HashMap<String, ThongTinTam>, gia: &GiaDon, khong_can_z: &dyn Fn(&str) -> bool) -> Result<(crate::Drawing, Vec<DongTam>), String> {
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
    let mut hinh_tam: HashMap<u64, (Option<Vec<(f64, f64)>>, Vec<Vec<(f64, f64)>>)> = HashMap::new();
    for h in &hinh {
        let r = csv_hinh::chay(h, &chu_quanh, &dan, cd.dung_sai, che_do, cd.tao_file_a);
        if let Some(t) = r.tam {
            quet.insert(h.handle_khung, t);
        }
        if !r.loi.is_empty() {
            loi_hinh.insert(h.handle_khung, r.loi.join("\n"));
        }
        canh_bao.insert(h.handle_khung, r.canh_bao);
        hinh_tam.insert(h.handle_khung, (r.bien_ngoai, r.lo));
    }
    // DongTam mới cho khung k: phần file A cần lấy từ kết quả hình
    let dong_tam = |k: &KhungTho, ten: Option<String>, tam: Option<Tam>, loi: Option<String>, bo_qua: bool, canh_bao: Vec<String>, dong_fname: Vec<String>| {
        let (bien_ngoai, lo) = hinh_tam.get(&k.handle).cloned().unwrap_or_default();
        let fname_hop = hinh.iter().find(|h| h.handle_khung == k.handle).and_then(|h| {
            let c = &h.chu_fname;
            (!c.is_empty()).then(|| {
                let f = |g: fn(f64, f64) -> f64, v: &dyn Fn(&csv_hinh::ChuHinh) -> f64| c.iter().map(v).reduce(g).unwrap();
                (f(f64::min, &|x| x.min_x), f(f64::min, &|x| x.min_y), f(f64::max, &|x| x.max_x), f(f64::max, &|x| x.max_y))
            })
        });
        DongTam { ten, tam, loi, bo_qua, canh_bao, dong_fname, handle: k.handle, khung_hop: (k.min_x, k.min_y, k.max_x, k.max_y), bien_ngoai, lo, fname_hop }
    };

    let mut loi_ds = Vec::new();
    let mut tot: Vec<(Tam, DongTam)> = Vec::new();
    for k in khung.iter().filter(|k| csv_khung::co_fname(k)) {
        let dong_fname = csv_khung::dong_fname(k);
        if csv_khung::la_khung_chu_thich(k) {
            loi_ds.push(dong_tam(k, None, None, Some("Bỏ qua: khung chú thích, không tính vào CSV.".into()), true, vec![], dong_fname));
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
                tot.push((tam.clone(), dong_tam(k, Some(tam.khung.n.clone()), Some(tam), lh, false, cb, dong_fname)));
            }
            Err(e) => {
                let khac = if lh.is_some() && e == csv_xuat::LOI_CHUA_CO_THONG_TIN { None } else { Some(e) };
                loi_ds.push(dong_tam(k, ten, None, noi(lh, khac), false, cb, dong_fname));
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
    Ok((d, ds))
}

/// Giờ sửa của tệp theo ticks UTC của .NET (File.GetLastWriteTimeUtc(f).Ticks); không có tệp → 0.
pub fn moc_tep(f: &Path) -> i64 {
    std::fs::metadata(f)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| (d.as_nanos() / 100) as i64 + 621_355_968_000_000_000)
}

/// XuatDon.TepRa: chưa có, hoặc vẫn đúng bản lệnh ghi lần trước (mốc khớp) → ghi đè; đã sửa tay → "<tên> (2)".
pub fn tep_ra(f: &Path, moc_cu: i64) -> PathBuf {
    if !f.exists() || (moc_cu != 0 && moc_tep(f) == moc_cu) {
        return f.to_path_buf();
    }
    f.with_file_name(format!("{} (2).{}", f.file_stem().unwrap_or_default().to_string_lossy(), f.extension().unwrap_or_default().to_string_lossy()))
}

/// Tạo file A từ kết quả quét (TaoNhanh của C#). Lỗi → danh sách lỗi, không ghi gì.
fn xuat_file_a(d: &crate::Drawing, ds: &[DongTam], f: &Path) -> Result<(), Vec<String>> {
    let mut tam = Vec::new();
    let mut loi = Vec::new();
    for x in ds.iter().filter(|x| !x.bo_qua) {
        let Some(t) = &x.tam else { continue };
        let cho = match (&x.bien_ngoai, x.fname_hop, t.khung.y.parse::<f64>()) {
            (Some(ngoai), Some(h), Ok(y)) => crate::file_a::tim_cho(ngoai, &x.lo, h.2 - h.0, h.3 - h.1, y).map(|c| (c, h)),
            _ => None,
        };
        match cho {
            Some((c, h)) => tam.push(crate::file_a::TamFileA {
                handle_khung: x.handle,
                ten: t.khung.n.clone(),
                khung: x.khung_hop,
                goc: (h.0, h.1),
                ti_le: c.ti_le,
                den: (c.x, c.y),
                dong_fname: x.dong_fname.clone(),
            }),
            None => loi.push(format!("{}: Không đặt được F-name vào phần thịt sau {} lần thu nhỏ. Kiểm tra lại hình.", t.khung.n, crate::file_a::SO_LAN_THU)),
        }
    }
    if !loi.is_empty() {
        return Err(loi);
    }
    let a = crate::file_a::tao(d, &tam)?;
    crate::file_a::ghi(&a, f).map_err(|e| vec![e])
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
    let (d_s, ds) = quet(dxf, cd, &cu, &gia, khong_can_z)?;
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
    let mut tam: Vec<Tam> = ds.iter().filter_map(|d| d.tam.clone()).collect();
    kq.so_tam = tam.len();
    if tam.is_empty() {
        kq.trang_thai = "Không có tấm đọc được. Giữ nguyên file data.".into();
        return Ok(kq);
    }
    if let Some(f) = tinh_gia {
        kq.canh_bao_gia.extend(f(&mut tam, &gia));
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
    if !cd.tao_file_a && !cd.in_pdf {
        return Ok(kq);
    }
    // TaoNhanh của C#: còn lỗi / cảnh báo (trừ giá) thì không tạo file A và PDF
    if !kq.canh_bao.is_empty() {
        kq.trang_thai += &format!(" Còn {} cảnh báo, chưa tạo file A và PDF.", kq.canh_bao.len());
        return Ok(kq);
    }
    // mốc lần ghi trước (ai\xuat_don.json): file chưa bị sửa tay thì ghi đè, đã sửa thì ghi "(2)"
    let moc = std::fs::read_to_string(tm.join("ai").join("xuat_don.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(s.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default();
    let ten = |f: &Path| f.file_name().unwrap_or_default().to_string_lossy().into_owned();
    if cd.tao_file_a {
        let f_a = tep_ra(&tm.join(format!("{ma}-A.dxf")), moc["moc_a"].as_i64().unwrap_or(0));
        match xuat_file_a(&d_s, &ds, &f_a) {
            Ok(()) => {
                kq.moc_a = moc_tep(&f_a);
                kq.trang_thai += &format!(" Đã tạo {}.", ten(&f_a));
                kq.file_a = Some(f_a);
            }
            Err(l) => {
                kq.trang_thai += &format!(" {} lỗi khi tạo file A, chưa tạo file A và PDF.", l.len());
                kq.loi.extend(l);
                return Ok(kq);
            }
        }
    }
    if cd.in_pdf {
        // tấm gia công (bẻ, pitchi, vát, Tapu, Sara, cuộn) in trước, giữ thứ tự danh sách
        let theo_thu_tu: Vec<&DongTam> = ds.iter().filter(|x| !x.bo_qua && x.tam.is_some()).collect();
        let gia_cong = |x: &&DongTam| x.tam.as_ref().is_some_and(|t| la_tam_gia_cong(&t.tt));
        let khung: Vec<(f64, f64, f64, f64)> =
            theo_thu_tu.iter().filter(|x| gia_cong(x)).chain(theo_thu_tu.iter().filter(|x| !gia_cong(x))).map(|x| x.khung_hop).collect();
        let f_pdf = tep_ra(&tm.join(format!("{ma}.pdf")), moc["moc_pdf"].as_i64().unwrap_or(0));
        match crate::pdf_cap::in_khung(&d_s, &khung, cd.pdf_mau).and_then(|b| {
            let tam_f = f_pdf.with_extension("pdf.tmp");
            std::fs::write(&tam_f, b).and_then(|_| std::fs::rename(&tam_f, &f_pdf)).map_err(|e| format!("{}: {e} (PDF đang mở?)", f_pdf.display()))
        }) {
            Ok(()) => {
                kq.moc_pdf = moc_tep(&f_pdf);
                kq.trang_thai += &format!(" Đã in {} ({} trang).", ten(&f_pdf), khung.len());
                kq.pdf = Some(f_pdf);
            }
            Err(e) => kq.loi.push(format!("Không in được PDF: {e}")),
        }
    }
    Ok(kq)
}

/// PhanTichKhung.LaTamGiaCong: có bẻ, pitchi, vát, Tapu, Sara hoặc cuộn (chỉ có lỗ thì không).
pub fn la_tam_gia_cong(t: &ThongTinTam) -> bool {
    !t.duong_be.is_empty() || t.pitchi_so_lan > 0 || t.vat > 0 || t.tappu > 0 || t.sara > 0 || csv_hinh::loai_cuon(&t.loai_gia_cong) != "0"
}
