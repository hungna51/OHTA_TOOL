//! So golden luồng xuất CSV (ADR 0012 bước 4c): chép <mã>-s.dxf + data\ + <mã>.csv của mỗi đơn sang thư mục tạm,
//! chạy cap::xuat_csv không tính giá (giữ giá đang có) rồi so <mã>.csv và data\<mã>-data.csv với bản CSVTOOL ghi.
//! Dùng: so-cap <thư mục chứa các đơn> <thư mục tạm> [trai|tren|ten] [chế độ tính]  (cài đặt của máy ghi golden; mặc định ten, 0)

use std::path::{Path, PathBuf};

use ohta_teams_cad::{cap, csv_khung::ma_don, csv_xuat};

const BOM: char = '\u{feff}';

/// Các dòng dữ liệu theo ô; data cũ 35 cột (lisp) bỏ "Loai cuon" (cột 13) — C# tự chuyển sang 34 cột khi mở bản vẽ.
/// Cột cuối (Uu dai cũ / Gia tay mới) không so.
fn o_data(s: &str) -> Vec<Vec<String>> {
    let s = s.trim_start_matches(BOM);
    let cu = s.starts_with(csv_xuat::TIEU_DE35);
    s.lines()
        .skip(1)
        .filter(|d| !d.trim().is_empty())
        .map(|d| {
            let mut o = csv_xuat::tach_o(d);
            if cu {
                o.remove(13);
            }
            o.pop();
            o
        })
        .collect()
}

fn so(a: &Path, b: &Path, la_data: bool) -> Option<String> {
    let (x, y) = (std::fs::read(a).ok()?, std::fs::read(b).unwrap_or_default());
    if x == y {
        return None;
    }
    let (x, y) = (String::from_utf8_lossy(&x).into_owned(), String::from_utf8_lossy(&y).into_owned());
    if la_data && x.trim_start_matches(BOM).starts_with(csv_xuat::TIEU_DE35) {
        let (gx, gy) = (o_data(&x), o_data(&y));
        if gx == gy {
            return None;
        }
        for (i, (p, q)) in gx.iter().zip(gy.iter()).enumerate() {
            if p != q {
                return Some(format!("dòng {} (theo ô): C# {:?}\n           Rust {:?}", i + 2, p.join(","), q.join(",")));
            }
        }
        return Some(format!("số dòng C# {} ≠ Rust {}", gx.len(), gy.len()));
    }
    let (lx, ly): (Vec<&str>, Vec<&str>) = (x.lines().collect(), y.lines().collect());
    for i in 0..lx.len().max(ly.len()) {
        if lx.get(i) != ly.get(i) {
            return Some(format!("dòng {}: C# {:?}\n           Rust {:?}", i + 1, lx.get(i).unwrap_or(&""), ly.get(i).unwrap_or(&"")));
        }
    }
    Some("khác (BOM / xuống dòng)".into())
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (goc, tam) = (PathBuf::from(&a[0]), PathBuf::from(&a[1]));
    let sap_xep = match a.get(2).map(String::as_str) {
        Some("trai") => csv_xuat::KieuSapXep::TraiSangPhai,
        Some("tren") => csv_xuat::KieuSapXep::TrenXuongDuoi,
        _ => csv_xuat::KieuSapXep::ChuCai,
    };
    let (mut don, mut khop) = (0, 0);
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&goc).unwrap().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    dirs.sort();
    for d in dirs {
        let Some(s) = std::fs::read_dir(&d)
            .ok()
            .and_then(|r| r.flatten().map(|e| e.path()).find(|p| p.file_name().unwrap().to_string_lossy().to_lowercase().ends_with("-s.dxf")))
        else {
            continue;
        };
        let ma = ma_don(&s.file_name().unwrap().to_string_lossy());
        let (fd, fc) = (d.join("data").join(format!("{ma}-data.csv")), d.join(format!("{ma}.csv")));
        if !fd.is_file() || !fc.is_file() {
            continue;
        }
        don += 1;
        let t = tam.join(&ma);
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(t.join("data")).unwrap();
        std::fs::copy(&s, t.join(s.file_name().unwrap())).unwrap();
        for e in std::fs::read_dir(d.join("data")).unwrap().flatten() {
            std::fs::copy(e.path(), t.join("data").join(e.file_name())).unwrap();
        }
        std::fs::copy(&fc, t.join(fc.file_name().unwrap())).unwrap();
        let che_do_tinh = a.get(3).and_then(|x| x.parse().ok()).unwrap_or(0);
        let cd = cap::CaiDat { sap_xep, che_do_tinh, ..Default::default() };
        match cap::xuat_csv(&t.join(s.file_name().unwrap()), &cd, &|_| false, None) {
            Err(e) => println!("== {ma}: lỗi {e}"),
            Ok(k) => {
                let lech: Vec<String> = [(&fd, t.join("data").join(format!("{ma}-data.csv")), true), (&fc, t.join(format!("{ma}.csv")), false)]
                    .iter()
                    .filter_map(|(a, b, la_data)| so(a, b, *la_data).map(|x| format!("  {}: {x}", a.file_name().unwrap().to_string_lossy())))
                    .collect();
                if lech.is_empty() {
                    khop += 1;
                }
                println!("== {ma}: {} tấm, {} — {}", k.so_tam, if lech.is_empty() { "khớp" } else { "LỆCH" }, k.trang_thai);
                for x in lech.iter().chain(k.loi.iter().take(3)) {
                    println!("  {x}");
                }
            }
        }
    }
    println!("TỔNG: {don} đơn, {khop} khớp");
}
