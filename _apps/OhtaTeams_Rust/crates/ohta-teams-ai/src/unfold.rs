use crate::ai_schema::{
    body_claude, khoi, kieu, lua_chon, mang, obj, parse_claude_envelope, pdf_khoi, TokenUsage,
};
use crate::ai_schema::so_json;
use crate::corner_cutout::{doc_goc, doc_khoet, goc_json, khoet_json, parse_tham_so, parse_tham_so_json};
use crate::plate_spec::{chua_chac_con_lai, TamAi};
use crate::qc_rules::{so, ten_tam, VanDe, TT_BO_QUA};
use crate::trav::TraVCandidate;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::path::Path;
use std::sync::OnceLock;

pub const CHUA_CO_MAU: &str = "chua_co";
pub const TIEU_DE_CSV: &str = "エクスポート用,数量,材質,板厚,曲げ,X,Y";
pub const HUONG_DAN_TD: &str = "Số = đoạn ngoài (mm), xen chỗ uốn: b90 = bẻ 90° (b90r2 có R), a90r10 = ấn 1 lần R10, c360r50 = cuộn cung 360° R50, p90 = pitchi. Vd: 50 b90 100 b90 50. Không uốn: một số.";
pub const MAX_TOKENS_TK: u32 = 16000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Uon {
    pub kieu: String,
    pub goc: f64,
    pub r: f64,
    pub cung: f64,
}

impl Default for Uon {
    fn default() -> Self {
        Self {
            kieu: "be".into(),
            goc: 90.0,
            r: 0.0,
            cung: 0.0,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TietDien {
    pub doan: Vec<f64>,
    pub uon: Vec<Uon>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TamTrienKhai {
    pub khoa: String,
    pub ten: String,
    pub kieu: String,
    pub ghi_chu: String,
    pub v_chon: String,
    pub bien_dang: String,
    pub mo_ta_bien_dang: String,
    pub x: TietDien,
    pub y: TietDien,
    pub dong_v: Vec<String>,
    pub x_phang: Option<f64>,
    pub y_phang: Option<f64>,
    pub lam_tay: bool,
    pub chi_tiet: Vec<String>,
    pub canh_bao: Vec<String>,
    pub cac_v: Vec<String>,
    pub ky_hieu: String,
    pub be_x: Vec<f64>,
    pub be_y: Vec<f64>,
    pub doan_phang_x: Vec<f64>,
    pub doan_phang_y: Vec<f64>,
}

impl TamTrienKhai {
    pub fn default_be() -> Self {
        Self {
            kieu: "phang".into(),
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KetQuaTrienKhai {
    pub tam: Vec<TamTrienKhai>,
    pub tu_xac_nhan: String,
    pub luc: String,
    pub token_vao: i64,
    pub token_ra: i64,
    pub tien: f64,
}

pub fn f2(d: f64) -> String {
    let r = (d * 100.0).round() / 100.0;
    let s = format!("{r:.2}");
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" {
        "0".into()
    } else {
        trimmed.to_string()
    }
}

pub fn delta_tu_chu(chu: &str) -> Option<f64> {
    static RX: OnceLock<Regex> = OnceLock::new();
    let rx = RX.get_or_init(|| Regex::new(r"(?:-|引代\s*)(\d+(?:\.\d+)?)\s*\(").unwrap());
    rx.captures(chu).and_then(|c| c[1].parse::<f64>().ok())
}

pub fn chu_td(td: &TietDien) -> String {
    let mut p = Vec::new();
    let n = td.doan.len().max(td.uon.len());
    for i in 0..n {
        if let Some(&d) = td.doan.get(i) {
            p.push(f2(d));
        }
        if let Some(u) = td.uon.get(i) {
            let r = if u.r > 0.0 {
                format!("r{}", f2(u.r))
            } else {
                String::new()
            };
            let part = match u.kieu.as_str() {
                "an_1_lan" => format!("a{}{r}", f2(u.goc)),
                "cuon" => format!("c{}{r}", f2(u.cung)),
                "pitchi" => format!("p{}{r}", f2(u.goc)),
                _ => format!("b{}{r}", f2(u.goc)),
            };
            p.push(part);
        }
    }
    p.join(" ")
}

pub fn doc_chu_td(s: &str) -> Result<TietDien, String> {
    static RX_UON: OnceLock<Regex> = OnceLock::new();
    let rx = RX_UON.get_or_init(|| {
        Regex::new(r"(?i)^([bacp])(\d+(?:\.\d+)?)°?(?:r(\d+(?:\.\d+)?))?$").unwrap()
    });
    let mut td = TietDien::default();
    let clean = s.replace([',', '+'], " ");
    let tu: Vec<&str> = clean.split_whitespace().collect();
    for (i, &w) in tu.iter().enumerate() {
        if i % 2 == 0 {
            let Ok(d) = w.parse::<f64>() else {
                return Err(format!("'{w}' phải là một đoạn (số mm)"));
            };
            if d < 0.0 {
                return Err(format!("'{w}' phải là một đoạn (số mm)"));
            }
            td.doan.push(d);
            continue;
        }
        let Some(m) = rx.captures(w) else {
            return Err(format!("'{w}' không phải chỗ uốn (b90, a90r10, c360r50, p90)"));
        };
        let so_val: f64 = m[2].parse::<f64>().unwrap_or(0.0);
        let r: f64 = m
            .get(3)
            .and_then(|g| g.as_str().parse::<f64>().ok())
            .unwrap_or(0.0);
        let k = m[1].chars().next().unwrap_or('b').to_ascii_lowercase();
        if k == 'c' {
            td.uon.push(Uon {
                kieu: "cuon".into(),
                goc: 90.0,
                cung: so_val,
                r,
            });
        } else {
            td.uon.push(Uon {
                kieu: match k {
                    'a' => "an_1_lan",
                    'p' => "pitchi",
                    _ => "be",
                }
                .into(),
                goc: so_val,
                r,
                cung: 0.0,
            });
        }
    }
    if !tu.is_empty() && tu.len() % 2 == 0 {
        return Err("phải kết thúc bằng một đoạn".into());
    }
    Ok(td)
}

#[derive(Debug, Clone, Default)]
pub struct UngVienV {
    pub v: String,
    pub chu: String,
    pub canh_bao: String,
    pub nguon: String,
    pub delta: f64,
}

impl From<&TraVCandidate> for UngVienV {
    fn from(c: &TraVCandidate) -> Self {
        Self {
            v: c.die_label.clone(),
            chu: c.formatted_text.clone(),
            canh_bao: c.warning.clone(),
            nguon: c.source.clone(),
            delta: delta_tu_chu(&c.formatted_text).unwrap_or(0.0),
        }
    }
}

pub fn tinh_trien_khai<F, L>(
    tk: &mut TamTrienKhai,
    tam: &TamAi,
    tra_v: &F,
    t_thuc: f64,
    lmin: &L,
) where
    F: Fn(f64) -> Vec<UngVienV>,
    L: Fn(&str) -> Option<f64>,
{
    tk.chi_tiet.clear();
    tk.canh_bao.clear();
    tk.cac_v.clear();
    tk.be_x.clear();
    tk.be_y.clear();
    tk.doan_phang_x.clear();
    tk.doan_phang_y.clear();
    tk.dong_v.clear();
    tk.x_phang = None;
    tk.y_phang = None;
    tk.lam_tay = tk.kieu == "lam_tay";
    let t_nom = so(&tam.t).unwrap_or(0.0);

    let tat_ca_uon: Vec<Uon> = tk.x.uon.iter().chain(tk.y.uon.iter()).cloned().collect();
    if tat_ca_uon.iter().any(|u| u.kieu == "pitchi") {
        tk.lam_tay = true;
    }
    if tk.lam_tay {
        tk.chi_tiet.push(
            "Làm tay (pitchi / kakumaru / ống co / hình phức tạp) — triển khai trên SolidWorks theo QC B-3, B-4, C-3."
                .into(),
        );
        tk.ky_hieu = ky_hieu(tam, &tat_ca_uon);
        return;
    }

    let be: Vec<&Uon> = tat_ca_uon.iter().filter(|u| u.kieu == "be").collect();
    if let Some(first_be) = be.first() {
        let uv90 = tra_v(first_be.goc);
        for u in &uv90 {
            if !tk.cac_v.contains(&u.v) {
                tk.cac_v.push(u.v.clone());
            }
        }
        if tk.v_chon.is_empty() || !tk.cac_v.contains(&tk.v_chon) {
            let ngan = doan_canh_be(&tk.x)
                .into_iter()
                .chain(doan_canh_be(&tk.y))
                .fold(f64::MAX, f64::min);
            let hop = uv90
                .iter()
                .find(|u| lmin(&u.v).is_none_or(|l| l <= ngan))
                .or_else(|| uv90.first());
            tk.v_chon = hop.map(|u| u.v.clone()).unwrap_or_default();
        }
    }

    let td_x = tk.x.clone();
    let td_y = tk.y.clone();
    let mut be_x = Vec::new();
    let mut doan_x = Vec::new();
    let mut be_y = Vec::new();
    let mut doan_y = Vec::new();
    let ngoai = mat_ngoai(tam);
    tk.x_phang = trai_td(&td_x, "X", tk, tra_v, t_nom, t_thuc, ngoai, &mut be_x, &mut doan_x);
    tk.y_phang = trai_td(&td_y, "Y", tk, tra_v, t_nom, t_thuc, ngoai, &mut be_y, &mut doan_y);
    tk.be_x = be_x;
    tk.doan_phang_x = doan_x;
    tk.be_y = be_y;
    tk.doan_phang_y = doan_y;

    if tk.x.doan.is_empty() {
        tk.canh_bao.push("Chưa có tiết diện hướng X.".into());
    }
    if tk.y.doan.is_empty() {
        tk.canh_bao.push("Chưa có tiết diện hướng Y.".into());
    }
    tk.ky_hieu = ky_hieu(tam, &tat_ca_uon);
}

/// Mặt オモテ = ngoài (Out): `mat` = "Out" hoặc tham_so `m=1` (như mẫu cuon.py). Không ghi → In.
fn mat_ngoai(tam: &TamAi) -> bool {
    matches!(tam.mat.trim().to_lowercase().as_str(), "out" | "o" | "ngoai" | "ngoài")
        || parse_tham_so(&tam.tham_so).get("m") == Some(&1.0)
}

fn doan_canh_be(td: &TietDien) -> Vec<f64> {
    let mut out = Vec::new();
    for i in 0..td.uon.len() {
        if i + 1 < td.doan.len() && td.uon[i].kieu == "be" {
            out.push(td.doan[i]);
            out.push(td.doan[i + 1]);
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn trai_td<F>(
    td: &TietDien,
    huong: &str,
    tk: &mut TamTrienKhai,
    tra_v: &F,
    t_nom: f64,
    t_thuc: f64,
    ngoai: bool,
    vi_tri_be: &mut Vec<f64>,
    doan_phang: &mut Vec<f64>,
) -> Option<f64>
where
    F: Fn(f64) -> Vec<UngVienV>,
{
    if td.doan.is_empty() {
        return None;
    }
    if td.doan.len() != td.uon.len() + 1 {
        tk.canh_bao.push(format!(
            "Tiết diện {huong}: số đoạn phải = số chỗ uốn + 1."
        ));
        return None;
    }
    let mut tong: f64 = td.doan.iter().sum();
    let mut dong = format!(
        "{huong}: {}",
        td.doan.iter().map(|d| f2(*d)).collect::<Vec<_>>().join(" + ")
    );
    let mut cho: Vec<(f64, f64, f64)> = Vec::new();

    for (i, u) in td.uon.iter().enumerate() {
        match u.kieu.as_str() {
            "be" => {
                let uv = tra_v(u.goc);
                let Some(chon) = uv
                    .iter()
                    .find(|x| x.v == tk.v_chon)
                    .or_else(|| uv.first())
                else {
                    tk.canh_bao.push(format!(
                        "{huong} chỗ {}: bảng TV không có góc {}° — tra tay / bẻ thử.",
                        i + 1,
                        f2(u.goc)
                    ));
                    return None;
                };
                tong -= 2.0 * chon.delta;
                cho.push((chon.delta, 0.0, chon.delta));
                let dv = if !chon.chu.is_empty() {
                    chon.chu.clone()
                } else {
                    format!(
                        "V={}-{}({}°)",
                        chon.v.trim_start_matches('V'),
                        f2(chon.delta),
                        f2(u.goc)
                    )
                };
                if !tk.dong_v.contains(&dv) {
                    tk.dong_v.push(dv);
                }
                let ng = if chon.nguon.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", chon.nguon)
                };
                dong.push_str(&format!(
                    " | {}° {} δ{} → −{}{ng}",
                    f2(u.goc),
                    chon.v,
                    f2(chon.delta),
                    f2(2.0 * chon.delta)
                ));
                if !chon.canh_bao.is_empty() {
                    tk.canh_bao
                        .push(format!("{huong} chỗ {}: {}", i + 1, chon.canh_bao));
                }
                if chon.v != tk.v_chon && !tk.v_chon.is_empty() {
                    tk.canh_bao.push(format!(
                        "{huong} chỗ {}: góc {}° không có {}, dùng {}.",
                        i + 1,
                        f2(u.goc),
                        tk.v_chon,
                        chon.v
                    ));
                }
            }
            "an_1_lan" => {
                let theta = 180.0 - u.goc;
                let rad = theta * std::f64::consts::PI / 180.0;
                let lui = (u.r + t_nom) * (rad / 2.0).tan();
                let cung = (u.r + 0.45 * t_thuc) * rad;
                tong += cung - 2.0 * lui;
                cho.push((lui, cung, lui));
                let an = format!("内R{}-発押し{}°", f2(u.r), f2(u.goc));
                if !tk.dong_v.contains(&an) {
                    tk.dong_v.push(an);
                }
                dong.push_str(&format!(
                    " | ấn 1 lần R{} {}°: −2×{} + cung {}",
                    f2(u.r),
                    f2(u.goc),
                    f2(lui),
                    f2(cung)
                ));
            }
            "cuon" => {
                if u.cung <= 0.0 {
                    tk.canh_bao
                        .push(format!("{huong} chỗ {}: cuộn chưa có góc cung.", i + 1));
                    return None;
                }
                // R khách cho: In = R trong, Out = R ngoài → R trung hoà = R ± T thực / 2
                let nua_t = if ngoai { -0.5 * t_thuc } else { 0.5 * t_thuc };
                let cung = (u.r + nua_t) * u.cung * std::f64::consts::PI / 180.0;
                tong += cung;
                cho.push((0.0, cung, 0.0));
                dong.push_str(&format!(
                    " | cuộn R{} cung {}°: + {}",
                    f2(u.r),
                    f2(u.cung),
                    f2(cung)
                ));
            }
            other => {
                tk.canh_bao.push(format!(
                    "{huong} chỗ {}: kiểu uốn '{other}' chưa tính được.",
                    i + 1
                ));
                return None;
            }
        }
    }

    let mut vi_tri = 0.0;
    for (k, &d_orig) in td.doan.iter().enumerate() {
        let truoc_sub = if k > 0 { cho[k - 1].2 } else { 0.0 };
        let sau_sub = if k < cho.len() { cho[k].0 } else { 0.0 };
        let doan = d_orig - truoc_sub - sau_sub;
        doan_phang.push((doan * 100.0).round() / 100.0);
        vi_tri += doan;
        if k < cho.len() {
            vi_tri_be.push(((vi_tri + cho[k].1 / 2.0) * 100.0).round() / 100.0);
            vi_tri += cho[k].1;
        }
    }
    let kq = (tong * 10.0).round() / 10.0;
    tk.chi_tiet.push(format!("{dong} ⇒ {}", f2(kq)));
    Some(kq)
}

pub fn ky_hieu(tam: &TamAi, uon: &[Uon]) -> String {
    let mut k = Vec::new();
    if uon.iter().any(|u| u.kieu == "cuon") {
        k.push('r');
    }
    if uon.iter().any(|u| u.kieu != "cuon") {
        k.push('m');
    }
    if let Ok(Value::Array(lo)) = serde_json::from_str::<Value>(&tam.lo_json) {
        if lo.iter().any(|l| {
            !l.get("taro")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .is_empty()
        }) {
            k.push('t');
        }
        if lo
            .iter()
            .any(|l| l.get("sara").and_then(|v| v.as_bool()) == Some(true))
        {
            k.push('s');
        }
    }
    match k.len() {
        0 => String::new(),
        1 => k[0].to_string(),
        _ => "*".into(),
    }
}

pub fn bien_dang_mac_dinh(tk: &TamTrienKhai) -> &'static str {
    if tk.lam_tay {
        return "";
    }
    if tk.x.uon.iter().chain(tk.y.uon.iter()).any(|u| u.kieu == "cuon") {
        return "cuon";
    }
    if !tk.x.uon.is_empty() && !tk.y.uon.is_empty() {
        return "hop";
    }
    if !tk.x.uon.is_empty() || !tk.y.uon.is_empty() {
        "be"
    } else {
        "phang"
    }
}

pub fn bien_dang_ve(tk: &TamTrienKhai) -> &str {
    if tk.bien_dang.is_empty() {
        bien_dang_mac_dinh(tk)
    } else {
        &tk.bien_dang
    }
}

pub fn bango(title: &str, stt: usize) -> String {
    format!("{title}-{stt}")
}

pub fn dong_fname(tam: &TamAi, tk: &TamTrienKhai, bg: &str) -> Vec<String> {
    let n = if !bg.is_empty() {
        bg
    } else if !tam.so_ban_ve.is_empty() {
        &tam.so_ban_ve
    } else {
        &tam.ten
    };
    let t_str = match tam.t.trim().parse::<f64>() {
        Ok(val) => {
            let s = format!("{val:.3}");
            let mut trimmed = s.trim_end_matches('0').to_string();
            if trimmed.ends_with('.') {
                trimmed.push('0');
            }
            trimmed
        }
        Err(_) => tam.t.clone(),
    };
    let mut d = vec![
        format!("N={n}"),
        format!("M={}", tam.m),
        format!("T={t_str}"),
        format!("Q={}", tam.q),
    ];
    d.extend(tk.dong_v.iter().cloned());
    d.push(format!("Z={}", tam.z));
    if tam.m.contains("縞板") || tam.z.trim().to_ascii_uppercase().ends_with("-SIMA") {
        d.push("裏から見た図".to_string());
    }
    d
}

pub fn ke_gaki_points(t: &TamAi) -> Vec<(f64, f64, f64, f64, f64)> {
    let mut ds = Vec::new();
    let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(&t.ke_gaki_json) else {
        return ds;
    };
    for o in arr.iter().filter_map(|v| v.as_object()) {
        let so_j = |k: &str| o.get(k).and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(so)));
        if let (Some(x), Some(y)) = (so_j("x"), so_j("y")) {
            ds.push((
                x,
                y,
                so_j("canh").unwrap_or(0.0),
                so_j("goc").unwrap_or(90.0),
                so_j("cao").unwrap_or(0.0),
            ));
        }
    }
    ds
}

fn ds_arr(json_str: &str) -> Value {
    serde_json::from_str::<Value>(json_str)
        .ok()
        .filter(|v| v.is_array())
        .unwrap_or_else(|| Value::Array(Vec::new()))
}

pub fn viec_ve(
    title: &str,
    ds: &[(&TamAi, &TamTrienKhai)],
    moi_truong: &str,
    thu_muc_ra: &str,
    thu_vien: &[String],
) -> String {
    let mut tam = Vec::new();
    for (i, (t, tk)) in ds.iter().enumerate() {
        let (Some(x), Some(y)) = (tk.x_phang, tk.y_phang) else { continue; };
        if tk.lam_tay {
            continue;
        }
        let bg = bango(title, i + 1);
        let kg: Vec<Value> = ke_gaki_points(t)
            .into_iter()
            .map(|k| {
                if k.2 > 0.0 {
                    json!([so_json(k.0), so_json(k.1), so_json(k.2), so_json(k.3), so_json(k.4)])
                } else {
                    json!([so_json(k.0), so_json(k.1)])
                }
            })
            .collect();
        let ts = parse_tham_so_json(&t.tham_so);
        let goc_val = doc_goc(&t.goc).map(|g| goc_json(&g)).unwrap_or_default();
        let khoet_val = doc_khoet(&t.khoet).map(|k| khoet_json(&k)).unwrap_or_default();
        tam.push(json!({
            "bango": bg,
            "bien_dang": bien_dang_ve(tk),
            "x": so_json(x),
            "y": so_json(y),
            "be_x": tk.be_x.iter().map(|d| so_json(*d)).collect::<Vec<_>>(),
            "be_y": tk.be_y.iter().map(|d| so_json(*d)).collect::<Vec<_>>(),
            "doan_x": tk.doan_phang_x.iter().map(|d| so_json(*d)).collect::<Vec<_>>(),
            "doan_y": tk.doan_phang_y.iter().map(|d| so_json(*d)).collect::<Vec<_>>(),
            "ke_gaki": kg,
            "slit": ds_arr(&t.slit_json),
            "duong_tam": ds_arr(&t.duong_tam_json),
            "dim_khach": ds_arr(&t.dim_khach_json),
            "dinh": ds_arr(&t.dinh_json),
            "chua_chac": chua_chac_con_lai(t),
            "lo": ds_arr(&t.lo_json),
            "tham_so": ts,
            "goc": goc_val,
            "khoet": khoet_val,
            "t_day": so_json(so(&t.t).unwrap_or(0.0)),
            "fname": dong_fname(t, tk, &bg),
            "ghi_chu": tk.chi_tiet,
        }));
    }
    json!({
        "moi_truong": moi_truong,
        "thu_muc_ra": thu_muc_ra,
        "thu_vien": thu_vien,
        "tam": tam,
    })
    .to_string()
}

pub fn td_phang(t: &TamAi) -> (String, String) {
    if !t.td_x.trim().is_empty()
        || !t.td_y.trim().is_empty()
        || (!t.kieu_td.is_empty() && t.kieu_td != "phang")
    {
        return (t.td_x.clone(), t.td_y.clone());
    }
    let dk = ds_arr(&t.dim_khach_json);
    let arr = dk.as_array().map(Vec::as_slice).unwrap_or(&[]);
    let lon = |loai: &str| -> f64 {
        arr.iter()
            .filter(|o| o.get("loai").and_then(|v| v.as_str()) == Some(loai))
            .filter_map(|o| o.get("gia_tri").and_then(|v| v.as_f64()))
            .fold(0.0, f64::max)
    };
    let mut x = lon("ngang");
    let mut y = lon("doc");
    let kt: Vec<&str> = t
        .kich_thuoc
        .split(['x', 'X', '×', '*'])
        .filter(|s| !s.trim().is_empty())
        .collect();
    if x <= 0.0 && kt.len() == 2 {
        x = so(kt[0]).unwrap_or(0.0);
    }
    if y <= 0.0 && kt.len() == 2 {
        y = so(kt[1]).unwrap_or(0.0);
    }
    (
        if x > 0.0 { f2(x) } else { String::new() },
        if y > 0.0 { f2(y) } else { String::new() },
    )
}

pub fn co_tiet_dien(t: &TamAi) -> bool {
    t.kieu_td == "lam_tay" || !t.td_x.trim().is_empty() || !t.td_y.trim().is_empty()
}

pub fn tu_tam(t: &TamAi) -> TamTrienKhai {
    let (tx, ty) = td_phang(t);
    TamTrienKhai {
        khoa: t.khoa(),
        ten: ten_tam(t),
        kieu: if t.kieu_td.is_empty() {
            "phang".into()
        } else {
            t.kieu_td.clone()
        },
        ghi_chu: t.ghi_chu_td.clone(),
        bien_dang: t.bien_dang.clone(),
        mo_ta_bien_dang: t.mo_ta_bien_dang.clone(),
        x: doc_chu_td(&tx).unwrap_or_default(),
        y: doc_chu_td(&ty).unwrap_or_default(),
        ..Default::default()
    }
}

pub fn chep_vao_tam(tk: &TamTrienKhai, t: &mut TamAi) {
    t.kieu_td = tk.kieu.clone();
    t.td_x = chu_td(&tk.x);
    t.td_y = chu_td(&tk.y);
    t.ghi_chu_td = tk.ghi_chu.clone();
    t.bien_dang = tk.bien_dang.clone();
    t.mo_ta_bien_dang = tk.mo_ta_bien_dang.clone();
}

pub fn dong_csv(title: &str, stt: usize, tam: &TamAi, tk: &TamTrienKhai) -> String {
    let clean = |s: &str| s.replace(',', " ").replace('\n', " ").trim().to_string();
    [
        bango(title, stt),
        clean(&tam.q),
        clean(&tam.m),
        clean(&tam.t),
        tk.ky_hieu.clone(),
        tk.x_phang.map(f2).unwrap_or_default(),
        tk.y_phang.map(f2).unwrap_or_default(),
    ]
    .join(",")
}

pub fn tom_tat_trien_khai(title: &str, ds: &[(&TamAi, &TamTrienKhai)]) -> String {
    let mut sb = format!("【Triển khai AI — cần kiểm】{title}\n");
    for (i, (tam, tk)) in ds.iter().enumerate() {
        sb.push_str(&format!(
            "{}. {} — {} t{} ×{}",
            i + 1,
            ten_tam(tam),
            tam.m,
            tam.t,
            tam.q
        ));
        if tk.lam_tay {
            sb.push_str(" — LÀM TAY");
        } else {
            sb.push_str(&format!(
                " — {} × {}",
                tk.x_phang.map(f2).unwrap_or_else(|| "?".into()),
                tk.y_phang.map(f2).unwrap_or_else(|| "?".into())
            ));
        }
        if !tk.v_chon.is_empty() {
            sb.push_str(&format!(" — {}", tk.v_chon));
        }
        if !tk.ky_hieu.is_empty() {
            sb.push_str(&format!(" [{}]", tk.ky_hieu));
        }
        sb.push('\n');
        for c in &tk.chi_tiet {
            sb.push_str(&format!("   {c}\n"));
        }
        for c in &tk.canh_bao {
            sb.push_str(&format!("   ⚠ {c}\n"));
        }
    }
    sb.trim_end_matches('\n').to_string()
}

pub fn doc_td_json(o: &Map<String, Value>) -> TietDien {
    let mut td = TietDien::default();
    if let Some(arr) = o.get("doan").and_then(|v| v.as_array()) {
        for d in arr {
            if let Some(v) = d.as_f64().or_else(|| d.as_str().and_then(so)) {
                td.doan.push(v);
            }
        }
    }
    if let Some(arr) = o.get("uon").and_then(|v| v.as_array()) {
        for item in arr.iter().filter_map(|v| v.as_object()) {
            let num = |k: &str| item.get(k).and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(so)));
            td.uon.push(Uon {
                kieu: item.get("kieu").and_then(|v| v.as_str()).unwrap_or("be").into(),
                goc: num("goc").unwrap_or(90.0),
                r: num("r_trong").unwrap_or(0.0),
                cung: num("cung").unwrap_or(0.0),
            });
        }
    }
    td
}

pub fn ghi_td_json(td: &TietDien) -> Value {
    json!({
        "doan": td.doan,
        "uon": td.uon.iter().map(|u| json!({
            "kieu": u.kieu,
            "goc": u.goc,
            "r_trong": u.r,
            "cung": u.cung,
        })).collect::<Vec<_>>()
    })
}

pub fn ghi_trien_khai(kq: &KetQuaTrienKhai) -> Result<String, String> {
    let o = json!({
        "tu_xac_nhan": kq.tu_xac_nhan,
        "luc": kq.luc,
        "token_vao": kq.token_vao,
        "token_ra": kq.token_ra,
        "tien": kq.tien,
        "tam": kq.tam.iter().map(|t| json!({
            "khoa": t.khoa,
            "ten": t.ten,
            "kieu": t.kieu,
            "ghi_chu": t.ghi_chu,
            "v_chon": t.v_chon,
            "bien_dang": t.bien_dang,
            "mo_ta_bien_dang": t.mo_ta_bien_dang,
            "x": ghi_td_json(&t.x),
            "y": ghi_td_json(&t.y),
        })).collect::<Vec<_>>()
    });
    serde_json::to_string(&o).map_err(|e| e.to_string())
}

pub fn doc_trien_khai(json_str: &str) -> Option<KetQuaTrienKhai> {
    let o = serde_json::from_str::<Value>(json_str).ok()?.as_object()?.clone();
    let s = |m: &Map<String, Value>, k: &str, d: &str| -> String {
        m.get(k).and_then(|v| v.as_str()).unwrap_or(d).into()
    };
    let tam = o
        .get("tam")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_object())
                .map(|x| TamTrienKhai {
                    khoa: s(x, "khoa", ""),
                    ten: s(x, "ten", ""),
                    kieu: s(x, "kieu", "phang"),
                    ghi_chu: s(x, "ghi_chu", ""),
                    v_chon: s(x, "v_chon", ""),
                    bien_dang: s(x, "bien_dang", ""),
                    mo_ta_bien_dang: s(x, "mo_ta_bien_dang", ""),
                    x: x.get("x").and_then(|v| v.as_object()).map(doc_td_json).unwrap_or_default(),
                    y: x.get("y").and_then(|v| v.as_object()).map(doc_td_json).unwrap_or_default(),
                    ..Default::default()
                })
                .collect()
        })
        .unwrap_or_default();
    Some(KetQuaTrienKhai {
        tu_xac_nhan: s(&o, "tu_xac_nhan", ""),
        luc: s(&o, "luc", ""),
        token_vao: o.get("token_vao").and_then(|v| v.as_i64()).unwrap_or(0),
        token_ra: o.get("token_ra").and_then(|v| v.as_i64()).unwrap_or(0),
        tien: o.get("tien").and_then(|v| v.as_f64()).unwrap_or(0.0),
        tam,
    })
}


pub const LOI_DAN_MAU_MOI: &str = r#"Bạn viết MẪU BIÊN DẠNG mới cho thư viện vẽ trải phẳng của OHTA (Python 3, ezdxf). Một mẫu = một tệp Python:
- MO_TA = "...", NHOM = "tam_don|tam_be|tam_cuon|...", THAM_SO = [("tên", "ý nghĩa", mặc định), ...], VI_DU = {"x": …, "y": …, "tham_so": {…}}, def ve(nen, t):
- CHỈ được import math và moi_truong. Không open, os, sys, subprocess, eval, exec.
- Viết tổng quát cho mọi tấm cùng loại. Trả: ten, mo_ta, ma."#;

pub const API_MOI_TRUONG: &str = r#"nen.vien(diem)                 # viền cắt kín, diem = [(x, y), ...] không lặp đỉnh đầu (0-KAKOU)
nen.chu_nhat(x0, y0, x1, y1)   # viền cắt chữ nhật
nen.duong(a, b)                # một cạnh viền rời (LINE 0-KAKOU)
nen.cung(tam, r, goc_dau, goc_cuoi, dim=False)
nen.moc_x.append(x); nen.moc_y.append(y)
nen.duong_be(a, b)
nen.slit(a, b)
nen.chu(x, y, noi_dung, cao=14.0)
nen.dim_ngang(x0, x1, y, y_dim)
nen.dim_doc(y0, y1, x, x_dim, vi_tri_chu=None)
moi_truong.LE_DIM = 80.0"#;

pub fn body_chung(
    model: &str,
    loi_dan: &str,
    schema: Value,
    quy_chuan: Option<&str>,
    pdf_b64: Option<&str>,
    dau_vao: &str,
    tom_tat_dxf: Option<&str>,
) -> String {
    let mut sys = vec![(loi_dan, false)];
    if let Some(qc) = quy_chuan {
        sys.push((qc, true));
    }
    let mut nd = Vec::new();
    if let Some(b64) = pdf_b64.filter(|s| !s.is_empty()) {
        nd.push(pdf_khoi(b64));
    }
    let chu = match tom_tat_dxf.filter(|s| !s.is_empty()) {
        Some(d) => format!("{dau_vao}\n\n{d}"),
        None => dau_vao.to_string(),
    };
    nd.push(khoi(&chu, false));
    body_claude(model, MAX_TOKENS_TK, sys, nd, schema)
}

pub fn dau_vao_mau_moi(
    tam: &TamAi,
    tk: &TamTrienKhai,
    ten_da_co: &[String],
    ma_vi_du: &str,
) -> String {
    let mut sb = format!(
        "Tấm cần mẫu mới: {} — {} t{}\nMô tả biên dạng (phòng Triển khai): {}\nSố của tấm này (chỉ để hiểu, không gắn cứng): x={} y={} be_x=[{}] be_y=[{}] doan_x=[{}] doan_y=[{}]\n",
        ten_tam(tam),
        tam.m,
        tam.t,
        if tk.mo_ta_bien_dang.is_empty() { "(không có)" } else { &tk.mo_ta_bien_dang },
        tk.x_phang.map(f2).unwrap_or_else(|| "?".into()),
        tk.y_phang.map(f2).unwrap_or_else(|| "?".into()),
        tk.be_x.iter().map(|d| f2(*d)).collect::<Vec<_>>().join(", "),
        tk.be_y.iter().map(|d| f2(*d)).collect::<Vec<_>>().join(", "),
        tk.doan_phang_x.iter().map(|d| f2(*d)).collect::<Vec<_>>().join(", "),
        tk.doan_phang_y.iter().map(|d| f2(*d)).collect::<Vec<_>>().join(", "),
    );
    for c in &tk.chi_tiet {
        sb.push_str(&format!("  {c}\n"));
    }
    sb.push_str(&format!(
        "\nTên mẫu đã có (không trùng): {}\n\nHàm môi trường:\n{}\n\nVí dụ một mẫu trong thư viện:\n```python\n{}\n```\n",
        ten_da_co.join(", "),
        API_MOI_TRUONG,
        ma_vi_du
    ));
    sb
}

pub fn body_mau_moi(
    model: &str,
    quy_chuan_ve: Option<&str>,
    pdf_b64: Option<&str>,
    dau_vao: &str,
) -> String {
    let s = kieu("string");
    let schema = obj(&[("ten", s.clone()), ("mo_ta", s.clone()), ("ma", s)]);
    body_chung(
        model,
        LOI_DAN_MAU_MOI,
        schema,
        quy_chuan_ve.filter(|s| !s.trim().is_empty()),
        pdf_b64,
        dau_vao,
        None,
    )
}

#[derive(Debug, Clone, Default)]
pub struct MauMoi {
    pub ten: String,
    pub mo_ta: String,
    pub ma: String,
    pub loi: Option<String>,
    pub usage: TokenUsage,
}

pub fn doc_mau_moi(json_str: &str, ten_da_co: &[String]) -> MauMoi {
    let (res, usage) = parse_claude_envelope(json_str);
    let mut kq = MauMoi {
        usage,
        ..Default::default()
    };
    let nd = match res {
        Ok(v) => v,
        Err(e) => {
            kq.loi = Some(e);
            return kq;
        }
    };
    kq.ten = nd.get("ten").and_then(|v| v.as_str()).unwrap_or("").trim().into();
    kq.mo_ta = nd.get("mo_ta").and_then(|v| v.as_str()).unwrap_or("").trim().into();
    kq.ma = nd.get("ma").and_then(|v| v.as_str()).unwrap_or("").into();
    kq.loi = kiem_mau(&kq.ten, &kq.ma, ten_da_co).err();
    kq
}

pub fn nhom_mau(ma: &str) -> String {
    static RX: OnceLock<Regex> = OnceLock::new();
    let rx = RX.get_or_init(|| Regex::new(r#"(?m)^NHOM\s*=\s*["']([a-z0-9_]{2,30})["']"#).unwrap());
    rx.captures(ma)
        .map(|c| c[1].to_string())
        .unwrap_or_else(|| "khac".into())
}

const TU_CAM_PY: &[&str] = &[
    "open(", "exec(", "eval(", "compile(", "__import__", "globals(", "locals(",
    "getattr(", "setattr(", "delattr(", "subprocess", "socket", "shutil", "ctypes",
    "os.", "sys.", "pathlib", "urllib", "requests", "input(", "breakpoint(",
];

pub fn kiem_import_va_tu_cam_python(ma: &str, ngữ_canh: &str) -> Result<(), String> {
    static RX_IMP: OnceLock<Regex> = OnceLock::new();
    let rx = RX_IMP
        .get_or_init(|| Regex::new(r"^(?:from\s+([\w.]+)\s+import\b|import\s+([\w.,\s]+))").unwrap());
    for line in ma.replace('\r', "").split('\n') {
        let d = line.trim();
        if d.starts_with('#') {
            continue;
        }
        if let Some(im) = rx.captures(d) {
            let mods: Vec<String> = if let Some(g1) = im.get(1) {
                vec![g1.as_str().to_string()]
            } else if let Some(g2) = im.get(2) {
                g2.as_str()
                    .split(',')
                    .map(|m| m.split_whitespace().next().unwrap_or("").to_string())
                    .collect()
            } else {
                Vec::new()
            };
            if let Some(la) = mods.into_iter().find(|m| m != "math" && m != "moi_truong") {
                return Err(format!("Mã import '{la}' — chỉ được import math, moi_truong."));
            }
        }
        if let Some(cam) = TU_CAM_PY.iter().find(|c| d.contains(*c)) {
            return Err(format!(
                "Mã dùng '{}' — không được phép {ngữ_canh}.",
                cam.trim_end_matches('(')
            ));
        }
    }
    Ok(())
}

pub fn kiem_mau(ten: &str, ma: &str, ten_da_co: &[String]) -> Result<(), String> {
    static TEN_HL: OnceLock<Regex> = OnceLock::new();
    static DEF_VE: OnceLock<Regex> = OnceLock::new();
    static THAM_SO: OnceLock<Regex> = OnceLock::new();
    static VI_DU: OnceLock<Regex> = OnceLock::new();

    let rx_ten = TEN_HL.get_or_init(|| Regex::new(r"^[a-z][a-z0-9_]{2,29}$").unwrap());
    let rx_ve = DEF_VE.get_or_init(|| Regex::new(r"def\s+ve\s*\(\s*nen\s*,\s*t\s*\)").unwrap());
    let rx_ts = THAM_SO.get_or_init(|| Regex::new(r"(?m)^THAM_SO\s*=").unwrap());
    let rx_vd = VI_DU.get_or_init(|| Regex::new(r"(?m)^VI_DU\s*=").unwrap());

    if !rx_ten.is_match(ten) {
        return Err(format!(
            "Tên mẫu không hợp lệ: '{ten}' (chữ thường không dấu, số, gạch dưới, 3–30 ký tự)."
        ));
    }
    if ten_da_co.iter().any(|x| x == ten) {
        return Err(format!("Tên mẫu '{ten}' đã có trong thư viện."));
    }
    if ma.trim().is_empty() || !ma.contains("MO_TA") || !rx_ve.is_match(ma) {
        return Err("Mã thiếu MO_TA hoặc def ve(nen, t).".into());
    }
    if !rx_ts.is_match(ma) || !rx_vd.is_match(ma) {
        return Err("Mã thiếu THAM_SO (thông số của mẫu) hoặc VI_DU (số ví dụ).".into());
    }
    kiem_import_va_tu_cam_python(ma, "trong mẫu vẽ")
}


pub const LOI_DAN_TD_CU: &str = r#"Bạn là kỹ sư triển khai kim loại tấm của OHTA (phòng Triển khai). Đầu vào: bản vẽ khách (PDF hoặc tóm tắt DXF), bảng tấm đã kiểm và câu trả lời.
Với MỖI tấm, đọc TIẾT DIỆN (kieu: phang / be / lam_tay, x, y, ghi_chu, bien_dang, mo_ta_bien_dang)."#;

pub fn body_trien_khai(
    model: &str,
    quy_chuan: &str,
    pdf_b64: Option<&str>,
    dau_vao: &str,
    tom_tat_dxf: Option<&str>,
) -> String {
    let s = kieu("string");
    let n = kieu("number");
    let uon_schema = obj(&[
        ("kieu", lua_chon(&["be", "an_1_lan", "cuon", "pitchi"])),
        ("goc", n.clone()),
        ("r_trong", n.clone()),
        ("cung", n.clone()),
    ]);
    let td_schema = obj(&[("doan", mang(n)), ("uon", mang(uon_schema))]);
    let schema = obj(&[(
        "tam",
        mang(obj(&[
            ("so_ban_ve", s.clone()),
            ("ten", s.clone()),
            ("kieu", lua_chon(&["phang", "be", "lam_tay"])),
            ("x", td_schema.clone()),
            ("y", td_schema),
            ("ghi_chu", s.clone()),
            ("bien_dang", s.clone()),
            ("mo_ta_bien_dang", s),
        ])),
    )]);
    body_chung(
        model,
        LOI_DAN_TD_CU,
        schema,
        Some(quy_chuan),
        pdf_b64,
        dau_vao,
        tom_tat_dxf,
    )
}

pub fn dau_vao_trien_khai(
    ten_tep: &str,
    tam: &[&TamAi],
    van_de: &[VanDe],
    thu_vien: &[(String, String)],
) -> String {
    let mut sb = format!("Tệp: {ten_tep}\n\nThư viện biên dạng (bien_dang = tên):\n");
    if thu_vien.is_empty() {
        sb.push_str("(trống — để bien_dang rỗng)\n");
    } else {
        for (ten, mo_ta) in thu_vien {
            sb.push_str(&format!("- {ten}: {mo_ta}\n"));
        }
    }
    sb.push_str("\nBảng tấm:\n");
    for t in tam {
        sb.push_str(&format!(
            "- so_ban_ve={} ten={} M={} T={} Q={} kích thước={} bẻ={} ghi chú={}\n",
            t.so_ban_ve, t.ten, t.m, t.t, t.q, t.kich_thuoc, t.canh_json, t.ghi_chu_vi
        ));
    }
    let tl: Vec<&VanDe> = van_de
        .iter()
        .filter(|v| !v.tra_loi.trim().is_empty() || v.trang_thai == TT_BO_QUA)
        .collect();
    if !tl.is_empty() {
        sb.push_str("\nPhòng Kiểm tra — câu trả lời / quyết định (dữ liệu đúng):\n");
        for v in tl {
            let kq = if !v.tra_loi.trim().is_empty() {
                format!("trả lời: {}", v.tra_loi.trim())
            } else {
                format!("bỏ qua: {}", v.ly_do)
            };
            sb.push_str(&format!("- {} | {} | {kq}\n", v.tam, v.noi_dung));
        }
    }
    sb
}

#[derive(Debug, Clone, Default)]
pub struct PhanHoiTk {
    pub tam: Vec<(String, String, TamTrienKhai)>,
    pub usage: TokenUsage,
    pub loi: Option<String>,
}

pub fn doc_phan_hoi_trien_khai(json_str: &str) -> PhanHoiTk {
    let (res, usage) = parse_claude_envelope(json_str);
    let kq = PhanHoiKtEmpty { usage };
    let _ = kq;
    let mut out = PhanHoiTk {
        usage,
        ..Default::default()
    };
    let nd = match res {
        Ok(v) => v,
        Err(e) => {
            out.loi = Some(e);
            return out;
        }
    };
    let Some(ds) = nd.get("tam").and_then(|v| v.as_array()) else {
        out.loi = Some("Phản hồi AI không đúng mẫu".into());
        return out;
    };
    for x in ds.iter().filter_map(|v| v.as_object()) {
        let s = |k: &str, d: &str| x.get(k).and_then(|v| v.as_str()).unwrap_or(d).to_string();
        let tk = TamTrienKhai {
            kieu: s("kieu", "phang"),
            ghi_chu: s("ghi_chu", ""),
            bien_dang: s("bien_dang", ""),
            mo_ta_bien_dang: s("mo_ta_bien_dang", ""),
            x: x.get("x").and_then(|v| v.as_object()).map(doc_td_json).unwrap_or_default(),
            y: x.get("y").and_then(|v| v.as_object()).map(doc_td_json).unwrap_or_default(),
            ..Default::default()
        };
        out.tam.push((s("so_ban_ve", ""), s("ten", ""), tk));
    }
    out
}

struct PhanHoiKtEmpty {
    #[allow(dead_code)]
    usage: TokenUsage,
}

pub fn ghep_trien_khai(
    tam: &TamAi,
    ds: &[(String, String, TamTrienKhai)],
    da_dung: &mut HashSet<usize>,
) -> Option<TamTrienKhai> {
    let bang = |a: &str, b: &str| !a.trim().is_empty() && a.trim().eq_ignore_ascii_case(b.trim());
    let idx = ds
        .iter()
        .enumerate()
        .find(|(i, x)| !da_dung.contains(i) && bang(&x.0, &tam.so_ban_ve))
        .or_else(|| {
            ds.iter()
                .enumerate()
                .find(|(i, x)| !da_dung.contains(i) && bang(&x.1, &tam.ten))
        })
        .or_else(|| ds.iter().enumerate().find(|(i, _)| !da_dung.contains(i)))
        .map(|(i, _)| i)?;
    da_dung.insert(idx);
    Some(ds[idx].2.clone())
}

pub fn la_csv_ai(path: &Path) -> bool {
    let Ok(s) = std::fs::read_to_string(path) else {
        return false;
    };
    let first = s.lines().next().unwrap_or("");
    first.trim_matches(['\u{feff}', ' ', '\r']) == TIEU_DE_CSV
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fname_tam_sima_ghi_nhin_tu_mat_sau_ngay_duoi_z() {
        let fname = |m: &str, z: &str| {
            let tam = TamAi { m: m.into(), z: z.into(), t: "3.2".into(), q: "1".into(), ..Default::default() };
            dong_fname(&tam, &TamTrienKhai::default(), "1-1")
        };
        for (m, z) in [("ムキ 縞板", "SS400-SIMA"), ("SUS304 縞板", "SUS-N2"), ("SS400", "ss400-sima")] {
            assert_eq!(fname(m, z)[4..], [format!("Z={z}"), "裏から見た図".to_string()], "{m} / {z}");
        }
        assert_eq!(fname("SS400", "SS400")[4..], ["Z=SS400".to_string()]);
    }

    #[test]
    fn td_chu_va_tinh_trai_phang_va_kiem_mau() {
        let td = doc_chu_td("50 b90 100 a90r10 40").unwrap();
        assert_eq!(td.doan.len(), 3);
        assert_eq!(td.uon.len(), 2);
        assert_eq!(chu_td(&td), "50 b90 100 a90r10 40");
        assert!(doc_chu_td("50 b90").is_err());

        let mut tk = TamTrienKhai {
            kieu: "be".into(),
            x: doc_chu_td("50 b90 100").unwrap(),
            y: doc_chu_td("200").unwrap(),
            ..Default::default()
        };
        let tam = TamAi {
            m: "SS400".into(),
            t: "3.2".into(),
            q: "2".into(),
            z: "SS400".into(),
            ..Default::default()
        };
        tinh_trien_khai(
            &mut tk,
            &tam,
            &|_| {
                vec![UngVienV {
                    v: "V16".into(),
                    chu: "V=16-4.8(90°)".into(),
                    delta: 2.4,
                    ..Default::default()
                }]
            },
            3.2,
            &|_| Some(10.0),
        );
        assert_eq!(tk.x_phang, Some(145.2));
        assert_eq!(tk.y_phang, Some(200.0));
        assert_eq!(tk.be_x, vec![47.6]);

        let ma_du = "from moi_truong import LE_DIM\nMO_TA = \"a\"\nTHAM_SO = [(\"x\", \"dai\", \"tự tính\")]\nVI_DU = {\"x\": 1}\ndef ve(nen, t):\n    pass\n";
        assert!(kiem_mau("mau_a", ma_du, &[]).is_ok());
        assert!(kiem_mau("mau_a", &ma_du.replace("VI_DU = {\"x\": 1}\n", ""), &[]).is_err());
    }

    #[test]
    fn cuon_trai_theo_mat_in_out() {
        // trả chiều dài cung (2 số lẻ) trong dòng "cuộn R… cung …°: + L"
        let trai = |td_x: &str, mat: &str, tham_so: &str| -> f64 {
            let mut tk = TamTrienKhai {
                kieu: "cuon".into(),
                x: doc_chu_td(td_x).unwrap(),
                y: doc_chu_td("1058").unwrap(),
                ..Default::default()
            };
            let tam = TamAi { t: "4.5".into(), mat: mat.into(), tham_so: tham_so.into(), ..Default::default() };
            tinh_trien_khai(&mut tk, &tam, &|_| Vec::new(), 4.2, &|_| None);
            let d = &tk.chi_tiet[0];
            let l: f64 = d[d.find(": + ").unwrap() + 4..].split_whitespace().next().unwrap().parse().unwrap();
            assert!((tk.x_phang.unwrap() - l).abs() <= 0.06, "{d}");
            l
        };
        let gan = |a: f64, b: f64| assert!((a - b).abs() <= 0.01, "{a} != {b}");
        gan(trai("0 c360r900 0", "In", ""), 5668.06);
        gan(trai("0 c360r904.5 0", "Out", ""), 5669.95);
        gan(trai("0 c360r904.5 0", "", "x=5668.1; y=1058; m=1"), 5669.95);
        gan(trai("0 c180r900 0", "In", ""), 2834.03);
        gan(trai("0 c180r904.5 0", "Out", ""), 2834.97);
        gan(trai("0 c360r900 0", "", ""), 5668.06); // không có mặt → In
        gan(trai("0 c360r900 0", "", "m=0"), 5668.06);
    }

    #[test]
    fn viec_ve_giu_tham_so_chu() {
        let mut t = TamAi { ten: "131941-6".into(), tham_so: "huong=V; dn=4.8".into(), ..Default::default() };
        t.t = "6".into();
        let tk = TamTrienKhai {
            kieu: "be".into(),
            x_phang: Some(2306.0),
            y_phang: Some(482.8),
            be_y: vec![89.2, 393.6],
            ..Default::default()
        };
        let v: Value = serde_json::from_str(&viec_ve("131941", &[(&t, &tk)], "", "", &[])).unwrap();
        let ts = &v["tam"][0]["tham_so"];
        assert_eq!(ts["huong"], "V");
        assert_eq!(ts["dn"], 4.8);
    }
}
