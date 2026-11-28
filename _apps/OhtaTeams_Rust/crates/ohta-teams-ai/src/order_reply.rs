use crate::ai_schema::json_str_or_scalar;
use ohta_teams_core::models::TinNhan;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoiDap {
    #[serde(default)]
    pub tin_id: String,
    #[serde(default)]
    pub ngay: String,
    #[serde(default)]
    pub nguoi: String,
    #[serde(default)]
    pub noi_dung: String,
    #[serde(default)]
    pub tep_kem: Vec<String>,
}

impl HoiDap {
    pub fn to_json(&self) -> Value {
        json!({
            "tin_id": self.tin_id,
            "ngay": self.ngay,
            "nguoi": self.nguoi,
            "noi_dung": self.noi_dung,
            "tep_kem": self.tep_kem,
        })
    }

    pub fn from_map(m: &Map<String, Value>) -> Self {
        let tep_kem = m
            .get("tep_kem")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        Self {
            tin_id: json_str_or_scalar(m.get("tin_id")),
            ngay: json_str_or_scalar(m.get("ngay")),
            nguoi: json_str_or_scalar(m.get("nguoi")),
            noi_dung: json_str_or_scalar(m.get("noi_dung")),
            tep_kem,
        }
    }
}

/// Ghép chuỗi tin nhắn của đơn thành văn bản để đưa vào AI đọc / kiểm tra bổ sung.
pub fn ghep_tin_chuoi_don(tin_list: &[TinNhan], da_doc_ids: Option<&HashSet<String>>) -> String {
    let mut parts = Vec::new();
    for tin in tin_list {
        if let Some(seen) = da_doc_ids {
            if !tin.id.is_empty() && seen.contains(&tin.id) {
                continue;
            }
        }
        let body = tin.chu.trim();
        let tep_str = if tin.tep.is_empty() {
            String::new()
        } else {
            let names: Vec<&str> = tin.tep.iter().map(|t| t.ten.as_str()).collect();
            format!(" [Tệp đính kèm: {}]", names.join(", "))
        };
        if body.is_empty() && tep_str.is_empty() {
            continue;
        }
        let luc_str = tin
            .luc
            .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_default();
        parts.push(format!(
            "- [{}] {}: {}{}",
            luc_str, tin.nguoi, body, tep_str
        ));
    }
    parts.join("\n")
}

/// Kiểm tra xem chuỗi tin mới từ Teams có tin mới nào chưa đọc trong `hoi_dap` hay không.
pub fn can_check_tin(tin_list: &[TinNhan], hoi_dap_cu: &[HoiDap]) -> bool {
    let seen: HashSet<&str> = hoi_dap_cu
        .iter()
        .map(|h| h.tin_id.as_str())
        .filter(|s| !s.is_empty())
        .collect();
    tin_list.iter().any(|t| !t.id.is_empty() && !seen.contains(t.id.as_str()))
}

pub fn khoi_hoi_dap(tin_list: &[TinNhan]) -> Vec<HoiDap> {
    tin_list
        .iter()
        .map(|t| HoiDap {
            tin_id: t.id.clone(),
            ngay: t
                .luc
                .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
                .unwrap_or_default(),
            nguoi: t.nguoi.clone(),
            noi_dung: t.chu.clone(),
            tep_kem: t.tep.iter().map(|f| f.ten.clone()).collect(),
        })
        .collect()
}

/// Liệt kê các tệp trong `<thu_muc_don>/ai/ban_ve` để đóng gói gửi lên Teams.
pub fn tep_dong_goi(thu_muc_don: &Path) -> Vec<PathBuf> {
    let bv = thu_muc_don.join("ai").join("ban_ve");
    if !bv.is_dir() {
        return Vec::new();
    }
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(&bv) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_file() {
                let name = p
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if name.ends_with(".dxf")
                    || name.ends_with(".csv")
                    || name.ends_with(".pdf")
                    || name.ends_with(".png")
                {
                    out.push(p);
                }
            }
        }
    }
    out.sort();
    out
}

/// Đóng gói danh sách tệp vào file `.zip` (thuần Rust qua crate `zip`).
pub fn dong_goi_zip(tep_list: &[PathBuf], dich_zip: &Path) -> Result<PathBuf, String> {
    if tep_list.is_empty() {
        return Err("Không có tệp nào trong ai/ban_ve để đóng gói".into());
    }
    if let Some(parent) = dich_zip.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let file = File::create(dich_zip).map_err(|e| e.to_string())?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut seen = HashSet::new();

    for path in tep_list {
        if !path.is_file() {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("file.bin")
            .to_string();
        if !seen.insert(name.clone()) {
            continue;
        }
        let mut f = File::open(path).map_err(|e| e.to_string())?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        zip.start_file(name, options).map_err(|e| e.to_string())?;
        zip.write_all(&buf).map_err(|e| e.to_string())?;
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(dich_zip.to_path_buf())
}

/// Đánh dấu một bango trong triển khai là đã sửa tay `s` để tránh AI tự ghi đè.
pub fn s_da_sua_tay(ket_qua_json: &mut Value, bango: &str) {
    if let Some(arr) = ket_qua_json.get_mut("tam").and_then(|v| v.as_array_mut()) {
        for item in arr {
            if item.get("bango").and_then(|v| v.as_str()) == Some(bango) {
                if let Some(obj) = item.as_object_mut() {
                    obj.insert("s_sua_tay".into(), Value::Bool(true));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ghep_tin_va_dong_goi_zip() {
        let msgs = vec![
            TinNhan {
                id: "m1".into(),
                nguoi: "Hung".into(),
                chu: "Đổi dày 3.2".into(),
                ..Default::default()
            },
            TinNhan {
                id: "m2".into(),
                nguoi: "Minh".into(),
                chu: "OK".into(),
                ..Default::default()
            },
        ];
        let mut seen = HashSet::new();
        seen.insert("m1".to_string());
        let text = ghep_tin_chuoi_don(&msgs, Some(&seen));
        assert!(!text.contains("m1"));
        assert!(text.contains("Minh: OK"));
        assert!(can_check_tin(&msgs, &[HoiDap { tin_id: "m1".into(), ..Default::default() }]));

        let tmp = std::env::temp_dir().join(format!("ohta_zip_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        let f1 = tmp.join("01.dxf");
        fs::write(&f1, "0\nSECTION\n0\nEOF\n").unwrap();
        let zip_path = tmp.join("out.zip");
        dong_goi_zip(&[f1], &zip_path).unwrap();
        assert!(zip_path.is_file());
        let _ = fs::remove_dir_all(&tmp);
    }
}
