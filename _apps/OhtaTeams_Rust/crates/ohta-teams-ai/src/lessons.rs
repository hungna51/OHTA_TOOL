use crate::ai_schema::{
    body_claude, json_str_or_scalar, khoi, kieu, lua_chon, mang, obj, parse_claude_envelope,
    TokenUsage,
};
use crate::corner_cutout::{doc_goc, doc_khoet};
use crate::plate_spec::{ChiTiet, TamAi, O_CHU, O_TD};
use crate::qc_rules::{ten_tam, TT_CHUA_XONG};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};

pub const LOI_DAN_BAI_HOC: &str = "\
Ban la ky su truong xuong gia cong kim loai tam (Nhat Ban).
Khi nguoi thiet ke sua ket qua AI hoac chon phuong an cho nghi van, hay rut ra bai hoc ngan gon, co gia tri ap dung cho cac don sau:
- Chi rut bai hoc khi that su co quy tac chung hoac quy tac rieng theo cong ty (khong rut cho loi go phim ngau nhien hoac so do chi dung 1 lan).
- Phan loai:
  + loai='chung': quy tac ap dung nhieu khach hang -> ghi vao tep 'quy_chuan.md' (tieu chuan / trien khai / QC) hoac 'quy_chuan_doc.md' (doc ban ve).
  + loai='rieng': quy tac rieng cua cong ty nay -> ghi vao tep 'cty/<cong_ty>.md'.
- Moi bai hoc 1-2 cau ngan gon, ro dieu kien -> hanh dong.
- Khong trung voi danh sach bai hoc da co.";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeXuatBaiHoc {
    #[serde(default)]
    pub loai: String,
    #[serde(default)]
    pub tep: String,
    #[serde(default)]
    pub muc: String,
    #[serde(default)]
    pub noi_dung: String,
    #[serde(default)]
    pub ly_do: String,
    #[serde(default)]
    pub trang_thai: String,
    #[serde(default)]
    pub nguon: String,
}

impl DeXuatBaiHoc {
    pub fn to_json(&self) -> Value {
        serde_json::json!({
            "loai": self.loai,
            "tep": self.tep,
            "muc": self.muc,
            "noi_dung": self.noi_dung,
            "ly_do": self.ly_do,
            "trang_thai": self.trang_thai,
            "nguon": self.nguon,
        })
    }

    pub fn from_map(m: &Map<String, Value>) -> Self {
        Self {
            loai: json_str_or_scalar(m.get("loai")),
            tep: json_str_or_scalar(m.get("tep")),
            muc: json_str_or_scalar(m.get("muc")),
            noi_dung: json_str_or_scalar(m.get("noi_dung")),
            ly_do: json_str_or_scalar(m.get("ly_do")),
            trang_thai: json_str_or_scalar(m.get("trang_thai")),
            nguon: json_str_or_scalar(m.get("nguon")),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChoSua {
    pub bango: String,
    pub muc: String,
    pub truoc: String,
    pub sau: String,
}

fn dong_tam(t: &TamAi) -> Vec<(&'static str, String)> {
    let mut cols = Vec::new();
    for o in O_CHU.iter().chain(O_TD.iter()) {
        cols.push((*o, t.lay(o).to_string()));
    }
    cols.push(("goc", t.goc.clone()));
    cols.push(("khoet", t.khoet.clone()));
    cols.push(("lo_json", t.lo_json.clone()));
    cols.push(("canh_json", t.canh_json.clone()));
    cols
}

/// So sánh `ChiTiet` trước và sau khi người dùng sửa để tìm các điểm khác biệt.
pub fn cac_cho_sua(truoc: &ChiTiet, sau: &ChiTiet) -> Vec<ChoSua> {
    let mut kq = Vec::new();
    let map_truoc: HashMap<String, &TamAi> = truoc
        .tam
        .iter()
        .map(|t| (ten_tam(t), t))
        .collect();

    for t_sau in &sau.tam {
        let ten = ten_tam(t_sau);
        let Some(t_truoc) = map_truoc.get(&ten) else {
            kq.push(ChoSua {
                bango: ten,
                muc: "them_tam".into(),
                truoc: String::new(),
                sau: format!("M={} t={} n={}", t_sau.m, t_sau.t, t_sau.q),
            });
            continue;
        };
        let a = dong_tam(t_truoc);
        let b = dong_tam(t_sau);
        for ((k, va), (_, vb)) in a.into_iter().zip(b.into_iter()) {
            if va != vb {
                kq.push(ChoSua {
                    bango: ten.clone(),
                    muc: k.to_string(),
                    truoc: va,
                    sau: vb,
                });
            }
        }
    }

    let nv_truoc: HashMap<String, String> = truoc
        .nghi_van
        .iter()
        .map(|v| (format!("{}::{}", v.tam, v.noi_dung), format!("{}:{}", v.trang_thai, v.tra_loi)))
        .collect();
    for v in &sau.nghi_van {
        let key = format!("{}::{}", v.tam, v.noi_dung);
        let val = format!("{}:{}", v.trang_thai, v.tra_loi);
        if nv_truoc.get(&key).map(|s| s != &val).unwrap_or(true)
            && (!v.tra_loi.trim().is_empty() || v.trang_thai != TT_CHUA_XONG)
        {
            kq.push(ChoSua {
                bango: v.tam.clone(),
                muc: format!("nghi_van:{}", v.nhom),
                truoc: v.noi_dung.clone(),
                sau: format!("[{}] {}", v.trang_thai, v.tra_loi),
            });
        }
    }

    kq
}

/// Trích danh sách dòng bài học (`- ...`) từ file Markdown; nếu truyền `muc` thì lọc theo mục `## <muc>`.
pub fn cac_bai_hoc(noi_dung_md: &str, muc: Option<&str>) -> Vec<String> {
    let target = muc.map(|s| s.trim().to_ascii_lowercase());
    let mut in_target = target.is_none();
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    for raw in noi_dung_md.lines() {
        let line = raw.trim();
        if let Some(h) = line.strip_prefix("## ") {
            if let Some(ref t) = target {
                in_target = h.trim().to_ascii_lowercase() == *t;
            }
            continue;
        }
        if !in_target {
            continue;
        }
        if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            let clean = item.trim().to_string();
            if !clean.is_empty() && seen.insert(clean.to_ascii_lowercase()) {
                out.push(clean);
            }
        }
    }
    out
}

/// Chèn một bài học mới vào mục `## <muc>` của tài liệu Markdown (tránh trùng lặp).
pub fn ap_dung_bai_hoc(md_hien_tai: &str, muc: &str, noi_dung: &str) -> String {
    let muc_clean = if muc.trim().is_empty() {
        "Lưu ý rút từ đơn".to_string()
    } else {
        muc.trim().to_string()
    };
    let item = noi_dung.trim().trim_start_matches('-').trim();
    if item.is_empty() {
        return md_hien_tai.to_string();
    }

    let existing: HashSet<String> = cac_bai_hoc(md_hien_tai, None)
        .into_iter()
        .map(|s| s.to_ascii_lowercase())
        .collect();
    if existing.contains(&item.to_ascii_lowercase()) {
        return md_hien_tai.to_string();
    }

    let bullet = format!("- {item}");
    let heading_target = format!("## {muc_clean}");
    let mut lines: Vec<String> = if md_hien_tai.trim().is_empty() {
        Vec::new()
    } else {
        md_hien_tai.lines().map(|l| l.to_string()).collect()
    };

    if let Some(idx) = lines
        .iter()
        .position(|l| l.trim().eq_ignore_ascii_case(&heading_target))
    {
        let mut insert_at = idx + 1;
        while insert_at < lines.len() && !lines[insert_at].trim_start().starts_with("## ") {
            insert_at += 1;
        }
        while insert_at > idx + 1 && lines[insert_at - 1].trim().is_empty() {
            insert_at -= 1;
        }
        lines.insert(insert_at, bullet);
        return lines.join("\n") + "\n";
    }

    if !lines.is_empty() && !lines.last().unwrap().trim().is_empty() {
        lines.push(String::new());
    }
    lines.push(heading_target);
    lines.push(bullet);
    lines.join("\n") + "\n"
}

pub fn dau_vao_bai_hoc(
    ten_don: &str,
    chi_tiet_sau: &ChiTiet,
    cho_sua: &[ChoSua],
    bai_hoc_da_co: &[String],
    cong_ty: &str,
) -> String {
    let mut s = format!("Don hang: {ten_don}\nCong ty: {cong_ty}\n\n## Cac cho nguoi dung da sua / xac nhan\n");
    if cho_sua.is_empty() {
        s.push_str("(Khong co)\n");
    } else {
        for c in cho_sua {
            s.push_str(&format!("- [{}] {}: '{}' -> '{}'\n", c.bango, c.muc, c.truoc, c.sau));
        }
    }

    let mut gk_notes = Vec::new();
    for t in &chi_tiet_sau.tam {
        let ten = ten_tam(t);
        if !t.goc.trim().is_empty() {
            let n = doc_goc(&t.goc).map(|v| v.len()).unwrap_or(0);
            gk_notes.push(format!("[{ten}] goc: {} ({n} muc)", t.goc));
        }
        if !t.khoet.trim().is_empty() {
            let n = doc_khoet(&t.khoet).map(|v| v.len()).unwrap_or(0);
            gk_notes.push(format!("[{ten}] khoet: {} ({n} muc)", t.khoet));
        }
    }
    if !gk_notes.is_empty() {
        s.push_str("\n## Ghi chu goc vat / khoet tren don\n");
        for n in gk_notes {
            s.push_str(&format!("- {n}\n"));
        }
    }
    if !bai_hoc_da_co.is_empty() {
        s.push_str("\n## Bai hoc da co (khong lap lai)\n");
        for b in bai_hoc_da_co.iter().take(60) {
            s.push_str(&format!("- {b}\n"));
        }
    }
    s
}

pub fn schema_bai_hoc() -> Value {
    obj(&[
        (
            "bai_hoc",
            mang(obj(&[
                ("loai", lua_chon(&["chung", "rieng"])),
                ("tep", kieu("string")),
                ("muc", kieu("string")),
                ("noi_dung", kieu("string")),
                ("ly_do", kieu("string")),
            ])),
        ),
        ("ghi_chu", kieu("string")),
    ])
}

pub fn body_bai_hoc(dau_vao: &str, model: &str, quy_chuan: Option<&str>) -> String {
    let mut sys = vec![(LOI_DAN_BAI_HOC, true)];
    if let Some(qc) = quy_chuan.filter(|q| !q.trim().is_empty()) {
        sys.push((qc, true));
    }
    body_claude(model, 4096, sys, vec![khoi(dau_vao, false)], schema_bai_hoc())
}

pub fn doc_phan_hoi_bai_hoc(phan_hoi_json: &str) -> (Result<Vec<DeXuatBaiHoc>, String>, TokenUsage) {
    let (parsed, usage) = parse_claude_envelope(phan_hoi_json);
    let root = match parsed {
        Ok(v) => v,
        Err(e) => return (Err(e), usage),
    };
    let mut out = Vec::new();
    if let Some(arr) = root.get("bai_hoc").and_then(|v| v.as_array()) {
        for item in arr {
            if let Some(m) = item.as_object() {
                let mut bh = DeXuatBaiHoc::from_map(m);
                if bh.noi_dung.trim().is_empty() {
                    continue;
                }
                if bh.nguon.is_empty() {
                    bh.nguon = "ai".into();
                }
                if bh.tep.is_empty() {
                    bh.tep = if bh.loai == "rieng" {
                        "cty/mac_dinh.md".into()
                    } else {
                        "quy_chuan.md".into()
                    };
                }
                out.push(bh);
            }
        }
    }
    (Ok(out), usage)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tim_cho_sua_va_ap_dung_bai_hoc() {
        let mut t1 = TamAi::default();
        t1.ten = "01".into();
        t1.m = "SUS304".into();
        let mut t2 = t1.clone();
        t2.m = "SS400".into();

        let mut ct1 = ChiTiet::default();
        ct1.tam.push(t1);
        let mut ct2 = ChiTiet::default();
        ct2.tam.push(t2);

        let diff = cac_cho_sua(&ct1, &ct2);
        assert!(diff.iter().any(|c| c.bango == "01" && c.muc == "M"));

        let md = "# Quy chuẩn\n\n## Đọc bản vẽ\n- Kiểm tra dấu # trước số lỗ\n";
        let md2 = ap_dung_bai_hoc(md, "Đọc bản vẽ", "Kiểm tra dấu # trước số lỗ");
        assert_eq!(cac_bai_hoc(&md2, Some("Đọc bản vẽ")).len(), 1);
        let md3 = ap_dung_bai_hoc(&md2, "Đọc bản vẽ", "Bản vẽ có chữ 曲げ bên cạnh là có uốn.");
        assert_eq!(cac_bai_hoc(&md3, Some("Đọc bản vẽ")).len(), 2);
    }
}
