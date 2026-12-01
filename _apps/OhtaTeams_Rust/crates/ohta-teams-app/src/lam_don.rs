//! Nhóm lệnh `lamdon` (skill ohta-lamdon): nhận đơn → vẽ lại → CAP → gửi check, trả về JSON CLI-Anything.
//! Chạy exe làm đơn cùng giao thức `@`/`#KQ`/`#LOI` (`OhtaTeams_Rust.exe` cạnh exe này — `cs_cli`; dự phòng OhtaTeams.exe C#)
//! rồi đổi sang JSON. Tách tiến trình để CAD riêng (xuất đơn) và Python chạy như khi tab CAD gọi.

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
    /// Mốc bắt đầu làm: Người triển khai = người đăng nhập (hoặc --nguoi), Trạng thái → Đang triển khai
    Start {
        ma: String,
        #[arg(long)]
        nguoi: Option<String>,
        #[arg(long)]
        dry_run: bool,
    },
    /// Luật + trải phẳng + vẽ ai\ban_ve + gom <mã>-s.dxf từ ai\chi_tiet.json (không gọi AI)
    Redraw { dir: PathBuf },
    /// Render <mã>-s.dxf và <mã>-A.dxf bằng CadCraft ra <mã>-s.png / <mã>-A.png cạnh chúng (không sửa DXF)
    Render { dir: PathBuf },
    /// CAP không cần ZWCAD (CadCraft): quét <mã>-s.dxf → data\<mã>-data.csv + <mã>.csv có giá + <mã>-A.dxf + <mã>.pdf
    CapCsv {
        dir: PathBuf,
        /// Công ty tính giá (bỏ trống = CongTy trong data\<mã>-gia.json)
        company: Option<String>,
        /// Không tính giá, giữ giá đang có
        #[arg(long)]
        no_price: bool,
        /// Không tạo file A
        #[arg(long)]
        no_file_a: bool,
        /// Không in PDF
        #[arg(long)]
        no_pdf: bool,
        /// PDF in theo gro.ctb (đen, màu 1 giữ đỏ — như in tay trên tab CSV); mặc định giữ màu như OHTA_XUAT_DON (ohta_mau.ctb)
        #[arg(long)]
        pdf_gro: bool,
        /// Giá trên báo giá (見積) của từng tấm, dạng "tên tấm=giá" (lặp lại được): ghi làm giá tay, tính lại không đè
        #[arg(long = "gia-bao-gia")]
        gia_bao_gia: Vec<String>,
    },
    /// Đơn tham khảo (参考): truy đơn gốc, so từng tấm → ai\tham_khao.json (chưa chốt gì, không ghi kho)
    Ref {
        dir: PathBuf,
        /// Nguyên văn cột 注意 (bỏ trống = chu_y trong ai\tiep_nhan.json)
        #[arg(long)]
        note: Option<String>,
    },
    /// Ghi quyết định NGƯỜI DÙNG đã chốt cho một tấm (số thứ tự từ 1)
    RefDecide {
        dir: PathBuf,
        #[arg(long)]
        plate: usize,
        /// Tên tấm gốc để repeat
        #[arg(long, conflicts_with = "new", required_unless_present = "new")]
        repeat: Option<String>,
        /// Làm mới, không dùng lại
        #[arg(long)]
        new: bool,
    },
    /// Ghi lý do NGƯỜI DÙNG bỏ qua cảnh báo 🔴 (không thấy đơn gốc, nghi nhầm mã…)
    RefSkip {
        dir: PathBuf,
        #[arg(long)]
        reason: String,
    },
    /// Tạo tệp repeat đã chốt: <mã>-rp.csv, <mã>.pdf, <mã>-番号.PDF, data\<mã>-rp.json
    RefBuild { dir: PathBuf },
    /// Mở bản sao "<mã>-s (2).dxf" trong app CadCraft (không bao giờ mở/ghi đè chính <mã>-s.dxf)
    Open { dir: PathBuf },
    /// CAP: ZWCAD ẩn xuất <mã>.csv có giá + <mã>-A.dxf + <mã>.pdf; kết quả = ai\xuat_don.json
    Cap {
        dir: PathBuf,
        /// Công ty tính giá (bỏ trống = cong_ty_gia trong ai\tiep_nhan.json)
        company: Option<String>,
    },
    /// Gửi check: tin theo mau_tin_don.txt + <mã>.zip vào chuỗi đơn ở kênh đơn, Người check + Đang check
    SendCheck {
        ma: String,
        /// Nhãn AI trong tin, vd "Opus 5.5(high)"
        #[arg(long)]
        ai: Option<String>,
        #[arg(long = "tag")]
        tags: Vec<String>,
        /// Thư mục đơn (bỏ trống = tự tìm theo ⚙ Thư mục đơn)
        #[arg(long)]
        dir: Option<PathBuf>,
        /// Tệp đính kèm thay cho zip tự đóng gói
        #[arg(long = "file")]
        files: Vec<PathBuf>,
        /// Tệp UTF-8 chứa nội dung tin thay cho mẫu
        #[arg(long)]
        text_file: Option<PathBuf>,
        #[arg(long)]
        dry_run: bool,
    },
    /// Gửi hoàn thành: đính <mã>.zip vào đơn, gửi tin tag người phụ trách, Đã hoàn thành + ngày + số tấm theo CSV
    SendDone {
        ma: String,
        /// Người tag thay cho bảng Người phụ trách
        #[arg(long = "tag")]
        tags: Vec<String>,
        #[arg(long)]
        dir: Option<PathBuf>,
        #[arg(long)]
        text_file: Option<PathBuf>,
        /// Người dùng xác nhận Câu hỏi - xác nhận của đơn đã được trả lời
        #[arg(long)]
        answered: bool,
        #[arg(long)]
        dry_run: bool,
    },
}

/// Tham số dòng lệnh của OhtaTeams.exe cho từng lệnh.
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
        | OrderAction::Ref { .. }
        | OrderAction::RefDecide { .. }
        | OrderAction::RefSkip { .. }
        | OrderAction::RefBuild { .. } => {} // chạy trong tiến trình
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

/// Đọc stdout giao thức ThuNhanhCli: `@ …` tiến độ (dòng không tiền tố nối vào dòng trước), `#KQ json`, `#LOI …`.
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

/// Exe chạy lệnh làm đơn: `OhtaTeams_Rust.exe` cạnh exe này (bản Rust, cùng cờ với C#), không có thì
/// `_apps\OhtaTeams\bin\OhtaTeams.exe` gần nhất khi đi ngược từ thư mục exe / thư mục hiện tại.
fn tim_exe_cs() -> Result<PathBuf, String> {
    if let Some(p) = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("OhtaTeams_Rust.exe"))).filter(|p| p.is_file()) {
        return Ok(p);
    }
    let goc = [
        std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)),
        std::env::current_dir().ok(),
    ];
    for g in goc.into_iter().flatten() {
        for d in g.ancestors() {
            let p = d.join("_apps").join("OhtaTeams").join("bin").join("OhtaTeams.exe");
            if p.is_file() {
                return Ok(p);
            }
        }
    }
    Err("Không thấy _apps\\OhtaTeams\\bin\\OhtaTeams.exe (build bằng build_ohta.ps1 ở thư mục chính).".into())
}

pub fn chay_order(a: OrderArgs) -> Result<(Value, String), String> {
    if let OrderAction::CapCsv { dir, company, no_price, no_file_a, no_pdf, pdf_gro, gia_bao_gia } = &a.action {
        let gia_bao_gia = doc_gia_bao_gia(gia_bao_gia)?;
        let tuy_chon = TuyChonCap { tinh_gia: !no_price, tao_file_a: !no_file_a, in_pdf: !no_pdf, pdf_mau: !pdf_gro, gia_bao_gia };
        return cap_csv_json(dir, company.as_deref().unwrap_or(""), &tuy_chon);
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
    // lỗi vẫn kèm kết quả (vd xuat_don.json có danh sách loi) để agent sửa đúng chỗ
    let mut loi = r.loi.unwrap_or_else(|| format!("OhtaTeams.exe thoát mã {:?}", out.status.code()));
    if let Some(kq) = &r.ket_qua {
        loi.push_str(&format!(" | ket_qua: {kq}"));
    }
    if !human.is_empty() {
        loi.push_str(&format!(" | tien_do: {human}"));
    }
    Err(loi)
}

/// `<mã>-s.dxf` và `<mã>-A.dxf` (có thì) của thư mục đơn → PNG cùng tên. Trả về các PNG đã ghi.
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

/// Exe app CadCraft: `bin\cadcraft\cadcraft.exe` cạnh exe này (bản đóng gói), dự phòng bản `cargo install`
/// của build_rust.ps1 ở `%LOCALAPPDATA%\OHTA_TOOL\cadcraft\bin`. None → giao diện ẩn nút.
pub fn tim_cadcraft() -> Option<PathBuf> {
    let canh = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("cadcraft").join("cadcraft.exe")));
    let cai = std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join("OHTA_TOOL").join("cadcraft").join("bin").join("cadcraft.exe"));
    [canh, cai].into_iter().flatten().find(|p| p.is_file())
}

/// Bản sao để sửa trong CadCraft (ADR 0012, Q7): `<mã>-s (n).dxf` đầu tiên chưa có, hoặc bản đã có
/// mà mới hơn `-s.dxf` (đang sửa dở — giữ). Bản cũ hơn `-s.dxf` không bị ghi đè, lấy số kế tiếp.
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
    // log CadCraft không được lẫn vào stdout JSON của CLI
    use std::process::Stdio;
    std::process::Command::new(&exe).arg("--").arg(&p).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| format!("Không mở được {}: {e}", exe.display()))?;
    Ok(p)
}

/// CAP phần CSV trên CadCraft (ADR 0012 bước 4): cài đặt tab CSV + bảng giá của máy, như lệnh OHTA_XUAT_DON phần CSV.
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
    let cd = cap::CaiDat { sap_xep: KieuSapXep::tu_so(sap_xep), che_do_tinh: che_do_tinh as i32, tao_file_a: tc.tao_file_a, in_pdf: tc.in_pdf, pdf_mau: tc.pdf_mau, ..Default::default() };
    let cat = ohta_teams_ai::fname_store::FnameCatalogData::load_from_module_dir(&crate::cs_cli::goc().join("01_Fname"), None);
    let khong_can_z = |m: &str| cat.find_material(m).is_some_and(|x| x.z.trim().is_empty());
    let gia_vl = ohta_teams_cad::tinh_gia::doc_gia_vl(&ohta_teams_cad::csv_xuat::duong_gia_vl(tm, &ma))?;
    let bang = if tinh_gia { nguon_gia::doc_bang_gia()? } else { None };
    // giá báo giá của từng tấm: ghi làm giá tay trước khi tính, nên tính lại hay mất kết nối bảng giá đều không đè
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
    let mut kq = match &bang {
        Some((b, _)) => {
            let f = |ds: &mut [ohta_teams_cad::csv_xuat::Tam], don: &ohta_teams_cad::csv_xuat::GiaDon| {
                // bảng giá tra theo tên gốc: tên Nhật phải đổi trước (như CsvTabViewModel.XuatDonTuDong), không thì mất hệ số của công ty
                ap_bao_gia(ds);
                let nhap = if cong_ty.is_empty() { don.cong_ty.clone().unwrap_or_default() } else { cong_ty.to_string() };
                let goc = ohta_teams_ai::pricing::ten_goc_cong_ty(b.cong_ty_uu_dai.keys(), &b.ten_nhat, &nhap);
                let mut cb = tg::ham_tinh_gia(b, goc.as_deref().unwrap_or(&nhap), &gia_vl, khong_toi_thieu_kg)(ds, don);
                if goc.is_none() && !nhap.is_empty() {
                    cb.push(format!("Công ty \"{nhap}\" không xác định được trong bảng giá: giá tính theo hệ số thường, kiểm lại tên."));
                }
                cb
            };
            cap::xuat_csv(&s, &cd, &khong_can_z, Some(&f))?
        }
        None if !tc.gia_bao_gia.is_empty() => cap::xuat_csv(&s, &cd, &khong_can_z, Some(&chi_bao_gia))?,
        None => cap::xuat_csv(&s, &cd, &khong_can_z, None)?,
    };
    match (&bang, tinh_gia) {
        (Some((_, Some(ghi_chu))), _) => kq.canh_bao_gia.push(ghi_chu.clone()),
        (None, true) => kq.canh_bao_gia.push("Chưa cài kết nối bảng giá (tab CSV ⚙): giữ giá đang có.".into()),
        _ => {}
    }
    if kq.file_a.is_some() || kq.pdf.is_some() {
        // gộp mốc file A / PDF vào ai\xuat_don.json (giữ các trường khác của lần CAP trước): lần sau biết tệp đã bị sửa tay chưa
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
        }
        let _ = std::fs::create_dir_all(tm.join("ai"));
        let _ = ohta_teams_ai::ai_don::ghi_an_toan(&fj, serde_json::to_string_pretty(&v).unwrap_or_default().as_bytes());
    }
    Ok(kq)
}

/// Tuỳ chọn của lamdon cap-csv.
pub struct TuyChonCap {
    pub tinh_gia: bool,
    pub tao_file_a: bool,
    pub in_pdf: bool,
    pub pdf_mau: bool,
    /// (tên tấm, giá báo giá): ghi làm giá tay trước khi tính giá
    pub gia_bao_gia: Vec<(String, f64)>,
}

/// "131498-1=47000" → ("131498-1", 47000). Sai dạng thì lỗi, không đoán.
fn doc_gia_bao_gia(ds: &[String]) -> Result<Vec<(String, f64)>, String> {
    ds.iter()
        .map(|d| {
            let (n, g) = d.rsplit_once('=').ok_or_else(|| format!("--gia-bao-gia \"{d}\": cần dạng tên tấm=giá"))?;
            let gia = g.trim().replace(',', "").parse::<f64>().map_err(|_| format!("--gia-bao-gia \"{d}\": giá không phải số"))?;
            Ok((n.trim().to_string(), gia))
        })
        .collect()
}

/// Kết quả cap_csv cho CLI: chưa ghi được <mã>.csv (còn lỗi) thì là lỗi kèm kết quả để agent sửa đúng chỗ.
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
    if kq.csv.is_some() {
        Ok((v, human))
    } else {
        Err(format!("{} | ket_qua: {v}", kq.trang_thai))
    }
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
        assert_eq!(ban_sao_sua(&s).unwrap(), p2); // đang sửa dở, mới hơn -s → dùng lại
        std::thread::sleep(std::time::Duration::from_millis(50));
        std::fs::write(&s, "ve lai").unwrap(); // -s vẽ lại sau → không đè bản (2)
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
        let c = OrderAction::Cap { dir: PathBuf::from("D"), company: None };
        assert_eq!(tham_so_cs(&c), ["--xuat-don", "D"]);
        let s = OrderAction::Start { ma: "1".into(), nguoi: None, dry_run: false };
        assert_eq!(tham_so_cs(&s), ["--nhan-don", "1"]);
    }
}
