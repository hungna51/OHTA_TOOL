//! Biệt danh nhân viên: tên ngắn dễ nhận ra (nhất là tên tiếng Nhật / tên công ty) chỉ để HIỂN THỊ.
//! Dữ liệu trên Teams và giá trị gửi đi vẫn là tên thật. Lưu trên máy ở
//! %LOCALAPPDATA%\OHTA_TOOL\teams\biet_danh.json dạng {"<tên thật>": "<biệt danh>"}; nạp một lần vào bộ nhớ.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};

fn tep() -> Option<PathBuf> {
    crate::config::thu_muc_local_teams().map(|d| d.join("biet_danh.json"))
}

fn bang() -> &'static RwLock<BTreeMap<String, String>> {
    static B: OnceLock<RwLock<BTreeMap<String, String>>> = OnceLock::new();
    B.get_or_init(|| {
        let b = tep().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        RwLock::new(b)
    })
}

/// Biệt danh của `ten` (chuỗi rỗng nếu chưa đặt).
pub fn cua(ten: &str) -> String {
    bang().read().ok().and_then(|b| b.get(ten.trim()).cloned()).unwrap_or_default()
}

/// Tên để hiển thị: biệt danh nếu có, không thì tên thật.
pub fn hien(ten: &str) -> String {
    let b = cua(ten);
    if b.is_empty() {
        ten.trim().to_string()
    } else {
        b
    }
}

/// Như `hien` cho chuỗi nhiều tên "a, b".
pub fn hien_ds(ds: &str) -> String {
    ds.split(',').map(str::trim).filter(|x| !x.is_empty()).map(hien).collect::<Vec<_>>().join(", ")
}

/// Ghi cả bảng (tên → biệt danh); biệt danh rỗng thì bỏ.
pub fn ghi(moi: &BTreeMap<String, String>) -> Result<(), String> {
    let sach: BTreeMap<String, String> = moi
        .iter()
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .filter(|(k, v)| !k.is_empty() && !v.is_empty())
        .collect();
    let f = tep().ok_or("Không có LOCALAPPDATA")?;
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let tam = f.with_extension("json.tmp");
    std::fs::write(&tam, serde_json::to_string_pretty(&sach).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tam, &f).map_err(|e| e.to_string())?;
    *bang().write().map_err(|e| e.to_string())? = sach;
    Ok(())
}

/// Bản sao cả bảng (cho màn cài đặt).
pub fn tat_ca() -> BTreeMap<String, String> {
    bang().read().map(|b| b.clone()).unwrap_or_default()
}
