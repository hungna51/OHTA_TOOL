use crate::fname_store::{
    find_tam, fold_text, load_tam_records, load_trial_records, normalize_dao, normalize_loai,
    read_lines, same_loai, FnameCatalogData, TamRecord, TraVThuRecord,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

pub const MAX_INTERPOLATION_GAP: f64 = 10.0;
pub const MAX_EXTRAPOLATION_DISTANCE: f64 = 2.0;
pub const NO_CONFIRM_DISTANCE: f64 = 1.0;
const TABLE90_REF: &str = "bảng TraV";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TraVCandidate {
    pub formatted_text: String,
    pub die_label: String,
    pub detail_parts: Vec<String>,
    pub warning: String,
    pub source: String,
    pub source_info: String,
    pub needs_manager_confirm: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TraV90Row {
    pub mat: String,
    pub t: f64,
    pub t_thuc: f64,
    pub v: String,
    pub v2: String,
    pub denta90: f64,
    pub ri: f64,
    pub c8: String,
    pub c9: String,
    pub c10: String,
    pub c11: String,
    pub c12: String,
    pub c13: String,
    pub c14: String,
    pub c15: String,
}

#[derive(Debug, Clone, Default)]
pub struct GridTable {
    pub materials: Vec<String>,
    pub v_list: Vec<String>,
    pub thicknesses: Vec<f64>,
    pub rows: BTreeMap<i64, (f64, Vec<Option<f64>>)>,
}

impl GridTable {
    fn angle_key(a: f64) -> i64 {
        (a * 10000.0).round() as i64
    }

    pub fn parse(raw: &[String]) -> Self {
        let mut g = Self::default();
        if raw.len() < 3 {
            return g;
        }
        g.materials = raw[0].split(',').skip(1).map(|s| s.trim().to_string()).collect();
        g.v_list = raw[1].split(',').skip(1).map(|s| s.trim().to_string()).collect();
        g.thicknesses = raw[2]
            .split(',')
            .skip(1)
            .map(|s| s.trim().parse::<f64>().unwrap_or(0.0))
            .collect();
        for line in &raw[3..] {
            let parts: Vec<&str> = line.split(',').collect();
            let Ok(ang) = parts[0].trim().parse::<f64>() else { continue; };
            let vals: Vec<Option<f64>> = parts[1..]
                .iter()
                .map(|c| c.trim().parse::<f64>().ok())
                .collect();
            g.rows.insert(Self::angle_key(ang), (ang, vals));
        }
        g
    }

    pub fn get_col_indices(&self, mat: &str, thick: f64) -> Vec<usize> {
        (0..self.materials.len().min(self.thicknesses.len()))
            .filter(|&i| {
                self.materials[i].eq_ignore_ascii_case(mat)
                    && (self.thicknesses[i] - thick).abs() < 0.05
            })
            .collect()
    }

    pub fn get_value(&self, angle: f64, col: usize) -> Option<f64> {
        self.rows
            .get(&Self::angle_key(angle))
            .and_then(|(_, vals)| vals.get(col).copied().flatten())
    }

    pub fn find_column_angle_bounds(&self, col: usize, angle: f64) -> Option<(f64, f64)> {
        let mut angles: Vec<f64> = self
            .rows
            .values()
            .filter(|(_, vals)| vals.get(col).copied().flatten().is_some())
            .map(|(a, _)| *a)
            .collect();
        angles.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
        if angles.is_empty() {
            return None;
        }
        if angles.len() == 1 {
            return Some((angles[0], angles[0]));
        }
        if angle >= angles[0] {
            return Some((angles[0], angles[1]));
        }
        for i in 0..(angles.len() - 1) {
            if angle <= angles[i] && angle >= angles[i + 1] {
                return Some((angles[i], angles[i + 1]));
            }
        }
        let n = angles.len();
        Some((angles[n - 2], angles[n - 1]))
    }

    pub fn get_min_angle(&self, col: usize) -> Option<f64> {
        self.rows
            .values()
            .filter(|(_, vals)| vals.get(col).copied().flatten().is_some())
            .map(|(a, _)| *a)
            .fold(None, |acc, x| Some(acc.map_or(x, |m: f64| m.min(x))))
    }

    pub fn get_nearest_r_out(&self, mat: &str, thick: f64, v_label: &str, angle: f64) -> Option<f64> {
        let col = (0..self.materials.len().min(self.thicknesses.len()).min(self.v_list.len()))
            .find(|&i| {
                self.materials[i].eq_ignore_ascii_case(mat)
                    && (self.thicknesses[i] - thick).abs() < 0.05
                    && self.v_list[i].eq_ignore_ascii_case(v_label)
            })?;
        let mut best_dist = f64::MAX;
        let mut best_val = None;
        for (a, vals) in self.rows.values() {
            if let Some(Some(v)) = vals.get(col) {
                let d = (a - angle).abs();
                if d < best_dist {
                    best_dist = d;
                    best_val = Some(*v);
                }
            }
        }
        best_val
    }
}

#[derive(Debug, Clone, Default)]
pub struct TraVCalculator {
    pub table90: Vec<TraV90Row>,
    pub table_nho90: GridTable,
    pub table_nho90_r: GridTable,
    pub table_thu: Vec<TraVThuRecord>,
    pub table_tam: Vec<TamRecord>,
    pub catalog: FnameCatalogData,
}

impl TraVCalculator {
    pub fn load(module_dir: &Path, cache_dir: Option<&Path>) -> Self {
        Self {
            table90: Self::parse_table90(&read_lines(module_dir, "trav_90", cache_dir)),
            table_nho90: GridTable::parse(&read_lines(module_dir, "trav_nho90", cache_dir)),
            table_nho90_r: GridTable::parse(&read_lines(module_dir, "trav_nho90r", cache_dir)),
            table_thu: load_trial_records(module_dir, cache_dir),
            table_tam: load_tam_records(module_dir, cache_dir),
            catalog: FnameCatalogData::load_from_module_dir(module_dir, cache_dir),
        }
    }

    pub fn parse_table90(raw_lines: &[String]) -> Vec<TraV90Row> {
        const DEFAULT_COLS: &[&str] = &[
            "MAT", "T", "TTHUC", "V", "HIKISHIRO90", "DENTA90", "RI", "SAICHOU",
            "LSAITEI", "ZSAITEI", "JITSUNAIR", "NAIR", "GAIR", "REND", "THIENTHI",
        ];
        let mut idx: HashMap<String, usize> = DEFAULT_COLS
            .iter()
            .enumerate()
            .map(|(i, k)| ((*k).to_string(), i))
            .collect();
        let mut list = Vec::new();
        for line in raw_lines {
            let p: Vec<&str> = line.split(',').collect();
            if p.len() < 2 {
                continue;
            }
            let head: Vec<String> = p
                .iter()
                .map(|h| fold_text(h).replace(['_', ' '], ""))
                .collect();
            if head.iter().any(|h| h == "MAT") && head.iter().any(|h| h == "T") {
                idx.clear();
                for (i, h) in head.into_iter().enumerate() {
                    idx.entry(h).or_insert(i);
                }
                continue;
            }
            let cell = |name: &str| -> String {
                idx.get(name)
                    .and_then(|&i| p.get(i))
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default()
            };
            let num = |name: &str| -> f64 { cell(name).parse::<f64>().unwrap_or(0.0) };
            let Ok(t) = cell("T").parse::<f64>() else { continue; };
            let mat = cell("MAT");
            let v = cell("V");
            if mat.is_empty() || v.is_empty() {
                continue;
            }
            list.push(TraV90Row {
                mat,
                t,
                t_thuc: num("TTHUC"),
                v,
                v2: cell("HIKISHIRO90"),
                denta90: num("DENTA90"),
                ri: num("RI"),
                c8: cell("SAICHOU"),
                c9: cell("LSAITEI"),
                c10: cell("ZSAITEI"),
                c11: cell("JITSUNAIR"),
                c12: cell("NAIR"),
                c13: cell("GAIR"),
                c14: cell("REND"),
                c15: cell("THIENTHI"),
            });
        }
        list
    }

    pub fn get_material_type(&self, fname_m: &str) -> String {
        self.catalog
            .find_material(fname_m)
            .map(|m| m.loai.trim().to_string())
            .unwrap_or_default()
    }

    pub fn get_trav_material_keys(&self, fname_m: &str) -> Vec<String> {
        let mut list = Vec::new();
        let m = fname_m.trim();
        if m.is_empty() {
            list.push("SS".into());
            return list;
        }
        let u = m.to_uppercase();
        let is_sima = u.contains("縞板") || u.contains("SIMA");
        let loai = self.get_material_type(m);
        if !loai.is_empty() {
            if is_sima {
                list.push(format!("{loai} SIMA Trong"));
                list.push(format!("{loai} SIMA Ngoài"));
            } else {
                list.push(loai);
            }
            return list;
        }
        if is_sima {
            let p = if u.contains("SUS") {
                "SUS"
            } else if u.contains("AL") {
                "AL"
            } else {
                "SS"
            };
            list.push(format!("{p} SIMA Trong"));
            list.push(format!("{p} SIMA Ngoài"));
        } else if u.contains("SUS") {
            list.push("SUS".into());
        } else if u.contains("BON") {
            list.push("BON".into());
        } else if u.contains("AL") {
            list.push("AL".into());
        } else {
            list.push("SS".into());
        }
        list
    }

    pub fn get_real_thickness(&self, fname_m: &str, fname_t: &str) -> String {
        let Some(target_t) = fname_t.trim().parse::<f64>().ok() else {
            return String::new();
        };
        let keys = self.get_trav_material_keys(fname_m);
        for mat_key in &keys {
            if let Some(tam) = find_tam(&self.table_tam, mat_key, target_t) {
                return tam.t_hien_thi.clone();
            }
        }
        for mat_key in &keys {
            if let Some(r) = self.table90.iter().find(|r| {
                r.mat.eq_ignore_ascii_case(mat_key)
                    && (r.t - target_t).abs() < 0.05
                    && (!r.c15.is_empty() || r.t_thuc > 0.0)
            }) {
                if !r.c15.is_empty() {
                    return r.c15.clone();
                }
                if r.t_thuc > 0.0 {
                    return format_denta(r.t_thuc);
                }
            }
        }
        String::new()
    }

    pub fn get_bend_options_for_fname(&self, fname_m: &str, fname_t: &str, angle: f64) -> Vec<TraVCandidate> {
        let mut results: Vec<TraVCandidate> = Vec::new();
        let Some(target_t) = fname_t.trim().parse::<f64>().ok() else {
            return results;
        };
        for mat_key in self.get_trav_material_keys(fname_m) {
            let mut cands = self.lookup_candidates(&mat_key, target_t, angle);
            if cands.is_empty() {
                cands = self.lookup_trial_candidates(&mat_key, target_t, angle);
            }
            for c in cands {
                if !results.iter().any(|x| x.formatted_text == c.formatted_text) {
                    results.push(c);
                }
            }
        }
        results
    }

    pub fn lookup_candidates(&self, mat_key: &str, thick: f64, angle: f64) -> Vec<TraVCandidate> {
        let mut results = Vec::new();
        if angle <= 0.0 || angle >= 180.0 {
            return results;
        }
        let u = mat_key.to_uppercase();
        let is_sima_ngoai = u.contains("SIMA NGOÀI") || u.contains("SIMA NGOAI");
        let is_sima_trong = u.contains("SIMA TRONG");

        if (angle - 90.0).abs() < 1e-4 {
            for r in self.table90.iter().filter(|r| {
                r.mat.eq_ignore_ascii_case(mat_key) && (r.t - thick).abs() < 0.05
            }) {
                let fmt = if is_sima_ngoai {
                    format!("シマ目外 V{}引代 {} (90°)", r.v, r.v2)
                } else if is_sima_trong {
                    format!("シマ目内 V{}引代 {} (90°)", r.v, r.v2)
                } else {
                    format!("V={}-{}(90°)", r.v, r.v2)
                };
                results.push(TraVCandidate {
                    formatted_text: fmt,
                    die_label: format!("V{}", r.v),
                    detail_parts: build_detail_parts(r, true),
                    ..Default::default()
                });
            }
        } else if angle > 90.0 {
            let ang_str = format_angle(angle);
            for r in self.table90.iter().filter(|r| {
                r.mat.eq_ignore_ascii_case(mat_key) && (r.t - thick).abs() < 0.05 && r.t_thuc > 0.0
            }) {
                let Some(denta) = calc_denta(r.ri, r.t_thuc, angle, r.denta90) else {
                    continue;
                };
                let denta_str = format_denta(denta);
                let fmt = if is_sima_ngoai {
                    format!("シマ目外 V{}引代 {denta_str}({ang_str}°)", r.v)
                } else if is_sima_trong {
                    format!("シマ目内 V{}引代 {denta_str}({ang_str}°)", r.v)
                } else {
                    format!("V={}-{denta_str}({ang_str}°)", r.v)
                };
                results.push(TraVCandidate {
                    formatted_text: fmt,
                    die_label: format!("V{}", r.v),
                    detail_parts: build_detail_parts(r, true),
                    ..Default::default()
                });
            }
        } else if let Some(mat_code) = map_to_lt90_mat_code(mat_key) {
            let col_indices = self.table_nho90.get_col_indices(mat_code, thick);
            let ang_str = format_angle(angle);
            for col in col_indices {
                let Some((mut a1, mut a2)) = self.table_nho90.find_column_angle_bounds(col, angle) else {
                    continue;
                };
                let (Some(mut d1), Some(d2)) = (
                    self.table_nho90.get_value(a1, col),
                    self.table_nho90.get_value(a2, col),
                ) else {
                    continue;
                };
                let mut d2_val = d2;
                let raw_v = self.table_nho90.v_list[col].clone();
                let v_label = format_v_label(&raw_v);
                let r90 = self.find_row90(mat_key, thick, &raw_v);
                let v90 = denta90_of(r90);
                if angle > a1 + 1e-6 && a1 < 90.0 {
                    if let Some(dv90) = v90 {
                        a2 = a1;
                        d2_val = d1;
                        a1 = 90.0;
                        d1 = dv90;
                    }
                }
                let d = if (a1 - a2).abs() < 1e-6 {
                    d1
                } else {
                    d1 + (angle - a1) * (d2_val - d1) / (a2 - a1)
                };
                let denta_str = format_denta(d);
                let fmt = if is_sima_ngoai {
                    format!("シマ目外 {raw_v}引代 {denta_str}({ang_str}°)")
                } else if is_sima_trong {
                    format!("シマ目内 {raw_v}引代 {denta_str}({ang_str}°)")
                } else {
                    format!("{v_label}-{denta_str}({ang_str}°)")
                };
                let mut parts = Vec::new();
                if let Some(rr) = r90 {
                    parts.extend(build_detail_parts(rr, false));
                }
                if let Some(r_out) = self
                    .table_nho90_r
                    .get_nearest_r_out(mat_code, thick, &raw_v, angle)
                {
                    parts.push(format!("R ngoài({ang_str}°) {}", format_denta(r_out)));
                }
                let warning = match self.table_nho90.get_min_angle(col) {
                    Some(min_a) if angle < min_a - 1e-6 => format!(
                        "⚠ Góc {ang_str}° nhỏ hơn góc nhỏ nhất trong bảng là {}°",
                        format_angle(min_a)
                    ),
                    _ => String::new(),
                };
                results.push(TraVCandidate {
                    formatted_text: fmt,
                    die_label: raw_v,
                    detail_parts: parts,
                    warning,
                    ..Default::default()
                });
            }
        }
        results
    }

    pub fn lookup_trial_candidates(
        &self,
        mat_key: &str,
        thick: f64,
        angle: f64,
    ) -> Vec<TraVCandidate> {
        let mut results = Vec::new();
        if angle <= 0.0 || angle >= 180.0 {
            return results;
        }
        let mut groups: BTreeMap<String, Vec<TraVThuRecord>> = BTreeMap::new();
        for r in &self.table_thu {
            if same_loai(&r.loai, mat_key)
                && (r.t_value() - thick).abs() < 0.05
                && r.denta_value().is_some()
            {
                groups.entry(r.dao.to_uppercase()).or_default().push(r.clone());
            }
        }
        for (dao_key, mut die) in groups {
            if let Some(b90) = self.table90_base(mat_key, thick, &dao_key, &die[0]) {
                if !die.iter().any(|r| (r.goc - 90.0).abs() < 1e-4) {
                    die.push(b90);
                }
            }
            let exact: Vec<&TraVThuRecord> = die
                .iter()
                .filter(|r| (r.goc - angle).abs() < 1e-4)
                .collect();
            if !exact.is_empty() {
                for r in exact {
                    let info = if r.is_be_thu() {
                        format!("tham khảo tấm {}", ref_tam(&r.ma_tam))
                    } else {
                        format!("từ {}", ref_tam(&r.ma_tam))
                    };
                    results.push(self.build_trial_candidate(
                        mat_key,
                        thick,
                        angle,
                        &r.dao,
                        r.denta_value().unwrap_or(0.0),
                        r.source_label(),
                        &info,
                        Some(r),
                    ));
                }
                continue;
            }
            let be_thu: Vec<TraVThuRecord> = die.iter().filter(|r| r.is_be_thu()).cloned().collect();
            let derived = try_derive(&be_thu, angle).or_else(|| try_derive(&die, angle));
            let Some((a, b, d, extrap)) = derived else { continue; };
            let kind = if extrap {
                TraVThuRecord::NGOAI_SUY
            } else {
                TraVThuRecord::NOI_SUY
            };
            let source_info = format!("từ góc {} và {}", describe_base(&a), describe_base(&b));
            let die_source = if b.has_die_params() {
                Some(&b)
            } else if a.has_die_params() {
                Some(&a)
            } else {
                None
            };
            let mut c = self.build_trial_candidate(
                mat_key,
                thick,
                angle,
                &a.dao,
                d,
                kind,
                &source_info,
                die_source,
            );
            let non_real: Vec<&TraVThuRecord> =
                [&a, &b].into_iter().filter(|r| !r.is_be_thu()).collect();
            if !non_real.is_empty() {
                c.needs_manager_confirm = true;
                c.warning = format!(
                    "⚠ Gốc tính có góc {} không phải bẻ thử — cần xác nhận với quản lý",
                    non_real
                        .iter()
                        .map(|r| format!("{}° ({})", format_angle(r.goc), r.source_label().to_lowercase()))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            } else {
                let warning = if extrap {
                    format!(
                        "⚠ Ngoại suy ngoài khoảng đo {}° — cần xác nhận với quản lý",
                        format_angle((angle - a.goc).abs().min((angle - b.goc).abs()))
                    )
                } else if (b.goc - a.goc).abs() > MAX_INTERPOLATION_GAP + 1e-6 {
                    format!(
                        "⚠ 2 góc nội suy cách nhau quá {}° — cần xác nhận với quản lý",
                        format_angle(MAX_INTERPOLATION_GAP)
                    )
                } else {
                    String::new()
                };
                let close_enough = (a.goc - angle).abs().min((b.goc - angle).abs())
                    < NO_CONFIRM_DISTANCE - 1e-9;
                if !warning.is_empty() && !close_enough {
                    c.needs_manager_confirm = true;
                    c.warning = warning;
                }
            }
            results.push(c);
        }
        results
    }

    fn build_trial_candidate(
        &self,
        mat_key: &str,
        thick: f64,
        angle: f64,
        dao: &str,
        denta: f64,
        source: &str,
        source_info: &str,
        die_source: Option<&TraVThuRecord>,
    ) -> TraVCandidate {
        let loai = normalize_loai(mat_key);
        let is_sima_ngoai = loai.ends_with("SIMA NGOAI");
        let is_sima_trong = loai.ends_with("SIMA TRONG");
        let ang_str = format_angle(angle);
        let denta_str = format_denta(denta);
        let fmt = if is_sima_ngoai {
            format!("シマ目外 {dao}引代 {denta_str}({ang_str}°)")
        } else if is_sima_trong {
            format!("シマ目内 {dao}引代 {denta_str}({ang_str}°)")
        } else {
            format!("{}-{denta_str}({ang_str}°)", format_v_label(dao))
        };
        let mut parts = Vec::new();
        if let Some(ds) = die_source.filter(|x| x.has_die_params()) {
            parts.extend(ds.die_parts());
        } else if let Some(r90) = self.find_row90(mat_key, thick, dao) {
            parts.extend(build_detail_parts(r90, false));
        } else {
            parts.push("Chưa có thông số dao (Ｌ最低 / Ｚ最低 / Rend) — bổ sung ở Cài đặt → Góc bẻ thử".into());
        }
        if !parts.iter().any(|p| p.starts_with("最長")) {
            let sai = self.saichou_by_dao(dao);
            if !sai.is_empty() {
                parts.insert(0, format!("最長 {sai}"));
            }
        }
        TraVCandidate {
            formatted_text: fmt,
            die_label: dao.to_string(),
            detail_parts: parts,
            source: source.to_string(),
            source_info: source_info.to_string(),
            ..Default::default()
        }
    }

    pub fn saichou_by_dao(&self, dao: &str) -> String {
        let d = normalize_dao(dao);
        let mut counts: HashMap<String, usize> = HashMap::new();
        for r in &self.table_thu {
            if !r.saichou.is_empty() && r.dao.eq_ignore_ascii_case(&d) {
                *counts.entry(r.saichou.clone()).or_insert(0) += 1;
            }
        }
        for r in &self.table90 {
            if !r.c8.is_empty() && normalize_dao(&r.v).eq_ignore_ascii_case(&d) {
                *counts.entry(r.c8.trim().to_string()).or_insert(0) += 1;
            }
        }
        counts
            .into_iter()
            .max_by_key(|(_, cnt)| *cnt)
            .map(|(k, _)| k)
            .unwrap_or_default()
    }

    fn find_row90(&self, mat_key: &str, thick: f64, die_label: &str) -> Option<&TraV90Row> {
        let mut v = die_label.trim();
        if let Some(first) = v.chars().next() {
            if first.is_alphabetic() {
                v = &v[first.len_utf8()..];
            }
        }
        self.table90.iter().find(|r| {
            r.mat.eq_ignore_ascii_case(mat_key)
                && (r.t - thick).abs() < 0.05
                && r.v.eq_ignore_ascii_case(v)
        })
    }

    fn table90_base(
        &self,
        mat_key: &str,
        thick: f64,
        dao: &str,
        sample: &TraVThuRecord,
    ) -> Option<TraVThuRecord> {
        let v90 = denta90_of(self.find_row90(mat_key, thick, dao))?;
        Some(TraVThuRecord {
            loai: sample.loai.clone(),
            t: sample.t.clone(),
            goc: 90.0,
            dao: dao.to_string(),
            denta: format_denta(v90),
            ma_tam: TABLE90_REF.into(),
            dinh_danh: TraVThuRecord::BE_THU.into(),
            ..Default::default()
        })
    }
}

fn try_derive(
    bases: &[TraVThuRecord],
    angle: f64,
) -> Option<(TraVThuRecord, TraVThuRecord, f64, bool)> {
    let lo = bases
        .iter()
        .filter(|r| r.goc < angle)
        .max_by(|a, b| a.goc.partial_cmp(&b.goc).unwrap_or(std::cmp::Ordering::Equal));
    let hi = bases
        .iter()
        .filter(|r| r.goc > angle)
        .min_by(|a, b| a.goc.partial_cmp(&b.goc).unwrap_or(std::cmp::Ordering::Equal));

    let (a, b, extrap) = if let (Some(l), Some(h)) = (lo, hi) {
        (l.clone(), h.clone(), false)
    } else {
        let mut side: Vec<&TraVThuRecord> = if lo.is_some() {
            let mut v: Vec<_> = bases.iter().filter(|r| r.goc < angle).collect();
            v.sort_by(|a, b| b.goc.partial_cmp(&a.goc).unwrap_or(std::cmp::Ordering::Equal));
            v
        } else {
            let mut v: Vec<_> = bases.iter().filter(|r| r.goc > angle).collect();
            v.sort_by(|a, b| a.goc.partial_cmp(&b.goc).unwrap_or(std::cmp::Ordering::Equal));
            v
        };
        if side.len() < 2 || (side[0].goc - angle).abs() > MAX_EXTRAPOLATION_DISTANCE + 1e-6 {
            return None;
        }
        let near = side.remove(0);
        let far = side.into_iter().find(|r| (r.goc - near.goc).abs() > 1e-6)?;
        (far.clone(), near.clone(), true)
    };
    let da = a.denta_value()?;
    let db = b.denta_value()?;
    let d = da + (angle - a.goc) * (db - da) / (b.goc - a.goc);
    Some((a, b, d, extrap))
}

fn denta90_of(r: Option<&TraV90Row>) -> Option<f64> {
    let r = r?;
    if let Ok(v) = r.v2.trim().parse::<f64>() {
        if v > 0.0 {
            return Some(v);
        }
    }
    if r.denta90 > 0.0 {
        Some(r.denta90)
    } else {
        None
    }
}

fn ref_tam(ma_tam: &str) -> &str {
    let t = ma_tam.trim();
    if t.is_empty() { "?" } else { t }
}

fn describe_base(r: &TraVThuRecord) -> String {
    if r.ma_tam == TABLE90_REF {
        format!("{}° ({TABLE90_REF})", format_angle(r.goc))
    } else if r.is_be_thu() {
        format!("{}° (tấm {})", format_angle(r.goc), ref_tam(&r.ma_tam))
    } else {
        format!(
            "{}° ({}: {})",
            format_angle(r.goc),
            r.source_label().to_lowercase(),
            ref_tam(&r.ma_tam)
        )
    }
}

fn map_to_lt90_mat_code(mat: &str) -> Option<&'static str> {
    if mat.is_empty() {
        return Some("SS");
    }
    let s = mat.to_uppercase();
    if s.contains("SIMA") {
        return None;
    }
    if s.contains("SUS") {
        Some("SUS")
    } else if s.contains("AL") {
        Some("AL")
    } else if s.contains("SS") || s.contains("BON") {
        Some("SS")
    } else {
        None
    }
}

pub fn calc_denta(ri: f64, t_thuc: f64, angle: f64, denta90: f64) -> Option<f64> {
    if angle <= 0.0 || angle >= 180.0 {
        return None;
    }
    let angle_rad = (90.0 - angle / 2.0) * std::f64::consts::PI / 180.0;
    let term1 = (ri + t_thuc) * angle_rad.tan();
    let term2 = ((ri + t_thuc) - denta90) * ((180.0 - angle) / 90.0);
    let denta = term1 - term2;
    Some((denta * 100.0).floor() / 100.0)
}

pub fn format_angle(angle: f64) -> String {
    let i = angle.round();
    if (angle - i).abs() < 1e-4 {
        format!("{}", i as i64)
    } else {
        format_number_2(angle)
    }
}

pub fn format_denta(d: f64) -> String {
    let truncated = (d * 100.0).floor() / 100.0;
    format_number_2(truncated)
}

fn format_number_2(d: f64) -> String {
    let s = format!("{d:.2}");
    if s.contains('.') {
        let trimmed = s.trim_end_matches('0').trim_end_matches('.');
        if trimmed == "-0" {
            "0".into()
        } else {
            trimmed.to_string()
        }
    } else {
        s
    }
}

fn format_v_label(v: &str) -> String {
    if v.is_empty() {
        return "V=".into();
    }
    let first = v.chars().next().unwrap_or('V').to_ascii_uppercase();
    let rest = &v[first.len_utf8()..];
    if first == 'V' || first == 'U' {
        format!("{first}={rest}")
    } else {
        format!("V={v}")
    }
}

fn build_detail_parts(r: &TraV90Row, include_r: bool) -> Vec<String> {
    let mut parts = Vec::new();
    if !r.c8.is_empty() {
        parts.push(format!("最長 {}", r.c8));
    }
    if !r.c9.is_empty() {
        parts.push(format!("Ｌ最低 {}", r.c9));
    }
    if !r.c10.is_empty() {
        parts.push(format!("Ｚ最低 {}", r.c10));
    }
    if include_r {
        if !r.c11.is_empty() {
            parts.push(format!("実内R {}", r.c11));
        }
        if !r.c12.is_empty() {
            parts.push(format!("内R {}", r.c12));
        }
        if !r.c13.is_empty() {
            parts.push(format!("外R {}", r.c13));
        }
    }
    if !r.c14.is_empty() {
        parts.push(format!("Rend {}", r.c14));
    }
    parts
}

pub fn format_press_one_time_line(inner_r: &str, angle: &str) -> String {
    let mut r = inner_r.trim();
    let mut a = angle.trim().to_string();
    if a.is_empty() {
        a = "110".into();
    }
    if !a.ends_with('°') && !a.to_ascii_uppercase().ends_with("%%D") {
        a.push('°');
    }
    if !r.is_empty() {
        if r.starts_with("内R") || r.starts_with("内r") {
            r = r["内R".len()..].trim();
        } else if r.starts_with(['R', 'r']) {
            r = r[1..].trim();
        }
        format!("内R{r}-発押し{a}")
    } else {
        format!("発押し{a}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn trav_ba_mien_goc_du_lieu_that() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("01_Fname");
        let calc = TraVCalculator::load(&root, Some(&root.join("data")));
        let c90 = calc.get_bend_options_for_fname("SS400", "3.2", 90.0);
        assert!(!c90.is_empty());
        assert!(c90[0].formatted_text.contains("(90°)"));

        let c135 = calc.get_bend_options_for_fname("SS400", "3.2", 135.0);
        assert!(!c135.is_empty());
        assert!(c135[0].formatted_text.contains("(135°)"));

        let c60 = calc.get_bend_options_for_fname("SS400", "3.2", 60.0);
        assert!(!c60.is_empty());
    }
}
