//! Tự cài skill của OHTA_TOOL (OHTA_TOOL\.claude\skills, đồng bộ qua OneDrive) vào Claude Code của máy
//! (%USERPROFILE%\.claude\skills) để mở Claude Code ở thư mục nào cũng dùng được. Chạy mỗi lần mở app:
//! - chỉ ghi khi nội dung khác; skill cùng tên mà người dùng tự tạo (không có dấu .tu_ohta_tool) thì không đụng;
//! - SKILL.md bản cài có thêm dòng chỉ đường OHTA_TOOL trên máy này (skill viết đường dẫn tương đối OHTA_TOOL\…).

use std::path::{Path, PathBuf};

const DAU: &str = ".tu_ohta_tool";
/// skill dùng chung có plugin riêng trên máy → không cài đè
const BO_QUA: &[&str] = &["ponytail"];

/// Các tệp (đường dẫn tương đối) trong thư mục, sắp xếp.
fn tep_trong(goc: &Path) -> Vec<PathBuf> {
    fn di(goc: &Path, d: &Path, kq: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                di(goc, &p, kq);
            } else if let Ok(r) = p.strip_prefix(goc) {
                kq.push(r.to_path_buf());
            }
        }
    }
    let mut kq = Vec::new();
    di(goc, goc, &mut kq);
    kq.retain(|p| p.as_os_str() != DAU);
    kq.sort();
    kq
}

/// Nội dung bản cài của một tệp: SKILL.md thêm dòng chỉ đường OHTA_TOOL ngay sau phần đầu (frontmatter).
fn noi_dung_cai(rel: &Path, byte: Vec<u8>, goc_ohta: &Path) -> Vec<u8> {
    if rel != Path::new("SKILL.md") {
        return byte;
    }
    let s = String::from_utf8_lossy(&byte).to_string();
    let dong = format!("\n> Cài tự động từ OHTA_TOOL. OHTA_TOOL trên máy này: `{}` — mọi đường dẫn `OHTA_TOOL\\…` bên dưới tính từ đây.\n", goc_ohta.display());
    // frontmatter: "---\n…\n---\n"
    if let Some(sau) = s.strip_prefix("---") {
        if let Some(i) = sau.find("\n---") {
            let cat = 3 + i + 4;
            let (dau, than) = s.split_at(cat);
            return format!("{dau}\n{dong}{than}").into_bytes();
        }
    }
    format!("{dong}\n{s}").into_bytes()
}

/// Đồng bộ; trả số skill đã cài / cập nhật.
pub fn dong_bo(goc_ohta: &Path, dich: &Path) -> Result<usize, String> {
    let nguon = goc_ohta.join(".claude").join("skills");
    let mut so = 0;
    for e in std::fs::read_dir(&nguon).map_err(|e| format!("{}: {e}", nguon.display()))?.flatten() {
        let ten = e.file_name().to_string_lossy().to_string();
        let src = e.path();
        if !src.join("SKILL.md").is_file() || BO_QUA.contains(&ten.as_str()) {
            continue;
        }
        let dst = dich.join(&ten);
        if dst.exists() && !dst.join(DAU).exists() {
            continue; // skill người dùng tự đặt trùng tên
        }
        let tep = tep_trong(&src);
        let moi: Vec<(PathBuf, Vec<u8>)> = tep
            .iter()
            .filter_map(|r| std::fs::read(src.join(r)).ok().map(|b| (r.clone(), noi_dung_cai(r, b, goc_ohta))))
            .collect();
        let giong = dst.is_dir() && tep_trong(&dst) == tep && moi.iter().all(|(r, b)| std::fs::read(dst.join(r)).ok().as_ref() == Some(b));
        if giong {
            continue;
        }
        if dst.exists() {
            std::fs::remove_dir_all(&dst).map_err(|e| e.to_string())?;
        }
        for (r, b) in &moi {
            let f = dst.join(r);
            if let Some(d) = f.parent() {
                std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
            }
            std::fs::write(&f, b).map_err(|e| e.to_string())?;
        }
        std::fs::write(dst.join(DAU), "Cài tự động bởi OhtaTeams từ OHTA_TOOL\\.claude\\skills — sửa ở đó, bản này sẽ bị ghi đè.\n").map_err(|e| e.to_string())?;
        so += 1;
    }
    Ok(so)
}

/// Gọi khi mở app: tìm OHTA_TOOL từ vị trí exe, cài vào %USERPROFILE%\.claude\skills (chạy nền, lỗi bỏ qua).
pub fn dong_bo_nen() {
    std::thread::spawn(|| {
        let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default();
        let Some(goc) = ohta_teams_core::tim_thu_muc_teams(&exe).and_then(|t| t.parent().map(Path::to_path_buf)) else { return };
        let Some(nha) = std::env::var_os("USERPROFILE").map(PathBuf::from) else { return };
        let _ = dong_bo(&goc, &nha.join(".claude").join("skills"));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cai_va_khong_de_skill_rieng() {
        let t = std::env::temp_dir().join(format!("ohta_cai_skill_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let goc = t.join("OHTA_TOOL");
        let dich = t.join("user_skills");
        let s = goc.join(".claude").join("skills");
        std::fs::create_dir_all(s.join("ohta-ve").join("con")).unwrap();
        std::fs::write(s.join("ohta-ve").join("SKILL.md"), "---\nname: ohta-ve\n---\n# Vẽ\nOHTA_TOOL\\_apps\n").unwrap();
        std::fs::write(s.join("ohta-ve").join("con").join("a.py"), "x=1").unwrap();
        std::fs::create_dir_all(s.join("ponytail")).unwrap();
        std::fs::write(s.join("ponytail").join("SKILL.md"), "---\nname: ponytail\n---\n").unwrap();
        std::fs::create_dir_all(s.join("ohta-gui")).unwrap();
        std::fs::write(s.join("ohta-gui").join("SKILL.md"), "---\nname: ohta-gui\n---\n").unwrap();
        // skill người dùng tự tạo trùng tên
        std::fs::create_dir_all(dich.join("ohta-gui")).unwrap();
        std::fs::write(dich.join("ohta-gui").join("SKILL.md"), "của tôi").unwrap();

        assert_eq!(dong_bo(&goc, &dich).unwrap(), 1);
        let md = std::fs::read_to_string(dich.join("ohta-ve").join("SKILL.md")).unwrap();
        assert!(md.starts_with("---\nname: ohta-ve\n---\n") && md.contains("OHTA_TOOL trên máy này") && md.contains("# Vẽ"));
        assert!(dich.join("ohta-ve").join("con").join("a.py").is_file());
        assert!(!dich.join("ponytail").exists());
        assert_eq!(std::fs::read_to_string(dich.join("ohta-gui").join("SKILL.md")).unwrap(), "của tôi");
        // không đổi → không ghi lại; đổi nguồn → cập nhật
        assert_eq!(dong_bo(&goc, &dich).unwrap(), 0);
        std::fs::write(s.join("ohta-ve").join("con").join("a.py"), "x=2").unwrap();
        assert_eq!(dong_bo(&goc, &dich).unwrap(), 1);
        assert_eq!(std::fs::read_to_string(dich.join("ohta-ve").join("con").join("a.py")).unwrap(), "x=2");
        let _ = std::fs::remove_dir_all(&t);
    }
}
