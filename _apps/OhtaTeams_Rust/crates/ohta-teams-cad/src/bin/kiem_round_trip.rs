//! Phép kiểm round-trip (ADR 0012, Q7): CadCraft mở rồi lưu lại từng `-s.dxf` / `-A.dxf` / `ai\ban_ve\*.dxf` (bản lưu
//! nằm trong thư mục báo cáo, tệp gốc không bị đụng), ezdxf đếm thực thể model space theo LAYER|LOẠI của bản gốc và bản
//! lưu lại. Tệp đạt khi không loại nào bị mất / thêm. Chỉ khi mọi tệp đạt mới được cho CadCraft ghi đè (có .bak).
//! Dùng: kiem-round-trip <thư mục>... [--ra <thư mục báo cáo>]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn can_kiem(p: &Path) -> bool {
    let ten = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
    let trong_ban_ve = p.parent().and_then(|d| d.file_name()).is_some_and(|d| d.eq_ignore_ascii_case("ban_ve"));
    ten.ends_with(".dxf") && (trong_ban_ve || ten.ends_with("-s.dxf") || ten.ends_with("-a.dxf"))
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

type Dem = BTreeMap<String, i64>;

fn bang(v: Option<&BTreeMap<String, serde_json::Value>>) -> Result<Dem, String> {
    let v = v.ok_or("ezdxf không trả kết quả")?;
    if let Some(l) = v.get("!loi") {
        return Err(l.as_str().unwrap_or("?").to_string());
    }
    Ok(v.iter().map(|(k, n)| (k.clone(), n.as_i64().unwrap_or(0))).collect())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut goc = Vec::new();
    let mut ra_dir = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--ra" {
            i += 1;
            ra_dir = args.get(i).map(PathBuf::from);
        } else {
            goc.push(PathBuf::from(&args[i]));
        }
        i += 1;
    }
    if goc.is_empty() {
        eprintln!("Dùng: kiem-round-trip <thư mục>... [--ra <thư mục báo cáo>]");
        std::process::exit(2);
    }
    let ra_dir = ra_dir.unwrap_or_else(|| std::env::temp_dir().join("OHTA_TOOL").join("kiem_round_trip"));
    let rt = ra_dir.join("rt");
    std::fs::create_dir_all(&rt).expect("tạo thư mục báo cáo");
    let mut tep = Vec::new();
    for g in &goc {
        quet(g, &mut tep);
    }
    tep.sort();
    println!("@ {} tệp DXF", tep.len());

    // CadCraft mở + lưu lại (cùng phiên bản DXF với tệp gốc)
    let mut luu: Vec<Result<PathBuf, String>> = Vec::new();
    for (n, p) in tep.iter().enumerate() {
        let f = rt.join(format!("{n:04}.dxf"));
        let r = ohta_teams_cad::doc(p).and_then(|d| cadcraft_io::write(&d, &f).map_err(|e| e.to_string())).and_then(|b| std::fs::write(&f, b).map_err(|e| e.to_string()));
        luu.push(r.map(|_| f));
    }
    let mut ds: Vec<PathBuf> = tep.clone();
    ds.extend(luu.iter().filter_map(|r| r.as_ref().ok().cloned()));
    let ez = match ohta_teams_cad::dem_ezdxf(&ds, &ra_dir) {
        Ok(v) => v,
        Err(e) => {
            println!("#LOI ezdxf: {e}");
            std::process::exit(1);
        }
    };

    let (mut dat, mut truot) = (0, 0);
    let mut mat_tong: BTreeMap<String, i64> = BTreeMap::new();
    let mut md = String::from("# Round-trip CadCraft (mở → lưu lại) so bằng ezdxf\n\n");
    let mut chi_tiet = Vec::new();
    for (p, r) in tep.iter().zip(&luu) {
        let ten = p.display().to_string();
        let kq: Result<Vec<String>, String> = (|| {
            let f = r.as_ref().map_err(|e| format!("CadCraft không lưu được: {e}"))?;
            let a = bang(ez.get(&ten))?;
            let b = bang(ez.get(&f.display().to_string())).map_err(|e| format!("ezdxf không đọc được bản lưu lại: {e}"))?;
            let mut lech = Vec::new();
            for k in a.keys().chain(b.keys()).collect::<std::collections::BTreeSet<_>>() {
                let (x, y) = (a.get(k).copied().unwrap_or(0), b.get(k).copied().unwrap_or(0));
                if x != y {
                    lech.push(format!("{k}: {x} → {y}"));
                    *mat_tong.entry(k.clone()).or_default() += x - y;
                }
            }
            Ok(lech)
        })();
        match kq {
            Ok(l) if l.is_empty() => dat += 1,
            Ok(l) => {
                truot += 1;
                chi_tiet.push(format!("- `{ten}`: {}", l.join("; ")));
            }
            Err(e) => {
                truot += 1;
                chi_tiet.push(format!("- `{ten}`: {e}"));
            }
        }
    }
    md += &format!("{} tệp: **{dat} đạt**, **{truot} trượt**.\n\n", tep.len());
    if !mat_tong.is_empty() {
        md += "## Tổng lệch theo LAYER|LOẠI (dương = bản lưu lại mất bớt)\n\n";
        for (k, v) in &mat_tong {
            md += &format!("- {k}: {v}\n");
        }
        md += "\n";
    }
    md += "## Tệp trượt\n\n";
    md += &chi_tiet.join("\n");
    std::fs::write(ra_dir.join("bao_cao.md"), &md).expect("ghi báo cáo");
    println!("#TM {}", ra_dir.display());
    println!("#KQ {}", serde_json::json!({"so_tep": tep.len(), "dat": dat, "truot": truot, "lech": mat_tong}));
}
