//! Port 1:1 `06_Teams/plugin/TeamsTool.Plugin/Core/TinChuoiDon.cs`: câu hỏi xác nhận `hoi_dap` của chi_tiet.json,
//! tin trả lời vào chuỗi đơn theo `_apps/OhtaTeams/data/mau_tin_don.txt`, đóng gói `<mã>.zip`, phát hiện `-s.dxf` đã sửa tay.

use crate::plate_spec::ChiTiet;
use serde_json::{Map, Value};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Một câu hỏi xác nhận đã hỏi người dùng khi làm đơn (Q1, Q2…) — chi_tiet.json "hoi_dap".
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HoiDap {
    pub ma: String,
    pub tam: String,
    pub cau_hoi: String,
    pub de_xuat: String,
    pub tra_loi: String,
}

impl HoiDap {
    pub fn to_json(&self) -> Value {
        let mut o = Map::new();
        o.insert("ma".into(), Value::String(self.ma.clone()));
        o.insert("tam".into(), Value::String(self.tam.clone()));
        o.insert("cau_hoi".into(), Value::String(self.cau_hoi.clone()));
        o.insert("de_xuat".into(), Value::String(self.de_xuat.clone()));
        o.insert("tra_loi".into(), Value::String(self.tra_loi.clone()));
        Value::Object(o)
    }

    pub fn from_map(x: &Map<String, Value>) -> Self {
        let s = |k: &str| x.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        Self { ma: s("ma"), tam: s("tam"), cau_hoi: s("cau_hoi"), de_xuat: s("de_xuat"), tra_loi: s("tra_loi") }
    }
}

const O: [&str; 5] = ["{nhan_ai}", "{ma}", "{sua_tay}", "{can_check}", "{hoi_dap}"];

/// Dùng khi thiếu tệp mẫu — giống bản gốc của mau_tin_don.txt.
pub const MAU_MAC_DINH: &str = "{nhan_ai}\nĐơn {ma} đã triển khai xong, nhờ anh check.\nVẽ DXF trải phẳng + gom {ma}-s.dxf{sua_tay}.\nNhờ check kỹ: {can_check}\n{hoi_dap}\n";

/// Thay ô trống trong mẫu; dòng có ô trống mà giá trị rỗng thì bỏ cả dòng ({sua_tay} rỗng thì giữ dòng).
pub fn ghep(mau: &str, ma: &str, nhan_ai: &str, sua_tay: bool, ct: Option<&ChiTiet>) -> String {
    let gt: [(&str, String); 5] = [
        ("{nhan_ai}", if nhan_ai.trim().is_empty() { String::new() } else { format!("[AI-{}]", nhan_ai.trim()) }),
        ("{ma}", ma.to_string()),
        ("{sua_tay}", if sua_tay { " (người đã sửa tay -s.dxf)".into() } else { String::new() }),
        ("{can_check}", can_check(ct)),
        ("{hoi_dap}", khoi_hoi_dap(ct)),
    ];
    let gia_tri = |o: &str| gt.iter().find(|(k, _)| *k == o).map(|(_, v)| v.as_str()).unwrap_or("");
    let mut ra: Vec<String> = Vec::new();
    for dong in mau.replace('\r', "").split('\n') {
        if O.iter().any(|o| *o != "{sua_tay}" && dong.contains(o) && gia_tri(o).is_empty()) {
            continue;
        }
        let mut d = dong.to_string();
        for (k, v) in &gt {
            d = d.replace(k, v);
        }
        ra.push(d.trim_end().to_string());
    }
    ra.join("\n").trim().to_string()
}

/// Ô can_check AI ghi; trống thì ghép từ các tấm có ô không chắc.
pub fn can_check(ct: Option<&ChiTiet>) -> String {
    let Some(ct) = ct else { return String::new() };
    if !ct.can_check.trim().is_empty() {
        return ct.can_check.trim().to_string();
    }
    let ds: Vec<String> = ct
        .tam
        .iter()
        .filter(|t| !t.khong_chac.is_empty())
        .map(|t| {
            let mut kc: Vec<&String> = t.khong_chac.iter().collect();
            kc.sort();
            format!("{} ({})", t.ten, kc.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "))
        })
        .collect();
    // nhiều tấm: mỗi tấm một dòng gạch đầu dòng cho người check dễ đọc
    if ds.len() > 1 { format!("
{}", ds.iter().map(|x| format!("- {x}")).collect::<Vec<_>>().join("
")) } else { ds.join("") }
}

/// "Đã xác nhận:" (hoi_dap có trả lời) + "Cần hỏi khách:" (nghi_van còn mở); khối trống thì bỏ.
pub fn khoi_hoi_dap(ct: Option<&ChiTiet>) -> String {
    let Some(ct) = ct else { return String::new() };
    let mut k: Vec<String> = Vec::new();
    let da: Vec<&HoiDap> = ct.hoi_dap.iter().filter(|h| !h.tra_loi.trim().is_empty()).collect();
    if !da.is_empty() {
        k.push("Đã xác nhận:".into());
        for h in da {
            let tam = if h.tam.is_empty() { String::new() } else { format!(" ({})", h.tam) };
            k.push(format!("{}{}. {} → {}", h.ma, tam, h.cau_hoi.trim(), h.tra_loi.trim()));
        }
    }
    let mo: Vec<_> = ct.nghi_van.iter().filter(|v| v.con_mo()).collect();
    if !mo.is_empty() {
        k.push("Cần hỏi khách:".into());
        for v in mo {
            let tam = if v.tam.is_empty() { String::new() } else { format!("{}: ", v.tam) };
            k.push(format!("- {}{}", tam, v.noi_dung.trim()));
        }
    }
    k.join("\n")
}

fn moi_tep(dir: &Path, ra: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            moi_tep(&p, ra);
        } else {
            ra.push(p);
        }
    }
}

/// Tệp vào zip: mọi tệp của thư mục đơn trừ ai\, bản "(2)" và zip cũ.
pub fn tep_dong_goi(tm: &Path) -> Vec<PathBuf> {
    let mut tat_ca = Vec::new();
    moi_tep(tm, &mut tat_ca);
    if crate::tham_khao::repeat_het(tm) {
        // đơn repeat hoàn toàn chỉ gửi -番号.PDF, .pdf, -rp.csv
        let ma = crate::intake::ten_an_toan(&crate::ai_don::ma_don_cua(tm)).to_lowercase();
        let chi = [format!("{ma}-番号.pdf"), format!("{ma}.pdf"), format!("{ma}-rp.csv")];
        tat_ca.retain(|f| f.parent() == Some(tm) && f.file_name().is_some_and(|n| chi.contains(&n.to_string_lossy().to_lowercase())));
    }
    let mut ra: Vec<PathBuf> = tat_ca
        .into_iter()
        .filter(|f| {
            let rel = f.strip_prefix(tm).map(|r| r.to_string_lossy().to_lowercase()).unwrap_or_default();
            let ten = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            !rel.starts_with("ai\\") && !rel.starts_with("ai/") && !ten.to_lowercase().ends_with(".zip") && !ten.contains(" (")
        })
        .collect();
    ra.sort_by_key(|f| f.to_string_lossy().to_lowercase());
    ra
}

/// Tệp gói gửi check (trước CAP): file S, -番号, CSV; repeat một phần thêm -rp.csv và PDF tấm repeat.
/// GURO và repeat hoàn toàn giữ nguyên như `tep_dong_goi`. Thiếu tệp nào thì gói không có tệp đó.
pub fn tep_gui_check(tm: &Path, ma: &str, guro: bool) -> Vec<PathBuf> {
    let mut ra = tep_dong_goi(tm);
    if guro || crate::tham_khao::repeat_het(tm) {
        return ra;
    }
    let ma = crate::intake::ten_an_toan(ma);
    let mut chi = vec![format!("{ma}-s.dxf"), format!("{ma}-番号.pdf"), format!("{ma}.csv")];
    if crate::tham_khao::co_repeat(tm) {
        chi.extend([format!("{ma}-rp.csv"), format!("{ma}.pdf")]);
    }
    let chi: Vec<String> = chi.iter().map(|t| t.to_lowercase()).collect();
    ra.retain(|f| f.parent() == Some(tm) && f.file_name().is_some_and(|n| chi.contains(&n.to_string_lossy().to_lowercase())));
    ra
}

/// Gói gửi hoàn thành: mọi tệp đơn (`tep_dong_goi`).
pub fn dong_goi(tm: &Path, ma: &str) -> Result<PathBuf, String> {
    dong_goi_tep(tm, ma, &tep_dong_goi(tm))
}

/// Ghi `<tm>\<mã>.zip` (đè zip cũ) gồm `tep`; tên tệp không phải ASCII (番号) lưu UTF-8.
pub fn dong_goi_tep(tm: &Path, ma: &str, tep: &[PathBuf]) -> Result<PathBuf, String> {
    let ra = tm.join(format!("{ma}.zip"));
    let tam = tm.join(format!("{ma}.zip.tmp"));
    if tep.is_empty() {
        return Err("Thư mục đơn không có tệp nào để đóng gói.".into());
    }
    let _ = fs::remove_file(&tam);
    {
        let f = fs::File::create(&tam).map_err(|e| e.to_string())?;
        let mut z = zip::ZipWriter::new(f);
        let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for f in tep {
            let rel = f.strip_prefix(tm).map_err(|e| e.to_string())?.to_string_lossy().replace('\\', "/");
            z.start_file(rel, opt).map_err(|e| e.to_string())?;
            z.write_all(&fs::read(f).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        }
        z.finish().map_err(|e| e.to_string())?;
    }
    if ra.exists() {
        fs::remove_file(&ra).map_err(|e| e.to_string())?;
    }
    fs::rename(&tam, &ra).map_err(|e| e.to_string())?;
    Ok(ra)
}

/// `-s.dxf` khác lần gom gần nhất (`ai\gom_s.moc` = st_mtime_ns gom_s.py ghi) → người đã sửa tay.
/// Cùng luật tep_ra của gom_s.py: có -s.dxf mà không có mốc cũng tính là sửa tay.
pub fn s_da_sua_tay(file_s: &Path, f_moc: &Path) -> bool {
    let Ok(md) = fs::metadata(file_s) else { return false };
    let Ok(moc) = fs::read_to_string(f_moc) else { return true };
    let ns = md
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    moc.trim() != ns.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plate_spec::TamAi;
    use crate::qc_rules::VanDe;

    #[test]
    fn goi_gui_check_truoc_cap() {
        use crate::tham_khao::{TamSo, ThamKhao, MOI, REPEAT};
        let tm = std::env::temp_dir().join(format!("ohta_goi_check_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tm);
        for t in ["7-s.dxf", "7-番号.PDF", "7.csv", "7.pdf", "7-A.dxf", "7-rp.csv", "7-s (2).dxf", "plot.log", "data/7-data.csv", "ai/x.json"] {
            let f = tm.join(t);
            fs::create_dir_all(f.parent().unwrap()).unwrap();
            fs::write(f, "x").unwrap();
        }
        let ten = |ds: Vec<PathBuf>| ds.iter().map(|f| f.strip_prefix(&tm).unwrap().to_string_lossy().replace('\\', "/")).collect::<Vec<_>>();
        // đơn mới: không file A, PDF, data, plot.log
        assert_eq!(ten(tep_gui_check(&tm, "7", false)), ["7-s.dxf", "7-番号.PDF", "7.csv"]);
        // GURO giữ nguyên: mọi tệp đơn
        assert_eq!(tep_gui_check(&tm, "7", true), tep_dong_goi(&tm));
        let tk = |a: &str, b: &str| {
            let t = |q: &str| TamSo { quyet: q.into(), ..Default::default() };
            crate::tham_khao::ghi(&tm, &ThamKhao { tam: vec![t(a), t(b)], ..Default::default() }).unwrap();
        };
        tk(REPEAT, MOI);
        assert_eq!(ten(tep_gui_check(&tm, "7", false)), ["7-rp.csv", "7-s.dxf", "7-番号.PDF", "7.csv", "7.pdf"]);
        tk(REPEAT, REPEAT);
        assert_eq!(ten(tep_gui_check(&tm, "7", false)), ["7-rp.csv", "7-番号.PDF", "7.pdf"]);
        // zip đúng các tệp đưa vào; không có tệp nào thì báo lỗi
        let zip = dong_goi_tep(&tm, "7", &tep_gui_check(&tm, "7", false)).unwrap();
        assert_eq!(zip::ZipArchive::new(fs::File::open(zip).unwrap()).unwrap().len(), 3);
        assert!(dong_goi_tep(&tm, "7", &[]).is_err());
        fs::remove_dir_all(&tm).unwrap();
    }

    #[test]
    fn ghep_bo_dong_rong_giu_sua_tay() {
        let mut ct = ChiTiet::default();
        ct.hoi_dap.push(HoiDap { ma: "Q1".into(), tam: "A".into(), cau_hoi: "Lỗ M5? ".into(), tra_loi: "Taro M5".into(), ..Default::default() });
        ct.hoi_dap.push(HoiDap { ma: "Q2".into(), cau_hoi: "chưa".into(), ..Default::default() });
        let mut t = TamAi::default();
        t.ten = "Tấm 1".into();
        t.khong_chac.extend(["T".to_string(), "M".to_string()]);
        ct.tam.push(t);
        ct.nghi_van.push(VanDe { tam: "Tấm 1".into(), noi_dung: "Hỏi bán kính".into(), ..Default::default() });
        let chu = ghep(MAU_MAC_DINH, "130819", "Opus 5.5(high)", false, Some(&ct));
        assert_eq!(
            chu,
            "[AI-Opus 5.5(high)]\nĐơn 130819 đã triển khai xong, nhờ anh check.\nVẽ DXF trải phẳng + gom 130819-s.dxf.\nNhờ check kỹ: Tấm 1 (M, T)\nĐã xác nhận:\nQ1 (A). Lỗ M5? → Taro M5\nCần hỏi khách:\n- Tấm 1: Hỏi bán kính"
        );
        // không nhãn AI, không câu hỏi → bỏ dòng {nhan_ai}, {hoi_dap}, {can_check}
        let rong = ghep(MAU_MAC_DINH, "1", "", true, None);
        assert_eq!(rong, "Đơn 1 đã triển khai xong, nhờ anh check.\nVẽ DXF trải phẳng + gom 1-s.dxf (người đã sửa tay -s.dxf).");
    }

    #[test]
    fn hoi_dap_khu_hoi() {
        let h = HoiDap { ma: "Q1".into(), tam: "A".into(), cau_hoi: "c".into(), de_xuat: "d".into(), tra_loi: "t".into() };
        assert_eq!(HoiDap::from_map(h.to_json().as_object().unwrap()), h);
    }
}
