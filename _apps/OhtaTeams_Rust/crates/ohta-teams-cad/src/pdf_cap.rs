//! PDF của CAP trên CadCraft — thay OHTA_CSV_PDF (OHTATOOL, tab PRINT chế độ "frames") + PdfMerger.StampCheckBox:
//! mỗi tấm một trang (cửa sổ = khung Khung_IN, vừa trang, căn giữa), rồi đóng ô 材料寸法チェック ở góc trên-trái
//! và thu nhỏ nội dung xuống dưới (PrintCheckBoxLayout).

use cadcraft_doc::color::Rgb;
use cadcraft_doc::geom::{Bounds2, Vec2};
use cadcraft_doc::{Drawing, PlotStyle, PlotStyleTable, Space};
use cadcraft_io::PdfOptions;
use lopdf::content::{Content, Operation};
use lopdf::{Document, Object, Stream};

/// Khổ giấy mặc định của bản in OHTA (A3), mm theo chiều dọc.
pub const GIAY_MM: (f64, f64) = (297.0, 420.0);
pub const CHU_O_KIEM: &str = "材料寸法チェック";
const O_RONG_CAD: f64 = 150.0;
const O_CAO_CAD: f64 = 50.0;
const MM_PT: f64 = 72.0 / 25.4;

/// Bảng nét: `mau` = ohta_mau.ctb (giữ màu, cyan 4 / trắng 7 in đen — chạy tự động); không thì gro.ctb
/// (03_Guro/plot/gro.ctb: in đen hết, riêng màu 1 đỏ giữ màu đối tượng — in tay).
pub fn bang_net(mau: bool) -> PlotStyleTable {
    let den = |label: &str| {
        let mut s = PlotStyle::object(label);
        s.color = Some(Rgb(0, 0, 0));
        s
    };
    if mau {
        PlotStyleTable::color_dependent("ohta_mau.ctb", "OHTA: mau theo layer, cyan/trang in den", move |i| matches!(i, 4 | 7).then(|| den("x")))
    } else {
        PlotStyleTable::color_dependent("gro.ctb", "OHTA: in den, mau 1 giu mau", move |i| (i != 1).then(|| den("x")))
    }
}

/// PrintCheckBoxLayout.Compute (pt, gốc trên-trái): (ô trái, ô trên, ô rộng, ô cao, vạch chia x, nội dung trái, nội dung trên, tỉ lệ nội dung).
#[allow(clippy::type_complexity)]
pub fn bo_cuc_o_kiem(trang_w: f64, trang_h: f64, khung_w: f64, khung_h: f64) -> (f64, f64, f64, f64, f64, f64, f64, f64) {
    let s = (trang_w / khung_w).min(trang_h / khung_h);
    let (mut w, mut h) = (O_RONG_CAD * s, O_CAO_CAD * s);
    let len = (30.0 * MM_PT / w).max(6.0 * MM_PT / h).max(1.0);
    w *= len;
    h *= len;
    let xuong = (trang_w * 0.45 / w).min(trang_h * 0.18 / h).min(1.0);
    w *= xuong;
    h *= xuong;
    let le = (5.0 * MM_PT).min(trang_w * 0.04).min(trang_h * 0.04);
    let khe = (2.0 * MM_PT).min(trang_h * 0.02);
    let tren_noi_dung = le + h + khe;
    let ti_le = (trang_h - tren_noi_dung).max(1.0) / trang_h;
    let trai_noi_dung = (trang_w - trang_w * ti_le) / 2.0;
    (le, le, w, h, le + w * 0.55, trai_noi_dung, tren_noi_dung, ti_le)
}

fn so(v: f64) -> Object {
    Object::Real(v as f32)
}

/// Đường viền glyph của chữ ô kiểm (MS Gothic), căn giữa trong hộp (gốc dưới-trái, pt), cao chữ ≤ 50% ô, rộng ≤ 88% ô.
fn net_chu_o(x: f64, y: f64, w: f64, h: f64) -> Vec<Vec<Vec2>> {
    let font = cadcraft_fonts::TextFont::resolve("MS Gothic");
    let p = cadcraft_fonts::TextParams::new(Vec2::new(0.0, 0.0), 100.0);
    let (hinh, b) = cadcraft_fonts::place(&font, CHU_O_KIEM, &p);
    let (bw, bh) = (b.max.x - b.min.x, b.max.y - b.min.y);
    if !(bw > 0.0 && bh > 0.0) {
        return Vec::new();
    }
    let k = (h * 0.5 / bh).min(w * 0.88 / bw);
    let (dx, dy) = (x + (w - bw * k) / 2.0 - b.min.x * k, y + (h - bh * k) / 2.0 - b.min.y * k);
    hinh.outlines().into_iter().map(|c| c.into_iter().map(|q| Vec2::new(q.x * k + dx, q.y * k + dy)).collect()).collect()
}

/// Thu nhỏ nội dung trang xuống dưới và vẽ ô kiểm đỏ (StampCheckBox).
fn dong_o_kiem(doc: &mut Document, khung: &[(f64, f64)]) -> Result<(), String> {
    let trang: Vec<_> = doc.get_pages().into_values().collect();
    for (id, (kw, kh)) in trang.into_iter().zip(khung.iter().copied()) {
        let mb = doc.get_object(id).and_then(|o| o.as_dict()).and_then(|d| d.get(b"MediaBox")).and_then(|o| o.as_array()).map_err(|e| e.to_string())?.clone();
        let f = |o: &Object| o.as_float().map(f64::from).or_else(|_| o.as_i64().map(|v| v as f64)).unwrap_or(0.0);
        let (pw, ph) = (f(&mb[2]) - f(&mb[0]), f(&mb[3]) - f(&mb[1]));
        let (bl, bt, bw, bh, chia, tl, _tt, tile) = bo_cuc_o_kiem(pw, ph, kw, kh);
        let net = (bh * 0.04).clamp(0.7, 1.6);
        let by = ph - bt - bh; // gốc dưới-trái
        let mut op = vec![Operation::new("Q", vec![]), Operation::new("q", vec![])];
        op.push(Operation::new("RG", vec![so(1.0), so(0.0), so(0.0)]));
        op.push(Operation::new("rg", vec![so(1.0), so(1.0), so(1.0)]));
        op.push(Operation::new("w", vec![so(net)]));
        op.push(Operation::new("re", vec![so(bl), so(by), so(bw), so(bh)]));
        op.push(Operation::new("B", vec![]));
        op.push(Operation::new("m", vec![so(chia), so(by)]));
        op.push(Operation::new("l", vec![so(chia), so(by + bh)]));
        op.push(Operation::new("S", vec![]));
        let g = 40.0 / 255.0;
        op.push(Operation::new("rg", vec![so(g), so(g), so(g)]));
        for c in net_chu_o(bl, by, chia - bl, bh) {
            for (i, p) in c.iter().enumerate() {
                op.push(Operation::new(if i == 0 { "m" } else { "l" }, vec![so(p.x), so(p.y)]));
            }
            op.push(Operation::new("h", vec![]));
        }
        op.push(Operation::new("f", vec![]));
        op.push(Operation::new("Q", vec![]));
        // nội dung cũ: thu nhỏ theo tỉ lệ, đáy trang giữ nguyên, căn giữa ngang
        let dau = Content { operations: vec![Operation::new("q", vec![]), Operation::new("cm", vec![so(tile), so(0.0), so(0.0), so(tile), so(tl), so(0.0)])] };
        let cuoi = Content { operations: op };
        let id_dau = doc.add_object(Stream::new(lopdf::dictionary! {}, dau.encode().map_err(|e| e.to_string())?));
        let id_cuoi = doc.add_object(Stream::new(lopdf::dictionary! {}, cuoi.encode().map_err(|e| e.to_string())?));
        let page = doc.get_object_mut(id).and_then(|o| o.as_dict_mut()).map_err(|e| e.to_string())?;
        let cu: Vec<Object> = match page.get(b"Contents") {
            Ok(Object::Array(a)) => a.clone(),
            Ok(o) => vec![o.clone()],
            Err(_) => vec![],
        };
        let mut moi = vec![Object::Reference(id_dau)];
        moi.extend(cu);
        moi.push(Object::Reference(id_cuoi));
        page.set("Contents", Object::Array(moi));
    }
    Ok(())
}

/// In các khung (xmin, ymin, xmax, ymax) theo thứ tự, mỗi khung 1 trang A3, ra một tệp PDF.
pub fn in_khung(d: &Drawing, khung: &[(f64, f64, f64, f64)], mau: bool) -> Result<Vec<u8>, String> {
    if khung.is_empty() {
        return Err("Không có khung nào để in.".into());
    }
    let mut d = d.clone();
    let bang = bang_net(mau);
    let ten = bang.name.clone();
    d.plot_style_tables.retain(|t| !t.name.eq_ignore_ascii_case(&ten));
    d.plot_style_tables.push(bang);
    let trang: Vec<(Space, PdfOptions)> = khung
        .iter()
        .map(|&(x0, y0, x1, y1)| {
            // PrintCore.IsPortrait: cao ≥ rộng
            // shortcut: khung đứng in ra trang A3 dọc; ZWCAD in khung đứng xoay 90° trên giấy ngang — đổi khi xưởng cần đúng hướng giấy
            let doc_dung = y1 - y0 >= x1 - x0;
            let o = PdfOptions {
                plot_style_table: Some(ten.clone()),
                paper_mm: Some(GIAY_MM),
                landscape: Some(!doc_dung),
                fit: Some(true),
                center: Some(true),
                lineweights: Some(true),
                compress: true,
                window: Some(Bounds2::new(Vec2::new(x0, y0), Vec2::new(x1, y1))),
                // lề máy in: bỏ lề page setup Model của bản vẽ S, khung vừa trọn trang như bản ZWCAD
                margins: Some([0.0; 4]),
                layers: false,
                ..Default::default()
            };
            (Space::Model, o)
        })
        .collect();
    let chung = PdfOptions { compress: true, layers: false, ..Default::default() };
    let b = cadcraft_io::pdf::pdf_items(&d, &trang, &chung).map_err(|e| e.to_string())?;
    let mut doc = Document::load_mem(&b).map_err(|e| e.to_string())?;
    let kich: Vec<(f64, f64)> = khung.iter().map(|&(x0, y0, x1, y1)| (x1 - x0, y1 - y0)).collect();
    dong_o_kiem(&mut doc, &kich)?;
    let mut ra = Vec::new();
    doc.save_to(&mut ra).map_err(|e| e.to_string())?;
    Ok(ra)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bo_cuc_nhu_cs() {
        // A3 ngang 1190.55 × 841.89 pt, khung 1000 × 600: ô 150×50 CAD × 0.84 → kẹp tối thiểu 30 × 6 mm không đổi
        let (bl, bt, bw, bh, chia, tl, tt, tile) = bo_cuc_o_kiem(1190.55, 841.89, 1000.0, 600.0);
        assert!((bl - 14.17).abs() < 0.01 && (bt - 14.17).abs() < 0.01);
        assert!(bw >= 30.0 * MM_PT - 1e-9 && bh >= 6.0 * MM_PT - 1e-9);
        assert!((chia - (bl + bw * 0.55)).abs() < 1e-9);
        assert!((tt - (bl + bh + 2.0 * MM_PT)).abs() < 1e-6);
        assert!((tile - (841.89 - tt) / 841.89).abs() < 1e-9 && tl > 0.0);
    }
}
