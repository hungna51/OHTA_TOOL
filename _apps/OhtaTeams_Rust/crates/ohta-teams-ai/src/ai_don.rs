//! Port 1:1 lớp điều phối `_apps/OhtaTeams/Services/AiDon.cs` (phần không gọi AI): đường dẫn thư mục đơn, đọc / ghi JSON,
//! kiểm luật, hồ sơ md (`PhongHoSo`), triển khai, vẽ `ve.py`, gom `<đơn>-s.dxf`, xuất đơn qua CAD riêng, thử nhanh.
//! Bố cục thư mục đơn giữ y như bản C# / CAD / skill ohta-lamdon đọc:
//! `ai\{tiep_nhan,chi_tiet,kiem_tra,trien_khai,xuat_don}.json`, `ai\goc\`, `ai\ho_so\<bango>\`, `ai\ban_ve\`, `ai\<đơn>-ai.csv`, `<đơn>-s.dxf`.

use crate::fname_store::read_lines;
use crate::headless_cad;
use crate::intake::{doc_tiep_nhan as parse_tiep_nhan, ghi_tiep_nhan, ten_an_toan, ten_bango, TiepNhan};
use crate::plate_spec::{chua_chac_con_lai, doc_chi_tiet as parse_chi_tiet, ghi_chi_tiet, ChiTiet, TamAi};
use crate::qc_rules::{
    chuan_hoa_vat_lieu, doc_kiem_tra as parse_kiem_tra, doc_tv, ghi_kiem_tra, gop_van_de, lmin_rows, loai_tv, luat, so,
    ten_tam, KiemTra, VanDe, MUC_DO, MUC_VANG, NHOM_KHACH, NHOM_NOI_BO, TT_BO_QUA, TT_XONG,
};
use crate::trav::TraVCalculator;
use crate::unfold::{
    bango, chep_vao_tam, co_tiet_dien, doc_trien_khai as parse_trien_khai, dong_csv, f2, ghi_trien_khai, la_csv_ai,
    tinh_trien_khai, tu_tam, viec_ve, KetQuaTrienKhai, TamTrienKhai, UngVienV, HUONG_DAN_TD, TIEU_DE_CSV,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const TEN_THU_NHANH: &str = "TN";
const THU_MUC_AI: &str = "ai";
const THU_MUC_GOC_TEP: &str = "goc";
const THU_MUC_HO_SO: &str = "ho_so";
const TEP_DON: &str = "_don.md";

// ---------- Đường dẫn (giống AiDon / PhongTiepNhan / PhongHoSo) ----------

pub fn thu_muc_ai(tm: &Path) -> PathBuf {
    tm.join(THU_MUC_AI)
}
pub fn file_tiep_nhan(tm: &Path) -> PathBuf {
    thu_muc_ai(tm).join("tiep_nhan.json")
}
pub fn file_chi_tiet(tm: &Path) -> PathBuf {
    thu_muc_ai(tm).join("chi_tiet.json")
}
pub fn file_kiem_tra(tm: &Path) -> PathBuf {
    thu_muc_ai(tm).join("kiem_tra.json")
}
pub fn file_trien_khai(tm: &Path) -> PathBuf {
    thu_muc_ai(tm).join("trien_khai.json")
}
pub fn file_xuat_don(tm: &Path) -> PathBuf {
    thu_muc_ai(tm).join("xuat_don.json")
}
pub fn thu_muc_tep(tm: &Path) -> PathBuf {
    thu_muc_ai(tm).join(THU_MUC_GOC_TEP)
}
pub fn thu_muc_ho_so(tm: &Path) -> PathBuf {
    thu_muc_ai(tm).join(THU_MUC_HO_SO)
}
/// Tệp hồ sơ của tấm ten — `ai\ho_so\<ten>\<ten><duoi>` (".md", ".png", "-dinh.png", ".py", ".bak.py").
pub fn tep_ho_so(tm: &Path, ten: &str, duoi: &str) -> PathBuf {
    thu_muc_ho_so(tm).join(ten).join(format!("{ten}{duoi}"))
}
pub fn tep_ma_tam(tm: &Path, bango: &str) -> PathBuf {
    tep_ho_so(tm, bango, ".py")
}
pub fn tep_ma_tam_backup(tm: &Path, bango: &str) -> PathBuf {
    tep_ho_so(tm, bango, ".bak.py")
}
/// Dòng đầu `<bango>.py`: dấu số liệu của tấm lúc sinh ra code. Đi theo tệp nên bản .bak.py khôi phục vẫn mang dấu cũ.
pub const DAU_SO_LIEU: &str = "# so_lieu: ";

/// Giữ dấu của code cũ khi AI viết lại code; code cũ chưa có dấu → "?" (nhận code này, không dựng lại).
pub fn giu_dau_so_lieu(cu: &str, moi: &str) -> String {
    let dau = cu.lines().next().and_then(|l| l.strip_prefix(DAU_SO_LIEU)).unwrap_or("?").trim().to_string();
    let than = if moi.starts_with(DAU_SO_LIEU) { moi.split_once('\n').map(|x| x.1).unwrap_or("") } else { moi };
    format!("{DAU_SO_LIEU}{dau}\n{than}")
}

/// Code `.py` không còn khớp số liệu tấm (số đổi, hoặc code cũ chưa có dấu) → phải dựng lại.
fn ma_tam_cu(ma_py: &str, dau: &str) -> bool {
    match ma_py.lines().next().and_then(|l| l.strip_prefix(DAU_SO_LIEU)) {
        Some(d) => d.trim() != "?" && d.trim() != dau,
        None => true,
    }
}

fn ghi_dau_so_lieu(f: &Path, dau: &str) -> Result<(), String> {
    let s = fs::read_to_string(f).map_err(|e| e.to_string())?;
    fs::write(f, giu_dau_so_lieu(&format!("{DAU_SO_LIEU}{dau}"), &s)).map_err(|e| e.to_string())
}

/// Bảng AI `ai\<đơn>-ai.csv` (27/11: `<đơn>.csv` ở thư mục đơn là CSV có tính tiền của tab CSV).
pub fn file_csv(tm: &Path, title: &str) -> PathBuf {
    thu_muc_ai(tm).join(format!("{}-ai.csv", ten_an_toan(title)))
}
pub fn file_csv_gia(tm: &Path, title: &str) -> PathBuf {
    tm.join(format!("{}.csv", ten_an_toan(title)))
}
pub fn thu_muc_ban_ve(tm: &Path) -> PathBuf {
    thu_muc_ai(tm).join("ban_ve")
}
/// Mẫu AI đề xuất cho đơn này (vẽ thử) — chỉ máy Admin chép vào thư viện chung.
pub fn thu_vien_thu(tm: &Path) -> PathBuf {
    thu_muc_ban_ve(tm).join("mau_thu")
}
/// Bản vẽ S của đơn: các DXF trong ai\ban_ve gom lại, ở thư mục đơn cạnh `<đơn>.csv`.
pub fn file_s(tm: &Path, title: &str) -> PathBuf {
    tm.join(format!("{}-s.dxf", ten_an_toan(title)))
}
pub fn thu_muc_ve_dxf(goc: &Path) -> PathBuf {
    goc.join("_apps").join("OhtaTeams").join("ve_dxf")
}
pub fn thu_vien_chung(goc: &Path) -> PathBuf {
    thu_muc_ve_dxf(goc).join("thu_vien")
}
/// Môi trường vẽ người dùng gửi (layer, kiểu chữ, kiểu dim) — nền của mọi bản vẽ.
pub fn moi_truong_ve(goc: &Path) -> PathBuf {
    goc.join("_apps").join("OhtaTeams").join("data").join("quy_chuan").join("4_trien_khai").join("moi_truong").join("moi-truong-ve.dxf")
}
fn thu_muc_fname(goc: &Path) -> PathBuf {
    goc.join("01_Fname")
}
fn bang_fname(goc: &Path, ten: &str) -> String {
    read_lines(&thu_muc_fname(goc), ten, None).join("\n")
}

/// Mã đơn của thư mục: tên tệp `*-s.dxf` duy nhất có sẵn, không có thì tên thư mục.
pub fn ma_don_cua(tm: &Path) -> String {
    let s: Vec<String> = fs::read_dir(tm)
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| e.file_name().into_string().ok())
                .filter(|n| n.to_lowercase().ends_with("-s.dxf"))
                .collect()
        })
        .unwrap_or_default();
    if s.len() == 1 {
        return s[0][..s[0].len() - 6].to_string();
    }
    tm.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

// ---------- Đọc / ghi ----------

/// Ghi file tạm rồi thay — tắt máy giữa chừng không làm hỏng kết quả cũ.
pub fn ghi_an_toan(f: &Path, noi_dung: &[u8]) -> Result<(), String> {
    if let Some(d) = f.parent() {
        fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let mut tam = f.as_os_str().to_owned();
    tam.push(".tmp");
    let tam = PathBuf::from(tam);
    fs::write(&tam, noi_dung).map_err(|e| format!("{}: {e}", tam.display()))?;
    fs::rename(&tam, f).map_err(|e| format!("{}: {e}", f.display()))
}

fn doc_chu(f: &Path) -> Option<String> {
    let s = fs::read_to_string(f).ok()?;
    Some(s.trim_start_matches('\u{feff}').to_string())
}

/// Đọc tệp JSON của đơn ở `ai\`; bản Rust cũ (trước 28/11) để nhầm trong `ai\ho_so\` thì đọc ở đó.
fn doc_json_don(f: &Path) -> Option<String> {
    doc_chu(f).or_else(|| {
        let ten = f.file_name()?;
        doc_chu(&f.parent()?.join(THU_MUC_HO_SO).join(ten))
    })
}

pub fn doc_tiep_nhan(tm: &Path) -> Option<TiepNhan> {
    parse_tiep_nhan(&doc_json_don(&file_tiep_nhan(tm))?)
}
pub fn ghi_tiep_nhan_don(tm: &Path, tn: &TiepNhan) -> Result<(), String> {
    ghi_an_toan(&file_tiep_nhan(tm), ghi_tiep_nhan(tn)?.as_bytes())
}
pub fn doc_chi_tiet(tm: &Path) -> Option<ChiTiet> {
    parse_chi_tiet(&doc_json_don(&file_chi_tiet(tm))?)
}
pub fn ghi_chi_tiet_don(tm: &Path, ct: &ChiTiet) -> Result<(), String> {
    ghi_an_toan(&file_chi_tiet(tm), ghi_chi_tiet(ct)?.as_bytes())
}
pub fn doc_kiem_tra(tm: &Path) -> Option<KiemTra> {
    parse_kiem_tra(&doc_json_don(&file_kiem_tra(tm))?)
}
pub fn ghi_kiem_tra_don(tm: &Path, kt: &KiemTra) -> Result<(), String> {
    ghi_an_toan(&file_kiem_tra(tm), ghi_kiem_tra(kt)?.as_bytes())
}
pub fn doc_trien_khai(tm: &Path) -> Option<KetQuaTrienKhai> {
    parse_trien_khai(&doc_json_don(&file_trien_khai(tm))?)
}
pub fn ghi_trien_khai_don(tm: &Path, kq: &KetQuaTrienKhai) -> Result<(), String> {
    ghi_an_toan(&file_trien_khai(tm), ghi_trien_khai(kq)?.as_bytes())
}

fn bay_gio() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M").to_string()
}

// ---------- Cấu trúc thư mục cũ (PhongHoSo.ChuyenCauTrucCu) ----------

/// Cấu trúc thư mục đơn 18/11: `<đơn>-番号.PDF` và `<đơn>.csv` ở THƯ MỤC ĐƠN; hồ sơ mỗi tấm một thư mục `ai\ho_so\<đơn>-n\`.
/// Đơn làm trước đó: chuyển tệp từ chỗ cũ sang chỗ mới (không ghi đè tệp đã có ở chỗ mới). Trả số tệp đã chuyển.
/// Thêm: các JSON đơn mà bản Rust cũ đã dời nhầm vào `ai\ho_so\` được trả về `ai\`.
pub fn chuyen_cau_truc_cu(tm: &Path, title: &str) -> usize {
    if !tm.is_dir() {
        return 0;
    }
    let mut so_tep = 0;
    let mut chuyen = |tu: &Path, den: &Path| {
        if !tu.is_file() || den.exists() {
            return;
        }
        if let Some(d) = den.parent() {
            let _ = fs::create_dir_all(d);
        }
        if fs::rename(tu, den).is_ok() {
            so_tep += 1;
        }
    };
    let ai = thu_muc_ai(tm);
    let ten = ten_an_toan(title);
    chuyen(&ai.join(ten_bango(title)), &tm.join(ten_bango(title)));
    chuyen(&ai.join("trien_khai.csv"), &ai.join(format!("{ten}-ai.csv")));
    let csv_goc = tm.join(format!("{ten}.csv"));
    if la_csv_ai(&csv_goc) {
        chuyen(&csv_goc, &ai.join(format!("{ten}-ai.csv")));
    }
    let hs = ai.join(THU_MUC_HO_SO);
    for j in ["tiep_nhan.json", "chi_tiet.json", "kiem_tra.json", "trien_khai.json"] {
        chuyen(&hs.join(j), &ai.join(j));
    }
    if let Ok(rd) = fs::read_dir(&hs) {
        let tien_to = format!("{}-", ten.to_lowercase());
        for e in rd.flatten() {
            let f = e.path();
            if !f.is_file() {
                continue;
            }
            let ten_tep = e.file_name().to_string_lossy().into_owned();
            if ten_tep == TEP_DON {
                continue;
            }
            if ten_tep == "anh.json" {
                let _ = fs::remove_file(&f); // việc cắt ảnh cũ (tạm)
                continue;
            }
            let mut goc = f.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            if let Some(g) = goc.strip_suffix("-dinh") {
                goc = g.to_string();
            }
            if !goc.to_lowercase().starts_with(&tien_to) {
                continue; // không phải tệp tấm
            }
            chuyen(&f, &hs.join(&goc).join(&ten_tep));
        }
    }
    so_tep
}

// ---------- Hồ sơ tấm (PhongHoSo) ----------

/// Tên tấm `<đơn>-n`: đánh liên tục các tấm Mới theo thứ tự bảng — trùng bango phòng 3, tên DXF, CSV. Trả (chỉ số trong ct.tam, tên).
pub fn danh_so(ct: &ChiTiet, title: &str) -> Vec<(usize, String)> {
    ct.tam.iter().enumerate().filter(|(_, t)| t.moi).enumerate().map(|(n, (i, _))| (i, bango(title, n + 1))).collect()
}

/// Vấn đề thuộc tấm: luật (mã chứa khoá tấm); AI ghi đúng số BV / tên tấm; hoặc vấn đề AI của tệp chỉ có một tấm.
pub fn cua_tam(v: &VanDe, t: &TamAi, ct: &ChiTiet) -> bool {
    if v.ma.starts_with("luat|") {
        return v.ma.starts_with(&format!("luat|{}|", t.khoa()));
    }
    let tam = v.tam.trim().to_lowercase();
    let bang = |a: &str| !a.trim().is_empty() && a.trim().to_lowercase() == tam;
    if !tam.is_empty() && (bang(&t.so_ban_ve) || bang(&t.ten) || bang(&ten_tam(t))) {
        return true;
    }
    let tep = format!("ai|{}|", t.tep.to_lowercase());
    tam.is_empty() && v.ma.starts_with(&tep) && ct.tam.iter().filter(|x| x.moi && x.tep == t.tep).count() == 1
}

fn dong(sb: &mut String, nhan: &str, gia_tri: &str) {
    if !gia_tri.trim().is_empty() {
        sb.push_str(&format!("- {nhan}: {}\n", gia_tri.trim()));
    }
}

fn chu_json(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => if *b { "có" } else { "không" }.into(),
        Value::Array(l) => format!("[{}]", l.iter().map(chu_json).collect::<Vec<_>>().join(", ")),
        Value::Null => String::new(),
        Value::Object(_) => json_lite(v),
    }
}

/// Như `JsonLite.Serialize` bên C#: object / mảng nhiều dòng thụt 2 dấu cách, kết thúc bằng xuống dòng.
pub fn json_lite(v: &Value) -> String {
    fn viet(sb: &mut String, v: &Value, thut: usize) {
        match v {
            Value::Object(o) if o.is_empty() => sb.push_str("{}"),
            Value::Array(l) if l.is_empty() => sb.push_str("[]"),
            Value::Object(o) => {
                sb.push_str("{\n");
                for (k, (ten, x)) in o.iter().enumerate() {
                    sb.push_str(&"  ".repeat(thut + 1));
                    sb.push_str(&Value::String(ten.clone()).to_string());
                    sb.push_str(": ");
                    viet(sb, x, thut + 1);
                    if k + 1 < o.len() {
                        sb.push(',');
                    }
                    sb.push('\n');
                }
                sb.push_str(&"  ".repeat(thut));
                sb.push('}');
            }
            Value::Array(l) => {
                sb.push_str("[\n");
                for (k, x) in l.iter().enumerate() {
                    sb.push_str(&"  ".repeat(thut + 1));
                    viet(sb, x, thut + 1);
                    if k + 1 < l.len() {
                        sb.push(',');
                    }
                    sb.push('\n');
                }
                sb.push_str(&"  ".repeat(thut));
                sb.push(']');
            }
            Value::String(s) => sb.push_str(&chuoi_lite(s)),
            _ => sb.push_str(&v.to_string()),
        }
    }
    let mut sb = String::new();
    viet(&mut sb, v, 0);
    sb.push('\n');
    sb
}

/// Chuỗi JSON như JsonLite.WriteString: chỉ thoát " \\ \\n \\r \\t và ký tự điều khiển (giữ nguyên chữ Nhật / Việt).
fn chuoi_lite(s: &str) -> String {
    let mut sb = String::from('"');
    for c in s.chars() {
        match c {
            '"' => sb.push_str("\\\""),
            '\\' => sb.push_str("\\\\"),
            '\n' => sb.push_str("\\n"),
            '\r' => sb.push_str("\\r"),
            '\t' => sb.push_str("\\t"),
            c if (c as u32) < 0x20 => sb.push_str(&format!("\\u{:04x}", c as u32)),
            c => sb.push(c),
        }
    }
    sb.push('"');
    sb
}

/// Mảng JSON đối tượng → mỗi phần tử một dòng "khoá=giá trị".
fn ds_md(sb: &mut String, nhan: &str, json: &str) {
    let l = serde_json::from_str::<Value>(if json.trim().is_empty() { "[]" } else { json })
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default();
    if l.is_empty() {
        return;
    }
    sb.push_str(&format!("- {nhan}:\n"));
    for o in &l {
        let d = match o {
            Value::Object(j) => j.iter().map(|(k, v)| format!("{k}={}", chu_json(v))).collect::<Vec<_>>().join(", "),
            _ => chu_json(o),
        };
        sb.push_str(&format!("  - {d}\n"));
    }
}

fn cau_hoi(sb: &mut String, v: &VanDe) {
    let muc = if v.muc == MUC_DO { "đỏ" } else if v.muc == MUC_VANG { "vàng" } else { "ghi chú" };
    let nhom = if v.nhom == NHOM_KHACH { "hỏi khách" } else if v.nhom == NHOM_NOI_BO { "hỏi nội bộ" } else { "tự xử lý" };
    let qc = if v.muc_qc.is_empty() { String::new() } else { format!(" · QC {}", v.muc_qc) };
    sb.push_str(&format!("- [{muc} · {nhom}{qc}] {}\n", v.noi_dung));
    sb.push_str(&format!("  - Trả lời: {}\n", if v.tra_loi.trim().is_empty() { "(chưa)" } else { v.tra_loi.trim() }));
    if v.trang_thai == TT_BO_QUA {
        sb.push_str(&format!("  - Bỏ qua: {}\n", v.ly_do));
    } else if v.trang_thai == TT_XONG {
        sb.push_str("  - Đã xử lý\n");
    }
}

fn sap_xep(s: &HashSet<String>) -> Vec<String> {
    let mut v: Vec<String> = s.iter().cloned().collect();
    v.sort();
    v
}

/// Hồ sơ md của một tấm. tk = kết quả trải phẳng (None khi chưa xác nhận).
pub fn md_tam(ten: &str, t: &TamAi, van_de: &[&VanDe], tk: Option<&TamTrienKhai>, tep_anh: Option<&str>) -> String {
    let mut sb = format!("# {ten}\n\n## Tấm\n");
    dong(&mut sb, "Tên tấm", ten);
    dong(&mut sb, "Tệp bản vẽ", &t.tep);
    dong(&mut sb, "Trang", &t.trang);
    dong(&mut sb, "Số bản vẽ khách", &t.so_ban_ve);
    dong(&mut sb, "Tên trên bản vẽ", &t.ten);
    if let Some(a) = tep_anh.filter(|a| !a.is_empty()) {
        sb.push_str(&format!("\n![{ten}]({a})\n"));
    }
    sb.push_str("\n## Thông số\n");
    dong(&mut sb, "M (vật liệu)", &t.m);
    dong(&mut sb, "Z", &t.z);
    dong(&mut sb, "T (độ dày)", &t.t);
    dong(&mut sb, "Q (số lượng)", &t.q);
    dong(&mut sb, "Mặt", &t.mat);
    dong(&mut sb, "Kích thước bao", &t.kich_thuoc);
    dong(&mut sb, "Dung sai", &t.dung_sai);
    if !t.khong_chac.is_empty() {
        dong(&mut sb, "AI chưa chắc", &sap_xep(&t.khong_chac).join(", "));
    }
    if !t.da_sua.is_empty() {
        let ly_do = if t.ly_do_sua.is_empty() { String::new() } else { format!(" — {}", t.ly_do_sua) };
        dong(&mut sb, "Người đã sửa", &(sap_xep(&t.da_sua).join(", ") + &ly_do));
    }
    sb.push_str("\n## Mô tả chi tiết\n");
    sb.push_str(if t.mo_ta.trim().is_empty() { "(chưa có — đọc lại bản vẽ)" } else { t.mo_ta.trim() });
    sb.push('\n');
    sb.push_str("\n## Tiết diện\n");
    dong(&mut sb, "Kiểu", &t.kieu_td);
    dong(&mut sb, "X", &t.td_x);
    dong(&mut sb, "Y", &t.td_y);
    dong(&mut sb, "Ghi chú", &t.ghi_chu_td);
    let mo_ta_bd = if t.mo_ta_bien_dang.is_empty() { String::new() } else { format!(" — {}", t.mo_ta_bien_dang) };
    dong(&mut sb, "Mẫu biên dạng", &(t.bien_dang.clone() + &mo_ta_bd));
    dong(&mut sb, "Thông số mẫu", &t.tham_so);
    dong(&mut sb, "Góc vát / bo", &t.goc);
    dong(&mut sb, "Khoét trong", &t.khoet);
    sb.push_str(&format!("(cú pháp: {HUONG_DAN_TD})\n"));
    ds_md(&mut sb, "Bẻ / nhấn / cuộn", &t.canh_json);
    ds_md(&mut sb, "Lỗ", &t.lo_json);
    ds_md(&mut sb, "ケガキ (toạ độ trên hình trải phẳng, gốc trái dưới)", &t.ke_gaki_json);
    ds_md(&mut sb, "Kích thước khách (phải có đủ trên bản vẽ OHTA)", &t.dim_khach_json);
    ds_md(&mut sb, "Đỉnh viền (mẫu da_giac: [x, y] hoặc [x, y, R], gốc trái dưới)", &t.dinh_json);
    ds_md(&mut sb, "スリット (nét 4-SHT [x1, y1, x2, y2])", &t.slit_json);
    ds_md(&mut sb, "Đường tâm khách dim từ đó ([x1, y1, x2, y2])", &t.duong_tam_json);
    ds_md(&mut sb, "Cần xác nhận — AI tự suy vì khách không ghi số (vẽ VÀNG)", &Value::Array(chua_chac_con_lai(t)).to_string());
    dong(&mut sb, "Thông tin bổ sung của người dùng (gửi kèm ảnh)", &t.ghi_chu_nguoi);
    ds_md(&mut sb, "Ghi chú khác hình (đã làm theo ghi chú)", &t.mau_thuan_json);
    sb.push_str("\n## Ghi chú đặc biệt\n");
    if t.ghi_chu_jp.trim().is_empty() && t.ghi_chu_vi.trim().is_empty() {
        sb.push_str("(không có)\n");
    }
    if !t.ghi_chu_jp.trim().is_empty() {
        sb.push_str(&format!("- JP: {}\n", t.ghi_chu_jp.trim()));
    }
    if !t.ghi_chu_vi.trim().is_empty() {
        sb.push_str(&format!("- VI: {}\n", t.ghi_chu_vi.trim()));
    }
    sb.push_str("\n## Câu hỏi và trả lời\n");
    if van_de.is_empty() {
        sb.push_str("(không có)\n");
    }
    for v in van_de {
        cau_hoi(&mut sb, v);
    }
    if let Some(tk) = tk {
        sb.push_str("\n## Trải phẳng (chương trình tính theo bảng TV)\n");
        let xy = if tk.lam_tay {
            "LÀM TAY".to_string()
        } else {
            format!("{} × {}", tk.x_phang.map(f2).unwrap_or_else(|| "?".into()), tk.y_phang.map(f2).unwrap_or_else(|| "?".into()))
        };
        dong(&mut sb, "X × Y", &xy);
        dong(&mut sb, "V", &tk.v_chon);
        dong(&mut sb, "Ký hiệu 曲げ", &tk.ky_hieu);
        dong(&mut sb, "Đường bẻ X (mm từ mép trái)", &tk.be_x.iter().map(|d| f2(*d)).collect::<Vec<_>>().join(", "));
        dong(&mut sb, "Đường bẻ Y (mm từ mép dưới)", &tk.be_y.iter().map(|d| f2(*d)).collect::<Vec<_>>().join(", "));
        for c in &tk.chi_tiet {
            sb.push_str(&format!("- {c}\n"));
        }
        for c in &tk.canh_bao {
            sb.push_str(&format!("- ⚠ {c}\n"));
        }
    }
    sb
}

/// Hồ sơ chung cả đơn: ghi chú chung theo tệp + vấn đề không thuộc tấm nào.
pub fn md_don(title: &str, cong_ty: Option<&str>, ct: &ChiTiet, chung: &[&VanDe]) -> String {
    let mut sb = format!("# {title} — chung cả đơn\n\n");
    dong(&mut sb, "Công ty đặc biệt", cong_ty.filter(|c| !c.trim().is_empty()).unwrap_or("(không)"));
    dong(&mut sb, "Các tấm", &danh_so(ct, title).into_iter().map(|(_, t)| t).collect::<Vec<_>>().join(", "));
    sb.push_str("\n## Ghi chú chung của khách\n");
    let mut gc: Vec<(&String, &String)> = ct.ghi_chu_don.iter().filter(|(_, v)| !v.trim().is_empty()).collect();
    gc.sort();
    if gc.is_empty() {
        sb.push_str("(không có)\n");
    }
    for (k, v) in gc {
        sb.push_str(&format!("### {k}\n{}\n", v.trim()));
    }
    sb.push_str("\n## Câu hỏi chung và trả lời\n");
    if chung.is_empty() {
        sb.push_str("(không có)\n");
    }
    for v in chung {
        cau_hoi(&mut sb, v);
    }
    sb
}

fn ghi_neu_doi(f: &Path, noi_dung: &str) {
    // tệp md đang mở khoá: lần sau ghi lại, dữ liệu gốc vẫn ở JSON
    if doc_chu(f).as_deref() != Some(noi_dung) {
        let _ = ghi_an_toan(f, noi_dung.as_bytes());
    }
}

/// Ghi hồ sơ md mỗi tấm mới + _don.md từ chi_tiet.json / kiem_tra.json (ds = kết quả trải phẳng khi đã xác nhận).
pub fn ghi_ho_so(ct: &ChiTiet, kt: Option<&KiemTra>, tm: &Path, title: &str, ds: Option<&[(usize, TamTrienKhai)]>) {
    let dir = thu_muc_ho_so(tm);
    let _ = fs::create_dir_all(&dir);
    let van_de: Vec<&VanDe> = kt.map(|k| k.van_de.iter().collect()).unwrap_or_default();
    let dso = danh_so(ct, title);
    for (i, ten) in &dso {
        let t = &ct.tam[*i];
        let _ = fs::create_dir_all(dir.join(ten));
        let anh = tep_ho_so(tm, ten, ".png").is_file().then(|| format!("{ten}.png"));
        let tk = ds.and_then(|d| d.iter().find(|(j, _)| j == i)).map(|(_, tk)| tk);
        let cua: Vec<&VanDe> = van_de.iter().copied().filter(|v| cua_tam(v, t, ct)).collect();
        ghi_neu_doi(&tep_ho_so(tm, ten, ".md"), &md_tam(ten, t, &cua, tk, anh.as_deref()));
    }
    let chung: Vec<&VanDe> = van_de.iter().copied().filter(|v| !dso.iter().any(|(i, _)| cua_tam(v, &ct.tam[*i], ct))).collect();
    let tn = doc_tiep_nhan(tm).unwrap_or_default();
    let mut md = md_don(title, Some(tn.cong_ty.as_str()), ct, &chung);
    if !tn.chu_y.trim().is_empty() {
        md.push_str(&format!("\n## Chú ý của đơn (cột 注意 trên Teams)\n{}\n", tn.chu_y.trim()));
    }
    ghi_neu_doi(&dir.join(TEP_DON), &md);
}

// ---------- Luật, triển khai ----------

/// Luật (bảng TV + catalog như tab Fname) trên bảng tấm hiện tại + nghi vấn AI thấy khi đọc + vấn đề AI kiểm lại bằng chữ.
/// Không gọi AI. Giữ trạng thái, câu trả lời người dùng (theo mã vấn đề).
pub fn kiem_luat(goc: &Path, ct: &mut ChiTiet, tm: &Path, title: &str) -> Result<KiemTra, String> {
    let cu = doc_kiem_tra(tm);
    let catalog = bang_fname(goc, "catalog");
    // M / Z theo bảng tab Fname: AI ghi "SUS304", Z sai → M chuẩn + Z theo catalog
    if chuan_hoa_vat_lieu(&mut ct.tam, &catalog) > 0 {
        ghi_chi_tiet_don(tm, ct)?;
    }
    let moi: Vec<&TamAi> = ct.tam.iter().filter(|t| t.moi).collect();
    let mut van_de = luat(&moi, &doc_tv(&bang_fname(goc, "trav_90")), &catalog);
    van_de.extend(ct.nghi_van.iter().cloned());
    // "ai" = kiểm lại bằng chữ — chỉ có trong kiem_tra.json
    if let Some(c) = &cu {
        van_de.extend(c.van_de.iter().filter(|v| v.nguon == "ai").cloned());
    }
    let mut da_co = HashSet::new();
    van_de.retain(|v| da_co.insert(v.ma.clone()));
    let kt = KiemTra {
        token_vao: cu.as_ref().map_or(0, |c| c.token_vao),
        token_ra: cu.as_ref().map_or(0, |c| c.token_ra),
        tien: cu.as_ref().map_or(0.0, |c| c.tien),
        van_de: gop_van_de(cu.as_ref().map(|c| c.van_de.as_slice()).unwrap_or(&[]), van_de),
        luc: bay_gio(),
        ..Default::default()
    };
    ghi_kiem_tra_don(tm, &kt)?;
    ghi_ho_so(ct, Some(&kt), tm, title, None);
    Ok(kt)
}

/// Dữ liệu triển khai từ bảng tấm đã xác nhận — không gọi AI. Giữ V người đã chọn, token.
/// Đơn đọc bằng bản cũ: tiết diện phòng Triển khai cũ đã đọc được chép vào bảng tấm. Chỉ ghi trien_khai.json khi đổi.
pub fn tao_trien_khai(ct: &mut ChiTiet, tm: &Path) -> Result<KetQuaTrienKhai, String> {
    let cu = doc_trien_khai(tm);
    let mut kq = KetQuaTrienKhai {
        tu_xac_nhan: ct.xac_nhan.clone(),
        luc: cu.as_ref().map(|c| c.luc.clone()).unwrap_or_default(),
        token_vao: cu.as_ref().map_or(0, |c| c.token_vao),
        token_ra: cu.as_ref().map_or(0, |c| c.token_ra),
        tien: cu.as_ref().map_or(0.0, |c| c.tien),
        tam: Vec::new(),
    };
    let mut doi_ct = false;
    for tam in ct.tam.iter_mut().filter(|t| t.moi) {
        let khoa = tam.khoa();
        let c = cu.as_ref().and_then(|cu| cu.tam.iter().find(|x| x.khoa == khoa));
        if let Some(c) = c {
            if !co_tiet_dien(tam) && (c.kieu == "lam_tay" || !c.x.doan.is_empty() || !c.y.doan.is_empty()) {
                chep_vao_tam(c, tam);
                doi_ct = true;
            }
        }
        let mut tk = tu_tam(tam);
        tk.v_chon = c.map(|c| c.v_chon.clone()).unwrap_or_default();
        kq.tam.push(tk);
    }
    if doi_ct {
        ghi_chi_tiet_don(tm, ct)?;
    }
    let json = ghi_trien_khai(&kq)?;
    let cu_json = cu.as_ref().map(ghi_trien_khai).transpose()?;
    if cu_json.as_deref() != Some(json.as_str()) {
        kq.luc = bay_gio();
        ghi_trien_khai_don(tm, &kq)?;
    }
    Ok(kq)
}

/// Tính trải phẳng mọi tấm mới (V, δ từ TraV; Lmin từ trav_90; T thực từ tam / trav_90) rồi ghi `ai\<đơn>-ai.csv`.
/// Trả (chỉ số tấm trong ct.tam, kết quả) theo thứ tự bảng; kq được cập nhật theo.
pub fn tinh_lai(goc: &Path, ct: &ChiTiet, kq: &mut KetQuaTrienKhai, title: &str, tm: &Path) -> Vec<(usize, TamTrienKhai)> {
    let ra = tinh_lai_khong_ghi(goc, ct, kq);
    let mut csv = format!("\u{feff}{TIEU_DE_CSV}\r\n"); // BOM: Excel mở đúng chữ Nhật
    for (n, (i, tk)) in ra.iter().enumerate() {
        csv.push_str(&dong_csv(title, n + 1, &ct.tam[*i], tk));
        csv.push_str("\r\n");
    }
    let _ = ghi_an_toan(&file_csv(tm, title), csv.as_bytes()); // CSV đang mở trong Excel: giữ bản cũ
    ra
}

/// Như `tinh_lai` nhưng không ghi CSV (chỗ gọi không có thư mục đơn).
pub fn tinh_lai_khong_ghi(goc: &Path, ct: &ChiTiet, kq: &mut KetQuaTrienKhai) -> Vec<(usize, TamTrienKhai)> {
    let trav = TraVCalculator::load(&thu_muc_fname(goc), None);
    let tv = doc_tv(&bang_fname(goc, "trav_90"));
    let catalog = bang_fname(goc, "catalog");
    let mut ra = Vec::new();
    for (i, tam) in ct.tam.iter().enumerate().filter(|(_, t)| t.moi) {
        let khoa = tam.khoa();
        let Some(tk) = kq.tam.iter_mut().find(|x| x.khoa == khoa) else { continue };
        let tra_v = |goc_be: f64| -> Vec<UngVienV> {
            trav.get_bend_options_for_fname(&tam.m, &tam.t, goc_be).iter().map(UngVienV::from).filter(|u| u.delta > 0.0).collect()
        };
        let t = so(&tam.t).unwrap_or(0.0);
        let lm = loai_tv(&tam.m, &tam.mat, &catalog, &tv).map(|l| lmin_rows(&tv, &l, t)).unwrap_or_default();
        let lmin = |v: &str| lm.iter().find(|r| format!("V{}", f2(r.v)) == v).map(|r| r.lmin);
        let t_thuc = so(&trav.get_real_thickness(&tam.m, &tam.t)).unwrap_or(t);
        tinh_trien_khai(tk, tam, &tra_v, t_thuc, &lmin);
        ra.push((i, tk.clone()));
    }
    ra
}

// ---------- Python / ve.py ----------

/// Kết quả ve.py --kiem: python thật đang dùng, phiên bản ezdxf (None = chưa cài), có matplotlib / PyMuPDF không.
#[derive(Debug, Clone, Default)]
pub struct TinhTrangPython {
    pub python: Option<String>,
    pub ezdxf: Option<String>,
    pub loi: String,
    pub matplotlib: bool,
    pub pymupdf: bool,
}

impl TinhTrangPython {
    pub fn san_sang(&self) -> bool {
        self.python.is_some() && self.ezdxf.is_some()
    }
}

static PYTHON: Mutex<Option<TinhTrangPython>> = Mutex::new(None);

pub struct RaLenh {
    pub ma: i32,
    /// stdout + stderr (như C# ChayLenh) — để báo lỗi
    pub ra: String,
    pub stdout: String,
}

/// Chạy lệnh, đợi tối đa `giay`, trả mã thoát + đầu ra (UTF-8, PYTHONIOENCODING=utf-8). Quá giờ → giết, mã -1.
pub fn chay_lenh(exe: &str, thu_muc: &Path, tham_so: &[&str], giay: u64) -> Result<RaLenh, String> {
    use std::os::windows::process::CommandExt;
    let mut p = Command::new(exe)
        .args(tham_so)
        .current_dir(thu_muc)
        .env("PYTHONIOENCODING", "utf-8")
        .env("OPENBLAS_NUM_THREADS", "1") // numpy (matplotlib) nhiều luồng có lúc hết bộ nhớ khi vẽ ảnh xem trước
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .spawn()
        .map_err(|e| format!("{exe}: {e}"))?;
    let doc_luong = |r: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut b = Vec::new();
            if let Some(mut r) = r {
                let _ = r.read_to_end(&mut b);
            }
            String::from_utf8_lossy(&b).into_owned()
        })
    };
    let t_ra = doc_luong(p.stdout.take().map(|x| Box::new(x) as Box<dyn Read + Send>));
    let t_loi = doc_luong(p.stderr.take().map(|x| Box::new(x) as Box<dyn Read + Send>));
    let bat_dau = Instant::now();
    let ma = loop {
        if let Some(s) = p.try_wait().map_err(|e| e.to_string())? {
            break s.code().unwrap_or(-1);
        }
        if bat_dau.elapsed() > Duration::from_secs(giay) {
            let _ = p.kill();
            let _ = p.wait();
            return Ok(RaLenh { ma: -1, ra: format!("quá {} phút", giay / 60), stdout: String::new() });
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let stdout = t_ra.join().unwrap_or_default();
    let stderr = t_loi.join().unwrap_or_default();
    Ok(RaLenh { ma, ra: format!("{stdout}{stderr}"), stdout })
}

fn dong_cuoi(s: &str) -> String {
    s.trim().split('\n').last().unwrap_or("").trim().to_string()
}

/// Dòng JSON cuối của stdout (stderr — vd cảnh báo Python — không làm hỏng như bản C# gộp hai luồng).
fn json_cuoi(r: &RaLenh) -> Option<Value> {
    serde_json::from_str(&dong_cuoi(&r.stdout)).ok()
}

/// Tìm Python (py -3, python) chạy được ve.py --kiem; nhớ kết quả tới khi gọi lại với lai = true (sau khi cài).
pub fn kiem_python(goc: &Path, lai: bool) -> TinhTrangPython {
    let mut nho = PYTHON.lock().unwrap_or_else(|e| e.into_inner());
    if let (Some(kq), false) = (nho.as_ref(), lai) {
        return kq.clone();
    }
    let ve_dxf = thu_muc_ve_dxf(goc);
    let ve = ve_dxf.join("ve.py");
    let mut kq = TinhTrangPython {
        loi: "Máy chưa có Python 3 — cài từ python.org hoặc Microsoft Store (Python 3.12+), rồi mở lại OhtaTeams.".into(),
        ..Default::default()
    };
    if !ve.is_file() {
        kq.loi = format!("Thiếu {} (cập nhật OHTA TOOL).", ve.display());
    } else {
        let ve_s = ve.to_string_lossy().into_owned();
        for (exe, dau) in [("py", vec!["-3"]), ("python", vec![])] {
            let mut ts: Vec<&str> = dau;
            ts.extend([ve_s.as_str(), "--kiem"]);
            let Ok(r) = chay_lenh(exe, &ve_dxf, &ts, 180) else { continue }; // không có lệnh này: thử lệnh sau
            let Some(o) = json_cuoi(&r).filter(|_| r.ma == 0) else { continue };
            let chu = |k: &str| o.get(k).and_then(|v| v.as_str()).map(String::from);
            kq = TinhTrangPython {
                python: chu("python"),
                ezdxf: chu("ezdxf"),
                matplotlib: o.get("matplotlib").and_then(|v| v.as_bool()).unwrap_or(false),
                pymupdf: o.get("pymupdf").and_then(|v| v.as_bool()).unwrap_or(false),
                loi: String::new(),
            };
            if kq.ezdxf.is_none() {
                kq.loi = "Máy có Python nhưng chưa có ezdxf — bấm Cài ezdxf.".into();
            }
            break;
        }
    }
    *nho = Some(kq.clone());
    kq
}

/// Cài ezdxf (+ matplotlib cho ảnh xem trước, PyMuPDF cắt ảnh PDF) bằng pip của Python đã tìm thấy.
pub fn cai_ezdxf(goc: &Path, bao: &mut dyn FnMut(&str)) -> Result<TinhTrangPython, String> {
    let tt = kiem_python(goc, false);
    let py = tt.python.ok_or(tt.loi)?;
    bao("Đang cài ezdxf + matplotlib + PyMuPDF (pip, cần mạng — khoảng 1 phút)…");
    let r = chay_lenh(&py, &thu_muc_ve_dxf(goc), &["-m", "pip", "install", "--user", "--upgrade", "ezdxf", "matplotlib", "pymupdf"], 180)?;
    if r.ma != 0 {
        return Err(format!("pip lỗi: {}", dong_cuoi(&r.ra)));
    }
    Ok(kiem_python(goc, true))
}

/// Kết quả vẽ một tấm (ve.py).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KetQuaVe {
    pub bango: String,
    pub tep: Option<String>,
    pub anh: Option<String>,
    pub loi: Option<String>,
    /// Dim khách chưa có trên bản vẽ mà không tự thêm được — người vẽ bổ sung trên CAD.
    pub thieu_dim: Vec<String>,
    /// Khoét chạm / vượt viền, đè lỗ / khoét khác, mép mỏng hơn T — vẫn vẽ, người kiểm.
    pub canh_bao: Vec<String>,
}

fn ds_chu(v: Option<&Value>) -> Vec<String> {
    v.and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}

/// Vẽ trải phẳng mọi tấm vẽ được bằng ve_dxf\ve.py trên môi trường moi-truong-ve.dxf → ai\ban_ve\<bango>.dxf (+ .png).
/// Tệp đã sửa tay trên CAD không bị ghi đè (ve.py ghi `<bango> (2).dxf`).
/// `chi_hinh`: chỉ hình + dim, bỏ F-name và Khung_IN (Thử nhanh). `dung_lai_ma`: dựng lại `<bango>.py` từ mẫu (sao lưu .bak.py).
pub fn ve_ban_ve(
    goc: &Path,
    ct: &ChiTiet,
    ds: &[(usize, TamTrienKhai)],
    title: &str,
    tm: &Path,
    bao: &mut dyn FnMut(&str),
    chi_hinh: bool,
    dung_lai_ma: bool,
) -> Result<Vec<KetQuaVe>, String> {
    if let Some(l) = crate::tham_khao::chan(tm) {
        return Err(l);
    }
    let tt = kiem_python(goc, false);
    if !tt.san_sang() {
        return Err(tt.loi);
    }
    let mt = moi_truong_ve(goc);
    if !mt.is_file() {
        return Err(format!("Thiếu môi trường vẽ {} (chép tay từ máy Admin).", mt.display()));
    }
    let dir = thu_muc_ban_ve(tm);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let cap: Vec<(&TamAi, &TamTrienKhai)> = ds.iter().map(|(i, tk)| (&ct.tam[*i], tk)).collect();
    let thu_vien = [thu_vien_chung(goc).to_string_lossy().into_owned(), thu_vien_thu(tm).to_string_lossy().into_owned()];
    let mut o: Value = serde_json::from_str(&viec_ve(title, &cap, &mt.to_string_lossy(), &dir.to_string_lossy(), &thu_vien)).map_err(|e| e.to_string())?;
    if chi_hinh {
        o["chi_hinh"] = json!(true);
    }
    let mut dau_tam: HashMap<String, String> = HashMap::new();
    if let Some(tam) = o.get_mut("tam").and_then(|v| v.as_array_mut()) {
        for item in tam {
            let dau = format!("{:x}", Sha256::digest(item.to_string().as_bytes()));
            let Some(bg) = item.get("bango").and_then(|v| v.as_str()).map(String::from).filter(|s| !s.is_empty()) else { continue };
            let ma = tep_ma_tam(tm, &bg);
            item["tep_ma"] = json!(ma.to_string_lossy());
            // Thử nhanh (chi_hinh) có nút Dựng lại riêng; đơn thì tự dựng lại khi số liệu tấm đổi
            let ma_py = fs::read_to_string(&ma).unwrap_or_default();
            let mut cu = !chi_hinh && ma.is_file() && ma_tam_cu(&ma_py, &dau);
            let bd = item.get("bien_dang").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let co_mau = tep_mau_chung(goc, &bd).is_some() || thu_vien_thu(tm).join(format!("{bd}.py")).is_file();
            if cu && !co_mau && !ma_py.starts_with(DAU_SO_LIEU) {
                // tấm cũ chỉ có code, không có mẫu để dựng lại: giữ code nhưng báo để người đối chiếu
                bao(&format!("⚠ {bg}: không có mẫu '{bd}' để dựng lại, giữ {bg}.py cũ — đối chiếu kích thước với chi_tiet.json."));
                cu = false;
            }
            if cu && !dung_lai_ma {
                bao(&format!("{bg}: số liệu tấm đã đổi (hoặc code cũ chưa có dấu số liệu), dựng lại {bg}.py (bản cũ ở {bg}.bak.py)."));
            }
            let dung_lai_ma = dung_lai_ma || cu;
            dau_tam.insert(bg.clone(), dau);
            item["dung_lai_ma"] = json!(dung_lai_ma);
            if dung_lai_ma && ma.is_file() {
                let bak = tep_ma_tam_backup(tm, &bg);
                if let Some(d) = bak.parent() {
                    let _ = fs::create_dir_all(d);
                }
                fs::copy(&ma, &bak).map_err(|e| format!("Không sao lưu được {}: {e}", ma.display()))?;
            }
        }
    }
    let viec = dir.join("viec.json");
    fs::write(&viec, o.to_string()).map_err(|e| e.to_string())?;
    bao(&format!("Phòng 4: ezdxf đang vẽ {} tấm…", ds.iter().filter(|(_, tk)| !tk.lam_tay).count()));
    let ve_dxf = thu_muc_ve_dxf(goc);
    let py = tt.python.unwrap_or_default();
    let r = chay_lenh(&py, &ve_dxf, &[&ve_dxf.join("ve.py").to_string_lossy(), &viec.to_string_lossy()], 180)?;
    let kq = json_cuoi(&r).filter(|v| v.is_object() && r.ma == 0).ok_or_else(|| format!("ve.py lỗi: {}", dong_cuoi(&r.ra)))?;
    let chu = |x: &Value, k: &str| x.get(k).and_then(|v| v.as_str()).map(String::from);
    for x in kq.get("ket_qua").and_then(|v| v.as_array()).into_iter().flatten().filter(|x| chu(x, "loi").is_none()) {
        let bg = chu(x, "bango").unwrap_or_default();
        let f = tep_ma_tam(tm, &bg);
        if let Some(dau) = dau_tam.get(&bg).filter(|_| !chi_hinh && f.is_file()) {
            ghi_dau_so_lieu(&f, dau)?;
        }
    }
    Ok(kq
        .get("ket_qua")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter(|x| x.is_object())
                .map(|x| KetQuaVe {
                    bango: chu(x, "bango").unwrap_or_default(),
                    tep: chu(x, "tep"),
                    anh: chu(x, "anh"),
                    loi: chu(x, "loi"),
                    thieu_dim: ds_chu(x.get("thieu_dim")),
                    canh_bao: ds_chu(x.get("canh_bao")),
                })
                .collect()
        })
        .unwrap_or_default())
}

/// Gom ai\ban_ve\*.dxf → `<đơn>-s.dxf`. Trả file đã ghi: "(2)" khi bản -s.dxf đã sửa tay / đang mở.
pub fn gom_s(goc: &Path, tm: &Path, title: &str) -> Result<String, String> {
    let tt = kiem_python(goc, false);
    if !tt.san_sang() {
        return Err(tt.loi);
    }
    // đơn tham khảo: tấm chuyển sang repeat thì DXF vẽ trước đó không được gom vào -s.dxf → dời sang ban_ve/cu
    if let (Some(_), Some(ct)) = (crate::tham_khao::doc(tm), doc_chi_tiet(tm)) {
        let con: HashSet<String> = danh_so(&ct, title).into_iter().map(|(_, t)| t.to_lowercase()).collect();
        for p in fs::read_dir(thu_muc_ban_ve(tm)).into_iter().flatten().flatten().map(|e| e.path()) {
            let stem = p.file_stem().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
            if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("dxf")) && !stem.contains(" (") && !con.contains(&stem) {
                let cu = thu_muc_ban_ve(tm).join("cu");
                fs::create_dir_all(&cu).map_err(|e| e.to_string())?;
                fs::rename(&p, cu.join(p.file_name().unwrap_or_default())).map_err(|e| e.to_string())?;
            }
        }
    }
    let ve_dxf = thu_muc_ve_dxf(goc);
    let r = chay_lenh(
        &tt.python.unwrap_or_default(),
        &ve_dxf,
        &[&ve_dxf.join("gom_s.py").to_string_lossy(), &thu_muc_ban_ve(tm).to_string_lossy(), &file_s(tm, title).to_string_lossy()],
        180,
    )?;
    let d = dong_cuoi(&r.stdout);
    match d.strip_prefix("ra ") {
        Some(f) if r.ma == 0 => Ok(f.trim().to_string()),
        _ => Err(format!("gom_s.py lỗi: {}", dong_cuoi(&r.ra))),
    }
}

/// Sơ đồ đỉnh mỗi tấm (`ve.py --so-do`) → ai\ho_so\<bango>\<bango>-dinh.png. Trả câu báo (None = xong).
pub fn ve_so_do(goc: &Path, ct: &mut ChiTiet, tm: &Path, title: &str) -> Option<String> {
    let tt = kiem_python(goc, false);
    if !tt.san_sang() {
        return Some(format!("Chưa vẽ sơ đồ đỉnh: {}", tt.loi));
    }
    let mt = moi_truong_ve(goc);
    if !mt.is_file() {
        return Some(format!("Chưa vẽ sơ đồ đỉnh: thiếu môi trường vẽ {}", mt.display()));
    }
    let mut kq = match tao_trien_khai(ct, tm) {
        Ok(k) => k,
        Err(e) => return Some(format!("Sơ đồ đỉnh lỗi: {e}")),
    };
    let ds = tinh_lai(goc, ct, &mut kq, title, tm);
    if ds.is_empty() {
        return None;
    }
    let dir = thu_muc_ho_so(tm);
    let _ = fs::create_dir_all(&dir);
    let cap: Vec<(&TamAi, &TamTrienKhai)> = ds.iter().map(|(i, tk)| (&ct.tam[*i], tk)).collect();
    let thu_vien = [thu_vien_chung(goc).to_string_lossy().into_owned(), thu_vien_thu(tm).to_string_lossy().into_owned()];
    let viec = std::env::temp_dir().join(format!("ohta_so_do_{}.json", uuid::Uuid::new_v4().simple()));
    if fs::write(&viec, viec_ve(title, &cap, &mt.to_string_lossy(), &dir.to_string_lossy(), &thu_vien)).is_err() {
        return Some("Sơ đồ đỉnh lỗi: không ghi được tệp việc".into());
    }
    let ve_dxf = thu_muc_ve_dxf(goc);
    let r = chay_lenh(&tt.python.unwrap_or_default(), &ve_dxf, &[&ve_dxf.join("ve.py").to_string_lossy(), "--so-do", &viec.to_string_lossy()], 180);
    let _ = fs::remove_file(&viec);
    let r = match r {
        Ok(r) => r,
        Err(e) => return Some(format!("Sơ đồ đỉnh lỗi: {e}")),
    };
    let Some(l) = json_cuoi(&r).filter(|v| v.is_array() && r.ma == 0) else { return Some(format!("Sơ đồ đỉnh lỗi: {}", dong_cuoi(&r.ra))) };
    for x in l.as_array().into_iter().flatten() {
        if x.get("loi").and_then(|v| v.as_str()).is_some() {
            if let Some(bg) = x.get("bango").and_then(|v| v.as_str()) {
                let _ = fs::remove_file(tep_ho_so(tm, bg, "-dinh.png")); // tấm chưa có mẫu / khoét sai: bỏ ảnh cũ
            }
        }
    }
    None
}

/// Cắt ảnh từng tấm mới từ bản vẽ khách (vùng AI đọc) → ho_so\<đơn>-n\<đơn>-n.png bằng ve.py --cat-anh.
/// Máy chưa có Python / PyMuPDF → trả câu báo, không lỗi. Trả None khi cắt xong hết.
pub fn cat_anh(goc: &Path, ct: &ChiTiet, tm: &Path, title: &str) -> Option<String> {
    let tt = kiem_python(goc, false);
    let Some(py) = tt.python.clone() else { return Some(format!("Chưa cắt ảnh tấm: {}", tt.loi)) };
    let dir = thu_muc_ho_so(tm);
    let _ = fs::create_dir_all(&dir);
    let mut viec = Vec::new();
    for (i, ten) in danh_so(ct, title) {
        let t = &ct.tam[i];
        let f = thu_muc_tep(tm).join(&t.tep);
        let pdf = t.tep.to_lowercase().ends_with(".pdf");
        if !f.is_file() || (pdf && !tt.pymupdf) || (!pdf && tt.ezdxf.is_none()) {
            continue;
        }
        let mut o = serde_json::Map::new();
        o.insert("nguon".into(), json!(f.to_string_lossy()));
        o.insert("trang".into(), json!(so(&t.trang).unwrap_or(1.0) as i64));
        if !t.vung_json.is_empty() {
            if let Ok(v) = serde_json::from_str::<Value>(&t.vung_json) {
                o.insert("vung".into(), v);
            }
        }
        o.insert("ra".into(), json!(tep_ho_so(tm, &ten, ".png").to_string_lossy()));
        let _ = fs::create_dir_all(dir.join(&ten));
        let _ = fs::write(dir.join(&ten).join("anh.json"), Value::Object(o.clone()).to_string()); // vùng cắt của tấm (để xem lại)
        viec.push(Value::Object(o));
    }
    let bao = (!tt.pymupdf && ct.tam.iter().any(|t| t.tep.to_lowercase().ends_with(".pdf")))
        .then(|| "Chưa cắt ảnh tấm từ PDF: máy chưa có PyMuPDF — bấm 📐 Vẽ DXF ở phòng 3 để cài (hoặc pip install pymupdf).".to_string());
    if viec.is_empty() {
        return bao;
    }
    let tep = std::env::temp_dir().join(format!("ohta_cat_anh_{}.json", uuid::Uuid::new_v4().simple()));
    if fs::write(&tep, Value::Array(viec).to_string()).is_err() {
        return Some("Chưa cắt được ảnh tấm: không ghi được tệp việc".into());
    }
    let ve_dxf = thu_muc_ve_dxf(goc);
    let r = chay_lenh(&py, &ve_dxf, &[&ve_dxf.join("ve.py").to_string_lossy(), "--cat-anh", &tep.to_string_lossy()], 180);
    let _ = fs::remove_file(&tep);
    let r = match r {
        Ok(r) => r,
        Err(e) => return Some(format!("Chưa cắt được ảnh tấm: {e}")),
    };
    let Some(kq) = json_cuoi(&r).filter(|v| v.is_array() && r.ma == 0) else { return Some(format!("Chưa cắt được ảnh tấm: {}", dong_cuoi(&r.ra))) };
    let loi: Vec<String> = kq
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| {
            let l = x.get("loi")?.as_str()?;
            let ra = x.get("ra").and_then(|v| v.as_str()).unwrap_or("");
            Some(format!("{}: {l}", Path::new(ra).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()))
        })
        .collect();
    if loi.is_empty() {
        bao
    } else {
        Some(format!("Có ảnh tấm chưa cắt được:\n{}", loi.join("\n")))
    }
}

// ---------- Xuất đơn ----------

static DA_TAO_CTB: AtomicBool = AtomicBool::new(false);

/// Gom bản vẽ S (nếu gom = true) rồi CAD riêng xuất `<đơn>.csv` có giá + file A + PDF (lệnh OHTA_XUAT_DON).
/// Luôn xuất theo `<đơn>-s.dxf`: người đã sửa tay bản này thì bản sửa tay thắng, bản AI vẽ lại nằm ở "(2)".
pub fn xuat_don(
    goc: &Path,
    tm: &Path,
    title: &str,
    cong_ty: &str,
    gom: bool,
    bao: &mut dyn FnMut(&str),
) -> Result<(headless_cad::KetQua, Option<String>), String> {
    chan_cap(tm)?;
    let mut ghi_chu = None;
    chuyen_cau_truc_cu(tm, title); // <đơn>.csv cũ của AI phải vào ai\ trước khi tab CSV ghi <đơn>.csv có giá
    let csv_gia = file_csv_gia(tm, title);
    if la_csv_ai(&csv_gia) {
        return Err(format!(
            "{} vẫn là bảng của AI (đang mở, hoặc ai\\ đã có {}). Đóng / dời tệp rồi xuất lại.",
            csv_gia.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            file_csv(tm, title).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
        ));
    }
    let fs_don = file_s(tm, title);
    let ten_s = fs_don.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if gom {
        bao("Gom bản vẽ S…");
        match gom_s(goc, tm, title) {
            Ok(s) => {
                if !s.eq_ignore_ascii_case(&fs_don.to_string_lossy()) {
                    let ten_moi = Path::new(&s).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    ghi_chu = Some(format!("{ten_s} đã sửa tay / đang mở: xuất theo bản đó, bản AI vừa gom ở {ten_moi}."));
                }
            }
            // gom lỗi (vd bản (2) đang mở trên CAD) không chặn xuất: xuất luôn theo <đơn>-s.dxf có sẵn
            Err(e) if fs_don.is_file() => ghi_chu = Some(format!("Chưa gom lại được bản vẽ S ({e}); xuất theo {ten_s} có sẵn.")),
            Err(e) => return Err(e),
        }
    }
    if !DA_TAO_CTB.load(Ordering::Relaxed) {
        // kiểu in ohta_mau.ctb vào thư mục Plot Styles của ZWCAD / AutoCAD
        let tt = kiem_python(goc, false);
        let ve_dxf = thu_muc_ve_dxf(goc);
        let r = chay_lenh(&tt.python.ok_or(tt.loi)?, &ve_dxf, &[&ve_dxf.join("ctb_mau.py").to_string_lossy()], 180)?;
        if r.ma != 0 {
            return Err(format!("ctb_mau.py lỗi: {}", dong_cuoi(&r.ra)));
        }
        DA_TAO_CTB.store(true, Ordering::Relaxed);
    }
    Ok((headless_cad::xuat_don(&fs_don, cong_ty, goc, bao)?, ghi_chu))
}

/// Đơn tham khảo chưa chốt, hoặc repeat hoàn toàn (không có tấm nào để CAP) → Err.
pub fn chan_cap(tm: &Path) -> Result<(), String> {
    if let Some(l) = crate::tham_khao::chan(tm) {
        return Err(l);
    }
    if crate::tham_khao::repeat_het(tm) {
        return Err("Đơn repeat hoàn toàn: không CAP, dùng Tạo tệp repeat (lamdon ref-build).".into());
    }
    Ok(())
}

// ---------- Thử nhanh (không gọi AI) ----------

/// Nơi lưu các lần thử (18/11: ra khỏi %TEMP% — dọn ổ đĩa không mất danh sách đã thử).
pub fn thu_muc_thu_nhanh() -> PathBuf {
    let la = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    la.join("OHTA_TOOL").join("thu_nhanh")
}
fn thu_muc_thu_nhanh_cu() -> PathBuf {
    std::env::temp_dir().join("OHTA_TOOL").join("thu_nhanh") // trước 18/11
}

/// Các lần thử (thư mục có chi_tiet.json), mới nhất trước — gồm cả lần thử cũ còn trong %TEMP%.
pub fn cac_lan_thu() -> Vec<PathBuf> {
    let mut ds: Vec<PathBuf> = [thu_muc_thu_nhanh(), thu_muc_thu_nhanh_cu()]
        .iter()
        .filter_map(|g| fs::read_dir(g).ok())
        .flat_map(|rd| rd.flatten().map(|e| e.path()))
        .filter(|d| d.is_dir() && file_chi_tiet(d).is_file())
        .collect();
    ds.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
    ds
}

/// Thông tin bổ sung người dùng gõ cho lần thử — gửi kèm ảnh ở lượt đọc, thắng hình. None = không đổi.
pub fn dat_ghi_chu_thu_nhanh(tm: &Path, ghi_chu: Option<&str>) -> Result<(), String> {
    let Some(g) = ghi_chu else { return Ok(()) };
    let Some(mut ct) = doc_chi_tiet(tm) else { return Ok(()) };
    let Some(t) = ct.tam.first_mut() else { return Ok(()) };
    t.ghi_chu_nguoi = g.trim().to_string();
    ghi_chi_tiet_don(tm, &ct)
}

/// Thư mục thử mới (dựng như thư mục đơn): cả tệp coi là MỘT tấm. PNG dùng thẳng làm ảnh cắt; PDF / DXF cắt ảnh cả trang 1.
pub fn tao_thu_nhanh(goc: &Path, tep: &Path) -> Result<PathBuf, String> {
    let ext = tep.extension().map(|e| format!(".{}", e.to_string_lossy().to_lowercase())).unwrap_or_default();
    if ext != ".png" && ext != ".pdf" && ext != ".dxf" {
        return Err("Thử nhanh nhận PNG / PDF / DXF (ảnh khác đổi sang PNG trước).".into());
    }
    let tm = thu_muc_thu_nhanh().join(chrono::Local::now().format("%y%m%d-%H%M%S").to_string());
    fs::create_dir_all(thu_muc_tep(&tm)).map_err(|e| e.to_string())?;
    let ten = format!("ban_ve{ext}");
    fs::copy(tep, thu_muc_tep(&tm).join(&ten)).map_err(|e| e.to_string())?;
    let mut ct = ChiTiet::default();
    ct.tam.push(TamAi { tep: ten, trang: "1".into(), ..Default::default() });
    ghi_chi_tiet_don(&tm, &ct)?;
    let anh_tam = tep_ho_so(&tm, &bango(TEN_THU_NHANH, 1), ".png");
    if let Some(d) = anh_tam.parent() {
        fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    if ext == ".png" {
        fs::copy(tep, &anh_tam).map_err(|e| e.to_string())?;
    } else if let Some(loi) = cat_anh(goc, &ct, &tm, TEN_THU_NHANH) {
        return Err(loi);
    }
    Ok(tm)
}

pub type KetQuaThuNhanh = (ChiTiet, KetQuaTrienKhai, Vec<(usize, TamTrienKhai)>, Vec<KetQuaVe>);

/// Vẽ lại từ file `<bango>.py` của tấm (nếu có và dung_lai_ma = false) hoặc dựng lại từ chi_tiet.json + mẫu thư viện.
pub fn ve_thu_nhanh(goc: &Path, tm: &Path, bao: &mut dyn FnMut(&str), dung_lai_ma: bool) -> Result<KetQuaThuNhanh, String> {
    chuyen_cau_truc_cu(tm, TEN_THU_NHANH); // lần thử trước 18/11: ảnh ho_so\TN-1.png → ho_so\TN-1\
    let mut ct = doc_chi_tiet(tm).ok_or("Chưa đọc bản vẽ.")?;
    let mut kq = tao_trien_khai(&mut ct, tm)?;
    let ds = tinh_lai(goc, &ct, &mut kq, TEN_THU_NHANH, tm);
    let ve = ve_ban_ve(goc, &ct, &ds, TEN_THU_NHANH, tm, bao, true, dung_lai_ma)?;
    if let Some(sd) = ve_so_do(goc, &mut ct, tm, TEN_THU_NHANH) {
        bao(&sd);
    }
    Ok((ct, kq, ds, ve))
}

/// Khôi phục bản `<bango>.bak.py` trước lần tinh chỉnh / dựng lại gần nhất rồi vẽ lại.
pub fn hoan_tac_thu_nhanh(goc: &Path, tm: &Path, bao: &mut dyn FnMut(&str)) -> Result<KetQuaThuNhanh, String> {
    let bg = bango(TEN_THU_NHANH, 1);
    let (ma, bak) = (tep_ma_tam(tm, &bg), tep_ma_tam_backup(tm, &bg));
    if !bak.is_file() {
        return Err("Không có bản sao lưu trước đó để hoàn tác.".into());
    }
    fs::copy(&bak, &ma).map_err(|e| e.to_string())?;
    let _ = fs::remove_file(&bak);
    if let Some(mut ct) = doc_chi_tiet(tm) {
        if let Some(t) = ct.tam.first_mut() {
            t.nhat_ky_tinh_chinh = "Đã hoàn tác về bản code Python trước đó.".into();
            ghi_chi_tiet_don(tm, &ct)?;
        }
    }
    bao(&format!("Đã hoàn tác {bg}.py — đang vẽ lại…"));
    ve_thu_nhanh(goc, tm, bao, false)
}

/// Tệp mẫu trong thư viện chung (tìm cả thư mục nhóm), không có → None.
pub fn tep_mau_chung(goc: &Path, ten: &str) -> Option<PathBuf> {
    fn tim(d: &Path, ten: &str) -> Option<PathBuf> {
        let mut con = Vec::new();
        for e in fs::read_dir(d).ok()?.flatten() {
            let p = e.path();
            if p.is_dir() {
                con.push(p);
            } else if p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(&format!("{ten}.py"))) {
                return Some(p);
            }
        }
        con.iter().find_map(|c| tim(c, ten))
    }
    tim(&thu_vien_chung(goc), ten)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tam(ten: &str, tep: &str, moi: bool) -> TamAi {
        TamAi { ten: ten.into(), tep: tep.into(), moi, ..Default::default() }
    }

    #[test]
    fn dau_so_lieu_cua_ma_tam() {
        let a = format!("{DAU_SO_LIEU}aa\nx = 1\n");
        assert!(!ma_tam_cu(&a, "aa"));
        assert!(ma_tam_cu(&a, "bb")); // số liệu đổi
        assert!(ma_tam_cu("x = 1\n", "aa")); // code cũ chưa có dấu
        // AI viết lại code: giữ dấu cũ; code cũ chưa có dấu thì nhận bản AI vừa viết
        assert_eq!(giu_dau_so_lieu(&a, "x = 2\n"), format!("{DAU_SO_LIEU}aa\nx = 2\n"));
        assert_eq!(giu_dau_so_lieu(&a, &a), a);
        assert!(!ma_tam_cu(&giu_dau_so_lieu("x = 1\n", "x = 2\n"), "bb"));
        // bản .bak.py khôi phục (hoàn tác) vẫn mang dấu cũ nên lần vẽ sau dựng lại
        assert!(ma_tam_cu(&a, "cc"));
    }

    #[test]
    fn danh_so_chi_tam_moi() {
        let mut ct = ChiTiet::default();
        ct.tam = vec![tam("a", "x.pdf", true), tam("b", "x.pdf", false), tam("c", "y.pdf", true)];
        assert_eq!(danh_so(&ct, "130"), vec![(0, "130-1".to_string()), (2, "130-2".to_string())]);
    }

    #[test]
    fn cua_tam_theo_luat_ten_va_tep() {
        let mut ct = ChiTiet::default();
        ct.tam = vec![tam("A", "x.pdf", true), tam("B", "y.pdf", true), tam("C", "y.pdf", true)];
        let v = |ma: &str, t: &str| VanDe { ma: ma.into(), tam: t.into(), ..Default::default() };
        assert!(cua_tam(&v(&format!("luat|{}|M", ct.tam[0].khoa()), ""), &ct.tam[0], &ct));
        assert!(!cua_tam(&v(&format!("luat|{}|M", ct.tam[0].khoa()), ""), &ct.tam[1], &ct));
        assert!(cua_tam(&v("ai|y.pdf|1", " b "), &ct.tam[1], &ct));
        assert!(cua_tam(&v("ai|x.pdf|1", ""), &ct.tam[0], &ct)); // tệp chỉ một tấm
        assert!(!cua_tam(&v("ai|y.pdf|1", ""), &ct.tam[1], &ct)); // tệp hai tấm → chung
    }

    #[test]
    fn chuyen_cau_truc_cu_tra_json_ve_ai() {
        let tm = std::env::temp_dir().join(format!("ohta_cctc_{}", uuid::Uuid::new_v4().simple()));
        let hs = tm.join("ai").join("ho_so");
        fs::create_dir_all(&hs).unwrap();
        fs::write(hs.join("chi_tiet.json"), "{}").unwrap();
        fs::write(hs.join("130-1.png"), "x").unwrap();
        fs::write(hs.join("130-1-dinh.png"), "x").unwrap();
        fs::write(tm.join("ai").join("130-番号.PDF"), "x").unwrap();
        assert_eq!(chuyen_cau_truc_cu(&tm, "130"), 4);
        assert!(tm.join("ai").join("chi_tiet.json").is_file());
        assert!(hs.join("130-1").join("130-1.png").is_file() && hs.join("130-1").join("130-1-dinh.png").is_file());
        assert!(tm.join("130-番号.PDF").is_file());
        let _ = fs::remove_dir_all(&tm);
    }

    #[test]
    fn ma_don_theo_s_dxf() {
        let tm = std::env::temp_dir().join(format!("ohta_md_{}", uuid::Uuid::new_v4().simple())).join("Don 131");
        fs::create_dir_all(&tm).unwrap();
        assert_eq!(ma_don_cua(&tm), "Don 131");
        fs::write(tm.join("131-s.dxf"), "").unwrap();
        assert_eq!(ma_don_cua(&tm), "131");
        let _ = fs::remove_dir_all(tm.parent().unwrap());
    }
}
