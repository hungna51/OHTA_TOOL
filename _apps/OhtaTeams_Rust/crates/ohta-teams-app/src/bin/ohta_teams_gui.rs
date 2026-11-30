#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use ohta_teams_app::gui::launch_gui;
use ohta_teams_core::{
    doc_dang_lam, doc_ma_teams, file_dang_lam_mac_dinh, file_teams_json, file_token_bin,
    tim_thu_muc_teams,
};
use ohta_teams_ai::tim_thu_muc_ve_dxf;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize)]
struct KiemTraMoiTruong {
    thu_muc_teams: String,
    co_teams_json: bool,
    co_token_bin: bool,
    so_don_dang_lam: usize,
    luc_dang_lam: String,
    thu_muc_ve_dxf: String,
}

fn attach_parent_console_if_needed() {
    #[cfg(windows)]
    unsafe {
        extern "system" {
            fn AttachConsole(dw_process_id: u32) -> i32;
        }
        const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn kiem_tra_moi_truong() -> KiemTraMoiTruong {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let teams_dir = tim_thu_muc_teams(&exe_dir).or_else(|| tim_thu_muc_teams(&cwd));
    let co_teams_json = teams_dir
        .as_ref()
        .and_then(|d| std::fs::read_to_string(file_teams_json(d)).ok())
        .and_then(|s| doc_ma_teams(&s).ok())
        .map(|m| !m.tenant_id.is_empty() && !m.client_id.is_empty())
        .unwrap_or(false);
    let co_token_bin = file_token_bin()
        .and_then(|p| std::fs::read(p).ok())
        .map(|b| !b.is_empty())
        .unwrap_or(false);
    let mut so_don = 0usize;
    let mut luc = String::from("chưa có file");
    if let Some(f) = file_dang_lam_mac_dinh() {
        if let Ok(json) = std::fs::read_to_string(&f) {
            if let Ok(dl) = doc_dang_lam(&json) {
                so_don = dl.don.len();
                luc = if dl.luc.is_empty() { "không rõ".into() } else { dl.luc };
            }
        }
    }
    let ve_dxf_dir = tim_thu_muc_ve_dxf(&exe_dir).or_else(|| tim_thu_muc_ve_dxf(&cwd));
    KiemTraMoiTruong {
        thu_muc_teams: teams_dir
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "Không tìm thấy 06_Teams".into()),
        co_teams_json,
        co_token_bin,
        so_don_dang_lam: so_don,
        luc_dang_lam: luc,
        thu_muc_ve_dxf: ve_dxf_dir
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "Không tìm thấy _apps/OhtaTeams/ve_dxf".into()),
    }
}

fn main() {
    // worker đọc DWG (tự chuyển DWG → DXF khi tải tệp đơn, ADR 0013) — phải đứng đầu main
    #[cfg(feature = "cadcraft")]
    if let Some(ma) = ohta_teams_cad::chuyen_dxf::lam_worker() {
        std::process::exit(ma);
    }
    #[cfg(feature = "cadcraft")]
    let _ = ohta_teams_ai::pipeline::CHUYEN_DWG.set(|tm| ohta_teams_cad::chuyen_dxf::tu_chuyen_thu_muc(tm).1);
    let args: Vec<String> = std::env::args().skip(1).collect();
    // cờ của OhtaTeams.exe bản C# (tab CAD 05_AI, xuất đơn, skill ohta-lamdon): chạy ẩn, in giao thức @ / #KQ / #LOI
    if ohta_teams_app::cs_cli::la_lenh(&args) {
        std::process::exit(ohta_teams_app::cs_cli::chay(&args));
    }
    if args.iter().any(|a| a == "--version") {
        attach_parent_console_if_needed();
        println!("OhtaTeams_Rust {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if args.iter().any(|a| a == "--check") {
        attach_parent_console_if_needed();
        let info = kiem_tra_moi_truong();
        println!("{}", serde_json::to_string_pretty(&info).unwrap_or_default());
        return;
    }
    // bấm thông báo → ohtateams://don/<mã>; app đã chạy thì để app đó mở đơn, exe này thoát
    if ohta_teams_app::thong_bao_win::xu_ly_tham_so(&args) {
        return;
    }
    ohta_teams_app::thong_bao_win::dang_ky();
    // cài / cập nhật skill OHTA_TOOL vào Claude Code của máy (chạy nền)
    ohta_teams_app::cai_skill::dong_bo_nen();
    launch_gui();
}
