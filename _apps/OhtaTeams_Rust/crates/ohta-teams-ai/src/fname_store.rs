use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use unicode_normalization::UnicodeNormalization;

pub const TABLE_NAMES: &[&str] = &[
    "catalog",
    "trav_90",
    "trav_nho90",
    "trav_nho90r",
    "trav_thu",
    "tam",
    "cau_hinh",
];

pub fn default_cache_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|p| p.join("OHTA_TOOL").join("fname_data"))
}

pub fn split_lines(text: &str) -> Vec<String> {
    text.trim_start_matches('\u{feff}')
        .replace('\r', "")
        .split('\n')
        .filter(|l| !l.trim().trim_matches(',').is_empty())
        .map(String::from)
        .collect()
}

pub fn read_lines(module_dir: &Path, table: &str, cache_dir: Option<&Path>) -> Vec<String> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(c) = cache_dir {
        dirs.push(c.to_path_buf());
    } else if let Some(def) = default_cache_dir() {
        dirs.push(def);
    }
    dirs.push(module_dir.join("data"));

    for dir in dirs {
        let path = dir.join(format!("{table}.csv"));
        if !path.is_file() {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(&path) {
            return split_lines(&text);
        }
    }
    Vec::new()
}

/// Tách 1 dòng CSV có hỗ trợ ô bọc ngoặc kép (`"a, b"`, `""`).
pub fn split_csv_line(line: &str) -> Vec<String> {
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if quoted {
            if c == '"' && i + 1 < chars.len() && chars[i + 1] == '"' {
                cur.push('"');
                i += 1;
            } else if c == '"' {
                quoted = false;
            } else {
                cur.push(c);
            }
        } else if c == '"' {
            quoted = true;
        } else if c == ',' {
            cells.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
        i += 1;
    }
    cells.push(cur);
    cells
}

fn is_non_spacing_mark(c: char) -> bool {
    ('\u{0300}'..='\u{036F}').contains(&c)
        || ('\u{1AB0}'..='\u{1AFF}').contains(&c)
        || ('\u{1DC0}'..='\u{1DFF}').contains(&c)
        || ('\u{20D0}'..='\u{20FF}').contains(&c)
        || ('\u{FE20}'..='\u{FE2F}').contains(&c)
}

/// Viết hoa + bỏ dấu tiếng Việt (`đ → D`) đúng như `TraVThuData.Fold`.
pub fn fold_text(s: &str) -> String {
    let replaced = s.trim().replace('đ', "d").replace('Đ', "D");
    let mut out = String::with_capacity(replaced.len());
    for c in replaced.nfd() {
        if !is_non_spacing_mark(c) {
            out.push(c);
        }
    }
    out.nfc().collect::<String>().to_uppercase()
}

pub fn to_half_width(s: &str) -> String {
    s.chars()
        .map(|c| {
            if ('！'..='～').contains(&c) {
                char::from_u32(c as u32 - 0xFEE0).unwrap_or(c)
            } else if c == '　' {
                ' '
            } else {
                c
            }
        })
        .collect()
}

pub fn parse_number(s: &str) -> Option<f64> {
    s.trim().replace(',', ".").parse::<f64>().ok()
}

pub fn normalize_dao(s: &str) -> String {
    let d: String = s.trim().replace(' ', "").to_uppercase();
    if let Some(first) = d.chars().next() {
        if first.is_ascii_digit() {
            return format!("V{d}");
        }
    }
    d
}

pub fn normalize_loai(s: &str) -> String {
    fold_text(s)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn base_loai(loai: &str) -> String {
    let n = normalize_loai(loai);
    if n.contains(" SIMA ") && (n.ends_with(" TRONG") || n.ends_with(" NGOAI")) {
        if let Some(pos) = n.rfind(' ') {
            return n[..pos].to_string();
        }
    }
    n
}

pub fn same_loai(a: &str, b: &str) -> bool {
    normalize_loai(a) == normalize_loai(b)
}

pub fn same_base_loai(a: &str, b: &str) -> bool {
    base_loai(a) == base_loai(b)
}

fn col_key(h: &str) -> String {
    fold_text(h).replace(['_', ' '], "")
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FnameMaterialSpec {
    pub m: String,
    pub z: String,
    pub loai: String,
    pub thicknesses: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct FnameCatalogData {
    pub materials: Vec<FnameMaterialSpec>,
}

impl FnameCatalogData {
    pub fn find_material(&self, m_value: &str) -> Option<&FnameMaterialSpec> {
        let target = m_value.trim();
        if target.is_empty() {
            return None;
        }
        self.materials
            .iter()
            .find(|x| x.m.trim().eq_ignore_ascii_case(target))
    }

    pub fn parse(lines: &[String]) -> Self {
        let mut data = Self::default();
        let (mut i_m, mut i_z, mut i_t, mut i_loai) = (0isize, 1isize, 2isize, -1isize);
        for line in lines {
            let p: Vec<&str> = line.split(',').collect();
            if p.iter().any(|c| c.trim().eq_ignore_ascii_case("M")) {
                i_m = -1;
                i_z = -1;
                i_t = -1;
                i_loai = -1;
                for (i, raw) in p.iter().enumerate() {
                    let h = raw.trim().to_uppercase();
                    if h == "M" {
                        i_m = i as isize;
                    } else if h == "Z" {
                        i_z = i as isize;
                    } else if h == "T_LIST" || h == "T" {
                        i_t = i as isize;
                    } else if matches!(h.as_str(), "LOAI" | "LOẠI" | "TYPE") {
                        i_loai = i as isize;
                    }
                }
                continue;
            }
            let cell = |idx: isize| -> String {
                if idx >= 0 && (idx as usize) < p.len() {
                    p[idx as usize].trim().to_string()
                } else {
                    String::new()
                }
            };
            let m = cell(i_m);
            if m.is_empty() {
                continue;
            }
            let ts: Vec<String> = cell(i_t)
                .split([' ', ';'])
                .map(str::trim)
                .filter(|x| !x.is_empty())
                .map(String::from)
                .collect();
            data.materials.push(FnameMaterialSpec {
                m,
                z: cell(i_z),
                loai: cell(i_loai),
                thicknesses: ts,
            });
        }
        data
    }

    pub fn load_from_module_dir(module_dir: &Path, cache_dir: Option<&Path>) -> Self {
        let mut lines = read_lines(module_dir, "catalog", cache_dir);
        let local = load_catalog_local(cache_dir);
        for e in local {
            lines = upsert_catalog_lines(&lines, &e.m, &e.loai, &e.z, &e.thicknesses);
        }
        Self::parse(&lines)
    }

    /// Trả các dòng CSV đầy đủ (bao gồm `catalog_local.csv`) để tái sử dụng cho `doc_catalog`.
    pub fn merged_catalog_csv(module_dir: &Path, cache_dir: Option<&Path>) -> String {
        let mut lines = read_lines(module_dir, "catalog", cache_dir);
        let local = load_catalog_local(cache_dir);
        for e in local {
            lines = upsert_catalog_lines(&lines, &e.m, &e.loai, &e.z, &e.thicknesses);
        }
        lines.join("\n")
    }
}

#[derive(Debug, Clone, Default)]
pub struct LocalCatalogEntry {
    pub ngay: String,
    pub m: String,
    pub loai: String,
    pub z: String,
    pub thicknesses: Vec<String>,
}

pub fn load_catalog_local(cache_dir: Option<&Path>) -> Vec<LocalCatalogEntry> {
    let dir = match cache_dir.map(PathBuf::from).or_else(default_cache_dir) {
        Some(d) => d,
        None => return Vec::new(),
    };
    let path = dir.join("catalog_local.csv");
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in split_lines(&text) {
        let p: Vec<&str> = line.split(',').collect();
        if p.len() < 5 || p[0].trim() == "Ngay" || p[1].trim().is_empty() {
            continue;
        }
        out.push(LocalCatalogEntry {
            ngay: p[0].trim().to_string(),
            m: p[1].trim().to_string(),
            loai: p[2].trim().to_string(),
            z: p[3].trim().to_string(),
            thicknesses: p[4]
                .split([' ', ';'])
                .map(str::trim)
                .filter(|x| !x.is_empty())
                .map(String::from)
                .collect(),
        });
    }
    out
}

fn find_canonical_thickness<'a>(list: &'a [String], t: &str) -> Option<&'a str> {
    let trimmed = to_half_width(t).trim().to_string();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(ex) = list.iter().find(|x| x.trim().eq_ignore_ascii_case(&trimmed)) {
        return Some(ex.as_str());
    }
    if let Ok(v) = trimmed.parse::<f64>() {
        return list
            .iter()
            .find(|x| x.trim().parse::<f64>().is_ok_and(|y| (y - v).abs() < 1e-6))
            .map(String::as_str);
    }
    None
}

fn merge_thicknesses(existing: &[String], added: &[String]) -> Vec<String> {
    let mut all = existing.to_vec();
    for t in added {
        if find_canonical_thickness(&all, t).is_none() {
            all.push(t.clone());
        }
    }
    all.sort_by(|a, b| {
        let fa = a.trim().parse::<f64>().unwrap_or(f64::MAX);
        let fb = b.trim().parse::<f64>().unwrap_or(f64::MAX);
        fa.partial_cmp(&fb).unwrap_or(std::cmp::Ordering::Equal)
    });
    all
}

pub fn upsert_catalog_lines(
    lines: &[String],
    m: &str,
    loai: &str,
    z: &str,
    thicknesses: &[String],
) -> Vec<String> {
    let mut rows: Vec<Vec<String>> = lines
        .iter()
        .map(|l| l.split(',').map(String::from).collect())
        .collect();
    let mut hi = rows
        .iter()
        .position(|r| r.iter().any(|c| c.trim().eq_ignore_ascii_case("M")));
    if hi.is_none() {
        rows.insert(0, vec!["M".into(), "Z".into(), "T_list".into()]);
        hi = Some(0);
    }
    let hi = hi.unwrap();
    let find_col = |header: &[String], names: &[&str]| -> Option<usize> {
        header
            .iter()
            .position(|h| names.contains(&h.trim().to_uppercase().as_str()))
    };
    let i_m = find_col(&rows[hi], &["M"]).unwrap_or(0);
    let mut i_t = find_col(&rows[hi], &["T_LIST", "T"]).unwrap_or(usize::MAX);
    let mut i_z = find_col(&rows[hi], &["Z"]).unwrap_or(usize::MAX);
    let mut i_l = find_col(&rows[hi], &["LOAI", "LOẠI", "TYPE"]).unwrap_or(usize::MAX);
    if i_t == usize::MAX {
        rows[hi].push("T_list".into());
        i_t = rows[hi].len() - 1;
    }
    if i_z == usize::MAX {
        rows[hi].push("Z".into());
        i_z = rows[hi].len() - 1;
    }
    if i_l == usize::MAX {
        rows[hi].push("Loai".into());
        i_l = rows[hi].len() - 1;
    }
    let set_cell = |r: &mut Vec<String>, idx: usize, val: &str| {
        while r.len() <= idx {
            r.push(String::new());
        }
        r[idx] = val.replace(',', " ").trim().to_string();
    };

    let key = m.replace(',', " ").trim().to_string();
    let existing_pos = rows
        .iter()
        .enumerate()
        .skip(hi + 1)
        .find(|(_, r)| r.get(i_m).is_some_and(|c| c.trim().eq_ignore_ascii_case(&key)))
        .map(|(idx, _)| idx);

    if let Some(pos) = existing_pos {
        let old_str = rows[pos].get(i_t).cloned().unwrap_or_default();
        let old: Vec<String> = old_str
            .split([' ', ';'])
            .map(str::trim)
            .filter(|x| !x.is_empty())
            .map(String::from)
            .collect();
        let merged = merge_thicknesses(&old, thicknesses).join(" ");
        set_cell(&mut rows[pos], i_t, &merged);
        set_cell(&mut rows[pos], i_l, loai);
        if !z.trim().is_empty() {
            set_cell(&mut rows[pos], i_z, z);
        }
    } else {
        let mut new_row = Vec::new();
        set_cell(&mut new_row, i_m, &key);
        set_cell(&mut new_row, i_z, z);
        set_cell(
            &mut new_row,
            i_t,
            &merge_thicknesses(&[], thicknesses).join(" "),
        );
        set_cell(&mut new_row, i_l, loai);
        rows.push(new_row);
    }

    let width = rows[hi].len();
    rows.into_iter()
        .map(|mut r| {
            while r.len() < width {
                r.push(String::new());
            }
            r.join(",")
        })
        .collect()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TamRecord {
    pub loai: String,
    pub t: String,
    pub t_hien_thi: String,
    pub nguon: String,
    pub nguoi_xac_nhan: String,
    pub ghi_chu: String,
    pub anh: String,
    pub ngay: String,
    pub cho_duyet: bool,
}

impl TamRecord {
    pub fn t_value(&self) -> f64 {
        parse_number(&self.t).unwrap_or(0.0)
    }
}

pub fn parse_tam_records(lines: &[String]) -> Vec<TamRecord> {
    let mut list = Vec::new();
    let mut col: HashMap<String, usize> = HashMap::new();
    for line in lines {
        let p = split_csv_line(line);
        let keys: Vec<String> = p.iter().map(|h| col_key(h)).collect();
        if keys.iter().any(|k| k == "LOAI") && keys.iter().any(|k| k == "THIENTHI") {
            col.clear();
            for (i, k) in keys.into_iter().enumerate() {
                col.insert(k, i);
            }
            continue;
        }
        if col.is_empty() {
            continue;
        }
        let cell = |name: &str| -> String {
            col.get(name)
                .and_then(|&i| p.get(i))
                .map(|s| s.trim().to_string())
                .unwrap_or_default()
        };
        let loai = cell("LOAI");
        let t = cell("T");
        if loai.is_empty() || parse_number(&t).is_none() {
            continue;
        }
        let nguon = cell("NGUON");
        list.push(TamRecord {
            loai,
            t,
            t_hien_thi: cell("THIENTHI"),
            nguon: if nguon.is_empty() {
                "OFT".into()
            } else {
                nguon
            },
            nguoi_xac_nhan: cell("NGUOIXACNHAN"),
            ghi_chu: cell("GHICHU"),
            anh: cell("ANH"),
            ngay: cell("NGAY"),
            cho_duyet: false,
        });
    }
    list
}

pub fn load_tam_records(module_dir: &Path, cache_dir: Option<&Path>) -> Vec<TamRecord> {
    let mut list = parse_tam_records(&read_lines(module_dir, "tam", cache_dir));
    let dir = cache_dir.map(PathBuf::from).or_else(default_cache_dir);
    if let Some(d) = dir {
        let local_path = d.join("tam_local.csv");
        if let Ok(text) = std::fs::read_to_string(local_path) {
            for mut r in parse_tam_records(&split_lines(&text)) {
                r.cho_duyet = true;
                if let Some(pos) = list
                    .iter()
                    .position(|x| same_base_loai(&x.loai, &r.loai) && (x.t_value() - r.t_value()).abs() < 0.05)
                {
                    list[pos] = r;
                } else {
                    list.push(r);
                }
            }
        }
    }
    list
}

pub fn find_tam<'a>(rows: &'a [TamRecord], loai: &str, t: f64) -> Option<&'a TamRecord> {
    rows.iter()
        .find(|r| same_base_loai(&r.loai, loai) && (r.t_value() - t).abs() < 0.05 && !r.t_hien_thi.is_empty())
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TraVThuRecord {
    pub loai: String,
    pub t: String,
    pub goc: f64,
    pub dao: String,
    pub denta: String,
    pub ma_tam: String,
    pub dinh_danh: String,
    pub saichou: String,
    pub l_saitei: String,
    pub z_saitei: String,
    pub rend: String,
    pub nguoi_xac_nhan: String,
    pub ghi_chu: String,
    pub anh: String,
}

impl TraVThuRecord {
    pub const BE_THU: &'static str = "Bẻ thử";
    pub const NOI_SUY: &'static str = "Nội suy";
    pub const NGOAI_SUY: &'static str = "Ngoại suy";

    pub fn t_value(&self) -> f64 {
        parse_number(&self.t).unwrap_or(0.0)
    }

    pub fn denta_value(&self) -> Option<f64> {
        parse_number(&self.denta)
    }

    pub fn is_noi_suy(&self) -> bool {
        fold_text(&self.dinh_danh).starts_with("NOI")
    }

    pub fn is_ngoai_suy(&self) -> bool {
        fold_text(&self.dinh_danh).starts_with("NGOAI")
    }

    pub fn is_be_thu(&self) -> bool {
        !self.is_noi_suy() && !self.is_ngoai_suy()
    }

    pub fn source_label(&self) -> &'static str {
        if self.is_noi_suy() {
            Self::NOI_SUY
        } else if self.is_ngoai_suy() {
            Self::NGOAI_SUY
        } else {
            Self::BE_THU
        }
    }

    pub fn has_die_params(&self) -> bool {
        !(self.saichou.is_empty()
            && self.l_saitei.is_empty()
            && self.z_saitei.is_empty()
            && self.rend.is_empty())
    }

    pub fn die_parts(&self) -> Vec<String> {
        let mut p = Vec::new();
        if !self.saichou.is_empty() {
            p.push(format!("最長 {}", self.saichou));
        }
        if !self.l_saitei.is_empty() {
            p.push(format!("Ｌ最低 {}", self.l_saitei));
        }
        if !self.z_saitei.is_empty() {
            p.push(format!("Ｚ最低 {}", self.z_saitei));
        }
        if !self.rend.is_empty() {
            p.push(format!("Rend {}", self.rend));
        }
        p
    }

    pub fn same_key(&self, o: &Self) -> bool {
        same_loai(&self.loai, &o.loai)
            && (self.t_value() - o.t_value()).abs() < 0.05
            && (self.goc - o.goc).abs() < 1e-4
            && normalize_dao(&self.dao).eq_ignore_ascii_case(&normalize_dao(&o.dao))
    }
}

pub fn parse_trav_thu(lines: &[String]) -> Vec<TraVThuRecord> {
    let mut list = Vec::new();
    let (
        mut i_loai,
        mut i_t,
        mut i_goc,
        mut i_dao,
        mut i_denta,
        mut i_ma,
        mut i_dinh,
        mut i_sai,
        mut i_l,
        mut i_z,
        mut i_rend,
        mut i_nguoi,
        mut i_ghi,
        mut i_anh,
    ) = (
        0isize, 1isize, 2isize, 3isize, 4isize, 5isize, 6isize, 7isize, 8isize, 9isize, 10isize,
        11isize, 12isize, 13isize,
    );

    for line in lines {
        let p: Vec<&str> = line.split(',').collect();
        let heads: HashSet<String> = p.iter().map(|h| col_key(h)).collect();
        if heads.contains("LOAI") && heads.contains("GOC") {
            i_loai = -1;
            i_t = -1;
            i_goc = -1;
            i_dao = -1;
            i_denta = -1;
            i_ma = -1;
            i_dinh = -1;
            i_sai = -1;
            i_l = -1;
            i_z = -1;
            i_rend = -1;
            i_nguoi = -1;
            i_ghi = -1;
            i_anh = -1;
            for (i, h) in p.iter().enumerate() {
                match col_key(h).as_str() {
                    "LOAI" => i_loai = i as isize,
                    "T" => i_t = i as isize,
                    "GOC" => i_goc = i as isize,
                    "DAO" => i_dao = i as isize,
                    "DENTA" => i_denta = i as isize,
                    "MATAM" => i_ma = i as isize,
                    "DINHDANH" => i_dinh = i as isize,
                    "SAICHOU" => i_sai = i as isize,
                    "LSAITEI" => i_l = i as isize,
                    "ZSAITEI" => i_z = i as isize,
                    "REND" => i_rend = i as isize,
                    "NGUOIXACNHAN" => i_nguoi = i as isize,
                    "GHICHU" => i_ghi = i as isize,
                    "ANH" => i_anh = i as isize,
                    _ => {}
                }
            }
            continue;
        }
        let cell = |idx: isize| -> String {
            if idx >= 0 && (idx as usize) < p.len() {
                p[idx as usize].trim().to_string()
            } else {
                String::new()
            }
        };
        let loai = cell(i_loai);
        let dao = cell(i_dao);
        let t_str = cell(i_t);
        let denta = cell(i_denta);
        let Some(_) = parse_number(&t_str) else { continue; };
        let Some(goc) = parse_number(&cell(i_goc)) else { continue; };
        if parse_number(&denta).is_none() || loai.is_empty() || dao.is_empty() {
            continue;
        }
        let dinh = cell(i_dinh);
        list.push(TraVThuRecord {
            loai,
            t: t_str,
            goc,
            dao: normalize_dao(&dao),
            denta,
            ma_tam: cell(i_ma),
            dinh_danh: if dinh.is_empty() {
                TraVThuRecord::BE_THU.into()
            } else {
                dinh
            },
            saichou: cell(i_sai),
            l_saitei: cell(i_l),
            z_saitei: cell(i_z),
            rend: cell(i_rend),
            nguoi_xac_nhan: cell(i_nguoi),
            ghi_chu: cell(i_ghi),
            anh: cell(i_anh),
        });
    }
    list
}

pub fn load_trial_records(module_dir: &Path, cache_dir: Option<&Path>) -> Vec<TraVThuRecord> {
    let mut thu = parse_trav_thu(&read_lines(module_dir, "trav_thu", cache_dir));
    let dir = cache_dir.map(PathBuf::from).or_else(default_cache_dir);
    if let Some(d) = dir {
        let local_path = d.join("trav_thu_local.csv");
        if let Ok(text) = std::fs::read_to_string(local_path) {
            for r in parse_trav_thu(&split_lines(&text)) {
                if let Some(pos) = thu.iter().position(|x| x.same_key(&r)) {
                    thu[pos] = r;
                } else {
                    thu.push(r);
                }
            }
        }
    }
    thu
}
