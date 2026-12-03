//! TMT bằng Rust (thay lisp ToMauTapu.lsp): tô màu lỗ taro trong DXF bằng nhân CadCraft, không cần ZWCAD.
//! Mỗi Khung_IN: lỗ tròn 0-KAKOU có tâm trong khung và Ø (làm tròn 2 số lẻ) trùng một cỡ mũi mồi → hatch SOLID
//! (bán kính = r + offset/2, layer TAPU_TMT, màu theo cỡ, đặt dưới cùng) + một MTEXT "Mxx-タップ" mỗi cỡ ở góc
//! trên-phải khung (1-SUNPOU, chữ tô đúng màu cỡ). Chạy lại là ghi đè: hatch TAPU_TMT trong khung và MTEXT do chính
//! công cụ tạo bị thay mới. Khung đã có nhãn タップ khác (dim / mleader / chữ do bản vẽ đơn sinh) thì không thêm MTEXT.

use cadcraft_doc::color::Color;
use cadcraft_doc::geom::{PolyVertex, Vec2, Vec3};
use cadcraft_doc::{Common, Drawing, Entity, EntityKind, Hatch, HatchLoop};

use crate::csv_khung::tat_ca_khung;

pub const LOP_HATCH: &str = "TAPU_TMT";
pub const LOP_CHU: &str = "1-SUNPOU";
pub const LOP_LO: &str = "0-KAKOU";
pub const LOP_KHUNG: &str = "Khung_IN";
pub const TEN_M: [&str; 10] = ["M3", "M4", "M5", "M6", "M8", "M10", "M12", "M14", "M16", "M20"];
const MAU_MAC_DINH: [u8; 10] = [30, 3, 6, 140, 2, 1, 5, 32, 190, 8];
const CO_MAC_DINH: [f64; 10] = [2.6, 3.4, 4.3, 5.1, 6.9, 8.6, 10.5, 12.2, 14.3, 17.7];

#[derive(Clone, Debug)]
pub struct CaiDat {
    pub co: [f64; 10],
    pub mau: [u8; 10],
    pub offset: f64,
}

impl Default for CaiDat {
    fn default() -> Self {
        // offset 1.0: khớp hatch đơn đã có (Ø6.9 → bán kính 3.95)
        CaiDat { co: CO_MAC_DINH, mau: MAU_MAC_DINH, offset: 1.0 }
    }
}

impl CaiDat {
    /// Cài đặt người dùng đã lưu cho lisp TMT: HKCU\Software\ToMauTapu (Size_n chuỗi, Color_n số). Thiếu thì dùng mặc định.
    pub fn tu_registry() -> CaiDat {
        let mut c = CaiDat::default();
        let Ok(k) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey(r"Software\ToMauTapu") else { return c };
        for i in 0..10 {
            if let Ok(s) = k.get_value::<String, _>(format!("Size_{}", i + 1)) {
                if let Ok(v) = s.trim().parse::<f64>() {
                    if v > 0.0 {
                        c.co[i] = v;
                    }
                }
            }
            if let Ok(v) = k.get_value::<u32, _>(format!("Color_{}", i + 1)) {
                if (1..=255).contains(&v) {
                    c.mau[i] = v as u8;
                }
            }
        }
        c
    }

    fn tim(&self, duong_kinh: f64) -> Option<usize> {
        let r2 = |x: f64| (x * 100.0 + 0.5).floor() / 100.0;
        self.co.iter().position(|&c| c > 0.0 && (r2(c) - r2(duong_kinh)).abs() < 1e-9)
    }
}

#[derive(Debug, Default, serde::Serialize)]
pub struct KetQua {
    pub khung: usize,
    pub lo_to_mau: usize,
    pub theo_co: std::collections::BTreeMap<String, usize>,
    pub co_m20: bool,
    pub da_xoa_hatch_cu: usize,
    pub da_xoa_nhan_cu: usize,
}

fn trong_poly(p: (f64, f64), poly: &[(f64, f64)]) -> bool {
    let (mut trong, n) = (false, poly.len());
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let ((x1, y1), (x2, y2)) = (poly[i], poly[j]);
        if ((y1 < p.1 && y2 >= p.1) || (y2 < p.1 && y1 >= p.1)) && x1 + (p.1 - y1) / (y2 - y1) * (x2 - x1) < p.0 {
            trong = !trong;
        }
        j = i;
    }
    trong
}

fn dinh_khung(e: &Entity) -> Vec<(f64, f64)> {
    match &e.kind {
        EntityKind::LwPolyline(p) => p.vertices.iter().map(|v| (v.p.x, v.p.y)).collect(),
        EntityKind::Polyline3d(p) => p.points.iter().map(|v| (v.x, v.y)).collect(),
        _ => vec![],
    }
}

fn chung(lop: &str, mau: Option<u8>) -> Common {
    Common { layer: lop.to_string(), color: mau.map_or(Color::ByLayer, |m| Color::Index(m)), ..Default::default() }
}

fn la_nhan_cua_cong_cu(e: &Entity) -> bool {
    e.common.layer.eq_ignore_ascii_case(LOP_CHU)
        && match &e.kind {
            EntityKind::MText(m) => m.contents.contains("タップ") && m.contents.starts_with("{\\C"),
            EntityKind::Dimension(x) => x.text.contains("<>\\P") && x.text.ends_with("-タップ"),
            _ => false,
        }
}

fn la_chu_m(s: &str) -> bool {
    let t = crate::csv_khung::bo_boc_mtext(s);
    let t = t.trim();
    if t.contains("タップ") {
        return true;
    }
    // "8-M8", "M8": đúng nhãn cỡ ren, không phải câu dài
    let t = t.trim_start_matches(|c: char| c.is_ascii_digit() || c == '-' || c == ' ');
    t.len() >= 2 && t.len() <= 4 && t.starts_with('M') && t[1..].chars().all(|c| c.is_ascii_digit())
}

fn co_nhan_taro(e: &Entity) -> bool {
    match &e.kind {
        EntityKind::MText(m) => la_chu_m(&m.contents),
        EntityKind::Text(t) => la_chu_m(&t.value),
        EntityKind::Dimension(d) => d.text.contains("タップ"),
        _ => false,
    }
}

/// Tô màu mọi khung của bản vẽ. `xoa_hatch_cu`: bỏ hatch TAPU_TMT và nhãn cũ trước khi tô (luôn bật ở bin).
pub fn to_mau(d: &mut Drawing, cd: &CaiDat) -> KetQua {
    let mut kq = KetQua::default();
    // 1. xoá kết quả lần chạy trước (hatch TAPU_TMT + nhãn do công cụ tạo) để chạy lại không nhân đôi
    let cu: Vec<_> = d
        .model
        .iter()
        .filter(|e| (e.common.layer.eq_ignore_ascii_case(LOP_HATCH) && matches!(e.kind, EntityKind::Hatch(_) | EntityKind::Line(_))) || la_nhan_cua_cong_cu(e))
        .map(|e| e.handle)
        .collect();
    kq.da_xoa_hatch_cu = cu.len();
    for h in cu {
        d.remove_entity(h);
    }

    let khung = tat_ca_khung(d, LOP_KHUNG);
    kq.khung = khung.len();
    let lo: Vec<((f64, f64), f64)> = d
        .model
        .iter()
        .filter(|e| e.common.layer.eq_ignore_ascii_case(LOP_LO))
        .filter_map(|e| match &e.kind {
            EntityKind::Circle(c) => Some(((c.center.x, c.center.y), c.radius)),
            _ => None,
        })
        .collect();

    let mut moi_hatch: Vec<(Common, EntityKind)> = Vec::new();
    let mut moi_chu: Vec<(Common, EntityKind)> = Vec::new();
    let mut moi_gach: Vec<(Common, EntityKind)> = Vec::new();
    for h in &khung {
        let Some(ek) = d.model.get(cadcraft_doc::Handle(*h)).cloned() else { continue };
        let poly = dinh_khung(&ek);
        let (mut dem, mut tong) = ([0usize; 10], 0usize);
        for &(c, r) in &lo {
            if !trong_poly(c, &poly) {
                continue;
            }
            let Some(i) = cd.tim(r * 2.0) else { continue };
            let rh = r + cd.offset / 2.0;
            if rh <= 0.0 {
                continue;
            }
            let (a, b) = (Vec2::new(c.0 - rh, c.1), Vec2::new(c.0 + rh, c.1));
            let dinh = |p: Vec2| PolyVertex { p, bulge: 1.0, start_width: 0.0, end_width: 0.0 };
            moi_hatch.push((
                chung(LOP_HATCH, Some(cd.mau[i])),
                EntityKind::Hatch(Hatch {
                    pattern: "SOLID".into(),
                    solid: true,
                    loops: vec![HatchLoop { vertices: vec![dinh(a), dinh(b)], outer: true, boundary_flags: None, sources: vec![] }],
                    scale: 1.0,
                    angle: 0.0,
                    associative: false,
                    style: 0,
                    elevation: 0.0,
                    gradient: None,
                    origin: Vec2::new(0.0, 0.0),
                    background: None,
                    pattern_lines: vec![],
                }),
            ));
            dem[i] += 1;
            tong += 1;
            *kq.theo_co.entry(TEN_M[i].to_string()).or_insert(0) += 1;
        }
        kq.lo_to_mau += tong;
        if tong == 0 {
            continue;
        }
        // nhãn: bỏ qua khung đã có nhãn タップ của bản vẽ đơn
        let (xmin, xmax, ymin, ymax) = poly.iter().fold((f64::MAX, f64::MIN, f64::MAX, f64::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0), a.2.min(p.1), a.3.max(p.1)));
        let trong_khung = |d: &Drawing, e: &Entity| {
            let b = crate::csv_khung::hop(d, e);
            b.min.x.is_finite() && b.min.x >= xmin && b.max.x <= xmax && b.min.y >= ymin && b.max.y <= ymax
        };
        // xoá nhãn M-タップ cũ trong khung (chữ "8-M8", dim タップ của bản vẽ đơn) cùng đường dẫn LEADER của nó
        let cu_nhan: Vec<&Entity> = d.model.iter().filter(|e| co_nhan_taro(e) && trong_khung(d, e)).map(|e| e.as_ref()).collect();
        let mut xoa: Vec<cadcraft_doc::Handle> = cu_nhan.iter().map(|e| e.handle).collect();
        for e in &cu_nhan {
            if !matches!(e.kind, EntityKind::MText(_) | EntityKind::Text(_)) {
                continue;
            }
            let b = crate::csv_khung::hop(d, e);
            for l in d.model.iter() {
                if let EntityKind::Leader(ld) = &l.kind {
                    if ld.vertices.iter().any(|v| v.x >= b.min.x - 3.0 && v.x <= b.max.x + 3.0 && v.y >= b.min.y - 3.0 && v.y <= b.max.y + 3.0) {
                        xoa.push(l.handle);
                    }
                }
            }
        }
        kq.da_xoa_nhan_cu += xoa.len();
        for h in xoa {
            d.remove_entity(h);
        }
        kq.co_m20 |= dem[9] > 0;
        // đáy hình (nét + dim + chữ trong khung, trừ F-name) để đặt nhãn dưới hình
        let day = d
            .model
            .iter()
            .filter(|e| e.handle.0 != *h && !e.common.layer.eq_ignore_ascii_case("2-F-NAME") && !matches!(e.kind, EntityKind::Hatch(_)))
            .filter(|e| trong_khung(d, e))
            .map(|e| crate::csv_khung::hop(d, e).min.y)
            .filter(|y| y.is_finite())
            .fold(f64::MAX, f64::min);
        let day = if day == f64::MAX { ymin } else { day };
        let kieu_goc = d.header.str("DIMSTYLE", "Standard");
        let kieu_phi = format!("{kieu_goc}$4");
        let kieu = if d.dim_style(&kieu_phi).is_some() { kieu_phi } else { kieu_goc };
        // kiểu con $4 thiếu DIMDSEP trong tệp môi trường → CadCraft đọc thành "," rồi ghi 44; AutoCAD phải hiện 6.9
        if let Some(st) = d.dim_styles.by_name_mut(&kieu) {
            st.decimal_separator = ".".into();
        }
        let mut hang = 0.0;
        for i in 0..10 {
            if dem[i] == 0 {
                continue;
            }
            // lỗ đại diện: thấp nhất, rồi phải nhất; nhãn nằm dưới hình, kéo chéo sang trái
            let Some(&(c, r)) = lo
                .iter()
                .filter(|(c, r)| trong_poly(*c, &poly) && cd.tim(r * 2.0) == Some(i))
                .min_by(|a, b| a.0 .1.partial_cmp(&b.0 .1).unwrap().then(b.0 .0.partial_cmp(&a.0 .0).unwrap()))
            else {
                continue;
            };
            let at = Vec2::new(c.0, day - 3.0 - hang * 12.0);
            hang += 1.0;
            let u = (at - Vec2::new(c.0, c.1)).normalized();
            let pt = Vec2::new(c.0, c.1) + u * r;
            let mut ov = d.dim_overrides();
            ov.insert("textFill".into(), serde_json::json!(2));
            ov.insert("textOutsideHorizontal".into(), serde_json::json!(true));
            ov.insert("scale".into(), serde_json::json!(3.7));
            ov.insert("textOutsideHorizontal".into(), serde_json::json!(true));
            ov.insert("scale".into(), serde_json::json!(3.7));
            ov.insert("textFillColor".into(), serde_json::json!({"kind": "index", "value": cd.mau[i]}));
            let v3 = |p: Vec2| Vec3::new(p.x, p.y, 0.0);
            let dm = cadcraft_doc::Dimension {
                    kind: cadcraft_doc::DimKind::Diameter,
                    defpt: v3(Vec2::new(c.0, c.1) + (Vec2::new(c.0, c.1) - pt)),
                    text_mid: v3(at),
                    p13: Vec3::ZERO,
                    p14: Vec3::ZERO,
                    p15: v3(pt),
                    p16: Vec3::ZERO,
                    text: format!("{}-<>\\P{}-タップ", dem[i], TEN_M[i]),
                    style: kieu.clone(),
                    measurement: 0.0,
                    text_rotation: 0.0,
                    user_text_pos: true,
                    block: None,
                    insertion_point: Vec3::ZERO,
                    overrides: ov,
                    assoc: Vec::new(),
                    marks: Default::default(),
            };
            // gạch ngang giữa hai dòng chữ: giữa khung nền chữ của dim
            if let Some(st) = d.dim_style(&kieu) {
                let g = cadcraft_render::dimension_geometry(&dm, st, d.header.f64("DIMSCALE", 1.0));
                if let (Some(x0), Some(x1), Some(y0), Some(y1)) = (
                    g.text_fill.iter().map(|p| p.x).reduce(f64::min),
                    g.text_fill.iter().map(|p| p.x).reduce(f64::max),
                    g.text_fill.iter().map(|p| p.y).reduce(f64::min),
                    g.text_fill.iter().map(|p| p.y).reduce(f64::max),
                ) {
                    let y = (y0 + y1) / 2.0;
                    moi_gach.push((
                        Common { layer: LOP_HATCH.to_string(), color: Color::Index(8), ..Default::default() },
                        EntityKind::Line(cadcraft_doc::Line { a: Vec3::new(x0, y, 0.0), b: Vec3::new(x1, y, 0.0) }),
                    ));
                }
            }
            let mut c_dim = chung(LOP_CHU, None);
            c_dim.linetype = "Continuous".to_string();
            moi_chu.push((c_dim, EntityKind::Dimension(dm)));
        }
    }
    d.ensure_layer(LOP_HATCH);
    if let Some(l) = d.layer_mut(LOP_HATCH) {
        l.color = Color::Index(6);
    }
    for (c, k) in moi_hatch {
        let h = d.new_handle();
        d.model.push_front(Entity { handle: h, common: c, kind: k }); // hatch nằm dưới nét vẽ
    }
    for (c, k) in moi_chu.into_iter().chain(moi_gach) {
        let _ = d.add(&cadcraft_doc::Space::Model, c, k);
    }
    kq
}


/// CadCraft chưa có nền mặt nạ cho MTEXT (struct MText không giữ nhóm 90/45/63) nên thêm ở tầng OHTA: sau khi CadCraft
/// ghi DXF, mỗi MTEXT nhãn của công cụ (nội dung `{\C<màu>;Mxx-タップ}`) được chèn nhóm 90=1 (bật nền), 45=1.1
/// (tỉ lệ khung nền), 63=<màu> (ACI) ngay sau nhóm 1, đúng như lisp TMT. Đọc lại bằng CadCraft thì nền bị bỏ, nhưng
/// nhãn của công cụ luôn được tạo lại khi chạy lại nên không mất.
pub fn them_nen_mtext(bytes: &[u8]) -> Vec<u8> {
    let dong: Vec<&[u8]> = bytes.split_inclusive(|&b| b == b'\n').collect();
    let eol: &str = if dong.first().is_some_and(|d| d.ends_with(b"\r\n")) { "\r\n" } else { "\n" };
    let sach = |d: &[u8]| -> Vec<u8> { d.iter().copied().filter(|&b| b != b'\r' && b != b'\n').collect() };
    let co = |h: &[u8], k: &[u8]| h.windows(k.len()).any(|w| w == k);
    let (mut ra, mut trong, mut i) = (Vec::with_capacity(bytes.len() + 256), false, 0);
    while i + 1 < dong.len() {
        let ma = String::from_utf8_lossy(&sach(dong[i])).trim().to_string();
        let gt = sach(dong[i + 1]);
        ra.extend_from_slice(dong[i]);
        ra.extend_from_slice(dong[i + 1]);
        if ma == "0" {
            trong = gt == b"MTEXT";
        } else if trong && ma == "1" && gt.starts_with(b"{\\C") && (co(&gt, "タップ".as_bytes()) || co(&gt, b"\\U+30BF")) {
            let mau: String = gt[3..].iter().take_while(|b| b.is_ascii_digit()).map(|&b| b as char).collect();
            if !mau.is_empty() {
                if !ra.ends_with(b"\n") {
                    ra.extend_from_slice(eol.as_bytes());
                }
                for (c, v) in [("90", "1"), ("45", "1.1"), ("63", mau.as_str())] {
                    ra.extend_from_slice(format!("{c}{eol}{v}{eol}").as_bytes());
                }
            }
        }
        i += 2;
    }
    for d in &dong[i..] {
        ra.extend_from_slice(d);
    }
    ra
}

/// CadCraft ghi nét trong khối dim (`*D…`) không có nhóm 6: BYLAYER lấy CENTER của layer 1-SUNPOU nên đường dim / đường dẫn
/// hiện nét đứt (AutoCAD cũng vậy). Thêm nhóm 6 = ByBlock sau nhóm 8 của mỗi LINE trong khối dim để theo nét liền của dim.
pub fn them_byblock_khoi_dim(bytes: &[u8]) -> Vec<u8> {
    let dong: Vec<&[u8]> = bytes.split_inclusive(|&b| b == b'\n').collect();
    let eol: &str = if dong.first().is_some_and(|d| d.ends_with(b"\r\n")) { "\r\n" } else { "\n" };
    let sach = |d: &[u8]| -> String { String::from_utf8_lossy(d).trim().to_string() };
    let (mut ra, mut i) = (Vec::with_capacity(bytes.len() + 256), 0);
    let (mut trong_khoi, mut khoi_dim, mut la_line) = (false, false, false);
    while i + 1 < dong.len() {
        let (ma, gt) = (sach(dong[i]), sach(dong[i + 1]));
        ra.extend_from_slice(dong[i]);
        ra.extend_from_slice(dong[i + 1]);
        match ma.as_str() {
            "0" => {
                la_line = gt == "LINE";
                if gt == "SECTION" {
                    trong_khoi = false;
                }
            }
            "2" if gt == "BLOCKS" => trong_khoi = true,
            "2" if trong_khoi => khoi_dim = gt.starts_with("*D"),
            "8" if trong_khoi && khoi_dim && la_line => {
                let da_co = i + 2 < dong.len() && sach(dong[i + 2]) == "6";
                if !da_co {
                    if !ra.ends_with(b"\n") {
                        ra.extend_from_slice(eol.as_bytes());
                    }
                    ra.extend_from_slice(format!("6{eol}ByBlock{eol}").as_bytes());
                }
            }
            _ => {}
        }
        i += 2;
    }
    for d in &dong[i..] {
        ra.extend_from_slice(d);
    }
    ra
}

/// Ghi DXF (nguyên tử qua tệp tạm) kèm nền mặt nạ cho nhãn taro.
pub fn ghi(d: &Drawing, f: &std::path::Path) -> Result<(), String> {
    let b = cadcraft_io::write(d, f).map_err(|e| e.to_string())?;
    let b = them_byblock_khoi_dim(&them_nen_mtext(&b));
    let tam = f.with_extension("dxf.tmp");
    std::fs::write(&tam, b).and_then(|_| std::fs::rename(&tam, f)).map_err(|e| format!("{}: {e}", f.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadcraft_doc::{Circle, LwPolyline, Space};

    fn bv() -> Drawing {
        let mut d = Drawing::new_metric();
        let v = |x, y| PolyVertex { p: Vec2::new(x, y), bulge: 0.0, start_width: 0.0, end_width: 0.0 };
        let kh = LwPolyline { vertices: vec![v(0.0, 0.0), v(100.0, 0.0), v(100.0, 50.0), v(0.0, 50.0)], closed: true, const_width: 0.0, elevation: 0.0, plinegen: false };
        d.add(&Space::Model, chung(LOP_KHUNG, None), EntityKind::LwPolyline(kh)).unwrap();
        for (x, r) in [(20.0, 3.45), (50.0, 4.75), (80.0, 3.45), (300.0, 3.45)] {
            d.add(&Space::Model, chung(LOP_LO, None), EntityKind::Circle(Circle { center: Vec3::new(x, 25.0, 0.0), radius: r })).unwrap();
        }
        d
    }

    #[test]
    fn them_nen_vao_dung_mtext_nhan() {
        let dxf = "0\r\nMTEXT\r\n5\r\nA\r\n1\r\n{\\C5;M8-\\U+30BF\\U+30C3\\U+30D7}\r\n7\r\nStandard\r\n0\r\nMTEXT\r\n1\r\nabc\r\n0\r\nEOF\r\n";
        let ra = String::from_utf8(them_nen_mtext(dxf.as_bytes())).unwrap();
        assert!(ra.contains("\\U+30D7}\r\n90\r\n1\r\n45\r\n1.1\r\n63\r\n5\r\n7\r\n"), "{ra}");
        assert_eq!(ra.matches("63\r\n").count(), 1);
    }

    #[test]
    fn to_hai_lo_m8_trong_khung_bo_lo_thuong_va_lo_ngoai() {
        let mut d = bv();
        let kq = to_mau(&mut d, &CaiDat::default());
        assert_eq!((kq.khung, kq.lo_to_mau), (1, 2));
        assert_eq!(kq.theo_co["M8"], 2);
        let n_hatch = d.model.iter().filter(|e| matches!(e.kind, EntityKind::Hatch(_))).count();
        assert_eq!(n_hatch, 2);
        // chạy lại không nhân đôi
        let kq2 = to_mau(&mut d, &CaiDat::default());
        assert_eq!(kq2.lo_to_mau, 2);
        assert_eq!(d.model.iter().filter(|e| matches!(e.kind, EntityKind::Hatch(_))).count(), 2);
        assert_eq!(d.model.iter().filter(|e| matches!(e.kind, EntityKind::Dimension(_))).count(), 1);
    }
}
