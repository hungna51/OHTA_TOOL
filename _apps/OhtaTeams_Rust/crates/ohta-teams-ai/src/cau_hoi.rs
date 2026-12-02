use crate::ai_schema::json_str_or_scalar;
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CauHoi {
    pub q: String,
    pub de_xuat: String,
    pub anh: String,
    pub tra_loi: String,
    pub ngay: String,
}

pub fn doc(tm: &Path) -> Result<Vec<CauHoi>, String> {
    let f = tm.join("ai").join("hoi_dap.json");
    if !f.is_file() {
        return Ok(Vec::new());
    }
    let chu = std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
    parse(&chu).map_err(|e| format!("{}: {e}", f.display()))
}

pub fn parse(chu: &str) -> Result<Vec<CauHoi>, String> {
    let v: Value = serde_json::from_str(chu.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let ds = v.as_array().or_else(|| v.get("hoi_dap").and_then(Value::as_array)).ok_or("cần mảng các mục {q, de_xuat, anh, tra_loi, ngay}")?;
    Ok(ds
        .iter()
        .filter_map(Value::as_object)
        .map(|o| CauHoi {
            q: json_str_or_scalar(o.get("q")),
            de_xuat: json_str_or_scalar(o.get("de_xuat")),
            anh: json_str_or_scalar(o.get("anh")),
            tra_loi: json_str_or_scalar(o.get("tra_loi")),
            ngay: json_str_or_scalar(o.get("ngay")),
        })
        .collect())
}

pub fn chua_tra_loi(ds: &[CauHoi]) -> Vec<(usize, &CauHoi)> {
    ds.iter().enumerate().filter(|(_, c)| c.tra_loi.trim().is_empty() && !c.q.trim().is_empty()).collect()
}

pub fn tin(c: &CauHoi, so: usize, tong: usize, nhan_ai: &str) -> String {
    let mut s = String::new();
    if !nhan_ai.is_empty() {
        s.push_str(nhan_ai);
        s.push('\n');
    }
    s.push_str(&format!("Câu hỏi {so}/{tong}: {}", c.q.trim()));
    if !c.de_xuat.trim().is_empty() {
        s.push_str(&format!("\nĐề xuất: {}", c.de_xuat.trim()));
    }
    if !c.anh.trim().is_empty() {
        s.push_str(&format!("\n(Ảnh: {})", c.anh.trim()));
    }
    s
}

pub fn doc_anh(tm: &Path, c: &CauHoi) -> Result<Option<Vec<u8>>, String> {
    let ten = c.anh.trim();
    if ten.is_empty() {
        return Ok(None);
    }
    if Path::new(ten).file_name().map(PathBuf::from) != Some(PathBuf::from(ten)) {
        return Err(format!(r#"anh "{ten}": chỉ ghi tên tệp trong ai\, không kèm đường dẫn."#));
    }
    let p = tm.join("ai").join(ten);
    std::fs::read(&p).map(Some).map_err(|e| format!("Không đọc được ảnh {}: {e}", p.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAU: &str = "\u{feff}[{\"q\":\"Lỗ M5?\",\"de_xuat\":\"Taro\",\"anh\":\"hoi_Q1.png\",\"tra_loi\":\"\",\"ngay\":\"\"},\
        {\"q\":\"Dày?\",\"anh\":\"\",\"tra_loi\":\"2.3\"},{\"q\":\"Số lượng?\",\"tra_loi\":\"\"}]";

    #[test]
    fn doc_va_loc_cau_chua_tra_loi() {
        let ds = parse(MAU).unwrap();
        assert_eq!(ds.len(), 3);
        assert_eq!(ds[0].anh, "hoi_Q1.png");
        let cho: Vec<usize> = chua_tra_loi(&ds).iter().map(|(i, _)| *i).collect();
        assert_eq!(cho, [0, 2]);
        assert!(parse("{\"x\":1}").is_err());
        assert_eq!(parse("{\"hoi_dap\":[{\"q\":\"a\"}]}").unwrap().len(), 1);
    }

    #[test]
    fn ghep_tin_co_va_khong_anh() {
        let ds = parse(MAU).unwrap();
        assert_eq!(tin(&ds[0], 1, 3, "[AI-x]"), "[AI-x]\nCâu hỏi 1/3: Lỗ M5?\nĐề xuất: Taro\n(Ảnh: hoi_Q1.png)");
        assert_eq!(tin(&ds[2], 3, 3, ""), "Câu hỏi 3/3: Số lượng?");
    }

    #[test]
    fn doc_anh_giu_tep_va_chan_duong_dan() {
        let tm = std::env::temp_dir().join(format!("ohta_cau_hoi_{}", std::process::id()));
        std::fs::create_dir_all(tm.join("ai")).unwrap();
        std::fs::write(tm.join("ai").join("hoi_Q1.png"), [1u8, 2]).unwrap();
        let ds = parse(MAU).unwrap();
        assert_eq!(doc_anh(&tm, &ds[0]).unwrap(), Some(vec![1, 2]));
        assert!(tm.join("ai").join("hoi_Q1.png").is_file());
        assert_eq!(doc_anh(&tm, &ds[2]).unwrap(), None);
        let xau = CauHoi { anh: r"..\x.png".into(), ..Default::default() };
        assert!(doc_anh(&tm, &xau).is_err());
        let thieu = CauHoi { anh: "khong_co.png".into(), ..Default::default() };
        assert!(doc_anh(&tm, &thieu).is_err());
        std::fs::write(tm.join("ai").join("hoi_dap.json"), MAU).unwrap();
        assert_eq!(doc(&tm).unwrap().len(), 3);
        let _ = std::fs::remove_dir_all(&tm);
    }
}
