//! Port 1:1 `CsvXuat` + phần ghép / kiểm của `PhanTichKhung` (07_CSV): data\<đơn>-data.csv (34 cột, chung với
//! web price-calc) và <đơn>.csv (10 cột gửi nhà máy). UTF-8 BOM, CRLF sau mọi dòng.

use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::csv_hinh::ThongTinTam;
use crate::csv_khung::{export_a2b, TamXuat};

pub const TIEU_DE10: &str = "エクスポート用,数量,材質,板厚,noと安全,曲げ,X,Y,,単価";
pub const TIEU_DE34: &str = "Ten tam,Vat lieu,Do day,X (mm),Y (mm),So luong,Lo nho,Lo lon,Lo Tappu,Lo Sara,Pitchi - So lan,Pitchi - Chieu dai (mm),Loai gia cong,Vat (mm),Be1 - So duong,Be1 - Dai (mm),Be2 - So duong,Be2 - Dai (mm),Be3 - So duong,Be3 - Dai (mm),Be4 - So duong,Be4 - Dai (mm),Be5 - So duong,Be5 - Dai (mm),Be6 - So duong,Be6 - Dai (mm),Be7 - So duong,Be7 - Dai (mm),Be8 - So duong,Be8 - Dai (mm),Che do tinh,Gia bao gia,Tien vat lieu(nhap san),Gia tay";
pub const TIEU_DE35: &str = "Ten tam,Vat lieu,Do day,X (mm),Y (mm),So luong,Lo nho,Lo lon,Lo Tappu,Lo Sara,Pitchi - So lan,Pitchi - Chieu dai (mm),Loai gia cong,Loai cuon,Vat (mm),Be1 - So duong,Be1 - Dai (mm),Be2 - So duong,Be2 - Dai (mm),Be3 - So duong,Be3 - Dai (mm),Be4 - So duong,Be4 - Dai (mm),Be5 - So duong,Be5 - Dai (mm),Be6 - So duong,Be6 - Dai (mm),Be7 - So duong,Be7 - Dai (mm),Be8 - So duong,Be8 - Dai (mm),Che do tinh,Gia bao gia,Tien vat lieu(nhap san),Uu dai(%)";

/// Tên loại pitchi (TinhGia.DsLoaiPitchi) và mã trong m(...) cùng thứ tự.
pub const DS_LOAI_PITCHI: [&str; 5] = ["Pitchi", "Non", "NonLech", "Kakumaru", "KakumaruLech"];
pub const MA_PITCHI: [&str; 5] = ["pitchi", "non", "nonlech", "kakumaru", "kakumarulech"];
pub const GIA_CUON_CA_HINH: f64 = 12000.0;

/// Một tấm đủ dữ liệu để ghi CSV (TamXuat + Tt của C#).
#[derive(Debug, Clone)]
pub struct Tam {
    pub khung: TamXuat,
    pub tt: ThongTinTam,
}

/// CSV--csv-field: bọc nháy kép khi có dấu phẩy hoặc nháy.
pub fn o(s: &str) -> String {
    if s.contains(',') || s.contains('"') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// Mã cột 曲げ: 1 loại → mã của nó, từ 2 loại → "*", không có → "".
pub fn ma_mage(loai: &str) -> String {
    let mut ma: Vec<&str> = Vec::new();
    for p in loai.split(',') {
        let x = p.trim().to_lowercase();
        let m = if x == "m" || x.starts_with("m(") {
            Some("m")
        } else if x == "r1" || x == "r2" {
            Some("r")
        } else {
            ["k", "s", "t"].into_iter().find(|k| *k == x)
        };
        if let Some(m) = m {
            if !ma.contains(&m) {
                ma.push(m);
            }
        }
    }
    match ma.len() {
        0 => String::new(),
        1 => ma[0].to_string(),
        _ => "*".into(),
    }
}

/// TachMa: tách mã, bỏ trống, bỏ trùng (không phân biệt hoa thường, giữ cái đầu).
pub fn tach_ma(gc: &str) -> Vec<String> {
    let mut kq: Vec<String> = Vec::new();
    for x in gc.split(',').map(str::trim).filter(|x| !x.is_empty()) {
        if !kq.iter().any(|k| k.eq_ignore_ascii_case(x)) {
            kq.push(x.to_string());
        }
    }
    kq
}

fn la_ma_pitchi(x: &str) -> bool {
    x.len() >= 2 && x[..2].eq_ignore_ascii_case("m(")
}

pub fn co_pitchi(gc: &str) -> bool {
    tach_ma(gc).iter().any(|x| la_ma_pitchi(x))
}

/// m(non) → "Non"; không có hoặc lạ → "Pitchi".
pub fn loai_pitchi_cua(gc: &str) -> &'static str {
    let i = tach_ma(gc)
        .into_iter()
        .find(|x| la_ma_pitchi(x))
        .and_then(|m| {
            let t = m[2..].trim_end_matches(')').trim().to_lowercase();
            MA_PITCHI.iter().position(|x| *x == t)
        })
        .unwrap_or(0);
    DS_LOAI_PITCHI[i]
}

/// Đặt loại pitchi: thay mã m(...) đang có, chưa có thì thêm sau "m".
pub fn dat_loai_pitchi(gc: &str, loai: &str) -> String {
    let ma = format!("m({})", MA_PITCHI[DS_LOAI_PITCHI.iter().position(|x| *x == loai).unwrap_or(0)]);
    let mut ds = tach_ma(gc);
    match ds.iter().position(|x| la_ma_pitchi(x)) {
        Some(i) => ds[i] = ma,
        None => {
            // FindIndex("m") + 1: không có "m" → chèn đầu
            let i = ds.iter().position(|x| x.eq_ignore_ascii_case("m")).map_or(0, |i| i + 1);
            ds.insert(i, ma);
        }
    }
    ds.join(", ")
}

/// Cuộn chọn tay: 0 bỏ r1 / r2, 1 → r1, 2 → r2.
pub fn dat_cuon(gc: &str, cuon: u8) -> String {
    let mut ds: Vec<String> = tach_ma(gc).into_iter().filter(|x| !x.eq_ignore_ascii_case("r1") && !x.eq_ignore_ascii_case("r2")).collect();
    match cuon {
        1 => ds.push("r1".into()),
        2 => ds.push("r2".into()),
        _ => {}
    }
    ds.join(", ")
}

fn duoi_dong(tt: &ThongTinTam) -> String {
    let mut v = vec![
        tt.lo_nho.to_string(),
        tt.lo_lon.to_string(),
        tt.tappu.to_string(),
        tt.sara.to_string(),
        tt.pitchi_so_lan.to_string(),
        tt.pitchi_dai.to_string(),
        o(&tach_ma(&tt.loai_gia_cong).join(", ")),
        tt.vat.to_string(),
    ];
    for i in 0..8 {
        match tt.duong_be.get(i) {
            Some(b) => {
                v.push(b.1.to_string());
                v.push(b.0.to_string());
            }
            None => {
                v.push("0".into());
                v.push("0".into());
            }
        }
    }
    v.extend([o(&tt.che_do_tinh), o(&tt.gia_bao_gia), o(&tt.tien_vat_lieu), (if tt.gia_tay { "1" } else { "0" }).into()]);
    v.join(",")
}

/// Dong34: X, Y ghi thẳng như dimcsv.
pub fn dong34(t: &Tam) -> String {
    let k = &t.khung;
    format!("{},{},{},{},{},{},{}", o(&k.n), o(&k.m), o(&k.t), k.x, k.y, o(&k.q), duoi_dong(&t.tt))
}

pub fn dong10(t: &Tam, ma_don: &str) -> String {
    let k = &t.khung;
    [o(&k.n), o(&k.q), o(&k.m), o(&k.t), o(&format!("{ma_don}-")), ma_mage(&t.tt.loai_gia_cong), k.x.clone(), k.y.clone(), String::new(), o(&t.tt.gia_bao_gia)].join(",")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KieuSapXep {
    TraiSangPhai = 1,
    TrenXuongDuoi = 2,
    ChuCai = 3,
}

impl KieuSapXep {
    pub fn tu_so(n: i64) -> Self {
        match n {
            2 => Self::TrenXuongDuoi,
            3 => Self::ChuCai,
            _ => Self::TraiSangPhai,
        }
    }
}

/// SapXep: OrderBy của .NET là sắp xếp ổn định.
pub fn sap_xep(mut ds: Vec<Tam>, k: KieuSapXep) -> Vec<Tam> {
    match k {
        KieuSapXep::TrenXuongDuoi => ds.sort_by(|a, b| b.khung.diem_y.total_cmp(&a.khung.diem_y)),
        KieuSapXep::ChuCai => ds.sort_by(|a, b| {
            if truoc_ten(&a.khung.n, &b.khung.n) {
                std::cmp::Ordering::Less
            } else if truoc_ten(&b.khung.n, &a.khung.n) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        }),
        KieuSapXep::TraiSangPhai => ds.sort_by(|a, b| a.khung.diem_x.total_cmp(&b.khung.diem_x)),
    }
    ds
}

/// compare-fname của lisp.
fn truoc_ten(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.to_uppercase().chars().collect(), b.to_uppercase().chars().collect());
    let mut k = 0;
    while k < a.len() && k < b.len() && a[k] == b[k] {
        k += 1;
    }
    let (sa, sb): (String, String) = (a[k..].iter().collect(), b[k..].iter().collect());
    if sa.is_empty() && sb.is_empty() {
        return false;
    }
    if sa.is_empty() {
        return true;
    }
    if sb.is_empty() {
        return false;
    }
    let sa = export_a2b(&sa, "", "-").unwrap_or_default();
    let sb = export_a2b(&sb, "", "-").unwrap_or_default();
    let ca = sa.chars().next().map_or(0, |c| c as u32);
    let cb = sb.chars().next().map_or(0, |c| c as u32);
    if ca == 45 {
        return true;
    }
    if cb == 45 {
        return false;
    }
    if ca > 64 && cb > 64 {
        return ca < cb;
    }
    if ca > 64 {
        return true;
    }
    if cb > 64 {
        return false;
    }
    so_dau(&sa) < so_dau(&sb)
}

fn so_dau(s: &str) -> f64 {
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.' || (i == 0 && (c[i] == '-' || c[i] == '+'))) {
        i += 1;
    }
    c[..i].iter().collect::<String>().parse().unwrap_or(0.0)
}

/// Tên N trùng đầu tiên.
pub fn ten_trung<'a>(ds: impl IntoIterator<Item = &'a Tam>) -> Option<String> {
    let mut thay = std::collections::HashSet::new();
    ds.into_iter().find(|t| !thay.insert(t.khung.n.clone())).map(|t| t.khung.n.clone())
}

// ---------- Đọc data ----------

/// TachO: tách 1 dòng CSV, ô có nháy kép giữ nguyên dấu phẩy bên trong.
pub fn tach_o(dong: &str) -> Vec<String> {
    let c: Vec<char> = dong.chars().collect();
    let (mut kq, mut sb, mut nhay) = (Vec::new(), String::new(), false);
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if nhay {
            if ch != '"' {
                sb.push(ch);
            } else if i + 1 < c.len() && c[i + 1] == '"' {
                sb.push('"');
                i += 1;
            } else {
                nhay = false;
            }
        } else if ch == '"' {
            nhay = true;
        } else if ch == ',' {
            kq.push(std::mem::take(&mut sb));
        } else {
            sb.push(ch);
        }
        i += 1;
    }
    kq.push(sb);
    kq
}

/// atoi của AutoLISP: dấu + chữ số ở đầu chuỗi, không có → 0.
pub fn atoi(s: &str) -> i32 {
    let t = s.trim_start();
    let mut n = String::new();
    for (i, c) in t.chars().enumerate() {
        if c.is_ascii_digit() || (i == 0 && (c == '+' || c == '-')) {
            n.push(c);
        } else {
            break;
        }
    }
    n.parse().unwrap_or(0)
}

/// Phần của -gia.json cũ cần để chuyển dòng data 35 cột.
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct GiaTam {
    #[serde(rename = "TuDong", default, skip_serializing_if = "std::ops::Not::not")]
    pub tu_dong: bool,
    #[serde(rename = "LoaiPitchi", default, skip_serializing_if = "Option::is_none")]
    pub loai_pitchi: Option<String>,
    #[serde(rename = "DonGiaCuon", default, skip_serializing_if = "is_zero")]
    pub don_gia_cuon: f64,
    #[serde(rename = "CheDoRieng", default)]
    pub che_do_rieng: bool,
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

/// data\<đơn>-gia.json.
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct GiaDon {
    #[serde(rename = "CongTy", default)]
    pub cong_ty: Option<String>,
    #[serde(rename = "KhongTinhSauQuet", default)]
    pub khong_tinh_sau_quet: bool,
    #[serde(rename = "CheDoTinh", default)]
    pub che_do_tinh: Option<i32>,
    #[serde(rename = "Tam", default)]
    pub tam: BTreeMap<String, GiaTam>,
}

impl GiaDon {
    /// Chưa có file → đơn trống; hỏng → lỗi (để không ghi đè mất giá tay).
    pub fn doc_file(f: &Path) -> Result<Self, String> {
        if !f.is_file() {
            return Ok(Self::default());
        }
        let s = std::fs::read_to_string(f).map_err(|e| e.to_string())?;
        serde_json::from_str(s.trim_start_matches('\u{feff}')).map_err(|e| format!("{}: {e}", f.display()))
    }
}

fn dong_data(noi_dung: &str) -> Vec<Vec<String>> {
    noi_dung
        .trim_start_matches('\u{feff}')
        .split('\n')
        .map(|d| d.strip_suffix('\r').unwrap_or(d))
        .filter(|d| *d != TIEU_DE34 && *d != TIEU_DE35 && !d.trim().is_empty())
        .map(tach_o)
        .filter(|o| o.len() >= 34 && !o[0].is_empty())
        .collect()
}

/// DocData: data\<đơn>-data.csv → thông tin tấm theo tên N (đọc được cả dạng cũ 35 cột).
pub fn doc_data(noi_dung: &str, don: Option<&GiaDon>) -> HashMap<String, ThongTinTam> {
    let mut kq = HashMap::new();
    for o in dong_data(noi_dung) {
        let cu = o.len() >= 35;
        let d = usize::from(cu);
        let i = |k: usize| atoi(&o[k]);
        let mut tt = ThongTinTam {
            lo_nho: i(6),
            lo_lon: i(7),
            tappu: i(8),
            sara: i(9),
            pitchi_so_lan: i(10),
            pitchi_dai: i(11),
            loai_gia_cong: o[12].clone(),
            vat: i(13 + d),
            che_do_tinh: o[30 + d].clone(),
            gia_bao_gia: o[31 + d].clone(),
            tien_vat_lieu: o[32 + d].clone(),
            gia_tay: !cu && o[33] == "1",
            duong_be: Vec::new(),
        };
        for b in 0..8 {
            let (so, dai) = (i(14 + d + 2 * b), i(15 + d + 2 * b));
            if so != 0 || dai != 0 {
                tt.duong_be.push((dai, so));
            }
        }
        if cu {
            ap_dung_gia_cu(&mut tt, don.and_then(|g| g.tam.get(&o[0])));
        }
        kq.insert(o[0].clone(), tt);
    }
    kq
}

fn ap_dung_gia_cu(tt: &mut ThongTinTam, g: Option<&GiaTam>) {
    tt.gia_tay = !tt.gia_bao_gia.is_empty() && !g.is_some_and(|g| g.tu_dong);
    if tt.pitchi_so_lan > 0 || co_pitchi(&tt.loai_gia_cong) {
        let loai = g.and_then(|g| g.loai_pitchi.clone()).filter(|l| !l.is_empty()).unwrap_or_else(|| loai_pitchi_cua(&tt.loai_gia_cong).to_string());
        tt.loai_gia_cong = dat_loai_pitchi(&tt.loai_gia_cong, &loai);
        if tt.duong_be.is_empty() {
            tt.loai_gia_cong = tach_ma(&tt.loai_gia_cong).into_iter().filter(|x| !x.eq_ignore_ascii_case("m")).collect::<Vec<_>>().join(", ");
        }
    }
    if let Some(g) = g.filter(|g| g.don_gia_cuon != 0.0) {
        tt.loai_gia_cong = dat_cuon(&tt.loai_gia_cong, if g.don_gia_cuon >= GIA_CUON_CA_HINH { 2 } else if g.don_gia_cuon > 0.0 { 1 } else { 0 });
    }
}

// ---------- Ghép + kiểm (PhanTichKhung) ----------

pub const LOI_CHUA_CO_THONG_TIN: &str = "Chưa có thông tin tấm. Bấm Quét.";
pub const LOI_THIEU_PITCHI: &str = "Có gia công pitchi, chưa nhập số lần hoặc chiều dài.";

/// GiuGiaTriNhapTay: quét lại lấy bẻ / cuộn / Tapu / Sara theo bản vẽ; giữ pitchi (cả loại), vát, giá, cờ giá tay, tiền VL.
pub fn giu_gia_tri_nhap_tay(mut moi: ThongTinTam, cu: Option<&ThongTinTam>) -> ThongTinTam {
    let Some(cu) = cu else { return moi };
    moi.pitchi_so_lan = cu.pitchi_so_lan;
    moi.pitchi_dai = cu.pitchi_dai;
    moi.gia_bao_gia = cu.gia_bao_gia.clone();
    moi.gia_tay = cu.gia_tay;
    moi.tien_vat_lieu = cu.tien_vat_lieu.clone();
    if co_pitchi(&moi.loai_gia_cong) && co_pitchi(&cu.loai_gia_cong) {
        moi.loai_gia_cong = dat_loai_pitchi(&moi.loai_gia_cong, loai_pitchi_cua(&cu.loai_gia_cong));
    }
    if moi.vat == 0 {
        moi.vat = cu.vat;
    }
    moi
}

/// KiemTra: có k mà chưa có vát / m(pitchi) mà thiếu số lần hoặc chiều dài.
pub fn kiem_tra(tt: &ThongTinTam) -> Option<String> {
    if tach_ma(&tt.loai_gia_cong).iter().any(|x| x.eq_ignore_ascii_case("k")) && tt.vat <= 0 {
        return Some("Có gia công vát (k), chưa nhập chiều dài vát.".into());
    }
    if co_pitchi(&tt.loai_gia_cong) && (tt.pitchi_so_lan <= 0 || tt.pitchi_dai <= 0) {
        return Some(LOI_THIEU_PITCHI.into());
    }
    None
}

/// FnameParser.IsFnameComponentLine (dòng đã tách, đã bỏ mã định dạng).
fn la_dong_fname(s: &str) -> bool {
    let s = s.trim();
    let bat = |p: &str| s.len() >= p.len() && s.is_char_boundary(p.len()) && s[..p.len()].eq_ignore_ascii_case(p);
    !s.is_empty()
        && (["N=", "M=", "T=", "Q=", "Z=", "V=", "V1=", "V2=", "V3=", "U=", "内R"].iter().any(|p| bat(p))
            || s.starts_with("シマ目")
            || s.starts_with("裏から見た図")
            || s.contains("発押し"))
}

/// KiemTraDongFname: N, M, T, Q, Z đúng 1 dòng mỗi trường, các dòng khác phải là dòng F-name hợp lệ.
pub fn kiem_tra_dong_fname(dong: &[String], khong_can_z: &dyn Fn(&str) -> bool) -> Option<String> {
    let ds: Vec<&str> = dong.iter().map(|x| x.trim()).filter(|x| !x.is_empty()).collect();
    let bat = |x: &str, k: &str| x.len() >= k.len() && x[..k.len()].eq_ignore_ascii_case(k);
    let m = ds.iter().find(|x| bat(x, "M=")).map(|x| x[2..].trim().to_string());
    let mut loi = Vec::new();
    for k in ["N=", "M=", "T=", "Q=", "Z="] {
        let n = ds.iter().filter(|x| bat(x, k)).count();
        if n == 0 && k == "Z=" && m.as_deref().is_some_and(khong_can_z) {
            continue;
        }
        if n == 0 {
            loi.push(format!("thiếu dòng {k}"));
        } else if n > 1 {
            loi.push(format!("{n} dòng {k}"));
        }
    }
    let la: Vec<&str> = ds.iter().filter(|x| !la_dong_fname(x)).cloned().collect();
    if !la.is_empty() {
        loi.push(format!("dòng thừa \"{}\"", la.join("\", \"")));
    }
    if loi.is_empty() {
        return None;
    }
    let can = ds.len() - la.len();
    Some(format!(
        "F-name có {} dòng{}: {}. Xoá chữ thừa trên layer {} trong khung.",
        ds.len(),
        if la.is_empty() { String::new() } else { format!(", cần {can}") },
        loi.join(", "),
        crate::csv_khung::LOP_FNAME
    ))
}

// ---------- Ghi file ----------

pub fn duong_cuoi(tm: &Path, ma: &str) -> PathBuf {
    tm.join(format!("{ma}.csv"))
}
pub fn duong_data(tm: &Path, ma: &str) -> PathBuf {
    tm.join("data").join(format!("{ma}-data.csv"))
}
pub fn duong_gia(tm: &Path, ma: &str) -> PathBuf {
    tm.join("data").join(format!("{ma}-gia.json"))
}
pub fn duong_gia_vl(tm: &Path, ma: &str) -> PathBuf {
    tm.join("data").join(format!("{ma}-giavl.csv"))
}
pub fn duong_data_truoc_quet(tm: &Path, ma: &str) -> PathBuf {
    tm.join("data").join(format!("{ma}-data.truoc-quet.csv"))
}

/// Mở độc quyền (FileShare.None): file đang mở ở Excel → lỗi, không file nào bị đổi.
fn mo_doc_quyen(f: &Path) -> std::io::Result<std::fs::File> {
    let mut o = std::fs::OpenOptions::new();
    o.read(true).write(true).create(true).truncate(false);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        o.share_mode(0);
    }
    o.open(f)
}

/// GhiCacFile: mở độc quyền mọi file trước, một file bị khoá thì không file nào bị đổi.
pub fn ghi_cac_file(tm: &Path, tep: &[(PathBuf, Vec<String>)]) -> Result<(), String> {
    std::fs::create_dir_all(tm.join("data")).map_err(|e| e.to_string())?;
    let mut moi = Vec::new();
    let mut luong = Vec::new();
    for (f, _) in tep {
        let co = f.exists();
        match mo_doc_quyen(f) {
            Ok(s) => {
                if !co {
                    moi.push(f.clone());
                }
                luong.push(s);
            }
            Err(e) => {
                drop(luong);
                for f in &moi {
                    let _ = std::fs::remove_file(f);
                }
                return Err(format!("{} đang mở (Excel?) — đóng rồi làm lại. ({e})", f.display()));
            }
        }
    }
    for (mut s, (f, dong)) in luong.into_iter().zip(tep) {
        let mut b = vec![0xEF, 0xBB, 0xBF];
        for d in dong {
            b.extend_from_slice(d.as_bytes());
            b.extend_from_slice(b"\r\n");
        }
        s.set_len(0).and_then(|_| s.write_all(&b)).map_err(|e| format!("{}: {e}", f.display()))?;
    }
    Ok(())
}

pub fn noi_dung_data(ds: &[Tam]) -> Vec<String> {
    std::iter::once(TIEU_DE34.to_string()).chain(ds.iter().map(dong34)).collect()
}

pub fn noi_dung_cuoi(ma: &str, ds: &[Tam]) -> Vec<String> {
    std::iter::once(TIEU_DE10.to_string()).chain(ds.iter().map(|t| dong10(t, ma))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tam(n: &str, x: f64, tt: ThongTinTam) -> Tam {
        Tam {
            khung: TamXuat { n: n.into(), m: "SS400".into(), t: "3.2".into(), q: "2".into(), x: "100".into(), y: "50".into(), diem_x: x, diem_y: 0.0, handle_khung: 0 },
            tt,
        }
    }

    #[test]
    fn dong_va_doc_lai() {
        let tt = ThongTinTam { lo_nho: 2, loai_gia_cong: "m, m(non), t".into(), duong_be: vec![(100, 2), (30, 1)], che_do_tinh: "0".into(), gia_bao_gia: "1,200".into(), gia_tay: true, ..Default::default() };
        let t = tam("A-1", 0.0, tt.clone());
        let d = dong34(&t);
        assert_eq!(d, "A-1,SS400,3.2,100,50,2,2,0,0,0,0,0,\"m, m(non), t\",0,2,100,1,30,0,0,0,0,0,0,0,0,0,0,0,0,0,\"1,200\",,1");
        assert_eq!(dong10(&t, "131474"), "A-1,2,SS400,3.2,131474-,*,100,50,,\"1,200\"");
        let doc = doc_data(&format!("\u{feff}{TIEU_DE34}\r\n{d}\r\n"), None);
        assert_eq!(doc["A-1"], tt);
    }

    #[test]
    fn ma_va_pitchi() {
        assert_eq!(ma_mage("m, m(non)"), "m");
        assert_eq!(ma_mage("r1"), "r");
        assert_eq!(ma_mage("t, s"), "*");
        assert_eq!(loai_pitchi_cua("m, m(nonlech)"), "NonLech");
        assert_eq!(dat_loai_pitchi("m, t", "Kakumaru"), "m, m(kakumaru), t");
        assert_eq!(dat_loai_pitchi("t", "Non"), "m(non), t");
        assert_eq!(dat_cuon("m, r1", 2), "m, r2");
    }

    #[test]
    fn sap_xep_va_kiem() {
        let ds = vec![tam("B", 30.0, Default::default()), tam("A", 10.0, Default::default()), tam("C", 10.0, Default::default())];
        let n: Vec<String> = sap_xep(ds.clone(), KieuSapXep::TraiSangPhai).into_iter().map(|t| t.khung.n).collect();
        assert_eq!(n, ["A", "C", "B"]);
        let n: Vec<String> = sap_xep(vec![tam("X-10", 0.0, Default::default()), tam("X-9", 0.0, Default::default())], KieuSapXep::ChuCai).into_iter().map(|t| t.khung.n).collect();
        assert_eq!(n, ["X-9", "X-10"]);
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(kiem_tra_dong_fname(&s(&["N=1", "M=SS400", "T=3.2", "Q=1", "Z=SPC", "V=6-1.2(90°)"]), &|_| false), None);
        assert_eq!(
            kiem_tra_dong_fname(&s(&["N=1", "M=SS400", "T=3.2", "Q=1", "23213"]), &|_| false).unwrap(),
            "F-name có 5 dòng, cần 4: thiếu dòng Z=, dòng thừa \"23213\". Xoá chữ thừa trên layer 2-F-NAME trong khung."
        );
        assert_eq!(kiem_tra_dong_fname(&s(&["N=1", "M=AL", "T=3", "Q=1"]), &|m| m == "AL"), None);
        let tt = ThongTinTam { loai_gia_cong: "m(pitchi)".into(), ..Default::default() };
        assert_eq!(kiem_tra(&tt).as_deref(), Some(LOI_THIEU_PITCHI));
    }
}
