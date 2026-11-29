//! File A trên CadCraft — port `TaoFileACad` + `FnameTrongTam` + `ChuFileA` (07_CSV): bản vẽ DXF mới chỉ gồm 0-KAKOU,
//! 3-KEGAKI, 4-SHT, 2-F-NAME của các tấm, giữ nguyên toạ độ bản vẽ S. Cụm F-name thu nhỏ và dời vào phần thịt tấm,
//! chữ ケガキ / スリット thành nét (TXTEXP), mọi thứ ở dạng đơn LINE / ARC / CIRCLE / ELLIPSE / SPLINE / TEXT / POINT.

use std::collections::{HashMap, HashSet};

use cadcraft_doc::color::Color;
use cadcraft_doc::geom::{Vec2, Vec3};
use cadcraft_doc::{Arc, Common, Drawing, Entity, EntityKind, Line, Lineweight, Space, Text};

use crate::csv_khung::{hop, LOP_FNAME};

type P = (f64, f64);

const LOP_GIU: [&str; 4] = ["0-KAKOU", "3-KEGAKI", "4-SHT", LOP_FNAME];
const LOP_TACH_CHU: [&str; 2] = ["3-KEGAKI", "4-SHT"];
pub const KIEU_TXT: &str = "OHTA_TXT";
const EPS: f64 = 1e-6;

fn trong_ds(lop: &str, ds: &[&str]) -> bool {
    ds.iter().any(|l| l.eq_ignore_ascii_case(lop))
}

/// Một tấm đưa vào file A: hộp khung + phép biến đổi cụm F-name (thu nhỏ quanh gốc rồi dời).
#[derive(Debug, Clone)]
pub struct TamFileA {
    pub handle_khung: u64,
    pub ten: String,
    pub khung: (f64, f64, f64, f64),
    pub goc: P,
    pub ti_le: f64,
    pub den: P,
    /// Các dòng F-name đọc từ bản vẽ S: file A phải có đúng các dòng này
    pub dong_fname: Vec<String>,
}

impl TamFileA {
    fn bien_doi(&self, p: Vec3) -> Vec3 {
        Vec3::new(self.den.0 + (p.x - self.goc.0) * self.ti_le, self.den.1 + (p.y - self.goc.1) * self.ti_le, p.z)
    }
}

// ---------- FnameTrongTam ----------

pub const SO_LAN_THU: usize = 5;
const TOI_DA_VI_TRI: f64 = 40000.0;

/// Chỗ đặt cụm F-name: góc dưới-trái (x, y), chiều cao cụm, tỉ lệ thu nhỏ.
#[derive(Debug, Clone, PartialEq)]
pub struct ChoFname {
    pub x: f64,
    pub y: f64,
    pub cao: f64,
    pub ti_le: f64,
}

fn canh(v: &[P]) -> Vec<(P, P)> {
    (0..v.len()).map(|i| (v[i], v[(i + 1) % v.len()])).filter(|(a, b)| a != b).collect()
}

/// Đoạn thẳng cắt hoặc nằm trong hộp (Liang-Barsky).
fn cat_hop(c: &(P, P), x1: f64, y1: f64, x2: f64, y2: f64) -> bool {
    let ((cx1, cy1), (cx2, cy2)) = *c;
    if cx1.max(cx2) < x1 || cx1.min(cx2) > x2 || cy1.max(cy2) < y1 || cy1.min(cy2) > y2 {
        return false;
    }
    let (dx, dy) = (cx2 - cx1, cy2 - cy1);
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q) in [(-dx, cx1 - x1), (dx, x2 - cx1), (-dy, cy1 - y1), (dy, y2 - cy1)] {
        if p.abs() < 1e-12 {
            if q < 0.0 {
                return false;
            }
            continue;
        }
        let r = q / p;
        if p < 0.0 {
            if r > t1 {
                return false;
            }
            if r > t0 {
                t0 = r;
            }
        } else {
            if r < t0 {
                return false;
            }
            if r < t1 {
                t1 = r;
            }
        }
    }
    true
}

fn trong_thit(x1: f64, y1: f64, x2: f64, y2: f64, ngoai: &[P], canh_ngoai: &[(P, P)], lo: &[(Vec<P>, Vec<(P, P)>)]) -> bool {
    let goc = [(x1, y1), (x2, y1), (x2, y2), (x1, y2)];
    if !goc.iter().all(|p| crate::csv_hinh::trong_da_giac(*p, ngoai)) || canh_ngoai.iter().any(|c| cat_hop(c, x1, y1, x2, y2)) {
        return false;
    }
    for (diem, c) in lo {
        if c.iter().any(|c| cat_hop(c, x1, y1, x2, y2)) {
            return false;
        }
        let p0 = diem[0];
        if p0.0 > x1 && p0.0 < x2 && p0.1 > y1 && p0.1 < y2 {
            return false; // lỗ nằm gọn trong hộp
        }
        if crate::csv_hinh::trong_da_giac(goc[0], diem) {
            return false; // hộp nằm gọn trong lỗ
        }
    }
    true
}

/// TimCho: chiều cao cụm bắt đầu = Y / 10, không vừa thì giảm 1/2, tối đa 5 lần; trượt từ trên xuống, trái sang phải.
pub fn tim_cho(ngoai: &[P], lo: &[Vec<P>], rong0: f64, cao0: f64, y: f64) -> Option<ChoFname> {
    if ngoai.len() < 3 || rong0 <= 0.0 || cao0 <= 0.0 || y <= 0.0 {
        return None;
    }
    let canh_ngoai = canh(ngoai);
    let canh_lo: Vec<(Vec<P>, Vec<(P, P)>)> = lo.iter().filter(|v| v.len() >= 3).map(|v| (v.clone(), canh(v))).collect();
    let f = |g: fn(f64, f64) -> f64, i: usize| ngoai.iter().map(|p| if i == 0 { p.0 } else { p.1 }).reduce(g).unwrap();
    let (min_x, max_x, min_y, max_y) = (f(f64::min, 0), f(f64::max, 0), f(f64::min, 1), f(f64::max, 1));
    let mut cao = y / 10.0;
    for _ in 0..SO_LAN_THU {
        let (rong, le) = (rong0 * cao / cao0, 0.1 * cao);
        let mut buoc = cao / 4.0;
        let so_vi_tri = ((max_x - min_x) / buoc).max(1.0) * ((max_y - min_y) / buoc).max(1.0);
        if so_vi_tri > TOI_DA_VI_TRI {
            buoc *= (so_vi_tri / TOI_DA_VI_TRI).sqrt();
        }
        let mut yb = max_y - 1.5 * le - cao;
        while yb >= min_y + 1.5 * le - 1e-9 {
            let mut x = min_x + 1.5 * le;
            while x + rong <= max_x - 1.5 * le + 1e-9 {
                if trong_thit(x - le, yb - le, x + rong + le, yb + cao + le, ngoai, &canh_ngoai, &canh_lo) {
                    return Some(ChoFname { x, y: yb, cao, ti_le: cao / cao0 });
                }
                x += buoc;
            }
            yb -= buoc;
        }
        cao /= 2.0;
    }
    None
}

// ---------- So F-name ----------

/// ThongTinTamParser.ChuanHoa: giải \U+XXXX, bỏ dấu tiếng Việt, viết hoa.
pub fn chuan_hoa(s: &str) -> String {
    use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};
    let rx = regex::Regex::new(r"\\U\+([0-9A-Fa-f]{4})").unwrap();
    let s = rx.replace_all(s, |c: &regex::Captures| u32::from_str_radix(&c[1], 16).ok().and_then(char::from_u32).map(String::from).unwrap_or_default());
    let bo: String = s.nfd().filter(|c| !is_combining_mark(*c)).map(|c| if c == 'đ' { 'd' } else if c == 'Đ' { 'D' } else { c }).collect();
    bo.nfc().collect::<String>().to_uppercase()
}

/// PhanTichKhung.SoDongFname: so các dòng F-name (không kể thứ tự, %%d = °). Khớp → None.
pub fn so_dong_fname(mong_doi: &[String], thuc_te: &[String]) -> Option<String> {
    let chuan = |x: &String| chuan_hoa(&x.replace("%%d", "°").replace("%%D", "°")).trim().to_string();
    let can: Vec<String> = mong_doi.iter().map(chuan).filter(|x| !x.is_empty()).collect();
    let mut thieu = can.clone();
    let mut thua = Vec::new();
    for x in thuc_te.iter().map(chuan).filter(|x| !x.is_empty()) {
        match thieu.iter().position(|t| *t == x) {
            Some(i) => {
                thieu.remove(i);
            }
            None => thua.push(x),
        }
    }
    if thieu.is_empty() && thua.is_empty() {
        return None;
    }
    let mut p = Vec::new();
    if !thieu.is_empty() {
        p.push(format!("thiếu \"{}\"", thieu.join("\", \"")));
    }
    if !thua.is_empty() {
        p.push(format!("thừa \"{}\"", thua.join("\", \"")));
    }
    Some(p.join(", ") + ".")
}

// ---------- Dựng file A ----------

/// ChuFileA.DoiSangTxt: chữ kiểu mặc định (Standard / Text hoặc font Gothic) chỉ có ASCII → TXTEXP bằng txt.shx.
pub fn doi_sang_txt(ten_kieu: &str, file_font: &str, noi_dung: &str) -> bool {
    if noi_dung.is_empty() || noi_dung.chars().any(|c| c as u32 > 0x7E) || noi_dung.to_lowercase().contains("\\f") {
        return false;
    }
    ten_kieu.eq_ignore_ascii_case("Standard") || ten_kieu.eq_ignore_ascii_case("Text") || file_font.to_lowercase().contains("gothic")
}

fn hop_le(k: &EntityKind) -> bool {
    matches!(
        k,
        EntityKind::Line(_)
            | EntityKind::Arc(_)
            | EntityKind::Circle(_)
            | EntityKind::Ellipse(_)
            | EntityKind::Spline(_)
            | EntityKind::LwPolyline(_)
            | EntityKind::Polyline3d(_)
            | EntityKind::Text(_)
            | EntityKind::MText(_)
            | EntityKind::Point(_)
    )
}

fn ten_loai(e: &Entity) -> String {
    match &e.kind {
        EntityKind::Insert(_) => "Block (INSERT)".into(),
        k => k.dxf_name().to_string(),
    }
}

/// TXTEXP: nét của chữ (SHX = nét, TrueType = viền glyph) thành dãy LINE.
pub fn net_chu(d: &Drawing, e: &Entity) -> Vec<(Vec2, Vec2)> {
    let ts = d.text_style(match &e.kind {
        EntityKind::Text(t) => &t.style,
        EntityKind::MText(t) => &t.style,
        _ => return Vec::new(),
    });
    let ts = ts.cloned().unwrap_or_default();
    let noi = match &e.kind {
        EntityKind::Text(t) => t.value.clone(),
        EntityKind::MText(t) => t.contents.clone(),
        _ => String::new(),
    };
    let font = if doi_sang_txt(&ts.name, &ts.font, &noi) {
        cadcraft_fonts::TextFont::resolve_style("txt.shx", "", false)
    } else {
        cadcraft_render::style_font(&ts)
    };
    let duong: Vec<Vec<Vec2>> = match &e.kind {
        EntityKind::Text(t) => {
            let (h, v) = cadcraft_render::text_align(t.halign, t.valign);
            let p = cadcraft_fonts::TextParams {
                insert: t.insert.xy(),
                align_pt: t.align_pt.map(|p| p.xy()),
                height: t.height,
                rotation: t.rotation,
                width_factor: t.width_factor,
                oblique: t.oblique,
                h,
                v,
                backwards: ts.backwards,
                upside_down: ts.upside_down,
            };
            cadcraft_fonts::place(&font, &t.value, &p).0.outlines()
        }
        EntityKind::MText(t) => {
            let p = cadcraft_fonts::MTextParams {
                insert: t.insert.xy(),
                height: t.height,
                width: t.width,
                attach: t.attach,
                rotation: t.rotation,
                line_spacing: t.line_spacing,
                line_spacing_exact: t.line_spacing_exact,
                font,
                width_factor: ts.width_factor,
                oblique: ts.oblique,
                columns: None,
            };
            cadcraft_fonts::layout_mtext_with(&t.contents, &p).strokes
        }
        _ => Vec::new(),
    };
    duong.iter().flat_map(|s| s.windows(2).map(|w| (w[0], w[1]))).filter(|(a, b)| (a.x - b.x).abs() + (a.y - b.y).abs() > 1e-9).collect()
}

/// MTEXT → TEXT mỗi dòng (Explode của CAD). F-name: làm phẳng trước để mỗi dòng đúng 1 TEXT, không tự xuống dòng.
/// shortcut: vị trí dòng tính theo khoảng cách dòng mặc định (5/3 × cao chữ × hệ số) và điểm chèn trái-trên;
/// MTEXT căn giữa / phải hoặc xoay lệch vị trí vài mm — chỉ ảnh hưởng chỗ chữ, không ảnh hưởng nội dung.
fn tach_mtext(t: &cadcraft_doc::MText, la_fname: bool) -> Vec<Text> {
    let noi = if la_fname { crate::csv_khung::mtext_phang(&t.contents) } else { t.contents.clone() };
    let dong = crate::csv_khung::tach_dong(&noi, true);
    let buoc = t.height * 5.0 / 3.0 * if t.line_spacing > 0.0 { t.line_spacing } else { 1.0 };
    let (cos, sin) = (t.rotation.cos(), t.rotation.sin());
    dong.into_iter()
        .enumerate()
        .filter(|(_, s)| !s.is_empty())
        .map(|(i, s)| {
            let dy = -(t.height + buoc * i as f64);
            Text {
                insert: Vec3::new(t.insert.x - dy * sin, t.insert.y + dy * cos, t.insert.z),
                align_pt: None,
                height: t.height,
                value: s,
                rotation: t.rotation,
                width_factor: 1.0,
                oblique: 0.0,
                style: t.style.clone(),
                halign: Default::default(),
                valign: Default::default(),
            }
        })
        .collect()
}

/// LWPOLYLINE → LINE + ARC (Explode).
fn tach_polyline(p: &cadcraft_doc::LwPolyline) -> Vec<EntityKind> {
    let n = p.vertices.len();
    let so = if p.closed { n } else { n.saturating_sub(1) };
    let mut ra = Vec::new();
    for i in 0..so {
        let (a, b) = (&p.vertices[i], &p.vertices[(i + 1) % n]);
        let (pa, pb) = (Vec3::new(a.p.x, a.p.y, p.elevation), Vec3::new(b.p.x, b.p.y, p.elevation));
        if a.bulge.abs() < 1e-9 {
            if pa != pb {
                ra.push(EntityKind::Line(Line { a: pa, b: pb }));
            }
            continue;
        }
        let (dx, dy) = (b.p.x - a.p.x, b.p.y - a.p.y);
        let dd = (dx * dx + dy * dy).sqrt();
        if dd < 1e-12 {
            continue;
        }
        let h = dd * (1.0 - a.bulge * a.bulge) / (4.0 * a.bulge);
        let (cx, cy) = ((a.p.x + b.p.x) / 2.0 - dy / dd * h, (a.p.y + b.p.y) / 2.0 + dx / dd * h);
        let r = ((a.p.x - cx).powi(2) + (a.p.y - cy).powi(2)).sqrt();
        let (ga, gb) = ((a.p.y - cy).atan2(a.p.x - cx), (b.p.y - cy).atan2(b.p.x - cx));
        // bulge âm = cung đi theo chiều kim đồng hồ: ARC luôn ngược chiều, đổi đầu
        let (start, end) = if a.bulge > 0.0 { (ga, gb) } else { (gb, ga) };
        ra.push(EntityKind::Arc(Arc { center: Vec3::new(cx, cy, p.elevation), radius: r, start, end }));
    }
    ra
}

fn chung(lop: &str, linetype: &str) -> Common {
    Common { layer: lop.to_string(), color: Color::ByLayer, linetype: linetype.to_string(), lineweight: Lineweight::ByLayer, ..Default::default() }
}

/// Dựng file A. Lỗi theo tấm (đối tượng không hợp lệ, F-name sai) → Err, không có bản vẽ.
pub fn tao(d: &Drawing, ds: &[TamFileA]) -> Result<Drawing, Vec<String>> {
    let mut loi = Vec::new();
    let mut a = Drawing::new_metric();
    // layer, kiểu nét, kiểu chữ của bản vẽ S (F-name giữ kiểu chữ; đường bẻ giữ kiểu nét)
    for l in d.layers.iter().filter(|l| trong_ds(&l.name, &LOP_GIU)) {
        match a.layers.iter_mut().find(|x| x.name.eq_ignore_ascii_case(&l.name)) {
            Some(x) => *x = l.clone(),
            None => a.layers.push(l.clone()),
        }
    }
    for lt in d.linetypes.iter() {
        if a.linetypes.by_name(&lt.name).is_none() {
            a.linetypes.push(lt.clone());
        }
    }
    for ts in d.text_styles.iter() {
        if a.text_styles.by_name(&ts.name).is_none() {
            a.text_styles.push(ts.clone());
        }
    }
    if let Some(v) = d.header.get("LTSCALE") {
        a.header.set("LTSCALE", v.clone()); // nét đứt (đường bẻ) hiện giống bản vẽ S
    }

    let mut da: HashSet<u64> = HashSet::new();
    let mut chu_fname: HashMap<usize, Vec<String>> = HashMap::new();
    let mut moi: Vec<(Common, EntityKind)> = Vec::new();
    for (ti, t) in ds.iter().enumerate() {
        let (x0, y0, x1, y1) = t.khung;
        for e in d.model.iter() {
            if e.handle.0 == t.handle_khung || !e.common.visible || !trong_ds(&e.common.layer, &LOP_GIU) || da.contains(&e.handle.0) {
                continue;
            }
            let b = hop(d, e);
            if !b.min.x.is_finite() || b.min.x < x0 - EPS || b.max.x > x1 + EPS || b.min.y < y0 - EPS || b.max.y > y1 + EPS {
                continue;
            }
            if !hop_le(&e.kind) {
                loi.push(format!("{}: {} không được tạo trên layer {}. File A chỉ nhận nét và chữ, explode hoặc chuyển layer.", t.ten, ten_loai(e), e.common.layer));
                continue;
            }
            da.insert(e.handle.0);
            let lop = e.common.layer.as_str();
            let la_fname = lop.eq_ignore_ascii_case(LOP_FNAME);
            // mọi đối tượng về ByLayer; đường bẻ (LINE 0-KAKOU nét DASHED*) giữ nguyên kiểu nét
            let lt = if matches!(e.kind, EntityKind::Line(_)) && lop.eq_ignore_ascii_case("0-KAKOU") && e.common.linetype.to_uppercase().starts_with("DASHED") {
                e.common.linetype.clone()
            } else {
                "ByLayer".to_string()
            };
            match &e.kind {
                // chữ khắc / chữ slit phải thành nét mới cắt được
                EntityKind::Text(_) | EntityKind::MText(_) if trong_ds(lop, &LOP_TACH_CHU) => {
                    let n = net_chu(d, e);
                    if n.is_empty() {
                        loi.push(format!("{}: TXTEXP không tạo ra nét cho chữ trên {lop}.", t.ten));
                    }
                    for (p, q) in n {
                        moi.push((chung(lop, "ByLayer"), EntityKind::Line(Line { a: Vec3::new(p.x, p.y, 0.0), b: Vec3::new(q.x, q.y, 0.0) })));
                    }
                }
                EntityKind::Text(tx) => {
                    let mut tx = tx.clone();
                    if la_fname {
                        tx.insert = t.bien_doi(tx.insert);
                        tx.align_pt = tx.align_pt.map(|p| t.bien_doi(p));
                        tx.height *= t.ti_le;
                        chu_fname.entry(ti).or_default().push(tx.value.clone());
                    }
                    moi.push((chung(lop, &lt), EntityKind::Text(tx)));
                }
                EntityKind::MText(mt) => {
                    for mut tx in tach_mtext(mt, la_fname) {
                        if la_fname {
                            tx.insert = t.bien_doi(tx.insert);
                            tx.height *= t.ti_le;
                            chu_fname.entry(ti).or_default().push(tx.value.clone());
                        }
                        moi.push((chung(lop, &lt), EntityKind::Text(tx)));
                    }
                }
                EntityKind::LwPolyline(p) => moi.extend(tach_polyline(p).into_iter().map(|k| (chung(lop, &lt), k))),
                EntityKind::Polyline3d(p) => {
                    let mut ds: Vec<Vec3> = p.points.clone();
                    if p.closed && !ds.is_empty() {
                        ds.push(ds[0]);
                    }
                    for w in ds.windows(2).filter(|w| w[0] != w[1]) {
                        moi.push((chung(lop, &lt), EntityKind::Line(Line { a: w[0], b: w[1] })));
                    }
                }
                k => moi.push((chung(lop, &lt), k.clone())),
            }
        }
    }
    for (ti, t) in ds.iter().enumerate() {
        if let Some(sai) = so_dong_fname(&t.dong_fname, chu_fname.get(&ti).map_or(&[][..], |v| &v[..])) {
            loi.push(format!("{}: F-name trong file A sai: {sai}", t.ten));
        }
    }
    if moi.is_empty() {
        loi.push("Không có đối tượng nào để chép.".into());
    }
    if !loi.is_empty() {
        return Err(loi);
    }
    for (c, k) in moi {
        let _ = a.add(&Space::Model, c, k);
    }
    Ok(a)
}

/// Ghi file A ra DXF (ASCII, phiên bản mặc định của CadCraft: 2018).
pub fn ghi(a: &Drawing, f: &std::path::Path) -> Result<(), String> {
    let b = cadcraft_io::write(a, f).map_err(|e| e.to_string())?;
    let tam = f.with_extension("dxf.tmp");
    std::fs::write(&tam, b).and_then(|_| std::fs::rename(&tam, f)).map_err(|e| format!("{}: {e}", f.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tim_cho_trong_thit() {
        // tấm 200×100, lỗ vuông ở góc trên-trái: cụm F-name 40×20 (Y=100 → cao 10) phải tránh lỗ
        let ngoai = vec![(0.0, 0.0), (200.0, 0.0), (200.0, 100.0), (0.0, 100.0)];
        let lo = vec![vec![(5.0, 70.0), (60.0, 70.0), (60.0, 95.0), (5.0, 95.0)]];
        let c = tim_cho(&ngoai, &lo, 40.0, 20.0, 100.0).unwrap();
        assert_eq!(c.cao, 10.0);
        assert_eq!(c.ti_le, 0.5);
        assert!(c.x > 60.0 || c.y + c.cao < 70.0, "{c:?}");
        // 5 lần thu nhỏ còn cao 0.625 → rộng 1250 > tấm 200: không có chỗ
        assert!(tim_cho(&ngoai, &[], 40000.0, 20.0, 100.0).is_none());
    }

    #[test]
    fn so_fname_va_font() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(so_dong_fname(&s(&["N=A-1", "V=6-1.2(90%%d)"]), &s(&["V=6-1.2(90°)", "N=A-1"])), None);
        assert_eq!(so_dong_fname(&s(&["N=A-1", "Q=2"]), &s(&["N=A-1", "Q=3"])).unwrap(), "thiếu \"Q=2\", thừa \"Q=3\".");
        assert!(doi_sang_txt("Standard", "txt.shx", "ABC-12"));
        assert!(!doi_sang_txt("Standard", "txt.shx", "曲げ"));
        assert!(doi_sang_txt("X", "MS PGothic.ttf", "12"));
        assert!(!doi_sang_txt("ROMANS", "romans.shx", "12"));
    }

    #[test]
    fn polyline_thanh_line_arc() {
        use cadcraft_doc::geom::PolyVertex;
        let v = |x, y, b| PolyVertex { p: Vec2::new(x, y), bulge: b, ..Default::default() };
        let p = cadcraft_doc::LwPolyline { vertices: vec![v(0.0, 0.0, 0.0), v(10.0, 0.0, 1.0), v(10.0, 10.0, 0.0)], closed: false, const_width: 0.0, elevation: 0.0, plinegen: false };
        let k = tach_polyline(&p);
        assert_eq!(k.len(), 2);
        let EntityKind::Arc(a) = &k[1] else { panic!() };
        assert!((a.radius - 5.0).abs() < 1e-9 && (a.center.y - 5.0).abs() < 1e-9);
    }
}
