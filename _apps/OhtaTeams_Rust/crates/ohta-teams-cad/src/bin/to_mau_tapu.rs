//! to-mau-tapu: tô màu lỗ taro (TMT) cho các DXF bằng CadCraft.
//! Dùng: to-mau-tapu <tệp.dxf | thư mục> [--offset 1.0] [--dry-run] [--no-registry]
//! Ghi đè tại chỗ, sao lưu bản gốc thành <tên>.bak (nếu chưa có). Thư mục: mọi *-s.dxf (không *-A.dxf, không "(2)").

use std::path::{Path, PathBuf};

use ohta_teams_cad::to_mau_tapu::{to_mau, CaiDat};

fn danh_sach(p: &Path) -> Vec<PathBuf> {
    if p.is_file() {
        return vec![p.to_path_buf()];
    }
    let mut v: Vec<PathBuf> = std::fs::read_dir(p)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|f| {
            let n = f.file_name().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
            n.ends_with("-s.dxf")
        })
        .collect();
    v.sort();
    v
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (mut duong, mut dry, mut reg) = (None, false, true);
    let mut cd_offset = None;
    let mut i = 0;
    while i < a.len() {
        match a[i].as_str() {
            "--dry-run" => dry = true,
            "--no-registry" => reg = false,
            "--offset" => {
                i += 1;
                cd_offset = a.get(i).and_then(|s| s.parse::<f64>().ok());
            }
            s => duong = Some(PathBuf::from(s)),
        }
        i += 1;
    }
    let Some(duong) = duong else {
        eprintln!("Dùng: to-mau-tapu <tệp.dxf | thư mục> [--offset 1.0] [--dry-run] [--no-registry]");
        std::process::exit(2);
    };
    let mut cd = if reg { CaiDat::tu_registry() } else { CaiDat::default() };
    if let Some(o) = cd_offset {
        cd.offset = o;
    }
    let ds = danh_sach(&duong);
    if ds.is_empty() {
        eprintln!("Không có DXF nào: {}", duong.display());
        std::process::exit(1);
    }
    let mut loi = 0;
    for f in ds {
        let mut d = match ohta_teams_cad::doc(&f) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("LỖI {e}");
                loi += 1;
                continue;
            }
        };
        let kq = to_mau(&mut d, &cd);
        println!("{}: {} khung, {} lỗ tô màu {:?}{}", f.display(), kq.khung, kq.lo_to_mau, kq.theo_co, if kq.co_m20 { "  [CÓ M20: nhắc check]" } else { "" });
        if dry || (kq.lo_to_mau == 0 && kq.da_xoa_hatch_cu == 0) {
            continue;
        }
        let bak = f.with_extension("bak");
        if !bak.exists() {
            if let Err(e) = std::fs::copy(&f, &bak) {
                eprintln!("LỖI sao lưu {}: {e}", bak.display());
                loi += 1;
                continue;
            }
        }
        if let Err(e) = ohta_teams_cad::to_mau_tapu::ghi(&d, &f) {
            eprintln!("LỖI ghi {e}");
            loi += 1;
        }
    }
    std::process::exit(if loi > 0 { 1 } else { 0 });
}
