use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::OnceLock;

pub const TEN_GOC: &[&str] = &["trai_duoi", "phai_duoi", "phai_tren", "trai_tren"];

pub const HUONG_DAN_GOC: &str = "Mỗi góc: <đỉnh> C<số> (vát) hoặc R<số> (bo), cách nhau bằng ; — đỉnh = số trên sơ đồ đỉnh (1 = trái dưới, theo chiều kim đồng hồ), tên góc trai_duoi / phai_duoi / phai_tren / trai_tren, toạ độ x,y trên hình trải phẳng, hoặc đỉnh khoét k1.2. Vd: 1 C10; trai_tren R5; 120,40 C5";

pub const HUONG_DAN_KHOET: &str = "Mỗi khoét cách nhau bằng | — chữ nhật: □40x60 R5 G30 @ 100,50; 300,50 (R = bo 4 góc, G = góc xoay, sau @ là tâm các vị trí); đa giác: [0,0 40,0 40,20 0,20] @ 100,50 (đỉnh so với điểm đặt). Toạ độ trên hình trải phẳng, gốc trái dưới.";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GocVat {
    pub dinh: String,
    pub kieu: char,
    pub gia_tri: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Khoet {
    pub kieu: String,
    pub rong: f64,
    pub cao: f64,
    pub goc_xoay: f64,
    pub r: f64,
    pub dinh: Vec<(f64, f64)>,
    pub vi_tri: Vec<(f64, f64)>,
}

fn so(s: &str) -> Option<f64> {
    s.trim().replace(',', ".").parse::<f64>().ok()
}

fn fmt(d: f64) -> String {
    let r = (d * 1000.0).round() / 1000.0;
    let s = format!("{r:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn cap(p: &str) -> Option<(f64, f64)> {
    let mut parts = p.split(',');
    let a = parts.next()?.trim();
    let b = parts.next()?.trim();
    if parts.next().is_some() {
        return None;
    }
    Some((so(a)?, so(b)?))
}

pub fn doc_goc(s: &str) -> Result<Vec<GocVat>, String> {
    static MUC_GOC: OnceLock<Regex> = OnceLock::new();
    static DINH_SO: OnceLock<Regex> = OnceLock::new();
    static DINH_KHOET: OnceLock<Regex> = OnceLock::new();
    let muc_rx = MUC_GOC.get_or_init(|| {
        Regex::new(r"^\s*(?P<d>.+?)\s+(?P<k>[CcRr])\s*(?P<v>\d+(?:[.,]\d+)?)\s*$").unwrap()
    });
    let so_rx = DINH_SO.get_or_init(|| Regex::new(r"^\d+$").unwrap());
    let khoet_rx = DINH_KHOET.get_or_init(|| Regex::new(r"^[kK]\d+\.\d+$").unwrap());

    let mut ds: Vec<GocVat> = Vec::new();
    for muc in s.split([';', '\n']).map(str::trim).filter(|x| !x.is_empty()) {
        let Some(m) = muc_rx.captures(muc) else {
            return Err(format!("'{muc}' — đúng dạng <đỉnh> C10 / R5"));
        };
        let mut d = m["d"].replace(' ', "").to_lowercase();
        let parts: Vec<&str> = d.split(',').collect();
        let toa_do = d.contains(',') && parts.len() == 2 && parts.iter().all(|p| so(p).is_some());
        if !so_rx.is_match(&d) && !TEN_GOC.contains(&d.as_str()) && !toa_do && !khoet_rx.is_match(&d) {
            return Err(format!("đỉnh '{d}' không hiểu (số, tên góc, x,y hoặc k1.2)"));
        }
        if toa_do {
            d = parts
                .iter()
                .filter_map(|p| so(p).map(fmt))
                .collect::<Vec<_>>()
                .join(",");
        }
        let v = so(&m["v"]).unwrap_or(0.0);
        if v <= 0.0 {
            return Err(format!("'{muc}': giá trị phải > 0"));
        }
        let k = m["k"].chars().next().unwrap_or('C').to_ascii_uppercase();
        if ds.iter().any(|g| g.dinh == d && g.kieu != k) {
            return Err(format!("đỉnh {d} vừa vát C vừa bo R — chỉ chọn một"));
        }
        if ds.iter().any(|g| g.dinh == d) {
            return Err(format!("đỉnh {d} ghi hai lần"));
        }
        ds.push(GocVat {
            dinh: d,
            kieu: k,
            gia_tri: v,
        });
    }
    Ok(ds)
}

pub fn goc_tu_mang(a: &[Value]) -> String {
    a.iter()
        .map(|g| match g {
            Value::Object(o) => {
                let chu = |k: &str| match o.get(k) {
                    Some(Value::String(s)) => s.trim().to_string(),
                    Some(Value::Number(n)) => n.to_string(),
                    _ => String::new(),
                };
                format!("{} {}{}", chu("dinh"), chu("kieu"), chu("gia_tri"))
            }
            Value::String(s) => s.trim().to_string(),
            v => v.to_string(),
        })
        .collect::<Vec<_>>()
        .join("; ")
}

pub fn doc_khoet(s: &str) -> Result<Vec<Khoet>, String> {
    let mut ds: Vec<Khoet> = Vec::new();
    for muc in s.split(['|', '\n']).map(str::trim).filter(|x| !x.is_empty()) {
        let Some(at) = muc.find('@') else {
            return Err(format!("'{muc}' thiếu @ vị trí"));
        };
        let hinh = muc[..at].trim();
        let vi_tri = &muc[at + 1..];
        let mut k = Khoet {
            kieu: "chu_nhat".into(),
            rong: 0.0,
            cao: 0.0,
            goc_xoay: 0.0,
            r: 0.0,
            dinh: Vec::new(),
            vi_tri: Vec::new(),
        };
        for p in vi_tri.split(';').map(str::trim).filter(|x| !x.is_empty()) {
            let Some(c) = cap(p) else {
                return Err(format!("vị trí '{p}' phải là x,y"));
            };
            k.vi_tri.push(c);
        }
        if k.vi_tri.is_empty() {
            return Err(format!("'{muc}' chưa có vị trí sau @"));
        }
        if hinh.starts_with('[') {
            if !hinh.ends_with(']') {
                return Err(format!("đa giác '{hinh}' thiếu ]"));
            }
            k.kieu = "da_giac".into();
            for p in hinh.trim_matches(['[', ']']).split_whitespace() {
                let Some(c) = cap(p) else {
                    return Err(format!("đỉnh '{p}' của đa giác phải là x,y"));
                };
                k.dinh.push(c);
            }
            if k.dinh.len() < 3 {
                return Err(format!("đa giác '{hinh}' cần ít nhất 3 đỉnh"));
            }
        } else {
            let mut h = hinh.trim_start_matches(['□', '口']).trim();
            if h.len() >= 2 && h[..2].eq_ignore_ascii_case("cn") {
                h = h[2..].trim();
            }
            let tu: Vec<&str> = h.split_whitespace().collect();
            let first_lc = tu.first().map(|x| x.to_lowercase()).unwrap_or_default();
            let wh: Vec<&str> = if first_lc.is_empty() {
                Vec::new()
            } else {
                first_lc.split(['x', '×', '*']).collect()
            };
            if wh.len() != 2 {
                return Err(format!("khoét '{hinh}' — đúng dạng □rộngxcao (vd □40x60)"));
            }
            let (Some(rw), Some(rh)) = (so(wh[0]), so(wh[1])) else {
                return Err(format!("khoét '{hinh}' — đúng dạng □rộngxcao (vd □40x60)"));
            };
            if rw <= 0.0 || rh <= 0.0 {
                return Err(format!("khoét '{hinh}' — đúng dạng □rộngxcao (vd □40x60)"));
            }
            k.rong = rw;
            k.cao = rh;
            for t in tu.iter().skip(1) {
                let c0 = t.chars().next().unwrap_or(' ').to_ascii_uppercase();
                let rest = &t[c0.len_utf8()..];
                let Some(v) = so(rest) else {
                    return Err(format!("'{t}' trong khoét — chỉ R<số> (bo góc) hoặc G<số> (góc xoay)"));
                };
                match c0 {
                    'R' => k.r = v,
                    'G' => k.goc_xoay = v,
                    _ => return Err(format!("'{t}' trong khoét — chỉ R<số> (bo góc) hoặc G<số> (góc xoay)")),
                }
            }
            if k.r * 2.0 > k.rong.min(k.cao) + 0.001 {
                return Err(format!(
                    "khoét {}x{}: R{} quá lớn",
                    fmt(k.rong),
                    fmt(k.cao),
                    fmt(k.r)
                ));
            }
        }
        ds.push(k);
    }
    Ok(ds)
}

pub fn goc_json(ds: &[GocVat]) -> Vec<Value> {
    ds.iter()
        .map(|g| {
            json!({
                "dinh": g.dinh,
                "kieu": g.kieu.to_string(),
                "gia_tri": crate::ai_schema::so_json(g.gia_tri),
            })
        })
        .collect()
}

pub fn khoet_json(ds: &[Khoet]) -> Vec<Value> {
    ds.iter()
        .map(|k| {
            json!({
                "kieu": k.kieu,
                "rong": crate::ai_schema::so_json(k.rong),
                "cao": crate::ai_schema::so_json(k.cao),
                "goc_xoay": crate::ai_schema::so_json(k.goc_xoay),
                "r": crate::ai_schema::so_json(k.r),
                "dinh": k.dinh.iter().map(|(x, y)| json!([crate::ai_schema::so_json(*x), crate::ai_schema::so_json(*y)])).collect::<Vec<_>>(),
                "vi_tri": k.vi_tri.iter().map(|(x, y)| json!([crate::ai_schema::so_json(*x), crate::ai_schema::so_json(*y)])).collect::<Vec<_>>(),
            })
        })
        .collect()
}

fn json_num_or_str(v: Option<&Value>) -> String {
    match v {
        Some(Value::Number(n)) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(f) = n.as_f64() {
                fmt(f)
            } else {
                n.to_string()
            }
        }
        Some(Value::String(s)) => s.clone(),
        _ => String::new(),
    }
}

pub fn ke_gaki_chu(json_str: &str) -> String {
    let raw = if json_str.trim().is_empty() { "[]" } else { json_str };
    let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(raw) else {
        return json_str.to_string();
    };
    arr.iter()
        .filter_map(|item| item.as_object())
        .map(|o| {
            let mut s = format!("{},{}", json_num_or_str(o.get("x")), json_num_or_str(o.get("y")));
            for k in ["canh", "goc", "cao"] {
                if o.contains_key(k) {
                    s.push(',');
                    s.push_str(&json_num_or_str(o.get(k)));
                } else {
                    break;
                }
            }
            s
        })
        .collect::<Vec<_>>()
        .join("; ")
}

pub fn ke_gaki_json(chu: &str) -> Result<String, String> {
    let mut ds: Vec<Value> = Vec::new();
    let names = ["x", "y", "canh", "goc", "cao"];
    for p in chu.split([';', '\n']).map(str::trim).filter(|x| !x.is_empty()) {
        let parts: Vec<Option<f64>> = p.split(',').map(so).collect();
        if parts.len() < 2 || parts.len() > 5 || parts.iter().any(Option::is_none) {
            return Err(format!("'{p}' phải là x,y (tam giác: x,y,đáy,hướng[,cao])"));
        }
        let mut obj = serde_json::Map::new();
        for (i, val) in parts.into_iter().enumerate() {
            if let Some(v) = val {
                if let Some(num) = serde_json::Number::from_f64((v * 1000.0).round() / 1000.0) {
                    obj.insert(names[i].into(), Value::Number(num));
                }
            }
        }
        ds.push(Value::Object(obj));
    }
    serde_json::to_string(&ds).map_err(|e| e.to_string())
}

pub fn parse_tham_so_json(chu: &str) -> serde_json::Map<String, Value> {
    let mut d = serde_json::Map::new();
    for muc in chu.split([';', '\n']) {
        if let Some(i) = muc.find('=') {
            let ten = muc[..i].trim();
            let val = muc[i + 1..].trim();
            if !ten.is_empty() && !val.is_empty() {
                let v = so(val)
                    .map(crate::ai_schema::so_json)
                    .unwrap_or_else(|| Value::String(val.to_string()));
                d.insert(ten.to_string(), v);
            }
        }
    }
    d
}

pub fn parse_tham_so(chu: &str) -> HashMap<String, f64> {
    let mut d = HashMap::new();
    for muc in chu.split([';', '\n']) {
        if let Some(i) = muc.find('=') {
            let ten = muc[..i].trim();
            if !ten.is_empty() {
                if let Some(v) = so(&muc[i + 1..]) {
                    d.insert(ten.to_string(), v);
                }
            }
        }
    }
    d
}

pub fn doi_goc_cu_raw(bien_dang: &str, tham_so: &str, goc: &str) -> Option<(String, String)> {
    static RX_OLD: OnceLock<Regex> = OnceLock::new();
    if bien_dang != "phang" && bien_dang != "4canh" {
        return None;
    }
    let rx = RX_OLD.get_or_init(|| Regex::new(r"^[cr][1-4]$").unwrap());
    let mut items: Vec<(String, f64)> = Vec::new();
    for muc in tham_so.split([';', '\n']) {
        if let Some(i) = muc.find('=') {
            let ten = muc[..i].trim().to_string();
            if !ten.is_empty() {
                if let Some(v) = so(&muc[i + 1..]) {
                    items.push((ten, v));
                }
            }
        }
    }
    let cu: Vec<&(String, f64)> = items.iter().filter(|(k, v)| rx.is_match(k) && *v > 0.0).collect();
    if cu.is_empty() {
        return None;
    }
    let mut them: Vec<String> = Vec::new();
    if !goc.trim().is_empty() {
        them.push(goc.trim().to_string());
    }
    for (k, v) in cu {
        let idx = k.as_bytes().get(1).and_then(|b| (b - b'1').checked_add(0)).unwrap_or(0) as usize;
        if let Some(ten_goc) = TEN_GOC.get(idx) {
            let ch = k.chars().next().unwrap_or('c').to_ascii_uppercase();
            them.push(format!("{ten_goc} {ch}{}", fmt(*v)));
        }
    }
    let ts_moi = items
        .into_iter()
        .filter(|(k, _)| !rx.is_match(k))
        .map(|(k, v)| format!("{k}={}", fmt(v)))
        .collect::<Vec<_>>()
        .join("; ");
    Some((them.join("; "), ts_moi))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goc_dang_mang_khong_bi_bo() {
        let a = json!([{"dinh": "500,1300", "kieu": "C", "gia_tri": 20}, "1 R5"]);
        let s = goc_tu_mang(a.as_array().unwrap());
        let g = doc_goc(&s).expect("hop le");
        assert_eq!(g.len(), 2);
        assert_eq!((g[0].dinh.as_str(), g[0].kieu, g[0].gia_tri), ("500,1300", 'C', 20.0));
        assert!(doc_goc(&goc_tu_mang(json!([{"dinh": "1"}]).as_array().unwrap())).is_err());
    }

    #[test]
    fn kiem_goc_khoet_va_ke_gaki() {
        let g = doc_goc("1 C10; trai_tren R5; 120,40 C5; k1.2 R3").expect("hop le");
        assert_eq!(g.len(), 4);
        assert_eq!(g[0].kieu, 'C');
        assert_eq!(g[1].dinh, "trai_tren");
        assert!(doc_goc("1 C10; 1 R5").is_err());

        let kh = doc_khoet("□40x60 R5 G30 @ 100,50; 300,50 | [0,0 40,0 40,20] @ 10,10").expect("hop le");
        assert_eq!(kh.len(), 2);
        assert_eq!(kh[0].rong, 40.0);
        assert_eq!(kh[0].vi_tri.len(), 2);
        assert_eq!(kh[1].kieu, "da_giac");
        assert_eq!(kh[1].dinh.len(), 3);

        let kg = ke_gaki_json("120,27.5; 180,27.5,30,90").expect("kg");
        assert_eq!(ke_gaki_chu(&kg), "120,27.5; 180,27.5,30,90");
    }
}
