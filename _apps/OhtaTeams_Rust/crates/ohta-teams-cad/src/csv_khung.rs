//! Port 1:1 phần quét khung của CSVTOOL (07_CSV): `QuetKhungCad` (đọc bản vẽ — ở đây qua CadCraft),
//! `PhanTichKhung.DocFnameDim` / `Rtos` / `ExportA2b` và `ThongTinTamParser` (bóc MTEXT).
//! Kết quả N, M, T, Q, X, Y phải giống bản C# (so golden với data\<đơn>-data.csv).

use cadcraft_doc::{entity_bounds, DimKind, Drawing, EntityKind};

pub const LOP_FNAME: &str = "2-F-NAME";
pub const LOP_KHUNG_MAC_DINH: &str = "Khung_IN";
pub const LOP_DIM_MAC_DINH: &str = "1-XY";
const EPS: f64 = 1e-6;

#[derive(Debug, Clone)]
pub struct TextTho {
    pub lop: String,
    pub noi_dung: String,
    pub la_mtext: bool,
}

#[derive(Debug, Clone)]
pub struct DimTho {
    pub lop: String,
    pub co70: i32,
    pub do_dai: f64,
    pub dimdec: i32,
    pub dx: f64,
    pub dy: f64,
}

#[derive(Debug, Clone, Default)]
pub struct KhungTho {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub handle: u64,
    pub text: Vec<TextTho>,
    pub dim: Vec<DimTho>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TamXuat {
    pub n: String,
    pub m: String,
    pub t: String,
    pub q: String,
    pub x: String,
    pub y: String,
    pub diem_x: f64,
    pub diem_y: f64,
    pub handle_khung: u64,
}

fn cung_lop(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

// ---------- Đọc bản vẽ (QuetKhungCad) ----------

fn dinh_khung(k: &EntityKind) -> Option<(Vec<(f64, f64)>, bool)> {
    match k {
        EntityKind::LwPolyline(p) => Some((p.vertices.iter().map(|v| (v.p.x, v.p.y)).collect(), p.closed)),
        EntityKind::Polyline3d(p) => Some((p.points.iter().map(|v| (v.x, v.y)).collect(), p.closed)),
        _ => None,
    }
}

/// TatCaKhung: polyline trên lớp khung, ≥ 4 đỉnh, kín hoặc đỉnh đầu ≈ đỉnh cuối.
pub fn tat_ca_khung(d: &Drawing, lop_khung: &str) -> Vec<u64> {
    d.model
        .iter()
        .filter(|e| cung_lop(&e.common.layer, lop_khung))
        .filter_map(|e| {
            let (dinh, kin) = dinh_khung(&e.kind)?;
            let dong = dinh.len() >= 4 && {
                let (a, b) = (dinh[0], dinh[dinh.len() - 1]);
                kin || ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt() < 0.1
            };
            dong.then_some(e.handle.0)
        })
        .collect()
}

/// DIMDEC thực của dim: override trên dim → kiểu dim → 4 (mặc định AutoCAD).
fn dimdec(d: &Drawing, dim: &cadcraft_doc::Dimension) -> i32 {
    if let Some(v) = dim.overrides.get("decimals").and_then(|v| v.as_i64()) {
        return v as i32;
    }
    d.dim_style(&dim.style).map(|s| s.decimals as i32).unwrap_or(4)
}

/// DoDaiDim: số đo -1 (bản vẽ chưa regen) hoặc thiếu nhóm 42 (DXF do ve.py ghi → đọc ra 0) → dim thẳng tự tính từ 2 điểm gốc.
fn do_dai_dim(dim: &cadcraft_doc::Dimension) -> f64 {
    let m = dim.measurement;
    if m > 0.0 {
        return m;
    }
    let (vx, vy) = (dim.p14.x - dim.p13.x, dim.p14.y - dim.p13.y);
    match dim.kind {
        DimKind::Linear { rotation } => (vx * rotation.cos() + vy * rotation.sin()).abs(),
        DimKind::Aligned => (vx * vx + vy * vy).sqrt(),
        _ => m,
    }
}

/// Hộp bao như GeometricExtents của CAD. Chữ đo bằng font thật (entity_bounds của doc chỉ ước lượng bề rộng);
/// dim = hợp các đối tượng trong khối *D của nó (entity_bounds của dim cộng thêm lề, làm dim "lọt" ra ngoài khung).
pub(crate) fn hop(d: &Drawing, e: &cadcraft_doc::Entity) -> cadcraft_doc::geom::Bounds2 {
    match &e.kind {
        EntityKind::Text(t) => cadcraft_render::place_text_entity(d, t, &t.value).1,
        EntityKind::MText(t) => cadcraft_render::layout_mtext_entity(d, t).bounds,
        EntityKind::Dimension(dim) => {
            let Some(bl) = dim.block.as_ref().and_then(|n| d.blocks.get(n)) else { return entity_bounds(d, e, 0) };
            let mut b = cadcraft_doc::geom::Bounds2::EMPTY;
            for x in bl.entities.iter() {
                let h = hop(d, x);
                if h.min.x.is_finite() && h.max.x.is_finite() {
                    b = cadcraft_doc::geom::Bounds2::from_points([b.min, b.max, h.min, h.max].into_iter().filter(|p| p.x.is_finite()));
                }
            }
            let o = cadcraft_doc::geom::Vec2::new(dim.insertion_point.x, dim.insertion_point.y);
            if b.min.x.is_finite() {
                cadcraft_doc::geom::Bounds2::new(b.min + o, b.max + o)
            } else {
                entity_bounds(d, e, 0)
            }
        }
        _ => entity_bounds(d, e, 1),
    }
}

/// Quet: mỗi khung + mọi TEXT/MTEXT/DIMENSION nằm trọn trong hộp khung; kèm $DIMZIN của bản vẽ.
pub fn quet(d: &Drawing, khung: &[u64]) -> (Vec<KhungTho>, i32) {
    let dimzin = d.header.i64("DIMZIN", 8) as i32;
    let mut doi_tuong: Vec<((f64, f64, f64, f64), Result<TextTho, DimTho>)> = Vec::new();
    for e in d.model.iter() {
        let du = match &e.kind {
            EntityKind::MText(t) => Ok(TextTho { lop: e.common.layer.clone(), noi_dung: t.contents.clone(), la_mtext: true }),
            EntityKind::Text(t) => Ok(TextTho { lop: e.common.layer.clone(), noi_dung: t.value.clone(), la_mtext: false }),
            EntityKind::Dimension(dim) => {
                let co70 = match dim.kind {
                    DimKind::Linear { .. } => 32,
                    DimKind::Diameter => 3,
                    DimKind::Aligned => 33,
                    _ => 0,
                };
                let la_aligned = matches!(dim.kind, DimKind::Aligned);
                Err(DimTho {
                    lop: e.common.layer.clone(),
                    co70,
                    do_dai: do_dai_dim(dim),
                    dimdec: dimdec(d, dim),
                    dx: if la_aligned { dim.p14.x - dim.p13.x } else { 0.0 },
                    dy: if la_aligned { dim.p14.y - dim.p13.y } else { 0.0 },
                })
            }
            _ => continue,
        };
        // hộp chữ đo bằng font thật như GeometricExtents của CAD; entity_bounds của doc chỉ ước lượng bề rộng chữ
        let b = hop(d, e);
        if !b.min.x.is_finite() || !b.max.x.is_finite() {
            continue;
        }
        doi_tuong.push(((b.min.x, b.min.y, b.max.x, b.max.y), du));
    }
    let mut ra = Vec::new();
    for e in d.model.iter().filter(|e| khung.contains(&e.handle.0)) {
        let Some((dinh, _)) = dinh_khung(&e.kind) else { continue };
        if dinh.is_empty() {
            continue;
        }
        let f = |g: fn(f64, f64) -> f64, i: usize| dinh.iter().map(|p| if i == 0 { p.0 } else { p.1 }).reduce(g).unwrap();
        let mut k = KhungTho {
            min_x: f(f64::min, 0),
            max_x: f(f64::max, 0),
            min_y: f(f64::min, 1),
            max_y: f(f64::max, 1),
            handle: e.handle.0,
            ..Default::default()
        };
        for ((x0, y0, x1, y1), du) in &doi_tuong {
            if *x0 < k.min_x - EPS || *x1 > k.max_x + EPS || *y0 < k.min_y - EPS || *y1 > k.max_y + EPS {
                continue;
            }
            match du {
                Ok(t) => k.text.push(t.clone()),
                Err(dm) => k.dim.push(dm.clone()),
            }
        }
        ra.push(k);
    }
    (ra, dimzin)
}

// ---------- Bóc MTEXT (ThongTinTamParser) ----------

/// MtextPhang: bỏ mã định dạng giữa dòng và ngoặc nhóm, chỉ giữ font đầu tiên cho cả khối.
pub fn mtext_phang(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut sb = String::new();
    let mut font: Option<String> = None;
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch == '{' || ch == '}' {
            i += 1;
            continue;
        }
        if ch != '\\' || i + 1 >= c.len() {
            sb.push(ch);
            i += 1;
            continue;
        }
        let n = c[i + 1];
        if n == 'P' {
            sb.push_str("\\P");
            i += 1;
        } else if n == '\\' || n == '{' || n == '}' {
            sb.push('\\');
            sb.push(n);
            i += 1;
        } else if n == '~' {
            sb.push(' ');
            i += 1;
        } else if n == 'U' || n == 'u' {
            sb.push(ch);
        } else if "LlOoKkNn".contains(n) {
            i += 1;
        } else {
            match c[i..].iter().position(|&x| x == ';') {
                None => {
                    i += 1;
                }
                Some(p) => {
                    let ket = i + p;
                    let ma: String = c[i..=ket].iter().collect();
                    if n == 'S' {
                        let m: Vec<char> = ma.chars().collect();
                        sb.push_str(&m[2..m.len() - 1].iter().collect::<String>().replace(['^', '#'], "/"));
                    } else if (n == 'f' || n == 'F') && font.is_none() {
                        font = Some(ma);
                    }
                    i = ket;
                }
            }
        }
        i += 1;
    }
    match font {
        None => sb,
        Some(f) => format!("{{{f}{sb}}}"),
    }
}

/// BoBocMtext: \P → xuống dòng, bỏ khối "{\...;" đầu và "}" cuối.
pub fn bo_boc_mtext(txt: &str) -> String {
    let mut t = txt.replace("\\P", "\n");
    if t.chars().count() > 2 && t.starts_with("{\\") {
        if let Some(c) = t.find(';') {
            t = t[c + 1..].to_string();
        }
        if t.ends_with('}') {
            t.pop();
        }
    }
    t
}

/// TachDong: nội dung thô của 1 TEXT/MTEXT → các dòng đã trim (' ', '\r').
pub fn tach_dong(noi_dung: &str, la_mtext: bool) -> Vec<String> {
    let txt = if la_mtext { bo_boc_mtext(&mtext_phang(noi_dung)) } else { noi_dung.to_string() };
    txt.replace("\\P", "\n").split('\n').map(|p| p.trim_matches([' ', '\r']).to_string()).collect()
}

// ---------- PhanTichKhung ----------

pub fn co_fname(k: &KhungTho) -> bool {
    k.text.iter().any(|t| cung_lop(&t.lop, LOP_FNAME))
}

pub fn so_dong_n(k: &KhungTho) -> usize {
    k.text
        .iter()
        .filter(|t| cung_lop(&t.lop, LOP_FNAME))
        .map(|t| {
            if t.la_mtext {
                tach_dong(&t.noi_dung, true).iter().filter(|d| d.starts_with("N=")).count()
            } else {
                usize::from(t.noi_dung.starts_with("N="))
            }
        })
        .sum()
}

/// DongFname: mọi dòng F-name của khung (MTEXT tách theo dòng, đã bỏ mã định dạng).
pub fn dong_fname(k: &KhungTho) -> Vec<String> {
    k.text
        .iter()
        .filter(|t| cung_lop(&t.lop, LOP_FNAME))
        .flat_map(|t| if t.la_mtext { tach_dong(&t.noi_dung, true) } else { vec![t.noi_dung.clone()] })
        .collect()
}

pub fn la_khung_chu_thich(k: &KhungTho) -> bool {
    so_dong_n(k) >= 2
}

/// Rtos mode 2: soLe chữ số, làm tròn ra xa 0; DIMZIN bit 8 bỏ 0 cuối, bit 4 bỏ 0 đầu.
pub fn rtos(v: f64, so_le: i32, dimzin: i32) -> String {
    let so_le = so_le.max(0);
    let p = 10f64.powi(so_le);
    // Math.Round(v, n, AwayFromZero) của .NET: nhân, làm tròn nửa ra xa 0, chia
    let r = (v * p).round() / p;
    let mut s = format!("{r:.prec$}", prec = so_le as usize);
    if s == "-0" || s.starts_with("-0.") && s[1..].chars().all(|c| c == '0' || c == '.') {
        s = s[1..].to_string();
    }
    if dimzin & 8 != 0 && s.contains('.') {
        s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    if dimzin & 4 != 0 {
        if s.starts_with("0.") {
            s = s[1..].to_string();
        } else if s.starts_with("-0.") {
            s = format!("-{}", &s[2..]);
        }
    }
    s
}

/// export-string-a2b: chuỗi giữa lần gặp đầu của a và lần gặp b kế tiếp (tìm b từ sau ký tự đầu của a).
pub fn export_a2b(s: &str, a: &str, b: &str) -> Option<String> {
    let i = if a.is_empty() { 0 } else { s.find(a)? };
    let bat_dau = i + a.len();
    let tu = (i + s[i..].chars().next().map_or(0, char::len_utf8)).min(s.len());
    match s[tu..].find(b).map(|j| j + tu) {
        Some(j) if j >= bat_dau => Some(s[bat_dau..j].to_string()),
        _ => Some(if bat_dau <= s.len() { s[bat_dau..].to_string() } else { String::new() }),
    }
}

fn atof(s: &str) -> f64 {
    s.parse::<f64>().ok().or_else(|| s.starts_with('.').then(|| format!("0{s}").parse().ok()).flatten()).unwrap_or(0.0)
}

pub const LOI_KHONG_FNAME: &str = "Không tìm thấy F-name.";
const LOI_ALIGNED_XIEN: &str = "2 dim Aligned không theo phương X và Y (cần 1 dim ngang, 1 dim đứng).";
const LOI_SO_DIM: &str = "Sai số dim tổng (cần 2 dim, hoặc 1 dim phi).";

/// DocFnameDim: F-name (N, M, T, Q) + dim tổng (X ≥ Y) của khung.
pub fn doc_fname_dim(k: &KhungTho, lop_dim: &str, dimzin: i32) -> Result<TamXuat, String> {
    let fn_mtext: Vec<&TextTho> = k.text.iter().filter(|t| cung_lop(&t.lop, LOP_FNAME) && t.la_mtext).collect();
    let fn_text: Vec<&TextTho> = k.text.iter().filter(|t| cung_lop(&t.lop, LOP_FNAME) && !t.la_mtext).collect();
    if !fn_mtext.is_empty() && !fn_text.is_empty() {
        return Err("F-name trộn TEXT và MTEXT. Chỉ giữ 1 kiểu.".into());
    }
    let (mut n, mut m, mut t, mut q) = (None, None, None, None);
    if !fn_mtext.is_empty() {
        if fn_mtext.len() > 1 {
            return Err("Khung có nhiều hơn 1 F-name.".into());
        }
        let mut c = bo_boc_mtext(&mtext_phang(&fn_mtext[0].noi_dung));
        if !["N=", "M=", "Q=", "T=", "Z="].iter().any(|x| c.contains(x)) {
            return Err(LOI_KHONG_FNAME.into());
        }
        if c.contains('\r') {
            c = c.replace('\r', ",").replace('\n', "").replace("\\P", "");
        } else if c.contains('\n') {
            c = c.replace('\n', ",").replace("\\P", "");
        } else if c.contains("\\P") {
            c = c.replace("\\P", ",");
        }
        if !["N=", "M=", "Q=", "T="].iter().any(|x| c.contains(x)) {
            return Err("F-name không có N, M, T, Q.".into());
        }
        n = export_a2b(&c, "N=", ",");
        m = export_a2b(&c, "M=", ",");
        t = export_a2b(&c, "T=", ",");
        q = export_a2b(&c, "Q=", ",");
    } else if fn_text.len() >= 4 {
        for x in &fn_text {
            let s = x.noi_dung.as_str();
            // vl-string-left-trim cắt theo tập ký tự
            let cat = |c1: char| s.trim_start_matches([c1, '=']).to_string();
            if s.starts_with("N=") {
                n = Some(cat('N'));
            }
            if s.starts_with("M=") {
                m = Some(cat('M'));
            }
            if s.starts_with("T=") {
                t = Some(cat('T'));
            }
            if s.starts_with("Q=") {
                q = Some(cat('Q'));
            }
        }
    }
    let (Some(n), Some(m), Some(t), Some(q)) = (n, m, t, q) else {
        return Err(LOI_KHONG_FNAME.into());
    };
    if n.is_empty() || m.is_empty() || t.is_empty() || q.is_empty() {
        return Err("F-name có trường bị trống.".into());
    }

    let mut thang: Vec<&DimTho> = k.dim.iter().filter(|d| cung_lop(&d.lop, lop_dim) && (d.co70 == 32 || d.co70 == 160)).collect();
    let la_phi = |d: &&DimTho| cung_lop(&d.lop, lop_dim) && matches!(d.co70, 163 | 35 | 3);
    if thang.is_empty() {
        let canh: Vec<&DimTho> = k.dim.iter().filter(|d| cung_lop(&d.lop, lop_dim) && (d.co70 == 33 || d.co70 == 161)).collect();
        let ngang = |d: &&DimTho| d.dy.abs() <= 0.002 * d.dx.abs();
        let dung = |d: &&DimTho| d.dx.abs() <= 0.002 * d.dy.abs();
        if canh.len() == 2 && canh.iter().any(ngang) && canh.iter().any(dung) {
            thang = canh;
        } else if canh.len() == 2 && !k.dim.iter().any(|d| la_phi(&d)) {
            return Err(LOI_ALIGNED_XIEN.into());
        }
    }
    let (gx, gy) = if !thang.is_empty() {
        if thang.len() != 2 {
            return Err(LOI_SO_DIM.into());
        }
        let g1 = rtos(thang[0].do_dai, thang[0].dimdec, dimzin);
        let g2 = rtos(thang[1].do_dai, thang[1].dimdec, dimzin);
        if atof(&g1) >= atof(&g2) {
            (g1, g2)
        } else {
            (g2, g1)
        }
    } else {
        let phi: Vec<&DimTho> = k.dim.iter().filter(|d| la_phi(d)).collect();
        if phi.is_empty() {
            return Err("Không tìm thấy dim tổng.".into());
        }
        if phi.len() > 1 {
            return Err(LOI_SO_DIM.into());
        }
        let g = rtos(phi[0].do_dai, phi[0].dimdec, dimzin);
        (g.clone(), g)
    };
    Ok(TamXuat { n, m, t, q, x: gx, y: gy, diem_x: k.min_x, diem_y: k.max_y, handle_khung: k.handle })
}

/// Mã đơn: tên file bỏ đuôi và đúng 1 hậu tố -a / -s (MaDon.TuTenFile).
pub fn ma_don(ten_file: &str) -> String {
    let s = std::path::Path::new(ten_file).file_stem().and_then(|x| x.to_str()).unwrap_or("").to_string();
    let l = s.to_lowercase();
    if l.ends_with("-a") || l.ends_with("-s") {
        s[..s.len() - 2].to_string()
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rtos_nhu_lisp() {
        assert_eq!(rtos(2260.0, 0, 8), "2260");
        assert_eq!(rtos(700.5, 1, 8), "700.5");
        assert_eq!(rtos(700.0, 2, 8), "700");
        assert_eq!(rtos(700.0, 2, 0), "700.00");
        assert_eq!(rtos(0.25, 1, 0), "0.3");
        assert_eq!(rtos(0.5, 2, 12), ".5");
    }

    #[test]
    fn mtext_va_a2b() {
        let c = bo_boc_mtext(&mtext_phang("{\\fMS PGothic|b0;N=1-1\\PM=SUS30}{\\fArial;4 No.1\\PT=1.5\\PQ=2}"));
        assert_eq!(c, "N=1-1\nM=SUS304 No.1\nT=1.5\nQ=2");
        let c = c.replace('\n', ",");
        assert_eq!(export_a2b(&c, "M=", ",").as_deref(), Some("SUS304 No.1"));
        assert_eq!(export_a2b(&c, "Q=", ",").as_deref(), Some("2"));
        assert_eq!(tach_dong("{\\fx;N=A\\PQ=1}", true), vec!["N=A", "Q=1"]);
    }

    #[test]
    fn fname_text_va_dim() {
        let tx = |s: &str| TextTho { lop: "2-F-NAME".into(), noi_dung: s.into(), la_mtext: false };
        let dm = |l: f64| DimTho { lop: "1-xy".into(), co70: 32, do_dai: l, dimdec: 1, dx: 0.0, dy: 0.0 };
        let k = KhungTho { text: vec![tx("N=NN-1"), tx("M=SPHC"), tx("T=2.3"), tx("Q=10")], dim: vec![dm(700.0), dm(2260.04)], ..Default::default() };
        let t = doc_fname_dim(&k, LOP_DIM_MAC_DINH, 8).unwrap();
        assert_eq!((t.n.as_str(), t.x.as_str(), t.y.as_str()), ("-1", "2260", "700")); // cắt theo tập ký tự như lisp
        assert_eq!(ma_don("131474-S.dxf"), "131474");
    }
}
