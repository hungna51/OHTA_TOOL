//! Chuyển DWG → DXF bằng CadCraft. DWG lạ có thể làm sập bộ đọc nên CadCraft bắt đọc trong tiến trình con:
//! exe gọi `lam_worker` ngay đầu `main`, khi chuyển thì tự mở một bản của chính nó làm worker.

use crate::{doc, thong_ke};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Tiến trình này được mở làm worker đọc DWG → chạy xong trả mã thoát.
pub fn lam_worker() -> Option<i32> {
    cadcraft_io::dwg_worker::serve_if_asked()
}

#[derive(Debug, serde::Serialize)]
pub struct KetQua {
    pub dxf: PathBuf,
    /// Số thực thể model space trong DXF.
    pub so_thuc_the: usize,
    /// Loại bản ghi CadCraft không giữ được.
    pub bo_qua: BTreeMap<String, usize>,
    pub ghi_chu: Vec<String>,
}

/// `<tên>.dxf` trong `tm`, đã có thì `<tên> (2).dxf`… (không ghi đè).
fn ten_ra(dwg: &Path, tm: &Path) -> PathBuf {
    let ten = dwg.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    (1..).map(|i| tm.join(if i == 1 { format!("{ten}.dxf") } else { format!("{ten} ({i}).dxf") })).find(|p| !p.exists()).unwrap_or_default()
}

/// Chuyển một DWG. `tm` = thư mục ghi (mặc định cạnh DWG). Đọc lại DXF vừa tạo, thiếu / thừa thực thể so với bản đọc
/// từ DWG thì báo lỗi và không để lại tệp.
pub fn chuyen(dwg: &Path, tm: Option<&Path>) -> Result<KetQua, String> {
    let tm = tm.or(dwg.parent()).unwrap_or(Path::new("."));
    chuyen_ra(dwg, ten_ra(dwg, tm))
}

fn la_dwg(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("dwg"))
}

/// `x.dxf` cạnh `x.dwg` đã có và không cũ hơn DWG → khỏi chuyển lại.
fn dxf_con_moi(dwg: &Path) -> bool {
    let sua = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let dxf = dwg.with_extension("dxf");
    sua(&dxf).is_some() && sua(&dxf) >= sua(dwg)
}

/// Tự chuyển DWG khách vừa tải về (ADR 0013): ghi `x.dxf` ngay cạnh `x.dwg` (DXF cũ hơn DWG thì ghi đè — DXF ở đây
/// chỉ là bản chuyển, không ai sửa tay). Bỏ qua tệp không phải DWG / DWG đã có DXF mới. Lỗi không chặn việc tải:
/// trả (các DXF vừa tạo, các cảnh báo "⚠ …").
pub fn tu_chuyen(tep: impl IntoIterator<Item = PathBuf>) -> (Vec<PathBuf>, Vec<String>) {
    let (mut da, mut canh_bao) = (Vec::new(), Vec::new());
    for dwg in tep.into_iter().filter(|p| la_dwg(p) && p.is_file() && !dxf_con_moi(p)) {
        match chuyen_ra(&dwg, dwg.with_extension("dxf")) {
            Ok(k) => da.push(k.dxf),
            Err(e) => canh_bao.push(format!("⚠ không chuyển được {} sang DXF: {e}", dwg.file_name().unwrap_or_default().to_string_lossy())),
        }
    }
    (da, canh_bao)
}

/// `tu_chuyen` cho mọi tệp ngay trong thư mục (thường là `ai\goc`).
pub fn tu_chuyen_thu_muc(tm: &Path) -> (Vec<PathBuf>, Vec<String>) {
    tu_chuyen(std::fs::read_dir(tm).map(|r| r.flatten().map(|e| e.path()).collect::<Vec<_>>()).unwrap_or_default())
}

fn chuyen_ra(dwg: &Path, dxf: PathBuf) -> Result<KetQua, String> {
    if !la_dwg(dwg) {
        return Err(format!("{} không phải .dwg", dwg.display()));
    }
    cadcraft_io::dwg_worker::use_own_worker();
    let d = doc(dwg)?;
    let t = thong_ke(&d);
    let so_thuc_the: usize = t.the.values().sum();
    if so_thuc_the == 0 {
        return Err(format!("{}: model space trống sau khi đọc, không tạo DXF.", dwg.display()));
    }
    let b = cadcraft_io::write_with(&d, "x.dxf", &Default::default()).map_err(|e| e.to_string())?;
    let lai = cadcraft_io::read(&b, "x.dxf").map_err(|e| format!("DXF vừa tạo không đọc lại được: {e}"))?;
    let the2 = thong_ke(&lai).the;
    if the2 != t.the {
        let lech: Vec<String> = t.the.keys().chain(the2.keys().filter(|k| !t.the.contains_key(*k))).filter(|k| t.the.get(*k) != the2.get(*k)).map(|k| format!("{k}: {} → {}", t.the.get(k).unwrap_or(&0), the2.get(k).unwrap_or(&0))).collect();
        return Err(format!("DXF vừa tạo lệch số thực thể, không lưu: {}", lech.join(", ")));
    }
    if let Some(tm) = dxf.parent() {
        std::fs::create_dir_all(tm).map_err(|e| e.to_string())?;
    }
    std::fs::write(&dxf, b).map_err(|e| format!("{}: {e}", dxf.display()))?;
    Ok(KetQua { dxf, so_thuc_the, bo_qua: t.bo_qua, ghi_chu: t.ghi_chu_doc })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn khong_ghi_de_va_tu_choi_tep_khac() {
        let tm = std::env::temp_dir().join(format!("ohta_chuyen_{}", std::process::id()));
        std::fs::create_dir_all(&tm).unwrap();
        assert_eq!(ten_ra(Path::new("a.b.dwg"), &tm), tm.join("a.b.dxf"));
        std::fs::write(tm.join("a.b.dxf"), b"x").unwrap();
        assert_eq!(ten_ra(Path::new("a.b.dwg"), &tm), tm.join("a.b (2).dxf"));
        assert!(chuyen(&tm.join("a.b.dxf"), None).is_err());
        std::fs::remove_dir_all(&tm).unwrap();
    }

    #[test]
    fn tu_chuyen_bo_qua_dxf_moi_va_bao_loi_khong_chan() {
        let tm = std::env::temp_dir().join(format!("ohta_tu_chuyen_{}", std::process::id()));
        std::fs::create_dir_all(&tm).unwrap();
        std::fs::write(tm.join("ghi_chu.pdf"), b"x").unwrap();
        std::fs::write(tm.join("cu.dwg"), b"x").unwrap();
        std::fs::write(tm.join("cu.dxf"), b"x").unwrap(); // DXF ghi sau DWG → còn mới, khỏi chuyển
        std::fs::write(tm.join("hong.dwg"), b"khong phai dwg").unwrap();
        let (da, canh_bao) = tu_chuyen_thu_muc(&tm);
        assert!(da.is_empty());
        assert_eq!(canh_bao.len(), 1, "{canh_bao:?}");
        assert!(canh_bao[0].contains("hong.dwg"));
        assert!(!tm.join("hong.dxf").exists());
        std::fs::remove_dir_all(&tm).unwrap();
    }
}
