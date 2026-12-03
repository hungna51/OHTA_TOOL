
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

pub fn cua(ten: &str) -> String {
    bang().read().ok().and_then(|b| b.get(ten.trim()).cloned()).unwrap_or_default()
}

pub fn hien(ten: &str) -> String {
    let b = cua(ten);
    if b.is_empty() {
        ten.trim().to_string()
    } else {
        b
    }
}

pub fn hien_ds(ds: &str) -> String {
    ds.split(',').map(str::trim).filter(|x| !x.is_empty()).map(hien).collect::<Vec<_>>().join(", ")
}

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

pub fn tat_ca() -> BTreeMap<String, String> {
    bang().read().map(|b| b.clone()).unwrap_or_default()
}
