//! Cửa duy nhất của OhtaTeams sang CadCraft (ADR 0012): đọc DXF, thống kê thực thể, render PNG.
//! CadCraft đổi API thì chỉ sửa ở đây.

use std::collections::BTreeMap;
use std::path::Path;

pub use cadcraft_doc::Drawing;

pub mod cap;
pub mod csv_hinh;
pub mod csv_khung;
pub mod csv_xuat;
pub mod nguon_gia;
pub mod tinh_gia;

/// Font Nhật của bản vẽ OHTA (`MS PGothic.ttf`, `MS Mincho`) nằm trong .ttc của Windows: CadCraft chỉ tìm
/// được theo tên họ trong thư mục font người dùng (tối đa 200 tệp), nên chép các .ttc đó vào một thư mục riêng.
/// Thiếu font thì CadCraft đo chữ bằng font nét (rộng hơn) → chữ F-name "lọt" ra ngoài khung.
fn thiet_lap_font() {
    static MOT_LAN: std::sync::Once = std::sync::Once::new();
    MOT_LAN.call_once(|| {
        let (Some(win), Some(l)) = (std::env::var_os("WINDIR"), std::env::var_os("LOCALAPPDATA")) else { return };
        let dir = Path::new(&l).join("OHTA_TOOL").join("cadcraft_fonts");
        let _ = std::fs::create_dir_all(&dir);
        for f in ["msgothic.ttc", "msmincho.ttc"] {
            let (tu, toi) = (Path::new(&win).join("Fonts").join(f), dir.join(f));
            if tu.is_file() && !toi.is_file() {
                let _ = std::fs::copy(&tu, &toi);
            }
        }
        cadcraft_fonts::ttf::set_font_dirs(&[dir.to_string_lossy()]);
    });
}

/// Đọc một DXF/DWG bằng CadCraft.
pub fn doc(path: &Path) -> Result<Drawing, String> {
    thiet_lap_font();
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    cadcraft_io::read(&bytes, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Số thực thể model space theo "layer|LOẠI DXF", cộng những gì CadCraft báo là bỏ qua khi đọc.
#[derive(Debug, Default, serde::Serialize)]
pub struct ThongKe {
    pub the: BTreeMap<String, usize>,
    pub bo_qua: BTreeMap<String, usize>,
    pub ghi_chu_doc: Vec<String>,
}

pub fn thong_ke(d: &Drawing) -> ThongKe {
    let mut the = BTreeMap::new();
    for e in d.model.iter() {
        *the.entry(khoa(&e.common.layer, e.kind.dxf_name())).or_insert(0) += 1;
    }
    ThongKe { the, bo_qua: d.skipped_records.clone(), ghi_chu_doc: d.read_notes.clone() }
}

/// Layer so không phân biệt hoa thường như CAD.
pub fn khoa(layer: &str, loai: &str) -> String {
    format!("{}|{}", layer.to_uppercase(), loai.to_uppercase())
}

/// Render model space (vừa khung) ra PNG.
pub fn png(d: &Drawing) -> Result<Vec<u8>, String> {
    cadcraft_io::write(d, "x.png").map_err(|e| e.to_string())
}

/// Thực thể ezdxf thấy mà CadCraft thiếu, gộp theo layer (tên loại có thể khác nhau giữa hai bên,
/// ví dụ POLYLINE 2D ↔ LWPOLYLINE, nên cổng tính theo tổng mỗi layer).
pub fn thieu_theo_layer(ezdxf: &BTreeMap<String, usize>, cc: &BTreeMap<String, usize>) -> BTreeMap<String, usize> {
    let tong = |m: &BTreeMap<String, usize>| {
        let mut t: BTreeMap<String, usize> = BTreeMap::new();
        for (k, n) in m {
            *t.entry(k.split('|').next().unwrap_or("").to_string()).or_insert(0) += n;
        }
        t
    };
    let (a, b) = (tong(ezdxf), tong(cc));
    a.into_iter()
        .filter_map(|(l, n)| {
            let m = b.get(&l).copied().unwrap_or(0);
            (n > m).then(|| (l, n - m))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thieu_tinh_theo_tong_layer() {
        let ez: BTreeMap<String, usize> =
            [(khoa("0-kakou", "POLYLINE"), 2), (khoa("1-SUNPOU", "DIMENSION"), 3)].into_iter().collect();
        let cc: BTreeMap<String, usize> =
            [(khoa("0-KAKOU", "LWPOLYLINE"), 2), (khoa("1-SUNPOU", "DIMENSION"), 1)].into_iter().collect();
        let t = thieu_theo_layer(&ez, &cc);
        assert_eq!(t.len(), 1);
        assert_eq!(t["1-SUNPOU"], 2);
    }

    #[test]
    fn doc_dxf_toi_thieu() {
        let dxf = "0\nSECTION\n2\nENTITIES\n0\nLINE\n8\n0-KAKOU\n10\n0\n20\n0\n11\n10\n21\n0\n0\nENDSEC\n0\nEOF\n";
        let p = std::env::temp_dir().join("ohta_cad_test.dxf");
        std::fs::write(&p, dxf).unwrap();
        let d = doc(&p).unwrap();
        let t = thong_ke(&d);
        assert_eq!(t.the.get(&khoa("0-KAKOU", "LINE")), Some(&1));
        assert!(png(&d).unwrap().starts_with(b"\x89PNG"));
    }
}
