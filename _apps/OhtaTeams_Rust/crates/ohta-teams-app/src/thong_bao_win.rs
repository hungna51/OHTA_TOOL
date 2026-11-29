//! Thông báo Windows mang tên "OHTA Teams"; bấm vào thì mở đúng đơn trong app.
//! Cách chạy: registry HKCU đăng ký tên hiển thị (AppUserModelId) và giao thức `ohtateams://` trỏ về exe này.
//! Bấm thông báo → Windows chạy exe với `ohtateams://don/<mã>` → exe ghi yêu cầu vào mo_don.txt;
//! nếu đã có app đang chạy (giữ khoá dang_chay.lock) thì exe mới thoát ngay, app đang chạy đọc tệp và mở đơn.

use std::path::PathBuf;
use std::sync::OnceLock;

const AUMID: &str = "OFT.OhtaTeams";
const GIAO_THUC: &str = "ohtateams";

/// Ghi registry (HKCU, không cần quyền quản trị). Gọi mỗi lần mở app để luôn trỏ đúng exe đang dùng.
pub fn dang_ky() {
    #[cfg(windows)]
    {
        use winreg::{enums::HKEY_CURRENT_USER, RegKey};
        let Ok(exe) = std::env::current_exe() else { return };
        let hk = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok((k, _)) = hk.create_subkey(format!(r"Software\Classes\AppUserModelId\{AUMID}")) {
            let _ = k.set_value("DisplayName", &"OHTA Teams");
        }
        if let Ok((k, _)) = hk.create_subkey(format!(r"Software\Classes\{GIAO_THUC}")) {
            let _ = k.set_value("", &"URL:OHTA Teams");
            let _ = k.set_value("URL Protocol", &"");
            if let Ok((c, _)) = k.create_subkey(r"shell\open\command") {
                let _ = c.set_value("", &format!("\"{}\" \"%1\"", exe.display()));
            }
        }
    }
}

fn tep(ten: &str) -> Option<PathBuf> {
    ohta_teams_core::config::thu_muc_local_teams().map(|d| d.join(ten))
}

/// Giữ khoá "app đang chạy" tới hết tiến trình. false = đã có app khác giữ.
pub fn giu_khoa() -> bool {
    static KHOA: OnceLock<std::fs::File> = OnceLock::new();
    if KHOA.get().is_some() {
        return true;
    }
    let Some(f) = tep("dang_chay.lock") else { return true };
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let mut o = std::fs::OpenOptions::new();
    o.create(true).truncate(false).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        o.share_mode(0);
    }
    match o.open(&f) {
        Ok(h) => {
            let _ = KHOA.set(h);
            true
        }
        Err(_) => false,
    }
}

/// Gọi đầu `main`. Có tham số `ohtateams://…` thì ghi yêu cầu mở; trả true nếu app khác đang chạy (exe này nên thoát).
pub fn xu_ly_tham_so(args: &[String]) -> bool {
    let Some(a) = args.iter().find(|a| a.starts_with("ohtateams:")) else {
        giu_khoa();
        return false;
    };
    let id = a.trim_start_matches("ohtateams:").trim_start_matches('/').trim_start_matches("don/").trim_end_matches('/');
    let id = if id == "mo" { "" } else { id };
    if let Some(f) = tep("mo_don.txt") {
        let _ = std::fs::write(f, id);
    }
    !giu_khoa()
}

/// Yêu cầu mở đang chờ: Some("") = chỉ đưa app lên trước, Some(mã) = mở đơn đó.
pub fn lay_yeu_cau_mo() -> Option<String> {
    let f = tep("mo_don.txt")?;
    let s = std::fs::read_to_string(&f).ok()?;
    let _ = std::fs::remove_file(&f);
    Some(s.trim().to_string())
}

/// Hiện thông báo góc màn hình qua PowerShell ẩn (không thêm thư viện). Chữ đi qua biến môi trường và được
/// escape XML nên không chèn được lệnh. `don_id` rỗng = bấm vào chỉ mở app.
pub fn hien(tieu_de: &str, than: &str, don_id: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const PS: &str = r#"$m=[Windows.UI.Notifications.ToastNotificationManager,Windows.UI.Notifications,ContentType=WindowsRuntime];
$null=[Windows.Data.Xml.Dom.XmlDocument,Windows.Data.Xml.Dom.XmlDocument,ContentType=WindowsRuntime];
$e=[Security.SecurityElement];
$x=New-Object Windows.Data.Xml.Dom.XmlDocument;
$x.LoadXml('<toast launch="'+$e::Escape($env:OT_TB_MO)+'" activationType="protocol"><visual><binding template="ToastGeneric"><text>'+$e::Escape($env:OT_TB_TIEUDE)+'</text><text>'+$e::Escape($env:OT_TB_THAN)+'</text></binding></visual></toast>');
$m::CreateToastNotifier($env:OT_TB_AUMID).Show([Windows.UI.Notifications.ToastNotification]::new($x))"#;
        let mo = if don_id.is_empty() { format!("{GIAO_THUC}://mo") } else { format!("{GIAO_THUC}://don/{don_id}") };
        use base64::Engine as _;
        // -EncodedCommand (UTF-16LE base64): truyền -Command thì PowerShell 5.1 làm rơi dấu nháy kép trong XML
        let ma: Vec<u8> = PS.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let ma = base64::engine::general_purpose::STANDARD.encode(ma);
        let _ = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand", &ma])
            .env("OT_TB_TIEUDE", tieu_de)
            .env("OT_TB_THAN", than)
            .env("OT_TB_MO", mo)
            .env("OT_TB_AUMID", AUMID)
            .creation_flags(0x0800_0000)
            .spawn();
    }
}
