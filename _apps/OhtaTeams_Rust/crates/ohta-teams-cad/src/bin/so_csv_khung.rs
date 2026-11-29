//! So golden phần quét khung (ADR 0012 bước 4): với mỗi đơn có data\<mã>-data.csv (do CSVTOOL trên ZWCAD ghi),
//! quét bản vẽ S bằng CadCraft + csv_khung rồi so N → M, T, X, Y, Q. Chỉ đọc.
//! Dùng: so-csv-khung <thư mục chứa các đơn>...

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ohta_teams_cad::csv_hinh;
use ohta_teams_cad::csv_khung::*;

/// Tách 1 dòng CSV (ngoặc kép, "" là dấu nháy).
fn tach_csv(dong: &str) -> Vec<String> {
    let (mut ra, mut o, mut nhay) = (Vec::new(), String::new(), false);
    let mut it = dong.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '"' if nhay && it.peek() == Some(&'"') => {
                o.push('"');
                it.next();
            }
            '"' => nhay = !nhay,
            ',' if !nhay => ra.push(std::mem::take(&mut o)),
            _ => o.push(c),
        }
    }
    ra.push(o);
    ra
}

/// N → cột so: M, T, X, Y, Q, Lo nho, Lo lon, Tappu, Sara, Loai gia cong, Be1 so, Be1 dai … Be8 dai
type Bo = BTreeMap<String, Vec<String>>;
const TEN_COT: [&str; 10] = ["M", "T", "X", "Y", "Q", "Lo nho", "Lo lon", "Tappu", "Sara", "Loai gia cong"];

/// Loại pitchi là số người dùng chọn (m(non)…): quy về m(pitchi) để so phần đo từ hình.
fn chuan_loai(s: &str) -> String {
    let mut v: Vec<String> = s.split(',').map(|x| x.trim()).filter(|x| !x.is_empty()).map(|x| if x.starts_with("m(") { "m(pitchi)".to_string() } else { x.to_string() }).collect();
    v.sort();
    v.dedup();
    v.join(", ")
}

fn golden(f: &Path) -> Option<Bo> {
    let s = std::fs::read_to_string(f).ok()?;
    let mut ra = Bo::new();
    let mut dong = s.trim_start_matches('\u{feff}').lines();
    // data cũ của lisp (35 cột): thêm "Loai cuon" sau Loai gia cong → 8 cặp bẻ bắt đầu ở cột 15
    let be0 = if tach_csv(dong.next()?).len() >= 35 { 15 } else { 14 };
    for d in dong.filter(|d| !d.trim().is_empty()) {
        let c = tach_csv(d);
        if c.len() >= be0 + 16 {
            let mut v: Vec<String> = vec![c[1].clone(), c[2].clone(), c[3].clone(), c[4].clone(), c[5].clone(), c[6].clone(), c[7].clone(), c[8].clone(), c[9].clone(), chuan_loai(&c[12])];
            v.extend(c[be0..be0 + 16].iter().cloned());
            ra.insert(c[0].clone(), v);
        }
    }
    Some(ra)
}

fn ban_ve_s(d: &Path, ma: &str) -> Option<PathBuf> {
    let mut ds: Vec<PathBuf> = std::fs::read_dir(d)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let e = p.extension().and_then(|x| x.to_str()).unwrap_or("").to_lowercase();
            (e == "dxf" || e == "dwg") && ma_don(&p.file_name().unwrap().to_string_lossy()) == ma
        })
        .collect();
    // ưu tiên <mã>-s, rồi tới bản không hậu tố (bản (2), -A bị loại vì mã khác)
    ds.sort_by_key(|p| !p.file_stem().unwrap().to_string_lossy().to_lowercase().ends_with("-s"));
    ds.into_iter().next()
}

fn rust(f: &Path) -> Result<(Bo, Vec<String>), String> {
    let d = ohta_teams_cad::doc(f)?;
    let (khung, dimzin) = quet(&d, &tat_ca_khung(&d, LOP_KHUNG_MAC_DINH));
    let mot_n: Vec<KhungTho> = khung.iter().filter(|k| so_dong_n(k) == 1).cloned().collect();
    let (hinh, chu_quanh, dan) = csv_hinh::doc_hinh(&d, &mot_n, LOP_KHUNG_MAC_DINH, csv_hinh::LOP_TAPU_MAC_DINH, csv_hinh::BUOC_SPLINE);
    let mut ra = Bo::new();
    let mut loi = Vec::new();
    for k in khung.iter().filter(|k| co_fname(k) && !la_khung_chu_thich(k)) {
        match doc_fname_dim(k, LOP_DIM_MAC_DINH, dimzin) {
            Ok(t) => {
                let mut v = vec![t.m.clone(), t.t.clone(), t.x.clone(), t.y.clone(), t.q.clone()];
                match hinh.iter().find(|h| h.handle_khung == k.handle).map(|h| (h, csv_hinh::chay(h, &chu_quanh, &dan, csv_hinh::DUNG_SAI_KHE_HO, 0, false))) {
                    Some((h, kq)) if kq.tam.is_some() => {
                        let mut tt = kq.tam.unwrap();
                        csv_hinh::them_cuon_tu_hinh(&mut tt, &t.x, &t.y, &t.t, h, &csv_hinh::be_tu_fname(&dong_fname(k)));
                        v.push(tt.lo_nho.to_string());
                        v.extend([tt.lo_lon.to_string(), tt.tappu.to_string(), tt.sara.to_string(), chuan_loai(&tt.loai_gia_cong)]);
                        for i in 0..8 {
                            let b = tt.duong_be.get(i);
                            v.push(b.map_or("0".into(), |b| b.1.to_string()));
                            v.push(b.map_or("0".into(), |b| b.0.to_string()));
                        }
                    }
                    Some((_, kq)) => loi.push(format!("{}: lỗi hình {:?}", t.n, kq.loi)),
                    None => loi.push(format!("{}: không có dữ liệu hình", t.n)),
                }
                ra.insert(t.n.clone(), v);
            }
            Err(e) => loi.push(format!("khung {:X}: {e}", k.handle)),
        }
    }
    Ok((ra, loi))
}

fn main() {
    let (mut don, mut khop, mut lech) = (0, 0, 0);
    for goc in std::env::args().skip(1) {
        let Ok(rd) = std::fs::read_dir(&goc) else { continue };
        let mut dirs: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        dirs.sort();
        for d in dirs {
            let Some(fdata) = std::fs::read_dir(d.join("data")).ok().and_then(|rd| {
                rd.flatten().map(|e| e.path()).find(|p| p.to_string_lossy().ends_with("-data.csv"))
            }) else {
                continue;
            };
            let ma = fdata.file_name().unwrap().to_string_lossy().trim_end_matches("-data.csv").to_string();
            let Some(g) = golden(&fdata) else { continue };
            let Some(s) = ban_ve_s(&d, &ma) else {
                println!("== {ma}: không thấy bản vẽ S");
                continue;
            };
            don += 1;
            match rust(&s) {
                Err(e) => println!("== {ma}: lỗi đọc {e}"),
                Ok((r, loi)) => {
                    let mut sai = Vec::new();
                    for (n, v) in &g {
                        match r.get(n) {
                            Some(x) if x == v => khop += 1,
                            Some(x) => {
                                let cot: Vec<String> = (0..v.len())
                                    .filter(|&i| x.get(i) != Some(&v[i]))
                                    .map(|i| format!("{} C#={} Rust={}", TEN_COT.get(i).map_or(format!("Be{}{}", (i - 10) / 2 + 1, if (i - 10) % 2 == 0 { " so" } else { " dai" }), |s| s.to_string()), v[i], x.get(i).map_or("-", |s| s)))
                                    .collect();
                                sai.push(format!("  {n}: {}", cot.join("; ")));
                            }
                            None => sai.push(format!("  {n}: Rust không có")),
                        }
                    }
                    for n in r.keys().filter(|n| !g.contains_key(*n)) {
                        sai.push(format!("  {n}: chỉ Rust có"));
                    }
                    lech += sai.len();
                    println!("== {ma} ({}): {} tấm C#, {} tấm Rust, lệch {}", s.file_name().unwrap().to_string_lossy(), g.len(), r.len(), sai.len());
                    for x in sai.iter().take(8).chain(loi.iter().take(4)) {
                        println!("{x}");
                    }
                }
            }
        }
    }
    println!("TỔNG: {don} đơn, {khop} tấm khớp, {lech} chỗ lệch");
}
