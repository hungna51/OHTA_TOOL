//! Chốt "gửi lên Teams phải bấm duyệt" cho AI chạy trong app (Trợ lý, hội thoại đơn), ở mọi chế độ. App đặt
//! OHTA_CHAN_GUI=1: lệnh gửi không chạy mà trả dấu [[CAN_DUYET_GUI:…]] mang nguyên lệnh; người dùng bấm duyệt thì lượt
//! sau có OHTA_CHO_GUI=<mã>:<số> và chỉ ĐÚNG lệnh đó (cả nội dung tệp kèm) chạy được một lần.

use crate::cli::{ChatAction, ChatArgs, Cmd, FilesAction, FilesArgs};
use crate::lam_don::OrderAction;
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use std::path::Path;

pub const CHAN: &str = "OHTA_CHAN_GUI";
pub const CHO: &str = "OHTA_CHO_GUI";
const DAU: &str = "[[CAN_DUYET_GUI:";

fn la_gui(c: &Cmd) -> bool {
    match c {
        Cmd::Chat(ChatArgs { action: ChatAction::Reply { .. } | ChatAction::Create { .. } | ChatAction::Forward { .. } }) => true,
        Cmd::Files(FilesArgs { action: FilesAction::Upload { .. } }) => true,
        Cmd::LamDon(a) => matches!(a.action, OrderAction::SendCheck { dry_run: false, .. } | OrderAction::SendDone { dry_run: false, .. }),
        _ => false,
    }
}

/// Băm lệnh kèm nội dung mọi tệp nêu trong lệnh: sửa tệp sau khi duyệt thì mã không còn khớp.
fn ma_lenh(args: &[String]) -> String {
    let mut s = String::new();
    for a in args {
        s.push_str(&format!("{}:{a}\n", a.len()));
        if Path::new(a).is_file() {
            s.push_str(&ohta_teams_ai::intake::ma_bam_file(Path::new(a)).unwrap_or_else(|_| "?".into()));
        }
    }
    ohta_teams_ai::intake::ma_bam_chu(&s)
}

/// Lệnh cho người đọc; tệp nội dung tin (--text-file) hiện luôn nội dung.
fn mo_ta(args: &[String]) -> String {
    let mut s = args.iter().map(|a| if a.contains(' ') { format!("\"{a}\"") } else { a.clone() }).collect::<Vec<_>>().join(" ");
    for w in args.windows(2).filter(|w| w[0] == "--text-file") {
        s.push_str(&format!("\n\n{}", std::fs::read_to_string(&w[1]).unwrap_or_default().trim()));
    }
    s
}

/// Duyệt dùng một lần: lần thứ hai cùng số thì không tạo được tệp.
fn dung_mot_lan(so: &str) -> bool {
    if so.is_empty() || !so.chars().all(|c| c.is_ascii_alphanumeric()) {
        return false;
    }
    let d = std::env::temp_dir().join("OHTA_TOOL").join("duyet_gui");
    std::fs::create_dir_all(&d).is_ok() && std::fs::OpenOptions::new().write(true).create_new(true).open(d.join(so)).is_ok()
}

fn xet(args: &[String], cho: Option<&str>) -> Result<(), String> {
    let ma = ma_lenh(args);
    if let Some((m, so)) = cho.and_then(|c| c.split_once(':')) {
        if m == ma && dung_mot_lan(so) {
            return Ok(());
        }
    }
    let goi = B64.encode(format!("{ma}\n{}", mo_ta(args)));
    Err(format!("{DAU}{goi}]] Chưa gửi: gửi lên Teams phải được người dùng bấm duyệt trong app. Dừng ở đây, không thử cách khác."))
}

/// Ok(true) = lệnh gửi đã được duyệt (bỏ qua chế độ chỉ xem); Ok(false) = không phải lệnh gửi / không bị chốt.
pub fn kiem(c: &Cmd) -> Result<bool, String> {
    if std::env::var_os(CHAN).is_none() || !la_gui(c) {
        return Ok(false);
    }
    // REPL: mọi lệnh cùng một dòng tham số nên không duyệt riêng được → mã luôn khác, không chạy
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return Err("Chưa gửi: gửi lên Teams phải chạy bằng một lệnh riêng để người dùng duyệt.".into());
    }
    xet(&args, std::env::var(CHO).ok().as_deref())?;
    std::env::remove_var(CHAN); // tiến trình con của lamdon chạy tiếp được
    Ok(true)
}

/// Cờ gửi gọi thẳng OhtaTeams_Rust.exe (không qua CLI) khi đang bị chốt.
pub fn chan_goi_thang(thu: bool) -> Result<(), String> {
    if std::env::var_os(CHAN).is_some() && !thu {
        return Err("Chưa gửi: gọi qua cli-anything-ohta-teams lamdon send-check / send-done để người dùng duyệt.".into());
    }
    Ok(())
}

/// Tìm dấu xin duyệt trong kết quả lệnh → (mã, mô tả).
pub fn doc_dau(chu: &str) -> Option<(String, String)> {
    let (_, r) = chu.split_once(DAU)?;
    let (goi, _) = r.split_once("]]")?;
    let s = String::from_utf8(B64.decode(goi).ok()?).ok()?;
    let (ma, mt) = s.split_once('\n')?;
    (ma.len() == 64 && ma.chars().all(|c| c.is_ascii_hexdigit())).then(|| (ma.to_string(), mt.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn chi_dung_lenh_da_duyet_va_mot_lan() {
        let l = a(&["chat", "reply", "1", "--text", "xin chào bạn"]);
        let (ma, mt) = doc_dau(&xet(&l, None).unwrap_err()).unwrap();
        assert_eq!(mt, "chat reply 1 --text \"xin chào bạn\"");
        let so = format!("t{}", std::process::id());
        let tep = std::env::temp_dir().join("OHTA_TOOL").join("duyet_gui").join(&so);
        let _ = std::fs::remove_file(&tep);
        let cho = format!("{ma}:{so}");
        assert!(xet(&a(&["chat", "reply", "1", "--text", "khác"]), Some(&cho)).is_err());
        assert!(xet(&l, Some(&cho)).is_ok());
        assert!(xet(&l, Some(&cho)).is_err()); // gửi lần hai phải duyệt lại
        assert!(xet(&l, Some(&format!("{ma}:../x"))).is_err());
        std::fs::remove_file(&tep).unwrap();
    }

    #[test]
    fn sua_tep_sau_khi_duyet_thi_khong_khop() {
        let f = std::env::temp_dir().join(format!("ohta_duyet_{}.txt", std::process::id()));
        std::fs::write(&f, "nội dung 1").unwrap();
        let l = a(&["lamdon", "send-done", "1", "--text-file", f.to_str().unwrap()]);
        let (m1, mt) = doc_dau(&xet(&l, None).unwrap_err()).unwrap();
        assert!(mt.ends_with("nội dung 1"));
        std::fs::write(&f, "nội dung 2").unwrap();
        assert_ne!(m1, ma_lenh(&l));
        std::fs::remove_file(&f).unwrap();
    }

    #[test]
    fn dau_gia_bi_bo() {
        assert!(doc_dau("không có gì").is_none() && doc_dau("[[CAN_DUYET_GUI:abc]]").is_none());
        assert!(doc_dau(&format!("[[CAN_DUYET_GUI:{}]]", B64.encode("ngan\nx"))).is_none());
    }
}
