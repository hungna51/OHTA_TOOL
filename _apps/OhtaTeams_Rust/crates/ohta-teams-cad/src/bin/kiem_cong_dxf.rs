//! Cổng đọc DXF (ADR 0012): chỉ đọc. Với mỗi `-s.dxf`, `-A.dxf` và `ai\ban_ve\*.dxf` dưới các thư mục
//! đã cho: đếm thực thể theo layer/loại bằng CadCraft và ezdxf, ghi mục bỏ qua, render PNG, rồi viết báo cáo.
//! Dùng: kiem-cong-dxf <thư mục>... [--ra <thư mục báo cáo>] [--khong-png]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ohta_teams_cad::{doc, png, thieu_theo_layer, thong_ke};


fn can_kiem(p: &Path) -> bool {
    let ten = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
    if !ten.ends_with(".dxf") {
        return false;
    }
    let trong_ban_ve = p.parent().and_then(|d| d.file_name()).is_some_and(|d| d.eq_ignore_ascii_case("ban_ve"));
    trong_ban_ve || ten.ends_with("-s.dxf") || ten.ends_with("-a.dxf")
}

fn quet(d: &Path, ra: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(d) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            quet(&p, ra);
        } else if can_kiem(&p) {
            ra.push(p);
        }
    }
}


fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut goc = Vec::new();
    let mut ra_dir = None;
    let mut ve_png = true;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--ra" => {
                i += 1;
                ra_dir = args.get(i).map(PathBuf::from);
            }
            "--khong-png" => ve_png = false,
            a => goc.push(PathBuf::from(a)),
        }
        i += 1;
    }
    if goc.is_empty() {
        eprintln!("Dùng: kiem-cong-dxf <thư mục>... [--ra <thư mục báo cáo>] [--khong-png]");
        std::process::exit(2);
    }
    let ra_dir = ra_dir.unwrap_or_else(|| {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        std::env::temp_dir().join("OHTA_TOOL").join("kiem_cong_dxf").join(t.to_string())
    });
    std::fs::create_dir_all(ra_dir.join("png")).expect("tạo thư mục báo cáo");

    let mut tep = Vec::new();
    for g in &goc {
        quet(g, &mut tep);
    }
    tep.sort();
    println!("@ {} tệp DXF", tep.len());
    let ez = match ohta_teams_cad::dem_ezdxf(&tep, &ra_dir) {
        Ok(v) => v,
        Err(e) => {
            println!("#LOI ezdxf: {e}");
            std::process::exit(1);
        }
    };

    let mut ket_qua = Vec::new();
    let (mut qua, mut truot) = (0usize, 0usize);
    let mut thieu_layer: BTreeMap<String, usize> = BTreeMap::new();
    for (n, p) in tep.iter().enumerate() {
        let ten = p.display().to_string();
        let mut m_ez: BTreeMap<String, usize> = BTreeMap::new();
        let mut loi_ez = None;
        for (k, v) in ez.get(&ten).cloned().unwrap_or_default() {
            if k == "!loi" {
                loi_ez = v.as_str().map(String::from);
            } else {
                m_ez.insert(k, v.as_u64().unwrap_or(0) as usize);
            }
        }
        let (tk, loi_cc, anh) = match doc(p) {
            Ok(d) => {
                let anh = if ve_png {
                    let ap = ra_dir.join("png").join(format!("{n:04}.png"));
                    match png(&d).and_then(|b| std::fs::write(&ap, b).map_err(|e| e.to_string())) {
                        Ok(()) => Some(ap.display().to_string()),
                        Err(e) => Some(format!("lỗi render: {e}")),
                    }
                } else {
                    None
                };
                (Some(thong_ke(&d)), None, anh)
            }
            Err(e) => (None, Some(e), None),
        };
        let thieu = tk.as_ref().map(|t| thieu_theo_layer(&m_ez, &t.the)).unwrap_or_default();
        let dat = loi_cc.is_none() && thieu.is_empty() && tk.as_ref().is_some_and(|t| t.bo_qua.is_empty());
        if dat {
            qua += 1;
        } else {
            truot += 1;
        }
        for (l, k) in &thieu {
            *thieu_layer.entry(l.clone()).or_insert(0) += k;
        }
        // Loại khác nhau (cùng layer) — để người xem biết CadCraft đổi tên loại nào.
        let khac_loai: BTreeMap<String, (usize, usize)> = tk
            .as_ref()
            .map(|t| {
                let mut k: BTreeMap<String, (usize, usize)> = BTreeMap::new();
                for (x, &v) in &m_ez {
                    k.entry(x.clone()).or_default().0 = v;
                }
                for (x, &v) in &t.the {
                    k.entry(x.clone()).or_default().1 = v;
                }
                k.retain(|_, (a, b)| a != b);
                k
            })
            .unwrap_or_default();
        ket_qua.push(serde_json::json!({
            "tep": ten, "dat": dat, "loi_cadcraft": loi_cc, "loi_ezdxf": loi_ez,
            "thieu_theo_layer": thieu,
            "khac_loai": khac_loai.iter().map(|(k, (a, b))| (k.clone(), serde_json::json!({"ezdxf": a, "cadcraft": b}))).collect::<serde_json::Map<_, _>>(),
            "bo_qua": tk.as_ref().map(|t| t.bo_qua.clone()), "ghi_chu_doc": tk.as_ref().map(|t| t.ghi_chu_doc.clone()),
            "png": anh,
        }));
        if (n + 1) % 50 == 0 {
            println!("@ {}/{}", n + 1, tep.len());
        }
    }

    let tong = serde_json::json!({ "so_tep": tep.len(), "dat": qua, "truot": truot, "thieu_theo_layer": thieu_layer, "tep": ket_qua });
    std::fs::write(ra_dir.join("bao_cao.json"), serde_json::to_string_pretty(&tong).unwrap()).expect("ghi bao_cao.json");

    let mut md = format!(
        "# Cổng đọc DXF — CadCraft so với ezdxf\n\n{} tệp: **{} đạt**, **{} trượt**.\n\nCổng mở khi trượt = 0 (không thiếu thực thể trên layer nào, không có mục bỏ qua).\n\n",
        tep.len(), qua, truot
    );
    if !thieu_layer.is_empty() {
        md.push_str("## Thực thể CadCraft thiếu, theo layer\n\n| Layer | Thiếu |\n|---|---|\n");
        for (l, k) in &thieu_layer {
            md.push_str(&format!("| {l} | {k} |\n"));
        }
        md.push('\n');
    }
    md.push_str("## Tệp trượt\n\n");
    for r in ket_qua.iter().filter(|r| r["dat"] == false) {
        md.push_str(&format!("- `{}`", r["tep"].as_str().unwrap_or("")));
        if let Some(e) = r["loi_cadcraft"].as_str() {
            md.push_str(&format!(" — lỗi đọc: {e}"));
        }
        if let Some(m) = r["thieu_theo_layer"].as_object().filter(|m| !m.is_empty()) {
            md.push_str(&format!(" — thiếu {}", serde_json::Value::Object(m.clone())));
        }
        if let Some(m) = r["bo_qua"].as_object().filter(|m| !m.is_empty()) {
            md.push_str(&format!(" — bỏ qua {}", serde_json::Value::Object(m.clone())));
        }
        md.push('\n');
    }
    std::fs::write(ra_dir.join("bao_cao.md"), md).expect("ghi bao_cao.md");
    println!("#TM {}", ra_dir.display());
    println!("#KQ {}", serde_json::json!({"so_tep": tep.len(), "dat": qua, "truot": truot}));
}
