
use ohta_teams_ai::ai_don::{self, doc_chi_tiet, doc_tiep_nhan, ghi_an_toan};
use ohta_teams_ai::intake::{ten_an_toan, ten_bango};
use ohta_teams_ai::pdf_merge::gop_pdf;
use ohta_teams_ai::tham_khao::{self as tk, cho_ghi, moc_tep};
use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Serialize)]
pub struct KetQua {
    pub tep: Vec<PathBuf>,
    pub canh_bao: Vec<String>,
}

#[cfg(feature = "cadcraft")]
fn in_pdf(dxf: &Path) -> Result<Vec<u8>, String> {
    use ohta_teams_cad::{csv_khung, pdf_cap};
    ohta_teams_cad::thiet_lap_font_pub();
    let d = ohta_teams_cad::doc(dxf)?;
    let cd = ohta_teams_cad::cap::CaiDat::default();
    let (khung, _) = csv_khung::quet(&d, &csv_khung::tat_ca_khung(&d, &cd.lop_khung));
    let hop: Vec<_> = khung.iter().filter(|k| csv_khung::co_fname(k)).map(|k| (k.min_x, k.min_y, k.max_x, k.max_y)).collect();
    if hop.len() != 1 {
        return Err(format!("{}: {} khung có F-name (cần 1)", dxf.display(), hop.len()));
    }
    pdf_cap::in_khung(&d, &hop, true)
}

#[cfg(not(feature = "cadcraft"))]
fn in_pdf(_: &Path) -> Result<Vec<u8>, String> {
    Err("Bản build này không có CadCraft (feature cadcraft).".into())
}

/// Tấm gia công (cuộn, bẻ, tap, sara…) theo đúng định nghĩa của CAP; tấm chỉ cắt + mở lỗ là tấm đơn.
#[cfg(feature = "cadcraft")]
fn la_gia_cong(dxf: &Path) -> Result<bool, String> {
    use ohta_teams_cad::{cap, csv_xuat::GiaDon};
    ohta_teams_cad::thiet_lap_font_pub();
    let (_, ds) = cap::quet(dxf, &cap::CaiDat::default(), &std::collections::HashMap::new(), &GiaDon::default(), &|_| true)?;
    match ds.iter().find(|d| !d.bo_qua).and_then(|d| d.tam.as_ref()) {
        Some(t) => Ok(cap::la_tam_gia_cong(&t.tt)),
        None => Err(ds.iter().filter_map(|d| d.loi.clone()).collect::<Vec<_>>().join(" | ")),
    }
}

#[cfg(not(feature = "cadcraft"))]
fn la_gia_cong(_: &Path) -> Result<bool, String> {
    Err("Bản build này không có CadCraft (feature cadcraft).".into())
}

fn dat(nguon: &Path, dich: &Path, k: &mut tk::ThamKhao, kq: &mut KetQua) -> Result<(), String> {
    let ten = dich.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let f = cho_ghi(dich, k.moc.get(&ten).copied().unwrap_or(-1));
    std::fs::copy(nguon, &f).map_err(|e| format!("{}: {e}", f.display()))?;
    if f == dich {
        k.moc.insert(ten, moc_tep(&f));
    } else {
        kq.canh_bao.push(format!("{ten} là bản có sẵn / người đã sửa: giữ nguyên, bản mới ở {}", f.file_name().unwrap_or_default().to_string_lossy()));
    }
    kq.tep.push(f);
    Ok(())
}

fn doc_json(f: &Path) -> Value {
    std::fs::read_to_string(f).ok().and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok()).filter(Value::is_object).unwrap_or_else(|| json!({}))
}

#[derive(Debug, PartialEq)]
enum TrangCap {
    Khong,
    Moi,
    Cu,
}

fn trang_cap(co_pdf: bool, moc: i64, gop: i64, rieng: i64, co_cat: bool) -> TrangCap {
    if !co_pdf || moc == rieng {
        TrangCap::Khong
    } else if moc == gop && co_cat {
        TrangCap::Cu
    } else {
        TrangCap::Moi
    }
}

pub fn tao_tep(goc: &Path, tm: &Path) -> Result<KetQua, String> {
    if let Some(l) = tk::chan(tm) {
        return Err(l);
    }
    let mut k = tk::doc(tm).ok_or("Đơn không phải đơn tham khảo.")?;
    let ct = doc_chi_tiet(tm).ok_or("Chưa có ai\\chi_tiet.json.")?;
    let tn = doc_tiep_nhan(tm).unwrap_or_default();
    let ma = ten_an_toan(&ai_don::ma_don_cua(tm));
    let dong = tk::dong_rp(&ct, &k);
    if dong.is_empty() {
        return Err("Đơn không có tấm nào chốt repeat — làm như đơn mới.".into());
    }
    let het = tk::repeat_het(tm);
    let f_pdf = tm.join(format!("{ma}.pdf"));
    let f_xuat = ai_don::file_xuat_don(tm);
    let xuat = doc_json(&f_xuat);
    let mut kq = KetQua::default();
    let tam = tm.join("ai").join("tham_khao");
    std::fs::create_dir_all(&tam).map_err(|e| e.to_string())?;

    // Thứ tự trang: tấm gia công (mới rồi repeat) trước, tấm đơn (mới rồi repeat) sau.
    let (mut rep_g, mut rep_d): (Vec<PathBuf>, Vec<PathBuf>) = (Vec::new(), Vec::new());
    for (n, (ten, q, i)) in dong.iter().enumerate() {
        let u = k.tam[i[0]].ung_vien.iter().find(|u| &u.ten == ten).ok_or_else(|| format!("{ten}: mất thông tin đơn gốc — đối chiếu lại."))?;
        let dxf = tam.join(format!("{}_{}.dxf", n + 1, ten_an_toan(ten)));
        tk::py(goc, &["--q", &u.thu_muc.to_string_lossy(), ten, &q.to_string(), &dxf.to_string_lossy()]).map_err(|e| format!("{ten}: {e}"))?;
        let pdf = dxf.with_extension("pdf");
        ghi_an_toan(&pdf, &in_pdf(&dxf).map_err(|e| format!("{ten}: {e}"))?)?;
        if la_gia_cong(&dxf).map_err(|e| format!("{ten}: không xác định được tấm gia công hay tấm đơn: {e}"))? {
            rep_g.push(pdf);
        } else {
            rep_d.push(pdf);
        }
    }
    let python = ai_don::kiem_python(goc, false).python;
    let pdf_moi = tam.join("ra.pdf");
    let mut co_cap = false;
    let (mut cap_g, mut cap_d): (Vec<PathBuf>, Vec<PathBuf>) = (Vec::new(), Vec::new());
    if !het {
        let cap = tam.join("cap.pdf");
        let moc = |khoa: &str| k.moc.get(khoa).copied().unwrap_or(0);
        match trang_cap(f_pdf.is_file(), moc_tep(&f_pdf), moc("gop"), moc("rieng"), cap.is_file()) {
            TrangCap::Khong => {}
            nguon => {
                if nguon == TrangCap::Moi {
                    // Số trang gia công chỉ đáng tin khi PDF vừa do CAP ghi (mốc khớp xuat_don.json), không phải bản gộp/bản người sửa.
                    let m = moc_tep(&f_pdf);
                    let vua_cap = m == xuat["moc_pdf"].as_i64().unwrap_or(-1) && m != moc("gop");
                    std::fs::copy(&f_pdf, &cap).map_err(|e| e.to_string())?;
                    k.moc.insert("cap_gia_cong".into(), if vua_cap { xuat["trang_gia_cong"].as_i64().unwrap_or(-1) } else { -1 });
                }
                co_cap = true;
                match k.moc.get("cap_gia_cong").copied().unwrap_or(-1) {
                    n if n < 0 => {
                        kq.canh_bao.push("Không biết tấm nào của PDF CAP là tấm gia công (PDF không do CAP ghi): để nguyên thứ tự, tấm repeat xếp sau.".into());
                        cap_g.push(cap);
                    }
                    0 => cap_d.push(cap),
                    n => {
                        let tong = ohta_teams_ai::pdf_merge::so_trang(&cap)?;
                        if n as u32 >= tong {
                            cap_g.push(cap);
                        } else {
                            let (g, d) = (tam.join("cap_gia_cong.pdf"), tam.join("cap_don.pdf"));
                            ohta_teams_ai::pdf_merge::cat_trang(&cap, 1, n as u32, &g)?;
                            ohta_teams_ai::pdf_merge::cat_trang(&cap, n as u32 + 1, tong, &d)?;
                            cap_g.push(g);
                            cap_d.push(d);
                        }
                    }
                }
            }
        }
    }
    let trang: Vec<PathBuf> = cap_g.into_iter().chain(rep_g).chain(cap_d).chain(rep_d).collect();
    gop_pdf(&trang, &pdf_moi, python.as_deref())?;
    let csv = tam.join("rp.csv");
    ghi_an_toan(&csv, tk::csv_rp(&dong).as_bytes())?;
    let bango_moi = tam.join("bango.pdf");
    let viec = tam.join("bango.json");
    let v = tk::viec_bango(tm, &ct, &tn, &k, &bango_moi);
    let co: Vec<String> = v["tham_khao"].as_array().into_iter().flatten().filter_map(|x| x["ma"].as_str().map(String::from)).collect();
    ghi_an_toan(&viec, v.to_string().as_bytes())?;
    let b = tk::py(goc, &["--bango", &viec.to_string_lossy()]).map_err(|e| format!("-番号: {e}"))?;
    kq.canh_bao.extend(b["canh_bao"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)));
    if co.is_empty() {
        kq.canh_bao.push("Đơn được nêu không có -番号.PDF: chưa ghép được trang phiếu tham khảo.".into());
    }

    if het {
        dat(&pdf_moi, &f_pdf, &mut k, &mut kq)?;
    } else {
        let moc_cap = xuat["moc_pdf"].as_i64().unwrap_or(0);
        let m = moc_tep(&f_pdf);
        let ten = format!("{ma}.pdf");
        if m == moc_cap || k.moc.get("gop").copied() == Some(m) || k.moc.get("rieng").copied() == Some(m) {
            k.moc.insert(ten, m);
        }
        dat(&pdf_moi, &f_pdf, &mut k, &mut kq)?;
        if kq.tep.last() == Some(&f_pdf) {
            let m = moc_tep(&f_pdf);
            k.moc.insert(if co_cap { "gop" } else { "rieng" }.into(), m);
            let mut x = xuat;
            x["moc_pdf"] = json!(m);
            ghi_an_toan(&f_xuat, serde_json::to_string_pretty(&x).unwrap_or_default().as_bytes())?;
        }
    }
    dat(&csv, &tm.join(format!("{ma}-rp.csv")), &mut k, &mut kq)?;
    dat(&bango_moi, &tm.join(ten_bango(&ma)), &mut k, &mut kq)?;
    let j = json!({
        "ma": ma,
        "cong_ty": if tn.cong_ty_gia.trim().is_empty() { tn.cong_ty.trim() } else { tn.cong_ty_gia.trim() },
        "don_neu": k.don_neu.iter().map(|d| d.ma.clone()).collect::<Vec<_>>(),
        "tam": dong.iter().map(|(ten, q, i)| {
            let u = k.tam[i[0]].ung_vien.iter().find(|u| &u.ten == ten);
            json!({"ten": ten, "so_luong": q, "don_goc": u.map(|u| u.don_goc.clone()), "don_neu": u.map(|u| u.don_neu.clone())})
        }).collect::<Vec<_>>(),
    });
    let fj = tm.join("data").join(format!("{ma}-rp.json"));
    ghi_an_toan(&fj, serde_json::to_string_pretty(&j).unwrap_or_default().as_bytes())?;
    kq.tep.push(fj);
    tk::ghi(tm, &k)?;
    Ok(kq)
}

pub fn chan_gui(tm: &Path, ma: &str) -> Option<String> {
    if let Some(l) = tk::chan(tm) {
        return Some(l);
    }
    let (k, ct) = (tk::doc(tm)?, doc_chi_tiet(tm)?);
    let dong = tk::dong_rp(&ct, &k);
    if dong.is_empty() {
        return None;
    }
    let f = tm.join(format!("{}-rp.csv", ten_an_toan(ma)));
    let co = std::fs::read_to_string(&f).unwrap_or_default().replace('\r', "");
    let hai_cot = |s: &str| s.trim_start_matches('\u{feff}').lines().filter(|l| !l.trim().is_empty()).map(|l| l.split(',').take(2).map(str::trim).collect::<Vec<_>>().join(",")).collect::<Vec<_>>();
    (hai_cot(&co) != hai_cot(&tk::csv_rp(&dong))).then(|| format!("{} chưa có hoặc không khớp quyết định repeat — chạy tạo tệp repeat (lamdon ref-build).", f.file_name().unwrap_or_default().to_string_lossy()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trang_cap_khi_ghep_repeat_mot_phan() {
        assert_eq!(trang_cap(false, 0, 0, 0, false), TrangCap::Khong);
        assert_eq!(trang_cap(true, 5, 0, 5, false), TrangCap::Khong);
        assert_eq!(trang_cap(true, 9, 0, 5, false), TrangCap::Moi);
        assert_eq!(trang_cap(true, 7, 7, 5, true), TrangCap::Cu);
        assert_eq!(trang_cap(true, 8, 7, 5, true), TrangCap::Moi);
        assert_eq!(trang_cap(true, 7, 7, 0, false), TrangCap::Moi);
    }
}
