//! Đơn tham khảo (参考) — spec `_docs/specs/2026-11-30-don-tham-khao.md`: nhận mã trong 注意, truy đơn gốc trong kho
//! "Thư mục đơn hoàn thành" (chỉ đọc), so từng tấm, người chốt repeat / làm mới. Trạng thái: `ai\tham_khao.json`.
//! Đọc / đổi DXF và ghép PDF nằm ở `ve_dxf\tham_khao.py`.

use crate::ai_don::{self, chay_lenh, doc_chi_tiet, doc_tiep_nhan, ghi_an_toan, ghi_chi_tiet_don, kiem_python, thu_muc_ve_dxf};
use crate::intake::{thu_tu_bango, TiepNhan};
use crate::plate_spec::{ChiTiet, TamAi};
use ohta_teams_core::parse_graph::bo_dau;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const REPEAT: &str = "repeat";
pub const MOI: &str = "moi";
pub const GIONG: &str = "giong";
pub const KHAC: &str = "khac";
pub const KHONG_RO: &str = "khong_ro";

/// Đơn được nêu trong 注意.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DonNeu {
    pub ma: String,
    pub thu_muc: Option<PathBuf>,
    /// Đơn được nêu là đơn repeat (có -rp.csv)
    pub la_repeat: bool,
    pub loi: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UngVien {
    pub ten: String,
    pub don_goc: String,
    pub thu_muc: PathBuf,
    pub don_neu: String,
    pub ket_qua: String,
    pub khac: Vec<String>,
    pub khong_ro: Vec<String>,
    /// Thông số đơn mới không ghi → lấy theo đơn gốc, chờ người xác nhận
    pub de_xuat: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TamSo {
    pub khoa: String,
    pub ten: String,
    pub q: String,
    /// Thông số đã so; đổi sau khi chốt thì phải chốt lại
    pub dau_van: String,
    pub ung_vien: Vec<UngVien>,
    /// "" (chưa chốt) | repeat | moi
    pub quyet: String,
    /// Tên tấm gốc khi repeat
    pub chon: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThamKhao {
    pub chu_y: String,
    pub don_neu: Vec<DonNeu>,
    pub tam: Vec<TamSo>,
    /// Chuyện phải người xem: không thấy đơn gốc, có thể nhầm mã, dữ liệu đơn gốc lỗi
    pub can_xem: Vec<String>,
    /// Lý do người bỏ qua `can_xem` (trống = chưa bỏ qua)
    pub bo_qua: String,
    /// Mốc ghi các tệp đầu ra (ticks) — khác đi tức là người đã sửa, không ghi đè
    pub moc: std::collections::BTreeMap<String, i64>,
}

fn rx(o: &'static OnceLock<Regex>, s: &str) -> &'static Regex {
    o.get_or_init(|| Regex::new(s).unwrap())
}

/// Mã đơn được nêu trong 注意, theo thứ tự, không lặp. Số sau 見積 / 前回 không phải đơn tham khảo.
pub fn ma_tham_khao(chu_y: &str) -> Vec<String> {
    static BO: OnceLock<Regex> = OnceLock::new();
    static TRUOC: OnceLock<Regex> = OnceLock::new();
    static SAU: OnceLock<Regex> = OnceLock::new();
    static MA: OnceLock<Regex> = OnceLock::new();
    const M: &str = r"[A-Z]?[0-9]{5,6}(?:-[0-9]+)?";
    const CACH: &str = r"[ \t\u{3000}、,・/]";
    // chữ toàn dạng (０-９ Ａ-Ｚ －) về ASCII
    let s: String = chu_y
        .chars()
        .map(|c| match c {
            '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
            c => c,
        })
        .collect();
    let s = rx(&BO, r"(?:見積|前回)[^0-9\n]{0,6}[0-9]+(?:-[0-9]+)?").replace_all(&s, " ");
    let mut vi_tri: Vec<(usize, usize)> = Vec::new();
    for c in rx(&TRUOC, &format!(r"(?:参考|リピート){CACH}*(?:(?:No|NO)[.,]?)?:?({M}(?:{CACH}+{M})*)")).captures_iter(&s) {
        vi_tri.push((c.get(1).unwrap().start(), c.get(1).unwrap().end()));
    }
    for c in rx(&SAU, &format!(r"({M}(?:{CACH}+{M})*){CACH}*(?:図面)?{CACH}*参考")).captures_iter(&s) {
        vi_tri.push((c.get(1).unwrap().start(), c.get(1).unwrap().end()));
    }
    vi_tri.sort();
    let mut ra: Vec<String> = Vec::new();
    for (a, b) in vi_tri {
        for m in rx(&MA, M).find_iter(&s[a..b]) {
            if !ra.iter().any(|x| x == m.as_str()) {
                ra.push(m.as_str().to_string());
            }
        }
    }
    ra
}

/// Thư mục tên đúng `ma` dưới các gốc, tối đa 3 cấp.
pub fn tim_thu_muc(goc: &[PathBuf], ma: &str) -> Option<PathBuf> {
    let mut muc: Vec<PathBuf> = goc.to_vec();
    for _ in 0..3 {
        let mut con = Vec::new();
        for m in &muc {
            for p in std::fs::read_dir(m).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
                if p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(ma)) {
                    return Some(p);
                }
                con.push(p);
            }
        }
        muc = con;
    }
    None
}

/// Mã đơn của tên tấm: `121703-1` → `121703`, `131304-1-2` → `131304-1`.
fn don_cua_tam(ten: &str) -> &str {
    ten.rsplit_once('-').map(|x| x.0).unwrap_or(ten)
}

/// Thư mục có thể là đơn gốc của tấm `ten`: theo mã đơn trong tên (121703-1 → 121703). Mã đời cũ không có "-"
/// (X1016097) mà không có thư mục cùng tên → mọi đơn trong kho có `<mã>-S.dxf` và `<mã>.csv` ghi tấm đó.
pub fn tim_don_goc(kho: &[PathBuf], ten: &str) -> Vec<PathBuf> {
    if let Some(p) = tim_thu_muc(kho, don_cua_tam(ten)) {
        return vec![p];
    }
    if ten.contains('-') {
        return Vec::new();
    }
    let ghi_tam = |d: &Path| {
        let Some(ma) = d.file_name().map(|n| n.to_string_lossy().into_owned()) else { return false };
        d.join(format!("{ma}-S.dxf")).is_file()
            && std::fs::read(d.join(format!("{ma}.csv")))
                .is_ok_and(|b| String::from_utf8_lossy(&b).lines().any(|l| l.trim_start_matches('\u{feff}').split(',').next() == Some(ten)))
    };
    let mut muc: Vec<PathBuf> = kho.to_vec();
    let mut ra = Vec::new();
    for _ in 0..3 {
        let con: Vec<PathBuf> = muc.iter().flat_map(|m| std::fs::read_dir(m).into_iter().flatten().flatten().map(|e| e.path())).filter(|p| p.is_dir()).collect();
        ra.extend(con.iter().filter(|d| ghi_tam(d)).cloned());
        muc = con;
    }
    ra.sort();
    ra
}

pub fn file_tham_khao(tm: &Path) -> PathBuf {
    tm.join("ai").join("tham_khao.json")
}

pub fn doc(tm: &Path) -> Option<ThamKhao> {
    let s = std::fs::read_to_string(file_tham_khao(tm)).ok()?;
    serde_json::from_str(s.trim_start_matches('\u{feff}')).ok()
}

pub fn ghi(tm: &Path, t: &ThamKhao) -> Result<(), String> {
    ghi_an_toan(&file_tham_khao(tm), serde_json::to_string_pretty(t).map_err(|e| e.to_string())?.as_bytes())
}

/// Chạy `tham_khao.py`, trả JSON dòng cuối; {"loi"} → Err.
pub fn py(goc: &Path, ts: &[&str]) -> Result<Value, String> {
    let tt = kiem_python(goc, false);
    if !tt.san_sang() {
        return Err(tt.loi);
    }
    let ve_dxf = thu_muc_ve_dxf(goc);
    let f = ve_dxf.join("tham_khao.py").to_string_lossy().into_owned();
    let mut a: Vec<&str> = vec![&f];
    a.extend(ts);
    let r = chay_lenh(&tt.python.unwrap_or_default(), &ve_dxf, &a, 180)?;
    let cuoi = r.stdout.trim().rsplit('\n').next().unwrap_or("").trim().to_string();
    let v: Value = serde_json::from_str(&cuoi).map_err(|_| format!("tham_khao.py lỗi: {}", r.ra.trim()))?;
    match v.get("loi").and_then(Value::as_str) {
        Some(l) => Err(l.to_string()),
        None if r.ma == 0 => Ok(v),
        None => Err(format!("tham_khao.py lỗi: {}", r.ra.trim())),
    }
}

fn chuoi(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").trim().to_string()
}

fn cac_so(s: &str) -> Vec<f64> {
    static R: OnceLock<Regex> = OnceLock::new();
    rx(&R, r"[0-9]+(?:\.[0-9]+)?").find_iter(s).filter_map(|m| m.as_str().parse().ok()).collect()
}

fn bang(a: &str, b: &str) -> bool {
    match (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
        (Ok(x), Ok(y)) => (x - y).abs() < 1e-6,
        _ => bo_dau(a.trim()) == bo_dau(b.trim()),
    }
}

/// Kích thước phẳng của tấm mới: td_x / td_y là số đơn thì lấy, không thì `kich_thuoc`.
fn kich_moi(t: &TamAi) -> Vec<f64> {
    let mut k = match (t.td_x.trim().parse::<f64>(), t.td_y.trim().parse::<f64>()) {
        (Ok(x), Ok(y)) => vec![x, y],
        _ => cac_so(&t.kich_thuoc),
    };
    k.sort_by(f64::total_cmp);
    k
}

/// Ø từng lỗ của tấm mới; None = có lỗ không phải lỗ tròn thường (dài, khoá, sara, ren) hoặc thiếu số.
fn lo_moi(t: &TamAi) -> Option<Vec<f64>> {
    let l: Vec<Value> = serde_json::from_str(if t.lo_json.trim().is_empty() { "[]" } else { &t.lo_json }).ok()?;
    let mut ra = Vec::new();
    for g in &l {
        let so = |k: &str| g.get(k).and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
        if !chuoi(g, "kieu").is_empty() || !chuoi(g, "taro").is_empty() {
            return None;
        }
        ra.extend(std::iter::repeat_n(so("d")?, so("so_luong")? as usize));
    }
    ra.sort_by(f64::total_cmp);
    Some(ra)
}

fn mang_rong(s: &str) -> bool {
    matches!(s.trim(), "" | "[]" | "{}")
}

/// So tấm mới với một tấm gốc (JSON của `tham_khao.py --doc`). "giống" chỉ khi mọi thứ code so được đều khớp và không còn gì phải nhìn.
pub fn so_tam(t: &TamAi, g: &Value) -> UngVien {
    let mut u = UngVien { ten: chuoi(g, "ten"), ..Default::default() };
    for (ten, moi, cu) in [("M", &t.m, chuoi(g, "M")), ("T", &t.t, chuoi(g, "T")), ("Z", &t.z, chuoi(g, "Z"))] {
        if moi.trim().is_empty() {
            u.de_xuat.push(format!("{ten}={cu}"));
            u.khong_ro.push(format!("{ten} đơn mới không ghi"));
        } else if !bang(moi, &cu) {
            u.khac.push(format!("{ten}: {} ≠ {cu}", moi.trim()));
        } else if t.khong_chac.contains(ten) && !t.da_sua.contains(ten) {
            u.khong_ro.push(format!("{ten} đọc chưa chắc"));
        }
    }
    let mut cu: Vec<f64> = ["x", "y"].iter().filter_map(|k| g.get(*k).and_then(Value::as_f64)).collect();
    cu.sort_by(f64::total_cmp);
    let moi = kich_moi(t);
    let be_cu = g.get("be").and_then(Value::as_bool).unwrap_or(true);
    let be_moi = t.kieu_td != "phang" || t.td_x.trim().parse::<f64>().is_err() || t.td_y.trim().parse::<f64>().is_err();
    if moi.len() != 2 || cu.len() != 2 || be_moi {
        u.khong_ro.push("kích thước phẳng".into());
    } else if moi.iter().zip(&cu).any(|(a, b)| (a - b).abs() > 0.05) {
        u.khac.push(format!("kích thước: {} × {} ≠ {} × {}", moi[1], moi[0], cu[1], cu[0]));
    }
    if be_cu || be_moi {
        u.khong_ro.push("đường bẻ / cách bẻ".into());
    }
    let lo_cu: Vec<f64> = g.get("lo").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
    match lo_moi(t) {
        None => u.khong_ro.push("lỗ (dài / ren / sara)".into()),
        Some(l) if l.len() != lo_cu.len() || l.iter().zip(&lo_cu).any(|(a, b)| (a - b).abs() > 0.05) => u.khac.push(format!("lỗ: {} ≠ {}", l.len(), lo_cu.len())),
        Some(l) if !l.is_empty() => u.khong_ro.push("vị trí lỗ".into()),
        Some(_) => {}
    }
    if !g.get("chu_nhat").and_then(Value::as_bool).unwrap_or(false) || t.bien_dang != "4canh" {
        u.khong_ro.push("biên dạng".into());
    }
    if !mang_rong(&t.goc) || !mang_rong(&t.khoet) {
        u.khong_ro.push("góc bo / khoét".into());
    }
    if !mang_rong(&t.ke_gaki_json) || !mang_rong(&t.slit_json) || g.get("khac_lop").and_then(Value::as_array).is_some_and(|a| !a.is_empty()) {
        u.khong_ro.push("ケガキ / slit".into());
    }
    for (ten, v) in [("dung sai", &t.dung_sai), ("mặt đẹp", &t.mat), ("ghi chú riêng", &t.ghi_chu_jp)] {
        if !v.trim().is_empty() {
            u.khong_ro.push(ten.into());
        }
    }
    for d in g.get("them").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
        u.khong_ro.push(format!("đơn gốc ghi \"{d}\""));
    }
    if t.q.trim().parse::<u32>().map_or(true, |q| q == 0) {
        u.khong_ro.push("số lượng đơn mới".into());
    }
    u.ket_qua = if !u.khac.is_empty() { KHAC } else if !u.khong_ro.is_empty() { KHONG_RO } else { GIONG }.into();
    u
}

fn dau_van(t: &TamAi) -> String {
    [&t.m, &t.t, &t.z, &t.q, &t.kich_thuoc, &t.td_x, &t.td_y, &t.lo_json, &t.goc, &t.khoet, &t.bien_dang].map(|s| s.trim()).join("|")
}

/// Đối chiếu đơn (chỉ đọc kho). Giữ quyết định cũ của tấm không đổi thông số. `chu_y` trống → lấy 注意 trong tiep_nhan.json.
pub fn doi_chieu(goc: &Path, tm: &Path, chu_y: &str, kho: &[PathBuf]) -> Result<ThamKhao, String> {
    let cu = doc(tm).unwrap_or_default();
    let tn = doc_tiep_nhan(tm).unwrap_or_default();
    let chu_y = [chu_y, &tn.chu_y, &cu.chu_y].into_iter().find(|s| !s.trim().is_empty()).unwrap_or("").trim().to_string();
    let ma = ma_tham_khao(&chu_y);
    if ma.is_empty() {
        return Err("注意 của đơn không nêu mã đơn tham khảo.".into());
    }
    if kho.is_empty() {
        return Err("Chưa đặt Thư mục đơn hoàn thành (⚙ → Thư mục đơn).".into());
    }
    let mut ct = doc_chi_tiet(tm).ok_or("Chưa có ai\\chi_tiet.json — đọc bản vẽ trước rồi mới đối chiếu.")?;
    // chuẩn hoá M / Z trước khi so: vẽ lại cũng chuẩn hoá, để sau thì dấu vân bảng tấm đổi và phải chốt lại
    ai_don::kiem_luat(goc, &mut ct, tm, &ai_don::ma_don_cua(tm))?;
    let mut kq = ThamKhao { chu_y, moc: cu.moc.clone(), ..Default::default() };
    // (đơn được nêu, đơn gốc, thư mục gốc, JSON tấm)
    let mut nguon: Vec<(String, String, PathBuf, Value)> = Vec::new();
    for m in &ma {
        let mut d = DonNeu { ma: m.clone(), ..Default::default() };
        // 130566-5: thư mục 130566-5, không có thì tấm -5 của 130566
        let mut chi_tam: Option<&str> = None;
        d.thu_muc = tim_thu_muc(kho, m).or_else(|| {
            let (g, _) = m.rsplit_once('-')?;
            chi_tam = Some(m);
            tim_thu_muc(kho, g)
        });
        let Some(tmd) = d.thu_muc.clone() else {
            kq.can_xem.push(format!("Không thấy đơn {m} trong Thư mục đơn hoàn thành"));
            kq.don_neu.push(d);
            continue;
        };
        let j = match py(goc, &["--doc", &tmd.to_string_lossy()]) {
            Ok(j) => j,
            Err(e) => {
                kq.can_xem.push(format!("{m}: {e}"));
                kq.don_neu.push(d);
                continue;
            }
        };
        let ds_loi = |j: &Value| j.get("loi").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(String::from).collect::<Vec<_>>();
        d.loi = ds_loi(&j);
        // công ty hai đơn đều biết mà khác → có thể người tạo đơn ghi nhầm mã
        let nghi_cong_ty = |j: &Value, can_xem: &mut Vec<String>| {
            let c = chuoi(j, "cong_ty");
            if !c.is_empty() && !tn.cong_ty_gia.trim().is_empty() && !bang(&c, &tn.cong_ty_gia) {
                can_xem.push(format!("Có thể nhầm mã: đơn {} của {c}, đơn này của {}", chuoi(j, "ma"), tn.cong_ty_gia.trim()));
            }
        };
        nghi_cong_ty(&j, &mut kq.can_xem);
        let them = |nguon: &mut Vec<_>, j: &Value, thu_muc: &Path, loc: &dyn Fn(&str) -> bool| {
            let mut n = 0;
            for t in j.get("tam").and_then(Value::as_array).into_iter().flatten().filter(|t| loc(&chuoi(t, "ten"))) {
                nguon.push((m.clone(), chuoi(j, "ma"), thu_muc.to_path_buf(), t.clone()));
                n += 1;
            }
            n
        };
        them(&mut nguon, &j, &tmd, &|ten| chi_tam.is_none_or(|c| c == ten));
        // đơn repeat: nhảy thẳng theo tên tấm tới đơn gốc, không lần từng đời
        for r in j.get("rp").and_then(Value::as_array).into_iter().flatten() {
            d.la_repeat = true;
            let ten = chuoi(r, "ten");
            if chi_tam.is_some_and(|c| c != ten) {
                continue;
            }
            let don = don_cua_tam(&ten);
            let goc_co = tim_don_goc(kho, &ten);
            let [tmg] = goc_co.as_slice() else {
                kq.can_xem.push(if goc_co.is_empty() {
                    format!("Không thấy đơn gốc {don} (tấm {ten}, nêu ở đơn {m})")
                } else {
                    format!("Tấm {ten} (nêu ở đơn {m}) có ở nhiều đơn gốc: {}", goc_co.iter().filter_map(|p| p.file_name()).map(|n| n.to_string_lossy()).collect::<Vec<_>>().join(", "))
                });
                continue;
            };
            let tmg = tmg.clone();
            match py(goc, &["--doc", &tmg.to_string_lossy()]) {
                Ok(jg) => {
                    nghi_cong_ty(&jg, &mut kq.can_xem);
                    if them(&mut nguon, &jg, &tmg, &|t| t == ten) == 0 {
                        kq.can_xem.push(format!("Đơn gốc {don} không có tấm {ten}: {}", ds_loi(&jg).join("; ")));
                    }
                }
                Err(e) => kq.can_xem.push(format!("{don}: {e}")),
            }
        }
        kq.can_xem.extend(d.loi.iter().map(|l| format!("Đơn {m}: {l}")));
        kq.don_neu.push(d);
    }
    let mut co_tam_gan = false;
    for t in &ct.tam {
        let mut uv: Vec<UngVien> = Vec::new();
        for (neu, don, thu_muc, g) in &nguon {
            if uv.iter().any(|u| u.ten == chuoi(g, "ten")) {
                continue;
            }
            uv.push(UngVien { don_goc: don.clone(), thu_muc: thu_muc.clone(), don_neu: neu.clone(), ..so_tam(t, g) });
        }
        uv.sort_by_key(|u| (u.khac.len(), u.khong_ro.len()));
        co_tam_gan |= uv.iter().any(|u| !u.khac.iter().any(|k| k.starts_with("T:") || k.starts_with("kích thước")));
        let dv = dau_van(t);
        let c = cu.tam.iter().find(|c| c.khoa == t.khoa() && c.dau_van == dv && (c.quyet != REPEAT || uv.iter().any(|u| u.ten == c.chon)));
        kq.tam.push(TamSo {
            khoa: t.khoa(),
            ten: t.ten.clone(),
            q: t.q.trim().to_string(),
            dau_van: dv,
            ung_vien: uv,
            quyet: c.map(|c| c.quyet.clone()).unwrap_or_default(),
            chon: c.map(|c| c.chon.clone()).unwrap_or_default(),
        });
    }
    if !nguon.is_empty() && !co_tam_gan {
        kq.can_xem.push("Có thể nhầm mã: không tấm nào của đơn này giống tấm của đơn được nêu — hỏi lại người tạo đơn".into());
    }
    kq.can_xem.dedup();
    // chuyện phải xem đổi thì lý do bỏ qua cũ không còn giá trị
    kq.bo_qua = if cu.can_xem == kq.can_xem { cu.bo_qua } else { String::new() };
    dong_bo_moi(tm, &kq)?;
    ghi(tm, &kq)?;
    Ok(kq)
}

/// Cờ `moi` của chi_tiet.json theo quyết định: repeat → không đánh số, không vẽ.
fn dong_bo_moi(tm: &Path, k: &ThamKhao) -> Result<(), String> {
    let Some(mut ct) = doc_chi_tiet(tm) else { return Ok(()) };
    let mut doi = false;
    for (t, s) in ct.tam.iter_mut().zip(&k.tam) {
        // chưa chốt: giữ cờ người đã đặt ở bảng tấm; chốt rồi (kể cả mở lại từ repeat) thì theo quyết định
        let moi = match s.quyet.as_str() {
            REPEAT => false,
            MOI => true,
            _ => t.moi,
        };
        if t.moi != moi {
            t.moi = moi;
            doi = true;
        }
    }
    if doi {
        ghi_chi_tiet_don(tm, &ct)?;
    }
    Ok(())
}

/// Người chốt một tấm (`i` từ 0). Repeat phải chọn đúng một tấm gốc trong danh sách và số lượng hợp lệ.
pub fn chot(tm: &Path, i: usize, quyet: &str, chon: &str) -> Result<ThamKhao, String> {
    let mut k = doc(tm).ok_or("Chưa đối chiếu đơn tham khảo.")?;
    let n = k.tam.len();
    let t = k.tam.get_mut(i).ok_or_else(|| format!("Đơn có {n} tấm, không có tấm thứ {}.", i + 1))?;
    match quyet {
        REPEAT => {
            let u = t.ung_vien.iter().find(|u| u.ten == chon).ok_or_else(|| format!("Tấm gốc {chon} không có trong danh sách đối chiếu."))?;
            if t.q.parse::<u32>().map_or(true, |q| q == 0) {
                return Err(format!("{}: chưa có số lượng của đơn mới.", t.ten));
            }
            t.chon = u.ten.clone();
        }
        MOI => t.chon.clear(),
        _ => return Err("Quyết định phải là repeat hoặc moi.".into()),
    }
    t.quyet = quyet.into();
    dong_bo_moi(tm, &k)?;
    ghi(tm, &k)?;
    Ok(k)
}

/// Người bỏ qua các mục `can_xem`, bắt buộc có lý do.
pub fn bo_qua(tm: &Path, ly_do: &str) -> Result<ThamKhao, String> {
    if ly_do.trim().is_empty() {
        return Err("Ghi lý do bỏ qua.".into());
    }
    let mut k = doc(tm).ok_or("Chưa đối chiếu đơn tham khảo.")?;
    k.bo_qua = ly_do.trim().into();
    ghi(tm, &k)?;
    Ok(k)
}

/// Lý do chưa được vẽ / CAP / gửi; None = đơn không tham khảo gì hoặc đã chốt xong.
pub fn chan(tm: &Path) -> Option<String> {
    let tn = doc_tiep_nhan(tm).unwrap_or_default();
    let k = doc(tm);
    let chu_y = if tn.chu_y.trim().is_empty() { k.as_ref().map(|k| k.chu_y.clone()).unwrap_or_default() } else { tn.chu_y.clone() };
    if ma_tham_khao(&chu_y).is_empty() {
        return None;
    }
    let ds = ma_tham_khao(&chu_y).join(", ");
    let Some(k) = k else {
        return Some(format!("Đơn tham khảo {ds}: chưa đối chiếu với đơn gốc (phòng AI → Đối chiếu, hoặc lamdon ref)."));
    };
    if ma_tham_khao(&k.chu_y) != ma_tham_khao(&chu_y) {
        return Some(format!("注意 đã đổi ({ds}) sau lần đối chiếu — đối chiếu lại."));
    }
    let ct = doc_chi_tiet(tm).unwrap_or_default();
    if ct.tam.len() != k.tam.len() || ct.tam.iter().zip(&k.tam).any(|(t, s)| t.khoa() != s.khoa || dau_van(t) != s.dau_van) {
        return Some("Bảng tấm đã đổi sau lần đối chiếu đơn tham khảo — đối chiếu lại.".into());
    }
    if !k.can_xem.is_empty() && k.bo_qua.is_empty() {
        return Some(format!("🔴 Đơn tham khảo {ds}: {} (xem rồi bỏ qua kèm lý do).", k.can_xem.join("; ")));
    }
    // không có tấm gốc để so (đã bỏ qua) thì là tấm mới, khỏi chốt
    let con: Vec<String> = k.tam.iter().enumerate().filter(|(_, t)| t.quyet.is_empty() && !t.ung_vien.is_empty()).map(|(i, t)| format!("{}. {}", i + 1, t.ten)).collect();
    (!con.is_empty()).then(|| format!("Đơn tham khảo {ds}: chưa chốt repeat / làm mới cho {}.", con.join(", ")))
}

/// Dòng repeat của đơn: (tên tấm, số lượng, chỉ số tấm). Cùng tấm gốc, cùng 品番, cùng ghi chú (ngày giao…) thì cộng lại.
pub fn dong_rp(ct: &ChiTiet, k: &ThamKhao) -> Vec<(String, u32, Vec<usize>)> {
    let mut ra: Vec<(String, u32, Vec<usize>)> = Vec::new();
    for (i, s) in k.tam.iter().enumerate().filter(|(_, s)| s.quyet == REPEAT) {
        let q: u32 = s.q.parse().unwrap_or(0);
        let nhom = |i: usize| ct.tam.get(i).map(|t| (t.so_ban_ve.trim().to_string(), t.ghi_chu_jp.trim().to_string()));
        match ra.iter_mut().find(|r| r.0 == s.chon && nhom(r.2[0]) == nhom(i)) {
            Some(r) => {
                r.1 += q;
                r.2.push(i);
            }
            None => ra.push((s.chon.clone(), q, vec![i])),
        }
    }
    ra
}

/// `<mã>-rp.csv`: UTF-8 BOM, không tiêu đề, giá trống (= lấy giá đơn gần nhất).
pub fn csv_rp(dong: &[(String, u32, Vec<usize>)]) -> String {
    format!("\u{feff}{}", dong.iter().map(|d| format!("{},{},", d.0, d.1)).collect::<Vec<_>>().join("\r\n"))
}

/// Mọi tấm đều repeat (và có tấm).
pub fn repeat_het(tm: &Path) -> bool {
    doc(tm).is_some_and(|k| !k.tam.is_empty() && k.tam.iter().all(|t| t.quyet == REPEAT))
}

/// Có tấm chốt repeat (một phần hoặc hoàn toàn).
pub fn co_repeat(tm: &Path) -> bool {
    doc(tm).is_some_and(|k| k.tam.iter().any(|t| t.quyet == REPEAT))
}

/// Dòng thêm vào tin gửi check; không phải đơn tham khảo → "".
pub fn tin(tm: &Path) -> String {
    let Some(k) = doc(tm) else { return String::new() };
    let mut d = Vec::new();
    let rp = dong_rp(&doc_chi_tiet(tm).unwrap_or_default(), &k);
    let neu = k.don_neu.iter().map(|d| d.ma.as_str()).collect::<Vec<_>>().join(", ");
    if !rp.is_empty() {
        d.push(format!("Repeat: {} (đơn được nêu {neu})", rp.iter().map(|r| format!("{} ×{}", r.0, r.1)).collect::<Vec<_>>().join(", ")));
    } else if !k.don_neu.is_empty() {
        d.push(format!("Tham khảo: {neu}, không có tấm repeat"));
    }
    let mut kiem: Vec<String> = k
        .tam
        .iter()
        .filter_map(|t| {
            let u = if t.quyet == REPEAT { t.ung_vien.iter().find(|u| u.ten == t.chon) } else { t.ung_vien.first() }?;
            let y: Vec<&str> = u.khac.iter().chain(&u.khong_ro).map(String::as_str).collect();
            (!y.is_empty()).then(|| format!("{} so với {}: {}", t.ten, u.ten, y.join(", ")))
        })
        .collect();
    kiem.extend(k.can_xem.iter().cloned());
    if !kiem.is_empty() {
        d.push(format!("Nhờ check kỹ (tham khảo):
{}", kiem.iter().map(|x| format!("- {x}")).collect::<Vec<_>>().join("
")));
    }
    if !k.can_xem.is_empty() && !k.bo_qua.trim().is_empty() {
        d.push(format!("Cảnh báo đơn gốc đã bỏ qua vì: {}", k.bo_qua.trim()));
    }
    d.join("\n")
}

/// Các PDF phiếu / bản vẽ của đơn mới ở ai\goc, thứ tự như -番号.
pub fn pdf_chinh(tm: &Path, tn: &TiepNhan) -> Vec<PathBuf> {
    let dir = ai_don::thu_muc_tep(tm);
    let mut ds: Vec<PathBuf> = thu_tu_bango(&tn.tep).iter().map(|t| dir.join(crate::intake::ten_an_toan(&t.ten))).filter(|p| p.is_file()).collect();
    if ds.is_empty() {
        ds = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf"))).collect();
        ds.sort();
    }
    ds
}

/// Việc cho `tham_khao.py --bango`.
pub fn viec_bango(tm: &Path, ct: &ChiTiet, tn: &TiepNhan, k: &ThamKhao, ra: &Path) -> Value {
    let nhan: Vec<Value> = k
        .tam
        .iter()
        .zip(&ct.tam)
        .filter(|(s, _)| s.quyet == REPEAT)
        .map(|(s, t)| {
            let o = |j: &str| serde_json::from_str::<Value>(j).unwrap_or(json!({}));
            json!({"ten": s.chon, "tep": t.tep, "trang": t.trang, "vung": o(&t.vung_json), "phieu": o(&t.vung_phieu_json)})
        })
        .collect();
    let tk: Vec<Value> = k
        .don_neu
        .iter()
        .filter(|d| k.tam.iter().any(|t| t.quyet == REPEAT && t.ung_vien.iter().any(|u| u.ten == t.chon && u.don_neu == d.ma)))
        .filter_map(|d| {
            let dir = d.thu_muc.as_ref()?;
            let ma = dir.file_name()?.to_string_lossy().into_owned();
            let can = format!("{ma}-番号.pdf").to_lowercase();
            let f = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().to_lowercase() == can))?;
            Some(json!({"ma": ma, "pdf": f}))
        })
        .collect();
    json!({"ra": ra, "trang_chinh": pdf_chinh(tm, tn), "nhan": nhan, "tham_khao": tk})
}

/// Chỗ ghi `f` mà không đè bản người: chưa có / còn đúng mốc lần ghi trước → `f`, không thì "<tên> (2)".
pub fn cho_ghi(f: &Path, moc: i64) -> PathBuf {
    if !f.exists() || moc_tep(f) == moc {
        return f.to_path_buf();
    }
    let (s, e) = (f.file_stem().unwrap_or_default().to_string_lossy(), f.extension().unwrap_or_default().to_string_lossy());
    f.with_file_name(format!("{s} (2).{e}"))
}

pub fn moc_tep(f: &Path) -> i64 {
    std::fs::metadata(f)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| (d.as_nanos() / 100) as i64 + 621_355_968_000_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nhan_ma_trong_chu_y() {
        let m = |s: &str| ma_tham_khao(s).join(" ");
        assert_eq!(m("参考128125"), "128125");
        assert_eq!(m("120177 図面参考"), "120177");
        assert_eq!(m("見積NO,081124-23  \n85161 103845 図面参考"), "85161 103845");
        assert_eq!(m("参考130566-5"), "130566-5");
        assert_eq!(m("リピート124725"), "124725");
        assert_eq!(m("参考１２８１２５"), "128125");
        assert_eq!(m("参考124899　現場：12mmは材料をひっくり返して切断。"), "124899");
        assert_eq!(m("見積No,081117-20\n110900 図面参考"), "110900");
        assert_eq!(m("見積No,081022-8　参考111885"), "111885");
        // không phải đơn tham khảo
        assert_eq!(m("前回113832で貼り付けされていなかったとご指摘がありました\n120177 図面参考"), "120177");
        assert_eq!(m("見積No,081112-17"), "");
        assert_eq!(m("参考見積No,080526-16"), "");
        assert_eq!(m("現場:12/14無償支給材が入ります"), "");
    }

    fn tam() -> TamAi {
        TamAi { ten: "鉄板".into(), m: "SPHC".into(), t: "2.3".into(), z: "SPC".into(), q: "10".into(), kich_thuoc: "2260 x 700".into(), td_x: "2260".into(), td_y: "700".into(), kieu_td: "phang".into(), bien_dang: "4canh".into(), lo_json: "[]".into(), ..Default::default() }
    }
    fn goc() -> Value {
        json!({"ten": "121703-1", "M": "SPHC", "T": "2.30", "Z": "SPC", "x": 2260.0, "y": 700.0, "lo": [], "be": false, "chu_nhat": true, "them": [], "khac_lop": []})
    }

    #[test]
    fn so_tam_chi_giong_khi_khop_het() {
        assert_eq!(so_tam(&tam(), &goc()).ket_qua, GIONG);
        let khac = |f: &dyn Fn(&mut TamAi)| {
            let mut t = tam();
            f(&mut t);
            so_tam(&t, &goc()).ket_qua
        };
        assert_eq!(khac(&|t| t.t = "3.2".into()), KHAC);
        assert_eq!(khac(&|t| t.m = "SS400".into()), KHAC);
        assert_eq!(khac(&|t| t.td_y = "701".into()), KHAC);
        assert_eq!(khac(&|t| t.lo_json = r#"[{"d":10,"so_luong":2}]"#.into()), KHAC);
        assert_eq!(khac(&|t| t.m = String::new()), KHONG_RO);
        assert_eq!(khac(&|t| t.dung_sai = "±0.1".into()), KHONG_RO);
        assert_eq!(khac(&|t| t.bien_dang = "da_giac".into()), KHONG_RO);
        assert_eq!(khac(&|t| t.q = String::new()), KHONG_RO);
        assert_eq!(khac(&|t| { t.khong_chac.insert("M".into()); }), KHONG_RO);
        assert_eq!(khac(&|t| t.td_x = "100-V-50".into()), KHONG_RO);
        // Q không tham gia so sánh
        assert_eq!(khac(&|t| t.q = "3".into()), GIONG);
    }

    #[test]
    fn cong_dong_rp() {
        let ct = ChiTiet { tam: vec![tam(), tam(), TamAi { so_ban_ve: "B".into(), ..tam() }], ..Default::default() };
        let s = |q: &str| TamSo { q: q.into(), quyet: REPEAT.into(), chon: "121703-1".into(), ..Default::default() };
        let k = ThamKhao { tam: vec![s("10"), s("5"), s("2")], ..Default::default() };
        let d = dong_rp(&ct, &k);
        assert_eq!(csv_rp(&d), "\u{feff}121703-1,15,\r\n121703-1,2,");
        assert_eq!(csv_rp(&[("121703-1".into(), 10, vec![0])]).as_bytes(), b"\xef\xbb\xbf121703-1,10,");
    }

    #[test]
    fn chan_toi_khi_chot_xong() {
        let dir = std::env::temp_dir().join(format!("ohta_tk_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("ai")).unwrap();
        assert!(chan(&dir).is_none()); // đơn thường
        ai_don::ghi_tiep_nhan_don(&dir, &TiepNhan { chu_y: "参考128125".into(), ..Default::default() }).unwrap();
        ghi_chi_tiet_don(&dir, &ChiTiet { tam: vec![tam()], ..Default::default() }).unwrap();
        assert!(chan(&dir).unwrap().contains("chưa đối chiếu"));
        let u = UngVien { ten: "121703-1".into(), don_goc: "121703".into(), don_neu: "128125".into(), ..Default::default() };
        let t = &doc_chi_tiet(&dir).unwrap().tam[0];
        let mut k = ThamKhao { chu_y: "参考128125".into(), can_xem: vec!["x".into()], tam: vec![TamSo { khoa: t.khoa(), ten: "a".into(), q: "10".into(), dau_van: dau_van(t), ung_vien: vec![u], ..Default::default() }], ..Default::default() };
        ghi(&dir, &k).unwrap();
        assert!(chan(&dir).unwrap().contains("🔴"));
        assert!(bo_qua(&dir, " ").is_err());
        k = bo_qua(&dir, "đã hỏi").unwrap();
        assert!(chan(&dir).unwrap().contains("chưa chốt"));
        assert!(chot(&dir, 0, REPEAT, "999-1").is_err() && chot(&dir, 5, MOI, "").is_err());
        chot(&dir, 0, REPEAT, "121703-1").unwrap();
        assert!(chan(&dir).is_none() && repeat_het(&dir));
        assert!(!doc_chi_tiet(&dir).unwrap().tam[0].moi);
        assert!(tin(&dir).contains("Repeat: 121703-1 ×10"));
        // đổi lại làm mới → được đánh số, vẽ lại
        chot(&dir, 0, MOI, "").unwrap();
        assert!(doc_chi_tiet(&dir).unwrap().tam[0].moi && !repeat_het(&dir));
        // bảng tấm đổi / 注意 đổi → chặn lại
        ghi_chi_tiet_don(&dir, &ChiTiet { tam: vec![TamAi { q: "3".into(), ..tam() }], ..Default::default() }).unwrap();
        assert!(chan(&dir).unwrap().contains("Bảng tấm đã đổi"));
        ai_don::ghi_tiep_nhan_don(&dir, &TiepNhan { chu_y: "参考1234567".into(), ..Default::default() }).unwrap();
        assert!(chan(&dir).unwrap().contains("注意 đã đổi"));
        let _ = k;
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn don_goc_cua_ma_tam_doi_cu() {
        let kho = std::env::temp_dir().join(format!("ohta_cu_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&kho);
        let don = |ten: &str, dong: &str, co_s: bool| {
            let d = kho.join(ten);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join(format!("{ten}.csv")), format!("\u{feff}h,Q\r\n{dong},69,\r\n")).unwrap();
            if co_s {
                std::fs::write(d.join(format!("{ten}-S.dxf")), "").unwrap();
            }
            d
        };
        let goc = don("90770-2", "X1016097", true);
        don("131000", "X1016097", false); // không có bản vẽ S: không phải đơn gốc
        don("131001", "X10160970", true);
        let k = [kho.clone()];
        assert_eq!(tim_don_goc(&k, "X1016097"), vec![goc.clone()]);
        assert!(tim_don_goc(&k, "49636").is_empty());
        assert!(tim_don_goc(&k, "99999-1").is_empty()); // tên có mã đơn: chỉ tìm đúng thư mục đó
        assert_eq!(tim_don_goc(&k, "90770-2-1"), vec![goc.clone()]);
        don("131002", "X1016097", true);
        assert_eq!(tim_don_goc(&k, "X1016097").len(), 2); // hai đơn cùng nhận → người xem, không đoán
        std::fs::remove_dir_all(&kho).unwrap();
    }

    #[test]
    fn tim_thu_muc_toi_da_3_cap_va_khong_de_ban_nguoi() {
        let dir = std::env::temp_dir().join(format!("ohta_kho_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("2026").join("11").join("121703")).unwrap();
        std::fs::create_dir_all(dir.join("121703-HT")).unwrap();
        assert_eq!(tim_thu_muc(&[dir.clone()], "121703"), Some(dir.join("2026").join("11").join("121703")));
        assert_eq!(tim_thu_muc(&[dir.clone()], "1217"), None);
        let f = dir.join("a.pdf");
        assert_eq!(cho_ghi(&f, 0), f);
        std::fs::write(&f, "x").unwrap();
        assert_eq!(cho_ghi(&f, 0), dir.join("a (2).pdf"));
        assert_eq!(cho_ghi(&f, moc_tep(&f)), f);
        assert_eq!(don_cua_tam("131304-1-2"), "131304-1");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
