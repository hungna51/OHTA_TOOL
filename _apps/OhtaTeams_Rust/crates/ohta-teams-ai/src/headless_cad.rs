//! shortcut: mỗi đơn mở một CAD mới (~20 giây khởi động); nhiều đơn liên tục thì đổi sang CAD chờ việc qua thư mục hàng đợi.

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

pub const GIAY_TOI_DA: u64 = 600;
pub const BIEN_TEP: &str = "OHTA_XUAT_DON_TEP";
pub const BIEN_CONG_TY: &str = "OHTA_XUAT_DON_CONG_TY";

static MOT: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Default, PartialEq)]
pub struct KetQua {
    pub xong: bool,
    pub thanh_cong: bool,
    pub csv: Option<String>,
    pub file_a: Option<String>,
    pub pdf: Option<String>,
    pub trang_thai: String,
    pub so_tam: i64,
    pub loi: Vec<String>,
    pub canh_bao: Vec<String>,
}

pub fn doc(f_json: &Path) -> Option<KetQua> {
    let s = fs::read_to_string(f_json).ok()?;
    let o = serde_json::from_str::<Value>(s.trim_start_matches('\u{feff}')).ok()?;
    let o = o.as_object()?;
    let chu = |k: &str| o.get(k).and_then(|v| v.as_str()).map(String::from);
    let ds = |k: &str| -> Vec<String> {
        o.get(k).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
    };
    Some(KetQua {
        xong: o.get("xong").and_then(|v| v.as_bool()) == Some(true),
        thanh_cong: o.get("thanh_cong").and_then(|v| v.as_bool()) == Some(true),
        csv: chu("csv"),
        file_a: chu("file_a"),
        pdf: chu("pdf"),
        trang_thai: chu("trang_thai").unwrap_or_default(),
        so_tam: o.get("so_tam").and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok()))).unwrap_or(0),
        loi: ds("loi"),
        canh_bao: ds("canh_bao"),
    })
}

fn lisp(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "/").replace('"', ""))
}

pub fn exe_tu_lenh(lenh: &str) -> Option<String> {
    let lenh = lenh.trim();
    if lenh.is_empty() {
        return None;
    }
    if let Some(r) = lenh.strip_prefix('"') {
        return r.find('"').filter(|&j| j > 0).map(|j| r[..j].to_string());
    }
    match lenh.to_ascii_lowercase().find(".exe") {
        Some(i) if i > 0 => Some(lenh[..i + 4].to_string()),
        _ => Some(lenh.to_string()),
    }
}

fn exe_tu_com(prog_id: &str) -> Option<String> {
    use winreg::enums::HKEY_CLASSES_ROOT;
    let hkcr = winreg::RegKey::predef(HKEY_CLASSES_ROOT);
    let clsid: String = hkcr.open_subkey(format!("{prog_id}\\CLSID")).ok()?.get_value("").ok()?;
    let lenh: String = hkcr.open_subkey(format!("CLSID\\{clsid}\\LocalServer32")).ok()?.get_value("").ok()?;
    exe_tu_lenh(&lenh)
}

fn tim_cad() -> Result<(PathBuf, &'static str), String> {
    for (prog_id, mac_dinh, loai) in [
        ("ZWCAD.Application", r"C:\Program Files\ZWSOFT\ZWCAD 2026\ZWCAD.exe", "ZwCAD"),
        ("AutoCAD.Application", r"C:\Program Files\Autodesk\AutoCAD 2027\acad.exe", "AutoCAD"),
    ] {
        if let Some(f) = exe_tu_com(prog_id).map(PathBuf::from).filter(|f| f.is_file()) {
            return Ok((f, loai));
        }
        if Path::new(mac_dinh).is_file() {
            return Ok((PathBuf::from(mac_dinh), loai));
        }
    }
    Err("Máy chưa cài ZWCAD 2026 / AutoCAD 2027.".into())
}

pub fn script(file_s: &str, cong_ty: &str, dll_ohta: &str, dll_csv: &str) -> String {
    format!(
        "FILEDIA 0\n(command \"_.NETLOAD\" {})\n(command \"_.NETLOAD\" {})\nOHTA_XUAT_DON_TEP\n{}\n{}\n",
        lisp(dll_ohta),
        lisp(dll_csv),
        file_s,
        cong_ty.replace('\n', " ").trim()
    )
}

#[cfg(windows)]
mod cua_so {
    #[link(name = "user32")]
    extern "system" {
        fn ShowWindow(h: isize, n: i32) -> i32;
        fn EnumWindows(cb: extern "system" fn(isize, isize) -> i32, l: isize) -> i32;
        fn GetWindowThreadProcessId(h: isize, pid: *mut u32) -> u32;
        fn IsWindowVisible(h: isize) -> i32;
        fn GetWindow(h: isize, cmd: u32) -> isize;
    }
    struct Tim {
        pid: u32,
        h: isize,
    }
    extern "system" fn moi(h: isize, l: isize) -> i32 {
        let t = unsafe { &mut *(l as *mut Tim) };
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(h, &mut pid) };
        if pid == t.pid && unsafe { IsWindowVisible(h) } != 0 && unsafe { GetWindow(h, 4) } == 0 {
            t.h = h;
            return 0;
        }
        1
    }
    pub fn chinh(pid: u32) -> Option<isize> {
        let mut t = Tim { pid, h: 0 };
        unsafe { EnumWindows(moi, &mut t as *mut Tim as isize) };
        (t.h != 0).then_some(t.h)
    }
    pub fn hien(h: isize, n: i32) {
        unsafe { ShowWindow(h, n) };
    }
}

fn hien_cad(p: &mut Child) {
    if matches!(p.try_wait(), Ok(None)) {
        if let Some(h) = cua_so::chinh(p.id()) {
            cua_so::hien(h, 9);
        }
    }
}

fn mtime(f: &Path) -> Option<SystemTime> {
    fs::metadata(f).and_then(|m| m.modified()).ok()
}

pub fn xuat_don(file_s: &Path, cong_ty: &str, goc: &Path, bao: &mut dyn FnMut(&str)) -> Result<KetQua, String> {
    if !file_s.is_file() {
        return Err(format!(
            "Chưa có {} — vẽ DXF trước.",
            file_s.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
        ));
    }
    let f_json = file_s.parent().unwrap_or(Path::new(".")).join("ai").join("xuat_don.json");
    let _khoa = MOT.lock().unwrap_or_else(|e| e.into_inner());
    let scr = std::env::temp_dir().join(format!("ohta_xuat_don_{}.scr", uuid::Uuid::new_v4().simple()));
    let kq = (|| {
        let (exe, loai) = tim_cad()?;
        let dll = goc.join("07_CSV").join("bin").join(loai).join("CSVTOOL.dll");
        if !dll.is_file() {
            return Err(format!("Chưa build CSVTOOL.dll ({}).", dll.display()));
        }
        let dll_ohta = goc.join("_system").join("bin").join(loai).join("OHTATOOL.dll");
        let fs_str = file_s.to_string_lossy();
        let cty = cong_ty.replace('\n', " ").trim().to_string();
        fs::write(&scr, script(&fs_str, &cty, &dll_ohta.to_string_lossy(), &dll.to_string_lossy())).map_err(|e| e.to_string())?;
        let truoc = mtime(&f_json);
        bao(&format!("Đang mở {} riêng (thu nhỏ trên thanh tác vụ)…", if loai == "ZwCAD" { "ZWCAD" } else { "AutoCAD" }));
        let mut p = Command::new(&exe)
            .arg("/nologo")
            .arg("/b")
            .arg(&scr)
            .env(BIEN_TEP, fs_str.as_ref())
            .env(BIEN_CONG_TY, &cty)
            .spawn()
            .map_err(|e| format!("Không mở được {}: {e}", exe.display()))?;
        let moi_hon = |f: &Path| mtime(f).is_some_and(|m| truoc.is_none_or(|t| m > t));
        let mut kq: Option<KetQua> = None;
        let mut da_bao = false;
        let mut da_thu_nho = std::env::var("OHTA_CAD_HIEN").as_deref() == Ok("1");
        let dong_ho = Instant::now();
        let mut da_thoat = false;
        while dong_ho.elapsed().as_secs() < GIAY_TOI_DA {
            std::thread::sleep(Duration::from_secs(1));
            if !da_thu_nho {
                if let Some(h) = cua_so::chinh(p.id()) {
                    cua_so::hien(h, 7);
                    da_thu_nho = true;
                }
            }
            if moi_hon(&f_json) {
                if !da_bao {
                    bao("CAD đang quét, tạo file A, in PDF…");
                    da_bao = true;
                }
                kq = doc(&f_json);
                if kq.as_ref().is_some_and(|k| k.xong) {
                    break;
                }
            }
            if !matches!(p.try_wait(), Ok(None)) {
                da_thoat = true;
                kq = if moi_hon(&f_json) { doc(&f_json) } else { None };
                break;
            }
        }
        if !kq.as_ref().is_some_and(|k| k.xong) {
            hien_cad(&mut p);
            let tt = kq.as_ref().map(|k| format!(" ({})", k.trang_thai)).unwrap_or_default();
            return Err(format!(
                "{}{tt}. Mở {} trên CAD, gõ OHTA_XUAT_DON xem dòng lệnh báo gì.",
                if da_thoat { "CAD đã tắt trước khi xuất xong".to_string() } else { format!("CAD chưa xuất xong sau {} phút (cửa sổ CAD đã mở ra để xem)", GIAY_TOI_DA / 60) },
                file_s.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
            ));
        }
        let cho = Instant::now();
        while matches!(p.try_wait(), Ok(None)) && cho.elapsed() < Duration::from_secs(30) {
            std::thread::sleep(Duration::from_millis(500));
        }
        if matches!(p.try_wait(), Ok(None)) {
            hien_cad(&mut p);
            bao("CAD còn bản vẽ khác đang mở nên chưa thoát — để nguyên, đã hiện cửa sổ.");
        }
        Ok(kq.unwrap_or_default())
    })();
    let _ = fs::remove_file(&scr);
    kq
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exe_tu_lenh_dang_ky_com() {
        assert_eq!(exe_tu_lenh(r"C:\Program Files\ZWSOFT\ZWCAD 2026\ZWCAD.exe /Automation").as_deref(), Some(r"C:\Program Files\ZWSOFT\ZWCAD 2026\ZWCAD.exe"));
        assert_eq!(exe_tu_lenh(r#""C:\A B\acad.exe" /Automation"#).as_deref(), Some(r"C:\A B\acad.exe"));
        assert_eq!(exe_tu_lenh("  "), None);
    }

    #[test]
    fn script_giong_csharp() {
        assert_eq!(
            script(r"D:\Don\1-s.dxf", " 田坂\n鋼業 ", r"C:\O\OHTATOOL.dll", r#"C:\O\"CSVTOOL.dll"#),
            "FILEDIA 0\n(command \"_.NETLOAD\" \"C:/O/OHTATOOL.dll\")\n(command \"_.NETLOAD\" \"C:/O/CSVTOOL.dll\")\nOHTA_XUAT_DON_TEP\nD:\\Don\\1-s.dxf\n田坂 鋼業\n"
        );
    }

    #[test]
    fn doc_xuat_don_json() {
        let d = std::env::temp_dir().join(format!("ohta_xd_{}.json", uuid::Uuid::new_v4().simple()));
        fs::write(&d, r#"{"xong": true, "thanh_cong": false, "so_tam": "3", "loi": ["a"], "csv": "x.csv"}"#).unwrap();
        let k = doc(&d).unwrap();
        let _ = fs::remove_file(&d);
        assert!(k.xong && !k.thanh_cong);
        assert_eq!((k.so_tam, k.loi, k.csv.as_deref()), (3, vec!["a".to_string()], Some("x.csv")));
    }
}
