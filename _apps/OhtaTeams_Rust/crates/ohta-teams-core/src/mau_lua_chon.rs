//! Màu của các giá trị cột lựa chọn (choice) trong danh sách đơn và chi tiết đơn.
//! Mặc định: bảng màu Trạng thái (`mau_trang_thai`), giá trị khác lấy 1 trong 8 màu theo băm tên.
//! Người dùng tự chỉnh màu nền từng giá trị (nút 🎨): lưu trên máy ở %LOCALAPPDATA%\OHTA_TOOL\teams\mau_lua_chon.json
//! dạng {"<tên cột>": {"<giá trị>": "#rrggbb"}}; nạp một lần vào bộ nhớ (gọi trong lúc vẽ giao diện, không đọc tệp mỗi lần).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};

use crate::table_rules::{mau_nhan, mau_trang_thai};

pub const MAU_NEN: &[&str] = &["#DCEBFF", "#FFE3D6", "#DDF3DC", "#F1E1FF", "#FFF0C2", "#D6F2F2", "#FFDDE8", "#E6E6F5"];
pub const MAU_CHU: &[&str] = &["#1F4E99", "#9A3B10", "#1F6B2A", "#6B2C91", "#7A5B00", "#0F6466", "#9B1E4A", "#3D3D7A"];

type BangMau = BTreeMap<String, BTreeMap<String, String>>;

fn tep() -> Option<PathBuf> {
    crate::config::thu_muc_local_teams().map(|d| d.join("mau_lua_chon.json"))
}

fn bang() -> &'static RwLock<BangMau> {
    static B: OnceLock<RwLock<BangMau>> = OnceLock::new();
    B.get_or_init(|| {
        let b = tep().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        RwLock::new(b)
    })
}

/// "#rrggbb" hợp lệ → chữ thường; sai → None.
fn chuan_hex(s: &str) -> Option<String> {
    let s = s.trim();
    (s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())).then(|| s.to_lowercase())
}

/// Chữ đen hay trắng trên nền `hex` (độ sáng cảm nhận).
pub fn mau_chu_tren(hex: &str) -> &'static str {
    let v = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0) as f64;
    if hex.len() < 7 {
        return "#1B1B1B";
    }
    let sang = 0.299 * v(1) + 0.587 * v(3) + 0.114 * v(5);
    if sang > 150.0 {
        "#1B1B1B"
    } else {
        "#FFFFFF"
    }
}

/// (nền, chữ) của giá trị `gia_tri` ở cột `cot`.
pub fn mau(cot: &str, gia_tri: &str) -> (String, String) {
    if let Some(h) = bang().read().ok().and_then(|b| b.get(cot).and_then(|m| m.get(gia_tri)).cloned()) {
        let chu = mau_chu_tren(&h).to_string();
        return (h, chu);
    }
    mau_mac_dinh(gia_tri)
}

/// Màu khi chưa chỉnh: bảng Trạng thái, không có thì theo băm tên.
pub fn mau_mac_dinh(gia_tri: &str) -> (String, String) {
    if let Some((n, c)) = mau_trang_thai(gia_tri) {
        return (n.to_string(), c.to_string());
    }
    let i = mau_nhan(gia_tri, MAU_NEN.len());
    (MAU_NEN[i].to_string(), MAU_CHU[i].to_string())
}

/// Giá trị đã được người dùng chỉnh màu chưa.
pub fn da_chinh(cot: &str, gia_tri: &str) -> bool {
    bang().read().ok().is_some_and(|b| b.get(cot).is_some_and(|m| m.contains_key(gia_tri)))
}

fn luu(b: &BangMau) -> Result<(), String> {
    let f = tep().ok_or("Không có LOCALAPPDATA")?;
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let tam = f.with_extension("json.tmp");
    std::fs::write(&tam, serde_json::to_string_pretty(b).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tam, &f).map_err(|e| e.to_string())
}

/// Đặt màu nền (`#rrggbb`) cho giá trị; `None` = về màu mặc định.
pub fn dat_mau(cot: &str, gia_tri: &str, hex: Option<&str>) -> Result<(), String> {
    let mut b = bang().write().map_err(|e| e.to_string())?;
    match hex {
        Some(h) => {
            let h = chuan_hex(h).ok_or_else(|| format!("Màu không hợp lệ: {h}"))?;
            b.entry(cot.to_string()).or_default().insert(gia_tri.to_string(), h);
        }
        None => {
            if let Some(m) = b.get_mut(cot) {
                m.remove(gia_tri);
                if m.is_empty() {
                    b.remove(cot);
                }
            }
        }
    }
    luu(&b)
}

/// Màu của ô <input type=color> (luôn dạng #rrggbb).
pub fn hex_cho_o_mau(cot: &str, gia_tri: &str) -> String {
    let (n, _) = mau(cot, gia_tri);
    chuan_hex(&n).unwrap_or_else(|| "#dcebff".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_dinh_va_chu() {
        assert_eq!(mau_mac_dinh("STOP").0, "#B1262B");
        assert_eq!(mau_mac_dinh("STOP").1, "#FFFFFF");
        let (n, c) = mau_mac_dinh("データ作成中");
        assert!(MAU_NEN.contains(&n.as_str()) && MAU_CHU.contains(&c.as_str()));
        assert_eq!(mau_chu_tren("#ffffff"), "#1B1B1B");
        assert_eq!(mau_chu_tren("#202020"), "#FFFFFF");
        assert_eq!(chuan_hex("#ABCDEF").as_deref(), Some("#abcdef"));
        assert!(chuan_hex("red").is_none());
    }
}
