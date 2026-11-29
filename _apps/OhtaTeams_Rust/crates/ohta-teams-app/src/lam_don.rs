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
        OrderAction::Render { .. } | OrderAction::Open { .. } => {} // chạy trong tiến trình
        OrderAction::Cap { dir, company } => {
            v.extend(["--xuat-don".into(), s(dir)]);
            if let Some(c) = company {
                v.push(c.clone());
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
