//! Port 1:1 `TinhGia` + `BangGia` + `GiaVlDon` của CSVTOOL (07_CSV): công thức của web price-calc
//! (lib/calculate.ts + form cong-cu-tinh-tien). Repo public: không có giá thật trong mã.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::csv_hinh;
use crate::csv_xuat::{self, GiaDon, Tam};

/// Một dòng bảng giá theo vật liệu + độ dày (BangGiaVL). Tên trường như DataContract của C# (bản sao chung định dạng).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "PascalCase", default)]
pub struct DongBangGia {
    pub vat_lieu: String,
    pub do_day: f64,
    pub don_gia: f64,
    pub gia_uon: f64,
    pub gia_cat: f64,
    pub gia_mo_lo: f64,
    pub gia_tappu: f64,
    pub gia_vat: f64,
    pub ty_trong: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "PascalCase", default)]
pub struct CongTyDacBiet {
    pub don_gia_tam_don: f64,
    pub don_gia_tam_gia_cong: f64,
    pub so_sanh_gia_thuong: bool,
}

/// Toàn bộ dữ liệu giá (BangGia của C#).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct BangGia {
    /// DateTime của DataContractJsonSerializer ("/Date(…)/"), giữ nguyên
    pub cap_nhat: serde_json::Value,
    pub dong: Vec<DongBangGia>,
    pub cong_ty_uu_dai: BTreeMap<String, bool>,
    pub ten_nhat: BTreeMap<String, String>,
    pub dac_biet: BTreeMap<String, CongTyDacBiet>,
    #[serde(rename = "HeSoVL")]
    pub he_so_vl: BTreeMap<String, f64>,
    pub he_so_gia_cong: BTreeMap<String, f64>,
    pub pitchi_trong_luong: Vec<f64>,
    pub pitchi_chieu_dai: Vec<f64>,
    pub he_so_cuon: Vec<f64>,
    pub gia_toi_thieu: f64,
    pub bu_toi_da: f64,
}

pub const LOI_THIEU_CAI_DAT: &str = "Database chưa có cài đặt giá tối thiểu / bù tối đa (bảng CaiDatGia). Thêm trên web price-calc trước.";

#[derive(Debug, Clone, Default)]
pub struct DauVaoGia {
    pub vat_lieu: String,
    pub cong_ty: String,
    pub loai_pitchi: String,
    pub do_day: f64,
    pub x: f64,
    pub y: f64,
    pub so_luong: f64,
    pub lo_nho: f64,
    pub lo_lon: f64,
    pub tappu: f64,
    pub sara: f64,
    pub pitchi_so_lan: f64,
    pub pitchi_dai: f64,
    pub don_gia_cuon: f64,
    pub vat_mm: f64,
    pub don_gia_dat_ngoai: f64,
    /// (Số đường, Dài)
    pub be: Vec<(f64, f64)>,
    /// 0 thường, 1 chỉ gia công, 2 vật liệu khách cấp
    pub che_do_tinh: i32,
    pub tien_vl_tay: Option<f64>,
    pub khong_toi_thieu_kg: bool,
}

#[derive(Debug, Clone, Default)]
pub struct KetQuaGia {
    pub kl_thuc_te: f64,
    pub tien_vl: f64,
    pub tien_cat: f64,
    pub tong_gia_cong: f64,
    pub gia1_tam: f64,
    pub all_in: f64,
    pub kl_thuong: f64,
    pub don_gia_kg: f64,
}

pub const GIA_CUON_NUA_HINH: f64 = 6000.0;

/// Math.round của JS: .5 luôn làm tròn lên.
fn tron_js(x: f64) -> f64 {
    (x + 0.5).floor()
}
fn tron10(x: f64) -> f64 {
    tron_js(x / 10.0) * 10.0
}
/// "a || b" của JS: thiếu hoặc bằng 0 thì lấy mặc định.
fn hs(ds: &[f64], i: usize, mac_dinh: f64) -> f64 {
    ds.get(i).copied().filter(|v| *v != 0.0).unwrap_or(mac_dinh)
}
fn hs_ten(ds: &BTreeMap<String, f64>, k: &str, mac_dinh: f64) -> f64 {
    ds.get(k).copied().filter(|v| *v != 0.0).unwrap_or(mac_dinh)
}
fn he_so_kl(kg: f64) -> f64 {
    if kg < 40.0 {
        1.0
    } else if kg < 100.0 {
        1.5
    } else {
        2.0
    }
}
fn he_so_cd(dai_mm: f64) -> f64 {
    let m = dai_mm / 1000.0;
    if m < 3.0 {
        1.0
    } else if m < 4.0 {
        2.5
    } else if m < 5.0 {
        3.0
    } else if m < 6.0 {
        3.5
    } else {
        4.5
    }
}

/// Tên loại pitchi lưu trong data → tên dòng bảng HeSoGiaCong.
pub fn ten_he_so_pitchi(loai: &str) -> &str {
    match loai {
        "Non" => "Nón",
        "NonLech" => "Nón lệch",
        "KakumaruLech" => "Kakumaru lệch",
        "" => "Pitchi",
        x => x,
    }
}

fn tien_pitchi(v: &DauVaoGia, b: &BangGia) -> f64 {
    if v.pitchi_so_lan <= 0.0 {
        return 0.0;
    }
    let kl = (v.x + 10.0) * (v.y + 10.0) * v.do_day * 7.85 / 1_000_000.0;
    let t = &b.pitchi_trong_luong;
    let c = &b.pitchi_chieu_dai;
    let hs_tl = if kl < 20.0 {
        hs(t, 0, 0.8)
    } else if kl < 40.0 {
        hs(t, 1, 1.0)
    } else if kl < 100.0 {
        hs(t, 2, 1.5)
    } else {
        hs(t, 3, 2.0)
    };
    let m = v.pitchi_dai / 1000.0;
    let nguong = [0.83, 1.66, 2.49, 3.32, 4.15, 4.98, 5.81];
    let mac = [0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5];
    let i = nguong.iter().position(|n| m < *n).unwrap_or(7);
    let hs_cd = hs(c, i, mac[i]);
    let he_gc = hs_ten(&b.he_so_gia_cong, ten_he_so_pitchi(&v.loai_pitchi), 1.0);
    let phut = hs_tl.max(hs_cd) * he_gc * 2.0 * v.pitchi_so_lan;
    tron_js(if v.so_luong <= 5.0 { 1500.0 / v.so_luong + 100.0 * phut } else { 1500.0 / 5.0 + 100.0 * phut })
}

fn tien_cuon(v: &DauVaoGia, b: &BangGia) -> f64 {
    if v.don_gia_cuon <= 0.0 {
        return 0.0;
    }
    let kl = (v.x + 10.0) * (v.y + 10.0) * v.do_day * 7.85 / 1_000_000.0;
    let mut r = b.he_so_cuon.clone();
    r.sort_by(f64::total_cmp);
    let hs = if kl < 30.0 {
        hs(&r, 0, 0.4)
    } else if kl < 50.0 {
        hs(&r, 1, 0.5)
    } else if kl < 100.0 {
        hs(&r, 2, 0.75)
    } else if kl < 200.0 {
        hs(&r, 3, 1.0)
    } else if kl < 400.0 {
        hs(&r, 4, 1.5)
    } else {
        2.0
    };
    tron_js(hs * v.don_gia_cuon)
}

fn tim_dong<'a>(b: &'a BangGia, v: &DauVaoGia) -> Option<&'a DongBangGia> {
    b.dong.iter().find(|x| x.vat_lieu == v.vat_lieu && x.do_day == v.do_day)
}

fn loi_chua_co_gia(v: &DauVaoGia) -> String {
    format!("Chưa có giá: {} dày {}.", v.vat_lieu, v.do_day)
}

/// Tấm gia công (khác tấm đơn): có bẻ, pitchi, tappu, sara, cuộn hoặc vát. Lỗ không tính.
pub fn co_gia_cong(v: &DauVaoGia) -> bool {
    v.be.iter().any(|x| x.1 > 0.0) || v.pitchi_so_lan > 0.0 || v.tappu > 0.0 || v.sara > 0.0 || v.don_gia_cuon > 0.0 || v.vat_mm > 0.0
}

/// Giá tối thiểu: min(toiThieu, giá + buToiDa ÷ SL), làm tròn xuống 10 ¥.
pub fn ap_toi_thieu(gia: f64, so_luong: f64, toi_thieu: f64, bu_toi_da: f64) -> f64 {
    if gia >= toi_thieu || so_luong <= 0.0 {
        gia
    } else {
        toi_thieu.min(((gia + bu_toi_da / so_luong) / 10.0 + 1e-9).floor() * 10.0)
    }
}

/// Vật liệu thô quá 55% tổng (không inox) / 68% (inox) thì giá = vật liệu thô ÷ 0,55 / 0,68.
fn luat_ti_trong(vl_tho: f64, tong: f64, la_inox: bool) -> f64 {
    let ti_le = if tong > 0.0 { vl_tho / tong } else { 0.0 };
    if !la_inox && ti_le > 0.55 {
        vl_tho * (20.0 / 11.0)
    } else if la_inox && ti_le > 0.68 {
        vl_tho * (25.0 / 17.0)
    } else {
        tong
    }
}

/// Tính 1 tấm. Không có giá cho vật liệu + độ dày hoặc thiếu kích thước → Err.
pub fn tinh(v: &DauVaoGia, b: &BangGia) -> Result<KetQuaGia, String> {
    if v.vat_lieu.is_empty() || v.do_day <= 0.0 || v.x <= 0.0 || v.y <= 0.0 || v.so_luong <= 0.0 {
        return Err("Thiếu vật liệu, độ dày, kích thước hoặc số lượng.".into());
    }
    let g = tim_dong(b, v).ok_or_else(|| loi_chua_co_gia(v))?;
    let hoa = v.vat_lieu.to_uppercase();
    let co_sus = hoa.contains("SUS");
    let dat_ngoai = g.don_gia == 0.0 && v.don_gia_dat_ngoai > 0.0;
    let uu_dai = b.cong_ty_uu_dai.get(&v.cong_ty).copied().unwrap_or(false);
    let he_so_vl = if dat_ngoai {
        if co_sus || hoa.starts_with('A') {
            1.2
        } else {
            1.3
        }
    } else {
        hs_ten(&b.he_so_vl, &format!("{}{}", if uu_dai { "Ưu đãi " } else { "Không ưu đãi " }, if co_sus { "SUS" } else { "SS" }), 1.0)
    };
    let don_gia = if dat_ngoai { v.don_gia_dat_ngoai } else { g.don_gia };
    let kl = (v.x + 10.0) * (v.y + 10.0) * v.do_day * g.ty_trong / 1_000_000.0;
    let don_gia_vl = if don_gia > 0.0 { don_gia * he_so_vl } else { 0.0 };
    let tien_vl = if don_gia_vl > 0.0 { kl * don_gia_vl } else { 0.0 };
    let tien_cat = if g.gia_cat > 0.0 { g.gia_cat * v.do_day * ((v.x + v.y) / 1000.0) * 2.0 } else { 0.0 };
    let tien_lo = (v.lo_nho + v.lo_lon * 1.5) * g.gia_mo_lo;
    let (tien_tappu, tien_sara) = (v.tappu * g.gia_tappu, v.sara * g.gia_tappu);
    let hs_kl = he_so_kl(kl);
    let mut tien_be = 0.0;
    for be in &v.be {
        if be.1 <= 0.0 || g.gia_uon <= 0.0 {
            continue;
        }
        tien_be += be.0 * (be.1 / 1000.0 * g.gia_uon * hs_kl.max(he_so_cd(be.1))).max(300.0);
    }
    let tien_vat = v.vat_mm / 1000.0 * if g.gia_vat != 0.0 { g.gia_vat } else { 1800.0 };
    let gia_cong = tien_lo + tien_tappu + tien_sara + tien_be + tien_pitchi(v, b) + tien_cuon(v, b) + tien_vat;

    let la_inox = hoa.starts_with("SUS");
    let tho = luat_ti_trong(kl * don_gia, tien_vl + tien_cat + gia_cong, la_inox);
    let mut kq = KetQuaGia { kl_thuc_te: kl, kl_thuong: kl, tien_vl, tien_cat, tong_gia_cong: gia_cong, gia1_tam: tron10(tho), ..Default::default() };

    if v.che_do_tinh == 0 && !co_sus {
        if let Some(db) = b.dac_biet.get(&v.cong_ty) {
            let gia_kg = if co_gia_cong(v) { db.don_gia_tam_gia_cong } else { db.don_gia_tam_don };
            let kl_db = (v.x + 6.0) * (v.y + 6.0) * v.do_day * if g.ty_trong != 0.0 { g.ty_trong } else { 7.85 } / 1_000_000.0;
            let gia_kl = tron10(gia_kg * kl_db);
            if !db.so_sanh_gia_thuong || gia_kl < kq.gia1_tam {
                kq.tien_vl = gia_kg * kl_db;
                kq.kl_thuc_te = kl_db;
                kq.tien_cat = 0.0;
                kq.tong_gia_cong = 0.0;
                kq.gia1_tam = gia_kl;
                kq.don_gia_kg = gia_kg;
            }
        }
    }
    if v.che_do_tinh == 1 {
        // không cắt nên không tính lỗ; khác web, theo yêu cầu của xưởng
        kq.tien_vl = v.tien_vl_tay.unwrap_or(tien_vl * 0.15);
        kq.tien_cat = 0.0;
        kq.tong_gia_cong = gia_cong - tien_lo;
        kq.gia1_tam = tron10(kq.tien_vl + kq.tong_gia_cong);
    } else if let Some(tay) = v.tien_vl_tay {
        kq.tien_vl = tay;
        kq.kl_thuc_te = kl;
        kq.don_gia_kg = 0.0;
        kq.tien_cat = tien_cat;
        kq.tong_gia_cong = gia_cong;
        kq.gia1_tam = tron10(luat_ti_trong(kq.tien_vl, kq.tien_vl + tien_cat + gia_cong, la_inox));
    } else if v.che_do_tinh == 2 {
        kq.tien_vl *= 0.15;
        kq.gia1_tam = tron10(kq.tien_vl + kq.tien_cat + kq.tong_gia_cong);
    }
    if !(kq.don_gia_kg > 0.0 && v.khong_toi_thieu_kg) {
        kq.gia1_tam = ap_toi_thieu(kq.gia1_tam, v.so_luong, b.gia_toi_thieu, b.bu_toi_da);
    }
    kq.all_in = kq.gia1_tam * v.so_luong;
    Ok(kq)
}

/// Bảng giá = 0 mà tấm cần tiền vật liệu → báo thiếu (không ra báo giá thấp mà không ai biết).
fn loi_gia_vl_bang0(v: &DauVaoGia, b: &BangGia) -> Option<String> {
    let g = tim_dong(b, v)?;
    if g.don_gia > 0.0 || v.don_gia_dat_ngoai > 0.0 || v.tien_vl_tay.is_some() {
        return None;
    }
    let co_sus = v.vat_lieu.to_uppercase().contains("SUS");
    if v.che_do_tinh == 0 && !co_sus && b.dac_biet.get(&v.cong_ty).is_some_and(|db| !db.so_sanh_gia_thuong) {
        return None;
    }
    Some(loi_chua_co_gia(v))
}

fn so(s: &str) -> Option<f64> {
    s.trim().parse().ok()
}

/// Giá người dùng gõ có thể có dấu phẩy ngăn nghìn ("12,000").
pub fn so_tien(s: &str) -> Option<f64> {
    so(&s.replace(',', ""))
}

pub fn tao_dau_vao(t: &Tam, cong_ty: &str) -> Result<DauVaoGia, String> {
    let k = &t.khung;
    let (Some(do_day), Some(x), Some(y), Some(q)) = (so(&k.t), so(&k.x), so(&k.y), so(&k.q)) else {
        return Err("Độ dày, kích thước hoặc số lượng không phải số.".into());
    };
    let cuon = csv_hinh::loai_cuon(&t.tt.loai_gia_cong);
    Ok(DauVaoGia {
        vat_lieu: k.m.clone(),
        cong_ty: cong_ty.to_string(),
        loai_pitchi: csv_xuat::loai_pitchi_cua(&t.tt.loai_gia_cong).to_string(),
        do_day,
        x,
        y,
        so_luong: q,
        lo_nho: t.tt.lo_nho as f64,
        lo_lon: t.tt.lo_lon as f64,
        tappu: t.tt.tappu as f64,
        sara: t.tt.sara as f64,
        pitchi_so_lan: t.tt.pitchi_so_lan as f64,
        pitchi_dai: t.tt.pitchi_dai as f64,
        vat_mm: t.tt.vat as f64,
        don_gia_cuon: if cuon == "2" { csv_xuat::GIA_CUON_CA_HINH } else if cuon == "1" { GIA_CUON_NUA_HINH } else { 0.0 },
        che_do_tinh: t.tt.che_do_tinh.trim().parse().unwrap_or(0),
        tien_vl_tay: so_tien(&t.tt.tien_vat_lieu).filter(|v| *v >= 0.0),
        be: t.tt.duong_be.iter().map(|b| (b.1 as f64, b.0 as f64)).collect(),
        ..Default::default()
    })
}

/// ApDung: tính lại mọi tấm không phải giá tay; tấm không tính được thì xoá giá tự động cũ. Trả về "tên: lý do".
pub fn ap_dung(ds: &mut [Tam], cong_ty: &str, b: &BangGia, khong_toi_thieu_kg: bool) -> Vec<String> {
    let mut canh_bao = Vec::new();
    for t in ds.iter_mut() {
        let r = tao_dau_vao(t, cong_ty).and_then(|mut v| {
            v.khong_toi_thieu_kg = khong_toi_thieu_kg;
            match loi_gia_vl_bang0(&v, b) {
                Some(l) => Err(l),
                None => tinh(&v, b),
            }
        });
        if !t.tt.gia_bao_gia.is_empty() && t.tt.gia_tay {
            continue;
        }
        match r {
            Ok(kq) => {
                t.tt.gia_bao_gia = format!("{:.0}", kq.gia1_tam);
                t.tt.gia_tay = false;
            }
            Err(l) => {
                t.tt.gia_bao_gia.clear();
                t.tt.gia_tay = false;
                canh_bao.push(format!("{}: {l}", t.khung.n));
            }
        }
    }
    canh_bao
}

// ---------- data\<đơn>-giavl.csv ----------

/// Giá vật liệu tạm của đơn: (vật liệu, độ dày) → đơn giá. Thiếu file → trống; dòng hỏng → lỗi (như C#).
pub fn doc_gia_vl(f: &Path) -> Result<Vec<(String, f64, f64)>, String> {
    if !f.is_file() {
        return Ok(Vec::new());
    }
    let s = std::fs::read_to_string(f).map_err(|e| e.to_string())?;
    let mut kq = Vec::new();
    for d in s.trim_start_matches('\u{feff}').lines() {
        if d.starts_with("Vat lieu,Do day,Gia VL") || d.trim().is_empty() {
            continue;
        }
        let o = csv_xuat::tach_o(d);
        if o.len() < 3 {
            continue;
        }
        let day = o[1].parse::<f64>().map_err(|_| format!("{}: dòng hỏng \"{d}\"", f.display()))?;
        let gia = o[2].parse::<f64>().map_err(|_| format!("{}: dòng hỏng \"{d}\"", f.display()))?;
        kq.push((o[0].clone(), day, gia));
    }
    Ok(kq)
}

/// GiaVlDon.Gop: dòng có giá tạm chỉ thay đơn giá vật liệu, mọi thông số khác giữ của database.
pub fn gop_gia_vl(b: &BangGia, tam: &[(String, f64, f64)]) -> BangGia {
    let mut kq = b.clone();
    for d in kq.dong.iter_mut() {
        if let Some(t) = tam.iter().find(|t| t.0 == d.vat_lieu && t.1 == d.do_day) {
            d.don_gia = t.2;
        }
    }
    kq
}

/// Hàm tính giá cho cap::xuat_csv: công ty = tham số (rỗng → -gia.json của đơn); không có công ty thì không tính.
pub fn ham_tinh_gia<'a>(b: &'a BangGia, cong_ty: &'a str, gia_vl: &'a [(String, f64, f64)], khong_toi_thieu_kg: bool) -> impl Fn(&mut [Tam], &GiaDon) -> Vec<String> + 'a {
    move |ds: &mut [Tam], don: &GiaDon| {
        let ct = if cong_ty.is_empty() { don.cong_ty.clone().unwrap_or_default() } else { cong_ty.to_string() };
        if ct.is_empty() {
            return vec!["Chưa chọn công ty: chưa tính giá.".into()];
        }
        if b.gia_toi_thieu <= 0.0 || b.bu_toi_da <= 0.0 {
            return vec![LOI_THIEU_CAI_DAT.into()];
        }
        ap_dung(ds, &ct, &gop_gia_vl(b, gia_vl), khong_toi_thieu_kg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::too_many_arguments)]
    fn dong(v: &str, d: f64, dg: f64, u: f64, c: f64, l: f64, t: f64, vat: f64, ty: f64) -> DongBangGia {
        DongBangGia { vat_lieu: v.into(), do_day: d, don_gia: dg, gia_uon: u, gia_cat: c, gia_mo_lo: l, gia_tappu: t, gia_vat: vat, ty_trong: ty }
    }

    /// Bảng giá giả của TestGia.cs (số giả, repo public).
    fn bang_gia_gia() -> BangGia {
        let mut b = BangGia::default();
        b.dong = vec![
            dong("SS400", 3.2, 150.0, 700.0, 6.0, 30.0, 120.0, 1500.0, 7.85),
            dong("SS400", 6.0, 140.0, 900.0, 7.0, 45.0, 150.0, 1700.0, 7.85),
            dong("SS400", 12.0, 0.0, 1400.0, 9.0, 80.0, 200.0, 0.0, 7.85),
            dong("SUS304", 3.0, 620.0, 1100.0, 12.0, 60.0, 180.0, 2100.0, 7.93),
            dong("SUS304", 9.0, 700.0, 1800.0, 20.0, 140.0, 260.0, 2600.0, 7.93),
            dong("A5052", 2.0, 900.0, 600.0, 5.0, 25.0, 100.0, 1400.0, 2.68),
        ];
        for (k, v) in [("Ưu đãi SS", 1.15), ("Ưu đãi SUS", 1.05), ("Không ưu đãi SS", 1.2), ("Không ưu đãi SUS", 1.25)] {
            b.he_so_vl.insert(k.into(), v);
        }
        b.pitchi_trong_luong = vec![0.8, 1.0, 1.5, 2.0];
        b.pitchi_chieu_dai = vec![0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5];
        b.he_so_cuon = vec![0.4, 0.5, 0.75, 1.0, 1.5, 2.0];
        for (k, v) in [("Pitchi", 1.0), ("Nón", 1.5), ("Nón lệch", 2.0), ("Kakumaru", 1.2), ("Kakumaru lệch", 1.8)] {
            b.he_so_gia_cong.insert(k.into(), v);
        }
        for (k, v) in [("UD", true), ("TH", false), ("DB1", false), ("DB2", false)] {
            b.cong_ty_uu_dai.insert(k.into(), v);
        }
        b.dac_biet.insert("DB1".into(), CongTyDacBiet { don_gia_tam_don: 260.0, don_gia_tam_gia_cong: 330.0, so_sanh_gia_thuong: false });
        b.dac_biet.insert("DB2".into(), CongTyDacBiet { don_gia_tam_don: 260.0, don_gia_tam_gia_cong: 330.0, so_sanh_gia_thuong: true });
        b
    }

    // vật liệu|dày|x|y|q|lỗ nhỏ|lỗ lớn|tapu|sara|bẻ|pitchi lần|pitchi dài|loại|cuộn|vát|đặt ngoài|chế độ|tối thiểu|công ty|giá 1 tấm|all-in
    const CA_WEB: [&str; 8] = [
        "SUS304|3|1219|1072|106|0|0|0|1|2*4500;1*6000;4*3000|0|4200|Kakumaru|0|0|0|0|0|UD|113340|12014040",
        "SS400|12|301.1|1219|2|0|0|0|0|1*3999|0|829|Kakumaru|0|0|180|0|0|DB1|11690|23380",
        "SUS304|3|575|193|1|0|0|0|0||3|100|Pitchi|6000|0|0|1|1|UD|4660|4660",
        "SS400|3.2|86.8|200|1|10|0|0|0|1*1950;2*999|0|5000|Kakumaru|0|0|0|0|0|DB2|160|160",
        "SS400|6|30|1166|5|0|0|0|0||0|5900|KakumaruLech|0|0|0|0|0|DB1|520|2600",
        "SUS304|9|86.8|1076|3|10|0|2|0|3*2999;1*718|0|830|KakumaruLech|0|0|0|0|0|TH|26390|79170",
        "SS400|6|30|65|36|0|0|0|0||0|4200|KakumaruLech|0|0|0|0|1|TH|170|6120",
        "SS400|6|575|1219|3|2|0|0|3||0|829|Non|6000|0|0|2|0|UD|4510|13530",
    ];

    #[test]
    fn ca_web_price_calc() {
        let mut b = bang_gia_gia();
        for d in CA_WEB {
            let o: Vec<&str> = d.split('|').collect();
            let f = |i: usize| o[i].parse::<f64>().unwrap();
            let v = DauVaoGia {
                vat_lieu: o[0].into(),
                do_day: f(1),
                x: f(2),
                y: f(3),
                so_luong: f(4),
                lo_nho: f(5),
                lo_lon: f(6),
                tappu: f(7),
                sara: f(8),
                be: o[9].split(';').filter(|x| !x.is_empty()).map(|x| {
                    let p: Vec<f64> = x.split('*').map(|y| y.parse().unwrap()).collect();
                    (p[0], p[1])
                }).collect(),
                pitchi_so_lan: f(10),
                pitchi_dai: f(11),
                loai_pitchi: o[12].into(),
                don_gia_cuon: f(13),
                vat_mm: f(14),
                don_gia_dat_ngoai: f(15),
                che_do_tinh: o[16].parse().unwrap(),
                cong_ty: o[18].into(),
                ..Default::default()
            };
            (b.gia_toi_thieu, b.bu_toi_da) = if o[17] == "1" { (250.0, 5000.0) } else { (0.0, 0.0) };
            let kq = tinh(&v, &b).unwrap();
            assert_eq!(format!("{}/{}", kq.gia1_tam, kq.all_in), format!("{}/{}", o[19], o[20]), "{d}");
        }
        b.gia_toi_thieu = 0.0;
        let v = DauVaoGia { vat_lieu: "SPCC".into(), do_day: 1.0, x: 10.0, y: 10.0, so_luong: 1.0, ..Default::default() };
        assert_eq!(tinh(&v, &b).unwrap_err(), "Chưa có giá: SPCC dày 1.");
    }

    #[test]
    fn ap_dung_giu_gia_tay() {
        let b = bang_gia_gia();
        let tam = |n: &str, m: &str, gia: &str, tay: bool, gc: &str| Tam {
            khung: crate::csv_khung::TamXuat { n: n.into(), m: m.into(), t: "6.0".into(), q: "3".into(), x: "575".into(), y: "1219".into(), diem_x: 0.0, diem_y: 0.0, handle_khung: 0 },
            tt: csv_hinh::ThongTinTam { gia_bao_gia: gia.into(), gia_tay: tay, che_do_tinh: "0".into(), loai_gia_cong: gc.into(), ..Default::default() },
        };
        let mut ds = vec![tam("A-1", "SS400", "", false, ""), tam("A-2", "SS400", "12,000", true, ""), tam("A-3", "SPCC", "999", false, ""), tam("A-4", "SS400", "", false, "R1")];
        let cb = ap_dung(&mut ds, "TH", &b, false);
        assert!(!ds[0].tt.gia_bao_gia.is_empty() && !ds[0].tt.gia_tay);
        assert_eq!((ds[1].tt.gia_bao_gia.as_str(), ds[1].tt.gia_tay), ("12,000", true));
        assert_eq!(ds[2].tt.gia_bao_gia, "");
        assert_eq!(cb, vec!["A-3: Chưa có giá: SPCC dày 6.".to_string()]);
        // cuộn r1 cộng tiền cuộn → đắt hơn tấm thường cùng cỡ
        assert!(so_tien(&ds[3].tt.gia_bao_gia).unwrap() > so_tien(&ds[0].tt.gia_bao_gia).unwrap());
        assert_eq!(ap_toi_thieu(40.0, 36.0, 250.0, 5000.0), 170.0);
    }
}
