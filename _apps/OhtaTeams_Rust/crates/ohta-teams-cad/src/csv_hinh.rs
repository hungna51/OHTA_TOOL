//! Port 1:1 phần hình học của CSVTOOL (07_CSV): `QuetHinhCad` (đọc bản vẽ — ở đây qua CadCraft) và
//! `PhanTichHinh` (biên dạng → lỗ nhỏ / lớn, đường bẻ, Tapu, Sara, loại gia công, cuộn).
//! Kết quả phải giống bản C# (so golden với data\<đơn>-data.csv).

use std::collections::HashSet;
use std::sync::LazyLock;

use cadcraft_doc::color::Color;
use cadcraft_doc::{Drawing, EntityKind};
use regex::Regex;
use unicode_normalization::UnicodeNormalization;

use crate::csv_khung::{hop, KhungTho, LOP_FNAME};

pub const LOP_TAPU_MAC_DINH: &str = "TAPU_TMT";
pub const DUNG_SAI_KHE_HO: f64 = 0.01;
pub const BUOC_SPLINE: f64 = 1.0;
const EPS_KHUNG: f64 = 1e-6;
const LOP_KAKOU: &str = "0-KAKOU";
const LOAI_NET: [&str; 7] = ["LINE", "ARC", "CIRCLE", "ELLIPSE", "SPLINE", "LWPOLYLINE", "POLYLINE"];

type P = (f64, f64);
type Hop = (f64, f64, f64, f64);

#[derive(Debug, Clone)]
pub struct NetCat {
    pub id: usize,
    pub loai: &'static str,
    pub kin: bool,
    pub do_dai: f64,
    pub diem: Vec<P>,
}
impl NetCat {
    fn dau(&self) -> P {
        self.diem[0]
    }
    fn cuoi(&self) -> P {
        self.diem[self.diem.len() - 1]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NetBe {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

#[derive(Debug, Clone)]
pub struct CungHinh {
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
    pub goc: f64,
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

#[derive(Debug, Clone)]
pub struct ChuHinh {
    pub lop: String,
    pub noi_dung: String,
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

#[derive(Debug, Clone)]
pub struct GhiChuDan {
    pub lop: String,
    pub noi_dung: Option<String>,
    pub mui: Vec<P>,
}

#[derive(Debug, Clone, Default)]
pub struct DuLieuHinh {
    pub handle_khung: u64,
    pub net: Vec<NetCat>,
    pub be: Vec<NetBe>,
    pub sai_kakou: Vec<(String, Hop)>,
    pub sai_fname: Vec<(String, Hop)>,
    pub net_trang_sai_lop: Vec<(String, Hop)>,
    pub so_hatch: i32,
    pub chu_trong_khung: Vec<ChuHinh>,
    pub chu_fname: Vec<ChuHinh>,
    pub chu_dan_trong: Vec<String>,
    pub chu_dim: Vec<String>,
    pub cung_mat_cat: Vec<CungHinh>,
    pub doan_mat_cat: Vec<NetBe>,
    pub net_phu: Vec<(String, Vec<P>, Hop)>,
}

/// Thông tin gia công của 1 tấm, lưu ở data\<đơn>-data.csv (ThongTinTam của C#).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ThongTinTam {
    pub lo_nho: i32,
    pub lo_lon: i32,
    pub tappu: i32,
    pub sara: i32,
    pub pitchi_so_lan: i32,
    pub pitchi_dai: i32,
    pub vat: i32,
    /// "m, m(non), r1, t, s, k" — loại pitchi và cuộn nằm ở đây
    pub loai_gia_cong: String,
    /// (Dài, Số lượng)
    pub duong_be: Vec<(i32, i32)>,
    /// 4 trường giữ nguyên chuỗi người dùng gõ
    pub che_do_tinh: String,
    pub gia_bao_gia: String,
    pub tien_vat_lieu: String,
    /// gia_bao_gia là giá sửa tay: tính lại không đè
    pub gia_tay: bool,
}

#[derive(Debug, Default)]
pub struct KetQuaHinh {
    pub tam: Option<ThongTinTam>,
    pub loi: Vec<String>,
    pub canh_bao: Vec<String>,
    /// Biên ngoài và các lỗ đã làm phẳng (chỉ có khi không lỗi): phần thịt để đặt F-name trong file A
    pub bien_ngoai: Option<Vec<P>>,
    pub lo: Vec<Vec<P>>,
}

fn cung_lop(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

fn la_trang(c: &Color) -> bool {
    match c {
        Color::ByBlock => true,
        Color::Index(i) => *i == 7,
        Color::True(rgb) => rgb.0 == 255 && rgb.1 == 255 && rgb.2 == 255,
        Color::ByLayer => false,
    }
}

// ---------- LamPhang ----------

const SAI_SO_DAY: f64 = 0.005;

pub fn lam_phang_cung(cx: f64, cy: f64, r: f64, a0: f64, quet: f64) -> Vec<P> {
    let buoc = if r > SAI_SO_DAY { 2.0 * (1.0 - SAI_SO_DAY / r).acos() } else { std::f64::consts::FRAC_PI_4 };
    let n = ((quet.abs() / buoc).ceil() as i64).clamp(8, 2000) as usize;
    (0..=n)
        .map(|i| {
            let a = a0 + quet * i as f64 / n as f64;
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

pub fn lam_phang_polyline(dinh: &[(f64, f64, f64)], kin: bool) -> Vec<P> {
    let mut kq = Vec::new();
    if dinh.is_empty() {
        return kq;
    }
    kq.push((dinh[0].0, dinh[0].1));
    let so_canh = if kin { dinh.len() } else { dinh.len() - 1 };
    for i in 0..so_canh {
        let p = dinh[i];
        let q = dinh[(i + 1) % dinh.len()];
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let d = (dx * dx + dy * dy).sqrt();
        if p.2.abs() < 1e-9 || d < 1e-12 {
            kq.push((q.0, q.1));
            continue;
        }
        let h = d * (1.0 - p.2 * p.2) / (4.0 * p.2);
        let (cx, cy) = ((p.0 + q.0) / 2.0 - dy / d * h, (p.1 + q.1) / 2.0 + dx / d * h);
        let r = ((p.0 - cx).powi(2) + (p.1 - cy).powi(2)).sqrt();
        let mut cung = lam_phang_cung(cx, cy, r, (p.1 - cy).atan2(p.0 - cx), 4.0 * p.2.atan());
        let n = cung.len();
        cung[n - 1] = (q.0, q.1);
        kq.extend(cung.into_iter().skip(1));
    }
    kq
}

fn dai_day(d: &[P]) -> f64 {
    d.windows(2).map(|w| kc(w[0], w[1])).sum()
}

/// LamNet: nét cắt đã làm phẳng. None = loại không làm phẳng được.
fn lam_net(id: usize, k: &EntityKind, buoc_spline: f64) -> Option<NetCat> {
    let (loai, kin, do_dai, diem): (&'static str, bool, f64, Vec<P>) = match k {
        EntityKind::Line(l) => ("LINE", false, kc((l.a.x, l.a.y), (l.b.x, l.b.y)), vec![(l.a.x, l.a.y), (l.b.x, l.b.y)]),
        EntityKind::Circle(c) => {
            ("CIRCLE", true, 2.0 * std::f64::consts::PI * c.radius, lam_phang_cung(c.center.x, c.center.y, c.radius, 0.0, 2.0 * std::f64::consts::PI))
        }
        EntityKind::Arc(a) => {
            let mut tong = a.end - a.start;
            while tong <= 0.0 {
                tong += 2.0 * std::f64::consts::PI;
            }
            let mut d = lam_phang_cung(a.center.x, a.center.y, a.radius, a.start, tong);
            let n = d.len();
            d[n - 1] = (a.center.x + a.radius * a.end.cos(), a.center.y + a.radius * a.end.sin());
            ("ARC", false, a.radius * tong, d)
        }
        EntityKind::LwPolyline(p) => {
            let dinh: Vec<(f64, f64, f64)> = p.vertices.iter().map(|v| (v.p.x, v.p.y, v.bulge)).collect();
            let d = lam_phang_polyline(&dinh, p.closed);
            // chiều dài thật: cạnh thẳng + cung (dãy điểm chỉ xấp xỉ)
            let mut dai = 0.0;
            let so_canh = if p.closed { dinh.len() } else { dinh.len().saturating_sub(1) };
            for i in 0..so_canh {
                let (a, b) = (dinh[i], dinh[(i + 1) % dinh.len()]);
                let c = kc((a.0, a.1), (b.0, b.1));
                dai += if a.2.abs() < 1e-9 {
                    c
                } else {
                    let goc = 4.0 * a.2.atan().abs();
                    c / 2.0 / (goc / 2.0).sin() * goc
                };
            }
            ("LWPOLYLINE", p.closed, dai, d)
        }
        EntityKind::Polyline3d(p) => {
            let mut d: Vec<P> = p.points.iter().map(|v| (v.x, v.y)).collect();
            if p.closed && !d.is_empty() {
                d.push(d[0]);
            }
            ("POLYLINE", p.closed, dai_day(&d), d)
        }
        EntityKind::Ellipse(e) => {
            // shortcut: chia đều theo tham số (C# chia theo chiều dài), ellipse hiếm trên bản vẽ OHTA
            let (mx, my) = (e.major.x, e.major.y);
            let (bx, by) = (-my * e.ratio, mx * e.ratio);
            let mut tong = e.end - e.start;
            while tong <= 0.0 {
                tong += 2.0 * std::f64::consts::PI;
            }
            let nhap: Vec<P> = (0..=200)
                .map(|i| {
                    let t = e.start + tong * i as f64 / 200.0;
                    (e.center.x + mx * t.cos() + bx * t.sin(), e.center.y + my * t.cos() + by * t.sin())
                })
                .collect();
            let dai = dai_day(&nhap);
            let n = ((dai / if buoc_spline > 0.0 { buoc_spline } else { 1.0 }) as usize).max(20);
            let d: Vec<P> = (0..=n)
                .map(|i| {
                    let t = e.start + tong * i as f64 / n as f64;
                    (e.center.x + mx * t.cos() + bx * t.sin(), e.center.y + my * t.cos() + by * t.sin())
                })
                .collect();
            ("ELLIPSE", (tong - 2.0 * std::f64::consts::PI).abs() < 1e-9, dai, d)
        }
        EntityKind::Spline(s) => {
            let d: Vec<P> = s.tessellate(SAI_SO_DAY).into_iter().map(|v| (v.x, v.y)).collect();
            if d.is_empty() {
                return None;
            }
            let kin = kc(d[0], d[d.len() - 1]) < 1e-9;
            ("SPLINE", kin, dai_day(&d), d)
        }
        _ => return None,
    };
    if diem.is_empty() {
        return None;
    }
    Some(NetCat { id, loai, kin, do_dai, diem })
}

fn cung_cua(k: &EntityKind) -> Vec<CungHinh> {
    let mut kq = Vec::new();
    match k {
        EntityKind::Arc(a) => {
            let mut goc = (a.end - a.start).to_degrees();
            if goc <= 0.0 {
                goc += 360.0;
            }
            kq.push(CungHinh {
                cx: a.center.x,
                cy: a.center.y,
                r: a.radius,
                goc,
                x1: a.center.x + a.radius * a.start.cos(),
                y1: a.center.y + a.radius * a.start.sin(),
                x2: a.center.x + a.radius * a.end.cos(),
                y2: a.center.y + a.radius * a.end.sin(),
            });
        }
        EntityKind::Circle(c) => kq.push(CungHinh { cx: c.center.x, cy: c.center.y, r: c.radius, goc: 360.0, x1: 0.0, y1: 0.0, x2: 0.0, y2: 0.0 }),
        EntityKind::LwPolyline(p) => {
            let n = p.vertices.len();
            let so = if p.closed { n } else { n.saturating_sub(1) };
            for i in 0..so {
                let b = p.vertices[i].bulge;
                if b.abs() < 1e-9 {
                    continue;
                }
                let (d1, d2) = (p.vertices[i].p, p.vertices[(i + 1) % n].p);
                let (dx, dy) = (d2.x - d1.x, d2.y - d1.y);
                let d = (dx * dx + dy * dy).sqrt();
                if d < 1e-12 {
                    continue;
                }
                let h = d * (1.0 - b * b) / (4.0 * b);
                let (cx, cy) = ((d1.x + d2.x) / 2.0 - dy / d * h, (d1.y + d2.y) / 2.0 + dx / d * h);
                kq.push(CungHinh {
                    cx,
                    cy,
                    r: ((d1.x - cx).powi(2) + (d1.y - cy).powi(2)).sqrt(),
                    goc: (4.0 * b.abs().atan()).to_degrees(),
                    x1: d1.x,
                    y1: d1.y,
                    x2: d2.x,
                    y2: d2.y,
                });
            }
        }
        _ => {}
    }
    kq
}

fn doan_cua(k: &EntityKind) -> Vec<NetBe> {
    let mut kq = Vec::new();
    match k {
        EntityKind::Line(l) => kq.push(NetBe { x1: l.a.x, y1: l.a.y, x2: l.b.x, y2: l.b.y }),
        EntityKind::LwPolyline(p) => {
            let n = p.vertices.len();
            let so = if p.closed { n } else { n.saturating_sub(1) };
            for i in 0..so {
                if p.vertices[i].bulge.abs() >= 1e-9 {
                    continue;
                }
                let (d1, d2) = (p.vertices[i].p, p.vertices[(i + 1) % n].p);
                kq.push(NetBe { x1: d1.x, y1: d1.y, x2: d2.x, y2: d2.y });
            }
        }
        _ => {}
    }
    kq
}

fn trong(h: Hop, k: &KhungTho) -> bool {
    h.0 >= k.min_x - EPS_KHUNG && h.2 <= k.max_x + EPS_KHUNG && h.1 >= k.min_y - EPS_KHUNG && h.3 <= k.max_y + EPS_KHUNG
}

fn cham(h: Hop, k: &KhungTho) -> bool {
    h.2 >= k.min_x && h.0 <= k.max_x && h.3 >= k.min_y && h.1 <= k.max_y
}

/// Chữ thường (MText.Text: bỏ mã định dạng) của TEXT / MTEXT.
fn chu_cua(k: &EntityKind) -> Option<String> {
    match k {
        EntityKind::MText(t) => Some(cadcraft_fonts::plain_mtext(&t.contents)),
        EntityKind::Text(t) => Some(t.value.clone()),
        _ => None,
    }
}

/// QuetHinhCad.Doc: hình học từng khung (khung đã qua csv_khung::quet, chỉ khung có đúng 1 dòng N=).
pub fn doc_hinh(d: &Drawing, khung: &[KhungTho], lop_khung: &str, lop_tapu: &str, buoc_spline: f64) -> (Vec<DuLieuHinh>, Vec<ChuHinh>, Vec<GhiChuDan>) {
    let mut ds: Vec<DuLieuHinh> = khung.iter().map(|k| DuLieuHinh { handle_khung: k.handle, ..Default::default() }).collect();
    let mut chu_quanh = Vec::new();
    let mut dan: Vec<GhiChuDan> = Vec::new();
    if ds.is_empty() {
        return (ds, chu_quanh, dan);
    }
    let lop_an: HashSet<String> = d.layers.iter().filter(|l| !l.on || l.frozen).map(|l| l.name.to_uppercase()).collect();
    let lop_trang: HashSet<String> = d.layers.iter().filter(|l| la_trang(&l.color)).map(|l| l.name.to_uppercase()).collect();
    let net_lop = |lop: &str| d.layers.iter().find(|l| cung_lop(&l.name, lop)).map(|l| l.linetype.clone()).unwrap_or_default();

    // chữ cho leader: CadCraft không giữ liên kết annotation (DXF 340) của LEADER
    let chu_tat_ca: Vec<(String, String, Hop, f64)> = d
        .model
        .iter()
        .filter_map(|e| {
            let c = chu_cua(&e.kind)?;
            let h = hop(d, e);
            let cao = match &e.kind {
                EntityKind::MText(t) => t.height,
                EntityKind::Text(t) => t.height,
                _ => 0.0,
            };
            Some((e.common.layer.clone(), c, (h.min.x, h.min.y, h.max.x, h.max.y), cao))
        })
        .collect();

    for (id, e) in d.model.iter().enumerate() {
        if !e.common.visible || lop_an.contains(&e.common.layer.to_uppercase()) {
            continue;
        }
        match &e.kind {
            EntityKind::Leader(l) => {
                // shortcut: chữ của leader = TEXT/MTEXT gần đỉnh cuối nhất (≤ 2 lần cao chữ); đúng với leader AutoCAD tạo,
                // lệch khi chữ bị dời xa đỉnh cuối — CadCraft cần giữ annotation handle để bỏ phỏng đoán này
                let mut g = GhiChuDan { lop: e.common.layer.clone(), noi_dung: None, mui: Vec::new() };
                if let (Some(dau), Some(cuoi)) = (l.vertices.first(), l.vertices.last()) {
                    let p = (cuoi.x, cuoi.y);
                    let gan = chu_tat_ca
                        .iter()
                        .map(|(lop, c, h, cao)| {
                            let dx = (h.0 - p.0).max(0.0).max(p.0 - h.2);
                            let dy = (h.1 - p.1).max(0.0).max(p.1 - h.3);
                            ((dx * dx + dy * dy).sqrt(), lop, c, *cao)
                        })
                        .filter(|(kc, _, _, cao)| *kc <= 2.0 * cao.max(1.0))
                        .min_by(|a, b| a.0.total_cmp(&b.0));
                    if let Some((_, lop, c, _)) = gan {
                        if !cung_lop(lop, LOP_FNAME) {
                            g.noi_dung = Some(c.clone());
                            g.mui.push((dau.x, dau.y));
                        }
                    }
                }
                dan.push(g);
                continue;
            }
            EntityKind::MLeader(m) => {
                let mut g = GhiChuDan { lop: e.common.layer.clone(), noi_dung: None, mui: Vec::new() };
                if let Some(t) = &m.text {
                    g.noi_dung = Some(cadcraft_fonts::plain_mtext(&t.contents));
                    for duong in &m.leaders {
                        if let Some(p) = duong.first() {
                            g.mui.push((p.x, p.y));
                        }
                    }
                }
                dan.push(g);
                continue;
            }
            _ => {}
        }
        let b = hop(d, e);
        if !b.min.x.is_finite() || !b.max.x.is_finite() {
            continue;
        }
        let h: Hop = (b.min.x, b.min.y, b.max.x, b.max.y);
        let loai = e.kind.dxf_name().to_uppercase();
        let la_curve = LOAI_NET.contains(&loai.as_str());
        let lop = e.common.layer.as_str();
        let (la_kakou, la_fname) = (cung_lop(lop, LOP_KAKOU), cung_lop(lop, LOP_FNAME));
        let la_tapu = matches!(e.kind, EntityKind::Hatch(_)) && cung_lop(lop, lop_tapu);
        let la_khung = cung_lop(lop, lop_khung);
        let chu = chu_cua(&e.kind).map(|c| ChuHinh { lop: lop.to_string(), noi_dung: c, min_x: h.0, min_y: h.1, max_x: h.2, max_y: h.3 });
        if let Some(c) = &chu {
            chu_quanh.push(c.clone());
        }
        let lt = e.common.linetype.as_str();
        let bylayer = lt.is_empty() || lt.eq_ignore_ascii_case("BYLAYER");
        let net_dut = lt.to_uppercase().starts_with("DASHED");
        let la_be = la_kakou && la_curve && matches!(e.kind, EntityKind::Line(_)) && (lt.starts_with("DASHED") || (bylayer && net_lop(lop).starts_with("DASHED")));
        let trang_sai_lop = !la_kakou
            && !la_fname
            && !la_khung
            && la_curve
            && if matches!(e.common.color, Color::ByLayer) { lop_trang.contains(&lop.to_uppercase()) } else { la_trang(&e.common.color) };
        let (cung, doan_mc) = if la_kakou || la_khung { (Vec::new(), Vec::new()) } else { (cung_cua(&e.kind), doan_cua(&e.kind)) };
        let la_phu = (cung_lop(lop, "3-KEGAKI") || cung_lop(lop, "4-SHT")) && la_curve;
        let be = match (&e.kind, la_be) {
            (EntityKind::Line(l), true) => Some(NetBe { x1: l.a.x, y1: l.a.y, x2: l.b.x, y2: l.b.y }),
            _ => None,
        };
        let mirror = la_curve && e.common.extrusion.z < 0.0;
        let mut net: Option<Option<NetCat>> = None;

        for (i, k) in khung.iter().enumerate() {
            if e.handle.0 == k.handle {
                continue;
            }
            let dl = &mut ds[i];
            if let (Some(c), true) = (&chu, la_fname) {
                if cham(h, k) {
                    dl.chu_fname.push(c.clone());
                }
            }
            if let EntityKind::Dimension(dm) = &e.kind {
                let p = dm.text_mid;
                if !dm.text.is_empty() && p.x >= k.min_x && p.x <= k.max_x && p.y >= k.min_y && p.y <= k.max_y {
                    dl.chu_dim.push(dm.text.clone());
                }
            }
            if !trong(h, k) {
                continue;
            }
            if let Some(c) = &chu {
                dl.chu_trong_khung.push(c.clone());
            }
            dl.cung_mat_cat.extend(cung.iter().cloned());
            dl.doan_mat_cat.extend(doan_mc.iter().cloned());
            if la_phu {
                if let Some(n) = lam_net(id, &e.kind, buoc_spline) {
                    dl.net_phu.push((lop.to_string(), n.diem, h));
                }
            }
            if la_tapu {
                dl.so_hatch += 1;
            }
            if la_fname && chu.is_none() {
                dl.sai_fname.push((loai.clone(), h));
            }
            if trang_sai_lop {
                dl.net_trang_sai_lop.push((lop.to_string(), h));
            }
            if !la_kakou {
                continue;
            }
            if !la_curve {
                dl.sai_kakou.push((loai.clone(), h));
                continue;
            }
            if mirror {
                dl.sai_kakou.push((format!("{loai} mirror (-Z) chưa hỗ trợ"), h));
                continue;
            }
            if let Some(b) = &be {
                dl.be.push(b.clone());
            }
            if net_dut {
                continue;
            }
            let n = net.get_or_insert_with(|| lam_net(id, &e.kind, buoc_spline));
            match n {
                Some(n) => dl.net.push(n.clone()),
                None => dl.sai_kakou.push((loai.clone(), h)),
            }
        }
    }
    for (i, k) in khung.iter().enumerate() {
        ds[i].chu_dan_trong.extend(
            dan.iter()
                .filter(|g| g.noi_dung.as_deref().is_some_and(|s| !s.is_empty()) && g.mui.iter().any(|m| m.0 >= k.min_x && m.0 <= k.max_x && m.1 >= k.min_y && m.1 <= k.max_y))
                .map(|g| g.noi_dung.clone().unwrap()),
        );
    }
    (ds, chu_quanh, dan)
}

// ---------- PhanTichHinh ----------

const EPS: f64 = 1e-4;
const NGUONG_SAU: f64 = 0.01;
const BE_TOL: f64 = 0.001;
const POSHI: &str = "\u{767A}\u{62BC}\u{3057}";
const SHIMAME: &str = "\u{30B7}\u{30DE}\u{76EE}";
const HIKISHIRO: &str = "\u{5F15}\u{4EE3}";
const MAGE_KAKUDO: &str = "\u{66F2}\u{3052}\u{89D2}\u{5EA6}";
const KAISAKI: &str = "\u{958B}\u{5148}\u{65BD}\u{5DE5}\u{7BC4}\u{56F2}";

fn kc(a: P, b: P) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

/// Chay: phân tích 1 khung. chu_quanh / dan dùng chung cho mọi khung (ký hiệu bẻ có thể nằm ngoài khung).
/// kiem_net_phu: đang tạo file A → nét ケガキ / スリット ngoài hình chính là lỗi.
pub fn chay(d: &DuLieuHinh, chu_quanh: &[ChuHinh], dan: &[GhiChuDan], tol: f64, che_do_tinh: i32, kiem_net_phu: bool) -> KetQuaHinh {
    let mut kq = KetQuaHinh::default();
    let (loi, nho, lon, hinh) = bien(d, tol);
    kq.loi = loi;
    if let Some((ngoai, lo)) = hinh {
        if kiem_net_phu {
            kq.loi.extend(net_phu_ngoai_hinh(d, &ngoai, tol));
        }
        kq.bien_ngoai = Some(ngoai);
        kq.lo = lo;
    }
    if !kq.loi.is_empty() {
        return kq;
    }
    let fname: String = d.chu_fname.iter().map(|c| format!(",{}", c.noi_dung)).collect();
    let be = duong_be(d, chu_quanh, dan, &fname, &mut kq.canh_bao);
    let chu_trong: Vec<String> = d.chu_trong_khung.iter().map(|c| c.noi_dung.clone()).collect();
    let ghi_chu: Vec<String> = chu_trong
        .iter()
        .cloned()
        .chain(d.chu_dan_trong.iter().filter(|x| !chu_trong.contains(x)).cloned())
        .chain(d.chu_dim.iter().cloned())
        .collect();
    let (sara, tapu_ghi) = (dem_ghi_chu(&ghi_chu, &RX_SARA), dem_ghi_chu(&ghi_chu, &RX_TAPU));
    if d.so_hatch > 0 && tapu_ghi > 0 && d.so_hatch != tapu_ghi {
        kq.canh_bao.push(format!("Số Tapu lệch: tô màu {}, ghi chú {tapu_ghi}. Đang lấy số lớn hơn.", d.so_hatch));
    }
    let tapu = d.so_hatch.max(tapu_ghi);
    kq.tam = Some(ThongTinTam {
        lo_nho: nho,
        lo_lon: lon,
        tappu: tapu,
        sara,
        loai_gia_cong: loai_gia_cong(&d.chu_trong_khung, !be.is_empty(), tapu_ghi > 0, sara > 0),
        duong_be: be,
        che_do_tinh: che_do_tinh.to_string(),
        ..Default::default()
    });
    kq
}

struct Vong {
    diem: Vec<P>,
    dien_tich: f64,
    chu_vi: f64,
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
}

fn hop_net(n: &NetCat) -> Hop {
    let f = |g: fn(f64, f64) -> f64, i: usize| n.diem.iter().map(|p| if i == 0 { p.0 } else { p.1 }).reduce(g).unwrap();
    (f(f64::min, 0), f(f64::min, 1), f(f64::max, 0), f(f64::max, 1))
}

fn dem_diem(ds: impl IntoIterator<Item = P>, tol: f64) -> Vec<(P, i32)> {
    let mut kq: Vec<(P, i32)> = Vec::new();
    for p in ds {
        match kq.iter().position(|x| kc(p, x.0) <= tol) {
            Some(i) => kq[i].1 += 1,
            None => kq.push((p, 1)),
        }
    }
    kq
}

fn diem_tu(net: &[&NetCat], tol: f64) -> Vec<P> {
    let mut dau = Vec::new();
    for n in net {
        let co = match n.loai {
            "LINE" | "ARC" => true,
            "LWPOLYLINE" | "POLYLINE" => !n.kin,
            "SPLINE" | "ELLIPSE" => kc(n.dau(), n.cuoi()) > tol,
            _ => false,
        };
        if co {
            dau.push(n.dau());
            dau.push(n.cuoi());
        }
    }
    dem_diem(dau, tol).into_iter().filter(|x| x.1 != 2).map(|x| x.0).collect()
}

/// NhomVong → (nhóm kín, điểm hở, nhóm hở) — chỉ số trong `net`.
fn nhom_vong(net: &[&NetCat], tol: f64) -> (Vec<Vec<usize>>, Vec<P>, Vec<Vec<usize>>) {
    let (mut kq, mut ho, mut nhom_ho) = (Vec::new(), Vec::new(), Vec::new());
    let mut mo_ho = Vec::new();
    for (i, n) in net.iter().enumerate() {
        let tu_kin = n.loai == "CIRCLE" || (matches!(n.loai, "LWPOLYLINE" | "POLYLINE" | "SPLINE") && (n.kin || kc(n.dau(), n.cuoi()) <= tol));
        if tu_kin {
            kq.push(vec![i]);
        } else {
            mo_ho.push(i);
        }
    }
    let mut da_xet = HashSet::new();
    for &goc in &mo_ho {
        if !da_xet.insert(goc) {
            continue;
        }
        let mut cum = Vec::new();
        let mut hang = std::collections::VecDeque::from([goc]);
        while let Some(c) = hang.pop_front() {
            cum.push(c);
            for &k in &mo_ho {
                let (a, b) = (net[c], net[k]);
                if !da_xet.contains(&k)
                    && (kc(a.dau(), b.dau()) <= tol || kc(a.dau(), b.cuoi()) <= tol || kc(a.cuoi(), b.dau()) <= tol || kc(a.cuoi(), b.cuoi()) <= tol)
                {
                    da_xet.insert(k);
                    hang.push_back(k);
                }
            }
        }
        let ho_cum: Vec<P> = dem_diem(cum.iter().flat_map(|&i| [net[i].dau(), net[i].cuoi()]), tol).into_iter().filter(|x| x.1 != 2).map(|x| x.0).collect();
        if ho_cum.is_empty() {
            kq.push(cum);
        } else {
            ho.extend(ho_cum);
            nhom_ho.push(cum);
        }
    }
    (kq, ho, nhom_ho)
}

fn tao_vong(net: &[&NetCat], nhom: &[usize], tol: f64) -> Option<Vong> {
    let mut diem = net[nhom[0]].diem.clone();
    let mut con: Vec<usize> = nhom[1..].to_vec();
    while !con.is_empty() {
        let cuoi = diem[diem.len() - 1];
        let i = con.iter().position(|&n| kc(cuoi, net[n].dau()) <= tol || kc(cuoi, net[n].cuoi()) <= tol)?;
        let n = net[con[i]];
        if kc(cuoi, n.dau()) <= tol {
            diem.extend(n.diem.iter().skip(1));
        } else {
            diem.extend(n.diem.iter().rev().skip(1));
        }
        con.remove(i);
    }
    if kc(diem[0], diem[diem.len() - 1]) > tol {
        return None;
    }
    diem.pop();
    let mut gon: Vec<P> = Vec::with_capacity(diem.len());
    for p in diem {
        if gon.last().is_none_or(|q| kc(*q, p) > 1e-9) {
            gon.push(p);
        }
    }
    if gon.len() < 3 {
        return None;
    }
    let s: f64 = (0..gon.len()).map(|i| {
        let (a, b) = (gon[i], gon[(i + 1) % gon.len()]);
        a.0 * b.1 - b.0 * a.1
    }).sum();
    let f = |g: fn(f64, f64) -> f64, i: usize| gon.iter().map(|p| if i == 0 { p.0 } else { p.1 }).reduce(g).unwrap();
    let v = Vong {
        dien_tich: s.abs() / 2.0,
        chu_vi: nhom.iter().map(|&i| net[i].do_dai).sum(),
        min_x: f(f64::min, 0),
        min_y: f(f64::min, 1),
        max_x: f(f64::max, 0),
        max_y: f(f64::max, 1),
        diem: gon,
    };
    if v.dien_tich <= EPS || tu_cat(&v) {
        None
    } else {
        Some(v)
    }
}

fn kc_co_dau(a: P, b: P, p: P) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = (dx * dx + dy * dy).sqrt();
    if l < 1e-12 {
        0.0
    } else {
        (dx * (p.1 - a.1) - dy * (p.0 - a.0)) / l
    }
}

fn cat_sau(a: P, b: P, c: P, d: P) -> bool {
    if a.0.max(b.0) < c.0.min(d.0) || c.0.max(d.0) < a.0.min(b.0) || a.1.max(b.1) < c.1.min(d.1) || c.1.max(d.1) < a.1.min(b.1) {
        return false;
    }
    let (d1, d2, d3, d4) = (kc_co_dau(c, d, a), kc_co_dau(c, d, b), kc_co_dau(a, b, c), kc_co_dau(a, b, d));
    d1 * d2 < 0.0 && d3 * d4 < 0.0 && d1.abs().min(d2.abs()).min(d3.abs().min(d4.abs())) > NGUONG_SAU
}

fn tu_cat(v: &Vong) -> bool {
    let n = v.diem.len();
    for i in 0..n {
        for j in i + 2..n {
            if i == 0 && j == n - 1 {
                continue;
            }
            if cat_sau(v.diem[i], v.diem[(i + 1) % n], v.diem[j], v.diem[(j + 1) % n]) {
                return true;
            }
        }
    }
    false
}

fn cat_nhau(a: &Vong, b: &Vong) -> bool {
    let (m, n) = (a.diem.len(), b.diem.len());
    (0..m).any(|i| (0..n).any(|j| cat_sau(a.diem[i], a.diem[(i + 1) % m], b.diem[j], b.diem[(j + 1) % n])))
}

pub fn trong_da_giac(p: P, da: &[P]) -> bool {
    let mut t = false;
    let mut j = da.len() - 1;
    for i in 0..da.len() {
        if (da[i].1 > p.1) != (da[j].1 > p.1) && p.0 < (da[j].0 - da[i].0) * (p.1 - da[i].1) / (da[j].1 - da[i].1) + da[i].0 {
            t = !t;
        }
        j = i;
    }
    t
}

fn kc_doan(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 < 1e-12 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) };
    kc((a.0 + t * dx, a.1 + t * dy), p)
}

fn kc_bien(p: P, da: &[P]) -> f64 {
    (0..da.len()).map(|i| kc_doan(p, da[i], da[(i + 1) % da.len()])).fold(f64::MAX, f64::min)
}

fn nam_trong_vong(t: &Vong, n: &Vong) -> bool {
    let s = 2.0 * NGUONG_SAU;
    if t.min_x < n.min_x - s || t.max_x > n.max_x + s || t.min_y < n.min_y - s || t.max_y > n.max_y + s {
        return false;
    }
    if t.diem.iter().any(|&p| !trong_da_giac(p, &n.diem) && kc_bien(p, &n.diem) > s) {
        return false;
    }
    !cat_nhau(t, n)
}

fn diem_trong(v: &Vong) -> P {
    let y = v.min_y + (v.max_y - v.min_y) * 0.5137;
    let mut xs = Vec::new();
    for i in 0..v.diem.len() {
        let (a, b) = (v.diem[i], v.diem[(i + 1) % v.diem.len()]);
        if (a.1 > y) != (b.1 > y) {
            xs.push(a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0));
        }
    }
    xs.sort_by(f64::total_cmp);
    if xs.len() >= 2 {
        ((xs[0] + xs[1]) / 2.0, y)
    } else {
        v.diem[0]
    }
}

fn lan_chong(a: &Vong, b: &Vong) -> bool {
    if a.max_x < b.min_x || b.max_x < a.min_x || a.max_y < b.min_y || b.max_y < a.min_y {
        return false;
    }
    trong_da_giac(diem_trong(a), &b.diem) || trong_da_giac(diem_trong(b), &a.diem) || cat_nhau(a, b)
}

/// Bien: mọi lỗi biên dạng + số lỗ nhỏ (chu vi ≤ π·30) / lớn.
/// Biên ngoài + các lỗ (đa giác đã làm phẳng) khi không lỗi.
type HinhTam = Option<(Vec<P>, Vec<Vec<P>>)>;

/// NetPhuNgoaiHinh: nét 3-KEGAKI / 4-SHT có điểm ngoài biên ngoài (quá dung sai) → file A có nét lạc ngoài tấm.
fn net_phu_ngoai_hinh(d: &DuLieuHinh, ngoai: &[P], tol: f64) -> Vec<String> {
    let sai = tol.max(0.1);
    let ngoai_p = |p: &P| !trong_da_giac(*p, ngoai) && (0..ngoai.len()).all(|i| kc_doan(*p, ngoai[i], ngoai[(i + 1) % ngoai.len()]) > sai);
    let mut lop: Vec<String> = Vec::new();
    for (l, diem, _) in &d.net_phu {
        let l = l.to_uppercase();
        if diem.iter().any(ngoai_p) && !lop.contains(&l) {
            lop.push(l);
        }
    }
    lop.into_iter()
        .map(|l| format!("Nét {l}{} nằm ngoài hình chính. Xoá hoặc dời vào trong tấm.", if l == "4-SHT" { " (スリット)" } else { " (ケガキ)" }))
        .collect()
}

fn bien(d: &DuLieuHinh, tol: f64) -> (Vec<String>, i32, i32, HinhTam) {
    let mut kq = Vec::new();
    let khac = |v: &[(String, Hop)]| {
        let mut s: Vec<&str> = Vec::new();
        for (x, _) in v {
            if !s.contains(&x.as_str()) {
                s.push(x);
            }
        }
        s.join(", ")
    };
    if !d.sai_kakou.is_empty() {
        kq.push(format!("0-KAKOU có đối tượng không hợp lệ: {}", khac(&d.sai_kakou)));
    }
    if !d.sai_fname.is_empty() {
        kq.push(format!("2-F-NAME có đối tượng không hợp lệ: {}", khac(&d.sai_fname)));
    }
    if !d.net_trang_sai_lop.is_empty() {
        kq.push(format!("Nét màu trắng sai layer: {}. Chuyển sang 0-KAKOU.", khac(&d.net_trang_sai_lop)));
    }
    if d.net.is_empty() {
        kq.push("Khung chưa có nét cắt (layer 0-KAKOU).".into());
        return (kq, 0, 0, None);
    }
    let bang0: Vec<usize> = d.net.iter().filter(|n| n.loai != "CIRCLE" && !n.kin && kc(n.dau(), n.cuoi()) <= EPS && n.do_dai <= EPS).map(|n| n.id).collect();
    if !bang0.is_empty() {
        kq.push(format!("Có {} nét dài bằng 0. Xoá các nét này.", bang0.len()));
    }
    let net: Vec<&NetCat> = d.net.iter().filter(|n| !bang0.contains(&n.id)).collect();
    let tu = diem_tu(&net, tol);
    if !tu.is_empty() {
        kq.push("Nét cắt bị hở hoặc chồng nhau. Nối lại cho kín.".into());
    }
    let (nhom, ho, nhom_ho) = nhom_vong(&net, tol);
    if !ho.is_empty() && tu.is_empty() {
        kq.push("Biên dạng chưa khép kín. Nối lại cho kín.".into());
    }
    let mut vong = Vec::new();
    let mut hong: Vec<usize> = Vec::new();
    for g in &nhom {
        match tao_vong(&net, g, tol) {
            Some(v) => vong.push(v),
            None => hong.extend(g),
        }
    }
    if !hong.is_empty() {
        kq.push("Biên dạng tự cắt nhau. Sửa lại nét cắt.".into());
    }
    // OrderByDescending(...).First(): diện tích lớn nhất, bằng nhau thì cái đầu tiên
    let mut ngoai_i = None;
    for (i, v) in vong.iter().enumerate() {
        if ngoai_i.is_none_or(|j: usize| v.dien_tich > vong[j].dien_tich) {
            ngoai_i = Some(i);
        }
    }
    let Some(ni) = ngoai_i else {
        if kq.is_empty() {
            kq.push("Không xác định được biên ngoài của tấm.".into());
        }
        return (kq, 0, 0, None);
    };
    let ngoai = &vong[ni];
    let tin_bien_ngoai = hong.iter().chain(nhom_ho.iter().flatten()).all(|&i| {
        let h = hop_net(net[i]);
        h.0 >= ngoai.min_x && h.2 <= ngoai.max_x && h.1 >= ngoai.min_y && h.3 <= ngoai.max_y
    });
    let lo: Vec<&Vong> = if tin_bien_ngoai {
        let mut thua = false;
        let mut lo = Vec::new();
        for (i, v) in vong.iter().enumerate() {
            if i == ni {
                continue;
            }
            if nam_trong_vong(v, ngoai) {
                lo.push(v);
            } else {
                thua = true;
            }
        }
        if thua {
            kq.push("Có nét thừa hoặc lỗ cắt qua biên tấm.".into());
        }
        lo
    } else {
        vong.iter().collect()
    };
    let chong = (0..lo.len()).any(|i| (i + 1..lo.len()).any(|j| lan_chong(lo[i], lo[j])));
    if chong {
        kq.push("Có lỗ trùng hoặc chồng nhau. Xoá bớt hoặc sửa lại.".into());
    }
    if !kq.is_empty() {
        return (kq, 0, 0, None);
    }
    let chu_vi30 = std::f64::consts::PI * 30.0;
    let nho = lo.iter().filter(|v| v.chu_vi <= chu_vi30 + EPS).count() as i32;
    (kq, nho, lo.len() as i32 - nho, Some((ngoai.diem.clone(), lo.iter().map(|v| v.diem.clone()).collect())))
}

// ── Đường bẻ ──

struct NhomBe {
    dir_x: f64,
    dir_y: f64,
    base_x: f64,
    base_y: f64,
    min: f64,
    max: f64,
    doan: Vec<(f64, f64)>,
}
impl NhomBe {
    fn dai(&self) -> i32 {
        (self.max - self.min + 0.5).trunc() as i32
    }
    fn chieu(&self, x: f64, y: f64) -> f64 {
        (x - self.base_x) * self.dir_x + (y - self.base_y) * self.dir_y
    }
}

fn huong_be(b: &NetBe) -> Option<P> {
    let (dx, dy) = (b.x2 - b.x1, b.y2 - b.y1);
    let l = (dx * dx + dy * dy).sqrt();
    if l <= 0.0 {
        return None;
    }
    let (dx, dy) = (dx / l, dy / l);
    Some(if dx < 0.0 || (dx.abs() <= 1e-12 && dy < 0.0) { (-dx, -dy) } else { (dx, dy) })
}

fn nhom_duong_be(be: &[NetBe]) -> Vec<NhomBe> {
    let mut kq: Vec<NhomBe> = Vec::new();
    for b in be {
        let Some(h) = huong_be(b) else { continue };
        let g = kq.iter().position(|x| {
            (x.dir_x * h.1 - x.dir_y * h.0).abs() <= BE_TOL
                && ((b.x1 - x.base_x) * x.dir_y - (b.y1 - x.base_y) * x.dir_x).abs() <= BE_TOL
                && ((b.x2 - x.base_x) * x.dir_y - (b.y2 - x.base_y) * x.dir_x).abs() <= BE_TOL
        });
        match g {
            None => {
                let mut g = NhomBe { dir_x: h.0, dir_y: h.1, base_x: b.x1, base_y: b.y1, min: 0.0, max: 0.0, doan: Vec::new() };
                let c = g.chieu(b.x2, b.y2);
                g.min = c.min(0.0);
                g.max = c.max(0.0);
                g.doan.push((g.min, g.max));
                kq.insert(0, g);
            }
            Some(i) => {
                let g = &mut kq[i];
                let (p, q) = (g.chieu(b.x1, b.y1), g.chieu(b.x2, b.y2));
                g.min = g.min.min(p.min(q));
                g.max = g.max.max(p.max(q));
                g.doan.insert(0, (p.min(q), p.max(q)));
            }
        }
    }
    kq
}

fn cong(ds: &mut Vec<(i32, i32)>, dai: i32, so: i32) {
    match ds.iter().position(|x| x.0 == dai) {
        Some(i) => ds[i].1 += so,
        None => ds.push((dai, so)),
    }
}

fn duong_be(d: &DuLieuHinh, chu_quanh: &[ChuHinh], dan: &[GhiChuDan], fname: &str, canh_bao: &mut Vec<String>) -> Vec<(i32, i32)> {
    let nhom = nhom_duong_be(&d.be);
    let mut kq = Vec::new();
    if !co_poshi(fname) {
        for g in &nhom {
            cong(&mut kq, g.dai(), 1);
        }
    } else if !fname.contains("V=") && !co_shimame(fname) {
        for g in &nhom {
            cong(&mut kq, g.dai(), 2);
        }
    } else {
        let (mut thieu, mut it) = (false, false);
        for g in &nhom {
            let ghi_chu = ky_hieu_cua(g, chu_quanh, dan);
            let co_nhan = ghi_chu.iter().any(|a| co_poshi(&a.0));
            let co_khac = ghi_chu.iter().any(|a| !co_poshi(&a.0));
            let so_doan = g.doan.len();
            if co_nhan && !co_khac {
                if so_doan > 1 && ghi_chu.len() < so_doan {
                    it = true;
                }
                cong(&mut kq, g.dai(), 2);
            } else if !co_nhan {
                if ghi_chu.is_empty() {
                    thieu = true;
                }
                cong(&mut kq, g.dai(), 1);
            } else if so_doan == 1 {
                canh_bao.push("Đường bẻ vừa có ký hiệu thường vừa có nhấn 1 lần.".into());
                cong(&mut kq, g.dai(), 1);
            } else if ghi_chu.len() == so_doan {
                for s in &g.doan {
                    let giua = (s.0 + s.1) / 2.0;
                    // OrderBy(...).First(): khoảng cách nhỏ nhất, bằng nhau thì cái đầu tiên
                    let mut gan = &ghi_chu[0];
                    for a in &ghi_chu {
                        if (g.chieu(a.1, a.2) - giua).abs() < (g.chieu(gan.1, gan.2) - giua).abs() {
                            gan = a;
                        }
                    }
                    cong(&mut kq, (s.1 - s.0 + 0.5).trunc() as i32, if co_poshi(&gan.0) { 2 } else { 1 });
                }
            } else {
                // chạy tự động không có người gõ: như bấm Esc
                canh_bao.push("Chưa nhập số đường nhấn 1 lần, đang tính là bẻ thường.".into());
                cong(&mut kq, g.dai(), so_doan as i32);
            }
        }
        if thieu {
            canh_bao.push("Đường bẻ thiếu ký hiệu.".into());
        }
        if it {
            canh_bao.push("Đường bẻ có ít ký hiệu hơn số đoạn.".into());
        }
    }
    // OrderByDescending: ổn định
    kq.sort_by(|a, b| b.0.cmp(&a.0));
    kq
}

fn ky_hieu_cua(g: &NhomBe, chu_quanh: &[ChuHinh], dan: &[GhiChuDan]) -> Vec<(String, f64, f64)> {
    let (x1, y1) = (g.base_x + g.dir_x * g.min, g.base_y + g.dir_y * g.min);
    let (x2, y2) = (g.base_x + g.dir_x * g.max, g.base_y + g.dir_y * g.max);
    let mut kq = Vec::new();
    for c in chu_quanh {
        if !cung_lop(&c.lop, LOP_FNAME) && !c.noi_dung.is_empty() && doan_cham_hop(x1, y1, x2, y2, c.min_x, c.min_y, c.max_x, c.max_y) {
            kq.push((c.noi_dung.clone(), (c.min_x + c.max_x) / 2.0, (c.min_y + c.max_y) / 2.0));
        }
    }
    for a in dan {
        let Some(nd) = a.noi_dung.as_deref().filter(|s| !s.is_empty()) else { continue };
        if cung_lop(&a.lop, LOP_FNAME) {
            continue;
        }
        if let Some(m) = a.mui.iter().find(|m| kc_doan(**m, (x1, y1), (x2, y2)) <= 5.0) {
            kq.push((nd.to_string(), m.0, m.1));
        }
    }
    kq
}

#[allow(clippy::too_many_arguments)]
fn doan_cham_hop(x1: f64, y1: f64, x2: f64, y2: f64, min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> bool {
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    let (dx, dy) = (x2 - x1, y2 - y1);
    let mut cat = |p: f64, q: f64| -> bool {
        if p == 0.0 {
            return q >= 0.0;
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
        true
    };
    cat(-dx, x1 - min_x) && cat(dx, max_x - x1) && cat(-dy, y1 - min_y) && cat(dy, max_y - y1)
}

// ── Loại gia công, Tapu, Sara ──

static RX_U: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\U\+([0-9A-Fa-f]{4})").unwrap());
static RX_SARA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("\u{76BF}\\s*(\u{30E2}\u{30DF}|\u{3082}\u{307F}|\u{63C9}|\u{52A0}\u{5DE5}|\u{53D6}|\u{30B6}\u{30B0}\u{30EA}|\u{3056}\u{3050}\u{308A})|\u{30B5}\u{30E9}\\s*(\u{30E2}\u{30DF}|\u{3082}\u{307F}|\u{63C9}|\u{52A0}\u{5DE5}|\u{53D6})|\u{3055}\u{3089}\u{3082}\u{307F}").unwrap()
});
static RX_TAPU: LazyLock<Regex> = LazyLock::new(|| Regex::new("(?i)\u{30BF}\u{30C3}\u{30D7}|\\bTAP\\b").unwrap());
static RX_MA_MTEXT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\[A-OQ-Za-z][^;\\]*;|[{}]").unwrap());
static RX_TICH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(\d+)\s*[xX×*]\s*(\d+)\s*[-‐−–ー]").unwrap());
static RX_DAU_SO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(\d+)\s*(?:[-‐−–ー]|[xX×*]\s*[∅φΦØøMm%])").unwrap());
static RX_DONG_LO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\d+\s*(?:[xX×*]\s*\d+\s*)?[-‐−–ーxX×*]\s*(?:[∅φΦØø]|%%[Cc]|[Mm]\d)").unwrap());
static RX_CHO_SO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("(\\d+)\\s*(?:\u{7B87}\u{6240}|\u{30F6}\u{6240}|\u{304B}\u{6240}|\u{30AB}\u{6240}|\u{30B1}\u{6240}|\u{500B}\u{6240})").unwrap());

fn giai_ma(s: &str) -> String {
    RX_U.replace_all(s, |c: &regex::Captures| u32::from_str_radix(&c[1], 16).ok().and_then(char::from_u32).map(String::from).unwrap_or_default())
        .into_owned()
}

fn co_poshi(s: &str) -> bool {
    giai_ma(s).contains(POSHI) || s.contains("\\U+767A")
}
fn co_shimame(s: &str) -> bool {
    giai_ma(s).contains(SHIMAME) || s.contains("\\U+30B7")
}

fn chuan_chu(s: &str) -> String {
    RX_MA_MTEXT.replace_all(&giai_ma(s), "").nfkc().collect()
}

pub fn dem_ghi_chu(chu: &[String], loai: &Regex) -> i32 {
    let mut tong = 0;
    for c in chu {
        let dong: Vec<String> = chuan_chu(&c.replace("\\P", "\n")).split('\n').map(String::from).collect();
        for i in 0..dong.len() {
            if !loai.is_match(&dong[i]) {
                continue;
            }
            let mut so = so_lo_ghi(&dong[i]);
            if so.is_none() && i > 0 && RX_DONG_LO.is_match(&dong[i - 1]) && !RX_SARA.is_match(&dong[i - 1]) && !RX_TAPU.is_match(&dong[i - 1]) {
                so = so_lo_ghi(&dong[i - 1]);
            }
            tong += so.unwrap_or(1);
        }
    }
    tong
}

pub fn dem_sara(chu: &[String]) -> i32 {
    dem_ghi_chu(chu, &RX_SARA)
}
pub fn dem_tapu(chu: &[String]) -> i32 {
    dem_ghi_chu(chu, &RX_TAPU)
}

fn so_lo_ghi(dong: &str) -> Option<i32> {
    if let Some(m) = RX_TICH.captures(dong) {
        if let (Ok(a), Ok(b)) = (m[1].parse::<i32>(), m[2].parse::<i32>()) {
            if a > 0 && b > 0 && a <= 1000 && b <= 1000 {
                return Some(a * b);
            }
        }
    }
    let m = RX_DAU_SO.captures(dong).or_else(|| RX_CHO_SO.captures(dong))?;
    m[1].parse::<i32>().ok().filter(|n| *n > 0)
}

pub fn loai_gia_cong(chu: &[ChuHinh], co_duong_be: bool, co_tapu: bool, co_sara: bool) -> String {
    let (mut m, mut pitchi, mut t, mut s, mut k) = (co_duong_be, false, co_tapu, co_sara, false);
    for c in chu {
        let v = giai_ma(&c.noi_dung);
        let hoa = v.to_uppercase();
        if hoa.contains("V=") || hoa.contains("U=") || hoa.contains("P=") || hoa.contains("R=") || co_poshi(&c.noi_dung) || (co_shimame(&c.noi_dung) && v.contains(HIKISHIRO)) {
            m = true;
        }
        if v.contains(MAGE_KAKUDO) {
            pitchi = true;
        }
        let cc = chuan_chu(&c.noi_dung);
        if RX_TAPU.is_match(&cc) {
            t = true;
        }
        if RX_SARA.is_match(&cc) {
            s = true;
        }
        if v.contains(KAISAKI) {
            k = true;
        }
    }
    let mut kq = Vec::new();
    for (co, ten) in [(m, "m"), (pitchi, "m(pitchi)"), (t, "t"), (s, "s"), (k, "k")] {
        if co {
            kq.push(ten);
        }
    }
    kq.join(", ")
}

// ── Cuộn (LoaiCuonTuHinh) ──

const DUNG_SAI_TAM: f64 = 0.5;
const DUNG_SAI_DAY: f64 = 0.2;
const DUNG_SAI_GOC: f64 = 1.0;
const DUNG_SAI_CUON: f64 = 2.0;
const GOC_TIEP_TUYEN: f64 = 3.0;

static RX_V: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^V=(?<dao>\d+(?:\.\d+)?)-(?<d>-?\d+(?:\.\d+)?)\((?<g>\d+(?:\.\d+)?)°\)$").unwrap());
static RX_SIMA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^シマ目[外内]\s*V(?<dao>\d+(?:\.\d+)?)引代\s*(?<d>-?\d+(?:\.\d+)?)\s*\((?<g>\d+(?:\.\d+)?)°\)$").unwrap());

/// KiemTraFname.DocV → (góc, denta) của dòng bẻ "V=6-1.2(90°)" / "シマ目外 V6引代 1.2(90°)".
pub fn doc_v(dong: &str) -> Option<(f64, f64)> {
    let t = dong.trim();
    let m = RX_V.captures(t).or_else(|| RX_SIMA.captures(t))?;
    Some((m["g"].parse().ok()?, m["d"].parse().ok()?))
}

/// PhanTichKhung.BeTuFname.
pub fn be_tu_fname(dong: &[String]) -> Vec<(f64, f64)> {
    dong.iter().filter_map(|x| doc_v(x)).filter(|x| x.0 > 0.0).collect()
}

pub fn loai_cuon_tu_hinh(cung: &[CungHinh], x: f64, y: f64, do_day: f64, doan: &[NetBe], be: &[(f64, f64)]) -> Option<&'static str> {
    let mut kq = None;
    for a in cung {
        for b in cung {
            let lech_goc = DUNG_SAI_GOC + (2.0 * do_day / b.r.max(1e-9)).to_degrees();
            if a.r <= b.r || (a.r - b.r - do_day).abs() > DUNG_SAI_DAY || (a.goc - b.goc).abs() > lech_goc {
                continue;
            }
            if (a.cx - b.cx).abs() > DUNG_SAI_TAM || (a.cy - b.cy).abs() > DUNG_SAI_TAM {
                continue;
            }
            let goc = a.goc.max(b.goc);
            let dai = goc.to_radians() * (a.r + b.r) / 2.0;
            // shortcut: R < 10t coi là góc bẻ (130581-4-1: R9, t6), như bản C#
            let co_thang = if goc >= 359.0 || a.r < 10.0 * do_day { dai } else { dai + phan_thang(a, b, doan, do_day, be) };
            if ![dai, co_thang].iter().any(|l| (x - l).abs() <= DUNG_SAI_CUON || (y - l).abs() <= DUNG_SAI_CUON) {
                continue;
            }
            if goc >= 359.0 {
                return Some("r2");
            }
            kq = Some("r1");
        }
    }
    kq
}

fn net_tai_dau<'a>(c: &CungHinh, px: f64, py: f64, doan: &'a [NetBe], do_day: f64) -> (Option<&'a NetBe>, f64, f64) {
    let mut kq: (Option<&NetBe>, f64, f64) = (None, 0.0, 0.0);
    let (rx, ry) = (px - c.cx, py - c.cy);
    let r = (rx * rx + ry * ry).sqrt();
    for d in doan {
        let cham1 = (d.x1 - px).abs() <= DUNG_SAI_TAM && (d.y1 - py).abs() <= DUNG_SAI_TAM;
        if !cham1 && ((d.x2 - px).abs() > DUNG_SAI_TAM || (d.y2 - py).abs() > DUNG_SAI_TAM) {
            continue;
        }
        let (dx, dy) = (d.x2 - d.x1, d.y2 - d.y1);
        let l = (dx * dx + dy * dy).sqrt();
        if l <= 1.5 * do_day || l <= kq.1 || r < 1e-9 {
            continue;
        }
        let lech = ((dx * rx + dy * ry).abs() / (l * r)).min(1.0).asin().to_degrees();
        kq = (Some(d), l, lech);
    }
    kq
}

fn song_song(p: &NetBe, q: &NetBe) -> bool {
    let (ax, ay, bx, by) = (p.x2 - p.x1, p.y2 - p.y1, q.x2 - q.x1, q.y2 - q.y1);
    (ax * by - ay * bx).abs() <= 0.02 * (ax * ax + ay * ay).sqrt() * (bx * bx + by * by).sqrt()
}

fn denta(be: &[(f64, f64)], goc: f64) -> Option<f64> {
    be.iter().find(|v| (v.0 - goc).abs() <= DUNG_SAI_GOC).map(|v| v.1)
}

fn dau_kia(d: &NetBe, gan: P) -> P {
    if (d.x1 - gan.0).abs() + (d.y1 - gan.1).abs() <= (d.x2 - gan.0).abs() + (d.y2 - gan.1).abs() {
        (d.x2, d.y2)
    } else {
        (d.x1, d.y1)
    }
}

fn net_noi<'a>(doan: &'a [NetBe], p: P, bo: &NetBe, do_day: f64) -> Option<&'a NetBe> {
    let (mut kq, mut dai) = (None, 0.0);
    for d in doan {
        if std::ptr::eq(d, bo) {
            continue;
        }
        let cham = ((d.x1 - p.0).abs() <= DUNG_SAI_TAM && (d.y1 - p.1).abs() <= DUNG_SAI_TAM) || ((d.x2 - p.0).abs() <= DUNG_SAI_TAM && (d.y2 - p.1).abs() <= DUNG_SAI_TAM);
        let l = ((d.x2 - d.x1).powi(2) + (d.y2 - d.y1).powi(2)).sqrt();
        if cham && l > 1.5 * do_day && l > dai {
            kq = Some(d);
            dai = l;
        }
    }
    kq
}

#[allow(clippy::too_many_arguments)]
fn do_chan<'a>(mut fa: &'a NetBe, mut qa: P, mut fb: &'a NetBe, mut qb: P, doan: &'a [NetBe], do_day: f64, be: &[(f64, f64)]) -> Option<f64> {
    let mut tong = 0.0;
    for _ in 0..8 {
        let (ea, eb) = (dau_kia(fa, qa), dau_kia(fb, qb));
        let (mut ux, mut uy) = (ea.0 - qa.0, ea.1 - qa.1);
        let l = (ux * ux + uy * uy).sqrt();
        if l < 1e-9 {
            return None;
        }
        ux /= l;
        uy /= l;
        let chieu: Vec<f64> = [qa, ea, qb, eb].iter().map(|p| (p.0 - qa.0) * ux + (p.1 - qa.1) * uy).collect();
        tong += chieu.iter().cloned().fold(f64::MIN, f64::max) - chieu.iter().cloned().fold(f64::MAX, f64::min);
        let (ga, gb) = (net_noi(doan, ea, fa, do_day), net_noi(doan, eb, fb, do_day));
        let (Some(ga), Some(gb)) = (ga, gb) else { return Some(tong) };
        if std::ptr::eq(ga, gb) || !song_song(ga, gb) {
            return Some(tong);
        }
        let ka = dau_kia(ga, ea);
        let (vx, vy) = (ka.0 - ea.0, ka.1 - ea.1);
        let lv = (vx * vx + vy * vy).sqrt();
        let lech_chan = ((ux * vx + uy * vy) / lv.max(1e-9)).clamp(-1.0, 1.0).acos().to_degrees();
        if lech_chan > GOC_TIEP_TUYEN {
            tong -= 2.0 * denta(be, 180.0 - lech_chan)?;
        }
        fa = ga;
        fb = gb;
        qa = ea;
        qb = eb;
    }
    Some(tong)
}

fn phan_thang(a: &CungHinh, b: &CungHinh, doan: &[NetBe], do_day: f64, be: &[(f64, f64)]) -> f64 {
    let mut tong = 0.0;
    for (px, py) in [(a.x1, a.y1), (a.x2, a.y2)] {
        let dau1 = (b.x1 - px).abs() + (b.y1 - py).abs() <= (b.x2 - px).abs() + (b.y2 - py).abs();
        let qb = if dau1 { (b.x1, b.y1) } else { (b.x2, b.y2) };
        let na = net_tai_dau(a, px, py, doan, do_day);
        let nb = net_tai_dau(b, qb.0, qb.1, doan, do_day);
        let (Some(fa), Some(fb)) = (na.0, nb.0) else { continue };
        if std::ptr::eq(fa, fb) {
            continue;
        }
        if na.2 <= GOC_TIEP_TUYEN && nb.2 <= GOC_TIEP_TUYEN {
            if (na.1 - nb.1).abs() <= DUNG_SAI_CUON {
                tong += (na.1 + nb.1) / 2.0;
            }
            continue;
        }
        if na.2 <= GOC_TIEP_TUYEN || nb.2 <= GOC_TIEP_TUYEN || !song_song(fa, fb) {
            continue;
        }
        let Some(dt) = denta(be, 180.0 - (na.2 + nb.2) / 2.0) else { continue };
        if let Some(chan) = do_chan(fa, (px, py), fb, qb, doan, do_day, be) {
            tong += chan - 2.0 * dt;
        }
    }
    tong
}

/// CsvXuat.LoaiCuon (CSV--coil-type): "R2" → "2", "R1" → "1", không có → "0" (tìm chữ, không phân biệt hoa thường).
pub fn loai_cuon(loai: &str) -> &'static str {
    let u = loai.to_uppercase();
    if u.contains("R2") {
        "2"
    } else if u.contains("R1") {
        "1"
    } else {
        "0"
    }
}

/// ThemCuonTuHinh: tấm chưa có r1 / r2 → thêm nếu trong khung có mặt cắt cuộn khớp kích thước tấm.
pub fn them_cuon_tu_hinh(tt: &mut ThongTinTam, x: &str, y: &str, t: &str, d: &DuLieuHinh, be: &[(f64, f64)]) {
    if loai_cuon(&tt.loai_gia_cong) != "0" {
        return;
    }
    let (Ok(x), Ok(y), Ok(day)) = (x.parse::<f64>(), y.parse::<f64>(), t.trim().parse::<f64>()) else { return };
    if let Some(r) = loai_cuon_tu_hinh(&d.cung_mat_cat, x, y, day, &d.doan_mat_cat, be) {
        tt.loai_gia_cong = if tt.loai_gia_cong.is_empty() { r.to_string() } else { format!("{}, {r}", tt.loai_gia_cong) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dem_sara_tapu_nhu_ghi_chu() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(dem_sara(&s(&["2x2-∅8孔皿モミ"])), 4);
        assert_eq!(dem_sara(&s(&["4-φ8皿もみ"])), 4);
        assert_eq!(dem_sara(&s(&["皿モミ 3箇所"])), 3);
        assert_eq!(dem_sara(&s(&["5-∅6.8\\P皿加工(∅12.8)"])), 5);
        assert_eq!(dem_sara(&s(&["皿小ネジ"])), 0);
        assert_eq!(dem_tapu(&s(&["4-M5タップ", "5×2-M12タップ"])), 14);
        assert_eq!(dem_tapu(&s(&["ﾀｯﾌﾟ"])), 1);
    }

    #[test]
    fn doc_v_va_loai() {
        assert_eq!(doc_v("V=6-1.2(90°)"), Some((90.0, 1.2)));
        assert_eq!(doc_v("シマ目外 V6引代 1.2(90°)"), Some((90.0, 1.2)));
        let c = |s: &str| ChuHinh { lop: "x".into(), noi_dung: s.into(), min_x: 0.0, min_y: 0.0, max_x: 0.0, max_y: 0.0 };
        assert_eq!(loai_gia_cong(&[c("V=6-1.2(90°)"), c("曲げ角度"), c("4-M5タップ")], false, false, false), "m, m(pitchi), t");
    }

    #[test]
    fn lo_va_bien() {
        // tấm 100×50 với 1 lỗ tròn R5 (nhỏ) và 1 lỗ R20 (lớn)
        let canh = |id, a: P, b: P| NetCat { id, loai: "LINE", kin: false, do_dai: kc(a, b), diem: vec![a, b] };
        let tron = |id, cx, cy, r: f64| NetCat {
            id,
            loai: "CIRCLE",
            kin: true,
            do_dai: 2.0 * std::f64::consts::PI * r,
            diem: lam_phang_cung(cx, cy, r, 0.0, 2.0 * std::f64::consts::PI),
        };
        let d = DuLieuHinh {
            net: vec![
                canh(0, (0.0, 0.0), (100.0, 0.0)),
                canh(1, (100.0, 0.0), (100.0, 50.0)),
                canh(2, (100.0, 50.0), (0.0, 50.0)),
                canh(3, (0.0, 50.0), (0.0, 0.0)),
                tron(4, 20.0, 25.0, 5.0),
                tron(5, 65.0, 25.0, 20.0),
            ],
            ..Default::default()
        };
        let (loi, nho, lon, _) = bien(&d, DUNG_SAI_KHE_HO);
        assert!(loi.is_empty(), "{loi:?}");
        assert_eq!((nho, lon), (1, 1));
    }

    #[test]
    fn duong_be_gom_theo_duong() {
        let b = |x1, y1, x2, y2| NetBe { x1, y1, x2, y2 };
        let d = DuLieuHinh { be: vec![b(0.0, 10.0, 100.0, 10.0), b(0.0, 30.0, 40.0, 30.0), b(60.0, 30.0, 100.0, 30.0)], ..Default::default() };
        let mut cb = Vec::new();
        assert_eq!(duong_be(&d, &[], &[], ",N=1", &mut cb), vec![(100, 2)]);
    }

    // các ca của TestHinh.cs (bản C#)
    fn be_cua(be: Vec<NetBe>, fname: &str, quanh: &[ChuHinh]) -> (String, Vec<String>) {
        let d = DuLieuHinh { be, ..Default::default() };
        let mut cb = Vec::new();
        let v = duong_be(&d, quanh, &[], fname, &mut cb);
        (v.iter().map(|b| format!("{}x{}", b.0, b.1)).collect::<Vec<_>>().join(";"), cb)
    }

    #[test]
    fn be_nhu_test_cs() {
        let b = |x1, y1, x2, y2| NetBe { x1, y1, x2, y2 };
        assert_eq!(be_cua(vec![b(50.0, 0.0, 50.0, 100.0), b(150.0, 0.0, 150.0, 100.0), b(0.0, 40.0, 30.0, 40.0)], "", &[]).0, "100x2;30x1");
        assert_eq!(be_cua(vec![b(50.0, 0.0, 50.0, 40.0), b(50.0, 60.0, 50.0, 100.0)], "", &[]).0, "100x1");
        assert_eq!(be_cua(vec![b(50.0, 0.0, 50.0, 100.0)], ",N=A-1,発押し", &[]).0, "100x2");
        let ky = ChuHinh { lop: "1-SUNPOU".into(), noi_dung: "発押し".into(), min_x: 45.0, max_x: 55.0, min_y: 40.0, max_y: 50.0 };
        let (v, cb) = be_cua(vec![b(50.0, 0.0, 50.0, 100.0), b(150.0, 0.0, 150.0, 100.0)], ",N=A-1,V=1,発押し", &[ky]);
        assert_eq!((v.as_str(), cb), ("100x3", vec!["Đường bẻ thiếu ký hiệu.".to_string()]));
        let c = |s: &str| ChuHinh { lop: String::new(), noi_dung: s.into(), min_x: 0.0, min_y: 0.0, max_x: 0.0, max_y: 0.0 };
        assert_eq!(loai_gia_cong(&[c("開先施工範囲"), c("M6 タップ"), c("\\U+76BF\\U+3082\\U+307F"), c("曲げ角度 90")], true, false, false), "m, m(pitchi), t, s, k");
        assert_eq!(loai_gia_cong(&[c("v=12")], false, false, false), "m");
        assert_eq!(loai_gia_cong(&[c("N=A")], false, false, false), "");
    }
}
