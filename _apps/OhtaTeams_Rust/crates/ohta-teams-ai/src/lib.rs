pub mod ai_don;
pub mod ai_don_ai;
pub mod ai_refine;
pub mod ai_schema;
pub mod corner_cutout;
pub mod dossier;
pub mod dxf_text;
pub mod fname_store;
pub mod headless_cad;
pub mod intake;
pub mod lessons;
pub mod llm_client;
pub mod order_reply;
pub mod pdf_merge;
pub mod pipeline;
pub mod plate_spec;
pub mod pricing;
pub mod qa_update;
pub mod qc_rules;
pub mod queue;
pub mod tin_chuoi_don;
pub mod tham_khao;
pub mod tinh_chinh;
pub mod trav;
pub mod unfold;

use std::path::{Path, PathBuf};

/// Tiến trình con không mở cửa sổ console (CREATE_NO_WINDOW). Ứng dụng giao diện gọi Python / CLI mà thiếu cờ này
/// thì mỗi lần gọi Windows bật một cửa sổ đen và cướp focus.
pub fn lenh_an(exe: impl AsRef<std::ffi::OsStr>) -> std::process::Command {
    let mut c = std::process::Command::new(exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c
}

/// Tên các thư mục con chuẩn trong hồ sơ AI của một đơn (`<thư mục đơn>\ai\...`).
pub const THU_MUC_AI_GOC: &str = "ai\\goc";
pub const THU_MUC_AI_HO_SO: &str = "ai\\ho_so";
pub const THU_MUC_AI_BAN_VE: &str = "ai\\ban_ve";

/// Tìm thư mục script Python vẽ DXF (`_apps/OhtaTeams/ve_dxf`) đi ngược từ thư mục hiện tại / exe.
pub fn tim_thu_muc_ve_dxf(bat_dau: &Path) -> Option<PathBuf> {
    let mut cur = Some(bat_dau);
    while let Some(dir) = cur {
        let candidate = dir.join("_apps").join("OhtaTeams").join("ve_dxf");
        if candidate.is_dir() {
            return Some(candidate);
        }
        cur = dir.parent();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tim_duoc_thu_muc_ve_dxf_hien_tai() {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let ve_dxf = tim_thu_muc_ve_dxf(manifest_dir);
        assert!(ve_dxf.is_some(), "Phai tim thay _apps/OhtaTeams/ve_dxf");
        assert!(ve_dxf.unwrap().join("ve.py").is_file(), "Phai co script ve.py");
    }
}
