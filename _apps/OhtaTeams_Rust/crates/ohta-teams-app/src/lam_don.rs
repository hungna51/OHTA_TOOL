
use clap::{Args, Subcommand};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

#[derive(Args, Debug)]
pub struct OrderArgs {
    #[command(subcommand)]
    pub action: OrderAction,
}

#[derive(Subcommand, Debug)]
pub enum OrderAction {
    Start {
        ma: String,
        #[arg(long)]
        nguoi: Option<String>,
        #[arg(long)]
        dry_run: bool,
    },
    Redraw { dir: PathBuf },
    Render { dir: PathBuf },
    /// Chỉ làm <mã>-A.dxf (không tính giá, không ghi CSV).
    CapA {
        dir: PathBuf,
    },
    /// Chỉ làm <mã>.pdf (không tính giá, không ghi CSV). Đơn repeat một phần: gộp lại trang repeat.
    CapPdf {
        dir: PathBuf,
        #[arg(long)]
        pdf_gro: bool,
    },
    CapCsv {
        dir: PathBuf,
        company: Option<String>,
        #[arg(long)]
        no_price: bool,
        #[arg(long)]
        no_file_a: bool,
        #[arg(long)]
        no_pdf: bool,
        #[arg(long)]
        pdf_gro: bool,
        #[arg(long = "gia-bao-gia")]
        gia_bao_gia: Vec<String>,
    },
    Ref {
        dir: PathBuf,
        #[arg(long)]
        note: Option<String>,
    },
    RefDecide {
        dir: PathBuf,
        #[arg(long)]
        plate: usize,
        #[arg(long, conflicts_with = "new", required_unless_present = "new")]
        repeat: Option<String>,
        #[arg(long)]
        new: bool,
    },
    RefSkip {
        dir: PathBuf,
        #[arg(long)]
        reason: String,
    },
    RefBuild { dir: PathBuf },
    Open { dir: PathBuf },
    Cap {
        dir: PathBuf,
        company: Option<String>,
    },
    SendCheck {
        ma: String,
        #[arg(long)]
        ai: Option<String>,
        #[arg(long = "tag")]
        tags: Vec<String>,
        #[arg(long)]
        dir: Option<PathBuf>,
        #[arg(long = "file")]
        files: Vec<PathBuf>,
        #[arg(long)]
        text_file: Option<PathBuf>,
        #[arg(long)]
        dry_run: bool,
    },
    SendQuestions {
        ma: String,
        #[arg(long)]
        ai: Option<String>,
        #[arg(long = "tag")]
        tags: Vec<String>,
        #[arg(long)]
        dir: Option<PathBuf>,
        #[arg(long)]
        dry_run: bool,
    },
    SendDone {
        ma: String,
        #[arg(long = "tag")]
        tags: Vec<String>,
        #[arg(long)]
        dir: Option<PathBuf>,
        #[arg(long)]
        text_file: Option<PathBuf>,
        #[arg(long)]
        answered: bool,
        #[arg(long)]
        dry_run: bool,
    },
}

pub fn tham_so_cs(a: &OrderAction) -> Vec<String> {
    fn s(p: &Path) -> String {
        p.to_string_lossy().into_owned()
    }
    let mut v: Vec<String> = Vec::new();
    match a {
        OrderAction::Start { ma, nguoi, dry_run } => {
            v.extend(["--nhan-don".into(), ma.clone()]);
            if let Some(n) = nguoi {
                v.extend(["--nguoi".into(), n.clone()]);
            }
            if *dry_run {
                v.push("--thu".into());
            }
        }
        OrderAction::Redraw { dir } => v.extend(["--ve-lai".into(), s(dir)]),
        OrderAction::Render { .. }
        | OrderAction::Open { .. }
        | OrderAction::CapCsv { .. }
        | OrderAction::CapA { .. }
        | OrderAction::CapPdf { .. }
        | OrderAction::Ref { .. }
        | OrderAction::RefDecide { .. }
        | OrderAction::RefSkip { .. }
        | OrderAction::RefBuild { .. } => {}
        OrderAction::Cap { dir, company } => {
            v.extend(["--xuat-don".into(), s(dir)]);
            if let Some(c) = company {
                v.push(c.clone());
            }
        }
        OrderAction::SendDone { ma, tags, dir, text_file, answered, dry_run } => {
            v.extend(["--gui-hoan-thanh".into(), ma.clone()]);
            for t in tags {
                v.extend(["--tag".into(), t.clone()]);
            }
            if let Some(d) = dir {
                v.extend(["--tm".into(), s(d)]);
            }
            if let Some(f) = text_file {
                v.extend(["--chu-tep".into(), s(f)]);
            }
            if *answered {
                v.push("--da-tra-loi".into());
            }
            if *dry_run {
                v.push("--thu".into());
            }
        }
        OrderAction::SendQuestions { ma, ai, tags, dir, dry_run } => {
            v.extend(["--gui-cau-hoi".into(), ma.clone()]);
            if let Some(x) = ai {
                v.extend(["--ai".into(), x.clone()]);
            }
            for t in tags {
                v.extend(["--tag".into(), t.clone()]);
            }
            if let Some(d) = dir {
                v.extend(["--tm".into(), s(d)]);
            }
            if *dry_run {
                v.push("--thu".into());
            }
        }
        OrderAction::SendCheck { ma, ai, tags, dir, files, text_file, dry_run } => {
            v.extend(["--gui-chuoi-don".into(), ma.clone()]);
            if let Some(x) = ai {
                v.extend(["--ai".into(), x.clone()]);
            }
            for t in tags {
                v.extend(["--tag".into(), t.clone()]);
            }
            if let Some(d) = dir {
                v.extend(["--tm".into(), s(d)]);
            }
            for f in files {
                v.extend(["--tep".into(), s(f)]);
            }
            if let Some(f) = text_file {
                v.extend(["--chu-tep".into(), s(f)]);
            }
            if *dry_run {
                v.push("--thu".into());
            }
        }
    }
    v
}

#[derive(Debug, Default, PartialEq)]
pub struct DauRa {
    pub tien_do: Vec<String>,
    pub ket_qua: Option<Value>,
    pub loi: Option<String>,
}

pub fn doc_dau_ra(out: &str) -> DauRa {
    let mut r = DauRa::default();
    for dong in out.lines().map(|d| d.trim_end_matches('\r')) {
        if let Some(x) = dong.strip_prefix("@ ") {
            r.tien_do.push(x.to_string());
        } else if let Some(x) = dong.strip_prefix("#KQ ") {
            r.ket_qua = Some(serde_json::from_str(x).unwrap_or_else(|_| Value::String(x.to_string())));
        } else if let Some(x) = dong.strip_prefix("#LOI ") {
            r.loi = Some(x.to_string());
        } else if dong.starts_with("#TM ") {
        } else if let Some(cuoi) = r.tien_do.last_mut() {
            cuoi.push('\n');
            cuoi.push_str(dong);
        } else if !dong.is_empty() {
            r.tien_do.push(dong.to_string());
        }
    }
    r
}

fn tim_exe_cs() -> Result<PathBuf, String> {
    std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|d| d.join("OhtaTeams_Rust.exe")))
        .filter(|p| p.is_file())
        .ok_or_else(|| "Không thấy OhtaTeams_Rust.exe cạnh cli-anything-ohta-teams.exe (build bằng _apps\\OhtaTeams_Rust\\build_rust.ps1).".into())
}

pub fn chay_order(a: OrderArgs) -> Result<(Value, String), String> {
    if let OrderAction::CapCsv { dir, company, no_price, no_file_a, no_pdf, pdf_gro, gia_bao_gia } = &a.action {
        let gia_bao_gia = doc_gia_bao_gia(gia_bao_gia)?;
        let tuy_chon = TuyChonCap { tinh_gia: !no_price, tao_file_a: !no_file_a, in_pdf: !no_pdf, pdf_mau: !pdf_gro, ghi_csv: true, gia_bao_gia };
        return cap_csv_json(dir, company.as_deref().unwrap_or(""), &tuy_chon);
    }
    if let OrderAction::CapA { dir } = &a.action {
        return cap_csv_json(dir, "", &TuyChonCap { tinh_gia: false, tao_file_a: true, in_pdf: false, pdf_mau: true, ghi_csv: false, gia_bao_gia: Vec::new() });
    }
    if let OrderAction::CapPdf { dir, pdf_gro } = &a.action {
        let tc = TuyChonCap { tinh_gia: false, tao_file_a: false, in_pdf: true, pdf_mau: !pdf_gro, ghi_csv: false, gia_bao_gia: Vec::new() };
        return cap_pdf_json(dir, &tc);
    }
    use ohta_teams_ai::tham_khao as tk;
    let tra_tk = |tm: &Path, k: tk::ThamKhao| {
        let chan = tk::chan(tm);
        let human = k
            .tam
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let u = t.ung_vien.first().map(|u| format!("{} [{}] {}", u.ten, u.ket_qua, u.khac.iter().chain(&u.khong_ro).cloned().collect::<Vec<_>>().join(", "))).unwrap_or_else(|| "không có tấm gốc".into());
                format!("{}. {} Q={} → {u} | chốt: {} {}", i + 1, t.ten, t.q, if t.quyet.is_empty() { "chưa" } else { &t.quyet }, t.chon)
            })
            .chain(k.can_xem.iter().map(|c| format!("🔴 {c}")))
            .chain(chan.iter().cloned())
            .collect::<Vec<_>>()
            .join("\n");
        (json!({ "tham_khao": k, "con_chan": chan }), human)
    };
    match &a.action {
        OrderAction::Ref { dir, note } => {
            let k = tk::doi_chieu(&crate::cs_cli::goc(), dir, note.as_deref().unwrap_or(""), &ohta_teams_core::config::ds_thu_muc_hoan_thanh())?;
            return Ok(tra_tk(dir, k));
        }
        OrderAction::RefDecide { dir, plate, repeat, .. } => {
            let i = plate.checked_sub(1).ok_or("--plate đếm từ 1.")?;
            let k = tk::chot(dir, i, if repeat.is_some() { tk::REPEAT } else { tk::MOI }, repeat.as_deref().unwrap_or(""))?;
            return Ok(tra_tk(dir, k));
        }
        OrderAction::RefSkip { dir, reason } => return Ok(tra_tk(dir, tk::bo_qua(dir, reason)?)),
        OrderAction::RefBuild { dir } => {
            let kq = crate::don_tham_khao::tao_tep(&crate::cs_cli::goc(), dir)?;
            let human = kq.tep.iter().map(|p| p.display().to_string()).chain(kq.canh_bao.iter().map(|c| format!("⚠ {c}"))).collect::<Vec<_>>().join("\n");
            return Ok((serde_json::to_value(&kq).map_err(|e| e.to_string())?, human));
        }
        _ => {}
    }
    if let OrderAction::Open { dir } = &a.action {
        let tep = mo_cadcraft(dir)?;
        return Ok((json!({ "tep": tep }), format!("Đã mở {} trong CadCraft", tep.display())));
    }
    if let OrderAction::Render { dir } = &a.action {
        let anh = render_don(dir)?;
        let human = anh.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("
");
        return Ok((json!({ "anh": anh }), human));
    }
    let exe = tim_exe_cs()?;
    let out = std::process::Command::new(&exe)
        .args(tham_so_cs(&a.action))
        .output()
        .map_err(|e| format!("Không chạy được {}: {e}", exe.display()))?;
    let r = doc_dau_ra(&String::from_utf8_lossy(&out.stdout));
    let human = r.tien_do.join("\n");
    if out.status.success() {
        return Ok((json!({ "tien_do": r.tien_do, "ket_qua": r.ket_qua }), human));
    }
    let mut loi = r.loi.unwrap_or_else(|| format!("OhtaTeams.exe thoát mã {:?}", out.status.code()));
    if let Some(kq) = &r.ket_qua {
        loi.push_str(&format!(" | ket_qua: {kq}"));
    }
    if !human.is_empty() {
        loi.push_str(&format!(" | tien_do: {human}"));
    }
    Err(loi)
}

pub fn render_don(tm: &Path) -> Result<Vec<PathBuf>, String> {
    let ma = ohta_teams_ai::ai_don::ma_don_cua(tm);
    let s = ohta_teams_ai::ai_don::file_s(tm, &ma);
    if !s.is_file() {
        return Err(format!("Chưa có {} — vẽ lại (lamdon redraw) trước.", s.display()));
    }
    let a = tm.join(format!("{}-A.dxf", ohta_teams_ai::intake::ten_an_toan(&ma)));
    let mut ra = Vec::new();
    for dxf in [s, a].into_iter().filter(|p| p.is_file()) {
        let png = dxf.with_extension("png");
        std::fs::write(&png, ve_png(&dxf)?).map_err(|e| format!("{}: {e}", png.display()))?;
        ra.push(png);
    }
    Ok(ra)
}

pub fn tim_cadcraft() -> Option<PathBuf> {
    let canh = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("cadcraft").join("cadcraft.exe")));
    let cai = std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join("OHTA_TOOL").join("cadcraft").join("bin").join("cadcraft.exe"));
    [canh, cai].into_iter().flatten().find(|p| p.is_file())
}

pub fn ban_sao_sua(s: &Path) -> Result<PathBuf, String> {
    let stem = s.file_stem().and_then(|x| x.to_str()).unwrap_or("").to_string();
    let sua = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    for n in 2..100 {
        let p = s.with_file_name(format!("{stem} ({n}).dxf"));
        if !p.exists() {
            std::fs::copy(s, &p).map_err(|e| format!("{}: {e}", p.display()))?;
            return Ok(p);
        }
        if sua(&p) >= sua(s) {
            return Ok(p);
        }
    }
    Err("Quá nhiều bản (n).dxf — dọn bớt rồi thử lại.".into())
}

pub fn mo_cadcraft(tm: &Path) -> Result<PathBuf, String> {
    let exe = tim_cadcraft().ok_or(r"Chưa có app CadCraft (bin\cadcraft\cadcraft.exe) — chạy build_rust.ps1 -CadCraft.")?;
    let s = ohta_teams_ai::ai_don::file_s(tm, &ohta_teams_ai::ai_don::ma_don_cua(tm));
    if !s.is_file() {
        return Err(format!("Chưa có {} — vẽ lại (lamdon redraw) trước.", s.display()));
    }
    let p = ban_sao_sua(&s)?;
    use std::process::Stdio;
    std::process::Command::new(&exe).arg("--").arg(&p).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| format!("Không mở được {}: {e}", exe.display()))?;
    Ok(p)
}

#[cfg(feature = "cadcraft")]
pub fn cap_csv(tm: &Path, cong_ty: &str, tc: &TuyChonCap) -> Result<ohta_teams_cad::cap::KetQua, String> {
    ohta_teams_ai::ai_don::chan_cap(tm)?;
    let tinh_gia = tc.tinh_gia;
    use ohta_teams_cad::{cap, csv_xuat::KieuSapXep, nguon_gia, tinh_gia as tg};
    let ma = ohta_teams_ai::ai_don::ma_don_cua(tm);
    let s = ohta_teams_ai::ai_don::file_s(tm, &ma);
    if !s.is_file() {
        return Err(format!("Chưa có {} — vẽ lại (lamdon redraw) trước.", s.display()));
    }
    let (sap_xep, che_do_tinh, khong_toi_thieu_kg) = nguon_gia::cai_dat_may();
    let cd = cap::CaiDat { sap_xep: KieuSapXep::tu_so(sap_xep), che_do_tinh: che_do_tinh as i32, tao_file_a: tc.tao_file_a, in_pdf: tc.in_pdf, pdf_mau: tc.pdf_mau, ghi_csv: tc.ghi_csv, ..Default::default() };
    let cat = ohta_teams_ai::fname_store::FnameCatalogData::load_from_module_dir(&crate::cs_cli::goc().join("01_Fname"), None);
    let khong_can_z = |m: &str| cat.find_material(m).is_some_and(|x| x.z.trim().is_empty());
    let gia_vl = ohta_teams_cad::tinh_gia::doc_gia_vl(&ohta_teams_cad::csv_xuat::duong_gia_vl(tm, &ma))?;
    let bang = if tinh_gia { nguon_gia::doc_bang_gia()? } else { None };
    if let Some((b, _)) = &bang {
        let nhap = if cong_ty.is_empty() {
            ohta_teams_cad::csv_xuat::GiaDon::doc_file(&ohta_teams_cad::csv_xuat::duong_gia(tm, &ma))?.cong_ty.unwrap_or_default()
        } else {
            cong_ty.to_string()
        };
        ohta_teams_ai::pricing::chan_cong_ty_moi(b.cong_ty_uu_dai.keys(), &b.ten_nhat, &nhap)?;
    }
    let ap_bao_gia = |ds: &mut [ohta_teams_cad::csv_xuat::Tam]| {
        for t in ds.iter_mut() {
            if let Some((_, g)) = tc.gia_bao_gia.iter().find(|(n, _)| *n == t.khung.n) {
                t.tt.gia_bao_gia = format!("{g:.0}");
                t.tt.gia_tay = true;
            }
        }
    };
    let chi_bao_gia = |ds: &mut [ohta_teams_cad::csv_xuat::Tam], _: &ohta_teams_cad::csv_xuat::GiaDon| {
        ap_bao_gia(ds);
        Vec::new()
    };
    let cty_don = if cong_ty.is_empty() {
        ohta_teams_cad::csv_xuat::GiaDon::doc_file(&ohta_teams_cad::csv_xuat::duong_gia(tm, &ma)).ok().and_then(|d| d.cong_ty).unwrap_or_default()
    } else {
        cong_ty.to_string()
    };
    let ly_do_0 = ohta_teams_ai::pricing::ly_do_khong_tinh_gia(&cty_don);
    let gia_0 = |ds: &mut [ohta_teams_cad::csv_xuat::Tam], _: &ohta_teams_cad::csv_xuat::GiaDon| {
        for t in ds.iter_mut() {
            t.tt.gia_bao_gia = "0".into();
            t.tt.gia_tay = true;
        }
        Vec::new()
    };
    let mut kq = match &bang {
        _ if ly_do_0.is_some() && tc.ghi_csv => cap::xuat_csv(&s, &cd, &khong_can_z, Some(&gia_0))?,
        Some((b, _)) => {
            let f = |ds: &mut [ohta_teams_cad::csv_xuat::Tam], don: &ohta_teams_cad::csv_xuat::GiaDon| {
                ap_bao_gia(ds);
                let nhap = if cong_ty.is_empty() { don.cong_ty.clone().unwrap_or_default() } else { cong_ty.to_string() };
                let goc = ohta_teams_ai::pricing::ten_goc_cong_ty(b.cong_ty_uu_dai.keys(), &b.ten_nhat, &nhap);
                let cb = tg::ham_tinh_gia(b, goc.as_deref().unwrap_or(&nhap), &gia_vl, khong_toi_thieu_kg)(ds, don);
                cb
            };
            cap::xuat_csv(&s, &cd, &khong_can_z, Some(&f))?
        }
        None if !tc.gia_bao_gia.is_empty() => cap::xuat_csv(&s, &cd, &khong_can_z, Some(&chi_bao_gia))?,
        None => cap::xuat_csv(&s, &cd, &khong_can_z, None)?,
    };
    match (&bang, tinh_gia) {
        _ if ly_do_0.is_some() && tc.ghi_csv => kq.canh_bao_gia.push(ly_do_0.clone().unwrap_or_default()),
        (Some((_, Some(ghi_chu))), _) => kq.canh_bao_gia.push(ghi_chu.clone()),
        (None, true) => kq.canh_bao_gia.push("Chưa cài kết nối bảng giá (tab CSV ⚙): giữ giá đang có.".into()),
        _ => {}
    }
    if kq.file_a.is_some() || kq.pdf.is_some() {
        let fj = tm.join("ai").join("xuat_don.json");
        let mut v: serde_json::Value = std::fs::read_to_string(&fj)
            .ok()
            .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
            .filter(serde_json::Value::is_object)
            .unwrap_or_else(|| json!({}));
        if let Some(f) = &kq.file_a {
            v["file_a"] = json!(f.to_string_lossy());
            v["moc_a"] = json!(kq.moc_a);
        }
        if let Some(f) = &kq.pdf {
            v["pdf"] = json!(f.to_string_lossy());
            v["moc_pdf"] = json!(kq.moc_pdf);
            v["trang_gia_cong"] = json!(kq.trang_gia_cong);
        }
        let _ = std::fs::create_dir_all(tm.join("ai"));
        let _ = ohta_teams_ai::ai_don::ghi_an_toan(&fj, serde_json::to_string_pretty(&v).unwrap_or_default().as_bytes());
    }
    Ok(kq)
}

pub struct TuyChonCap {
    pub tinh_gia: bool,
    pub tao_file_a: bool,
    pub in_pdf: bool,
    pub pdf_mau: bool,
    /// false: giữ nguyên data/CSV đã có (chỉ làm file A và PDF).
    pub ghi_csv: bool,
    pub gia_bao_gia: Vec<(String, f64)>,
}

fn doc_gia_bao_gia(ds: &[String]) -> Result<Vec<(String, f64)>, String> {
    ds.iter()
        .map(|d| {
            let (n, g) = d.rsplit_once('=').ok_or_else(|| format!("--gia-bao-gia \"{d}\": cần dạng tên tấm=giá"))?;
            let gia = g.trim().replace(',', "").parse::<f64>().map_err(|_| format!("--gia-bao-gia \"{d}\": giá không phải số"))?;
            Ok((n.trim().to_string(), gia))
        })
        .collect()
}

#[cfg(feature = "cadcraft")]
fn cap_csv_json(tm: &Path, cong_ty: &str, tc: &TuyChonCap) -> Result<(Value, String), String> {
    let kq = cap_csv(tm, cong_ty, tc)?;
    let human = std::iter::once(kq.trang_thai.clone())
        .chain(kq.loi.iter().cloned())
        .chain(kq.canh_bao.iter().cloned())
        .chain(kq.canh_bao_gia.iter().cloned())
        .collect::<Vec<_>>()
        .join("\n");
    let v = serde_json::to_value(&kq).map_err(|e| e.to_string())?;
    let xong = if tc.ghi_csv { kq.csv.is_some() } else { (!tc.tao_file_a || kq.file_a.is_some()) && (!tc.in_pdf || kq.pdf.is_some()) };
    if xong {
        Ok((v, human))
    } else {
        Err(format!("{} | ket_qua: {v}", kq.trang_thai))
    }
}

/// Làm <mã>.pdf; đơn có tấm repeat thì gộp lại trang repeat (tấm gia công trước, tấm đơn sau).
fn cap_pdf_json(tm: &Path, tc: &TuyChonCap) -> Result<(Value, String), String> {
    let (mut v, mut human) = cap_csv_json(tm, "", tc)?;
    if ohta_teams_ai::tham_khao::co_repeat(tm) {
        let r = crate::don_tham_khao::tao_tep(&crate::cs_cli::goc(), tm).map_err(|e| format!("Gộp PDF repeat lỗi: {e}"))?;
        human.push_str(&format!("\nĐã gộp trang repeat vào {}.pdf", ohta_teams_ai::intake::ten_an_toan(&ohta_teams_ai::ai_don::ma_don_cua(tm))));
        human.extend(r.canh_bao.iter().map(|c| format!("\n⚠ {c}")));
        v["gop_repeat"] = json!(true);
    }
    Ok((v, human))
}

#[cfg(not(feature = "cadcraft"))]
fn cap_csv_json(_: &Path, _: &str, _: &TuyChonCap) -> Result<(Value, String), String> {
    Err("Bản build này không có CadCraft (feature cadcraft).".into())
}

#[cfg(feature = "cadcraft")]
fn ve_png(dxf: &Path) -> Result<Vec<u8>, String> {
    ohta_teams_cad::png(&ohta_teams_cad::doc(dxf)?)
}

#[cfg(not(feature = "cadcraft"))]
fn ve_png(_: &Path) -> Result<Vec<u8>, String> {
    Err("Bản build này không có CadCraft (feature cadcraft).".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gia_bao_gia_doc_va_loi() {
        let v = doc_gia_bao_gia(&["131498-1=47000".into(), "131498-3 = 74,200".into()]).unwrap();
        assert_eq!(v, vec![("131498-1".to_string(), 47000.0), ("131498-3".to_string(), 74200.0)]);
        assert!(doc_gia_bao_gia(&["131498-1".into()]).is_err());
        assert!(doc_gia_bao_gia(&["131498-1=abc".into()]).is_err());
    }

    #[test]
    fn ban_sao_khong_ghi_de() {
        let d = std::env::temp_dir().join(format!("ohta_ban_sao_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let s = d.join("1-s.dxf");
        std::fs::write(&s, "goc").unwrap();
        let p2 = ban_sao_sua(&s).unwrap();
        assert!(p2.ends_with("1-s (2).dxf"));
        std::fs::write(&p2, "sua tay").unwrap();
        assert_eq!(ban_sao_sua(&s).unwrap(), p2);
        std::thread::sleep(std::time::Duration::from_millis(50));
        std::fs::write(&s, "ve lai").unwrap();
        let p3 = ban_sao_sua(&s).unwrap();
        assert!(p3.ends_with("1-s (3).dxf"));
        assert_eq!(std::fs::read_to_string(&p2).unwrap(), "sua tay");
        assert_eq!(std::fs::read_to_string(&s).unwrap(), "ve lai");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn doc_giao_thuc() {
        let r = doc_dau_ra("@ Đang tải…\r\n@ [THỬ — chưa gửi]\n@Ana\nNội dung tin\n#TM x\n#KQ {\"thanh_cong\": false, \"loi\": [\"a\"]}\n#LOI hỏng\n");
        assert_eq!(r.tien_do, vec!["Đang tải…".to_string(), "[THỬ — chưa gửi]\n@Ana\nNội dung tin".to_string()]);
        assert_eq!(r.ket_qua, Some(json!({"thanh_cong": false, "loi": ["a"]})));
        assert_eq!(r.loi.as_deref(), Some("hỏng"));
        assert_eq!(doc_dau_ra("#KQ không-json").ket_qua, Some(json!("không-json")));
    }

    #[test]
    fn tham_so_dung_thu_tu() {
        let a = OrderAction::SendCheck {
            ma: "130819".into(),
            ai: Some("Opus 5.5(high)".into()),
            tags: vec!["An".into(), "Bình".into()],
            dir: Some(PathBuf::from(r"C:\Don\130819")),
            files: vec![],
            text_file: None,
            dry_run: true,
        };
        assert_eq!(
            tham_so_cs(&a),
            ["--gui-chuoi-don", "130819", "--ai", "Opus 5.5(high)", "--tag", "An", "--tag", "Bình", "--tm", r"C:\Don\130819", "--thu"]
        );
        let q = OrderAction::SendQuestions { ma: "1".into(), ai: None, tags: vec!["An".into()], dir: None, dry_run: true };
        assert_eq!(tham_so_cs(&q), ["--gui-cau-hoi", "1", "--tag", "An", "--thu"]);
        let c = OrderAction::Cap { dir: PathBuf::from("D"), company: None };
        assert_eq!(tham_so_cs(&c), ["--xuat-don", "D"]);
        let s = OrderAction::Start { ma: "1".into(), nguoi: None, dry_run: false };
        assert_eq!(tham_so_cs(&s), ["--nhan-don", "1"]);
    }
}
