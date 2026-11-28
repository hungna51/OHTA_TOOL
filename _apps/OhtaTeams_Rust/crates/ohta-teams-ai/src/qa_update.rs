use crate::ai_schema::{
    body_claude, khoi, kieu, mang, obj, parse_claude_envelope, TokenUsage,
};
use crate::plate_spec::{ChiTiet, TamAi};
use crate::qc_rules::{ten_tam, VanDe, TT_CHUA_XONG, TT_XONG};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;

pub const LOI_DAN_CAP_NHAT: &str = "\
Ban la ky su cap nhat thong so gia cong kim loai tam theo cau tra loi moi cua nguoi dung / khach hang.
Dua vao danh sach nghi van da duoc tra loi va thong so hien tai cua cac tam:
1. Cap nhat cac truong dung cho tam co thay doi (M, T, Q, Z, mat, kich_thuoc, td_x, td_y, ghi_chu_vi).
2. Chi sua nhung tam va truong lien quan truc tiep den cau tra loi. Khong xoa cac thong so dung da co.
3. Ghi chu ly do ngan gon trong truong tom_tat.";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TamCapNhat {
    pub bango: String,
    #[serde(default)]
    pub m: Option<String>,
    #[serde(default)]
    pub t: Option<String>,
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub z: Option<String>,
    #[serde(default)]
    pub mat: Option<String>,
    #[serde(default)]
    pub kich_thuoc: Option<String>,
    #[serde(default)]
    pub td_x: Option<String>,
    #[serde(default)]
    pub td_y: Option<String>,
    #[serde(default)]
    pub ghi_chu_them: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KetQuaCapNhat {
    pub cap_nhat: Vec<TamCapNhat>,
    pub tom_tat: String,
}

/// Lấy danh sách nghi vấn đã có câu trả lời hoặc đã đánh dấu xong từ UI.
pub fn cau_da_tra_loi(ct: &ChiTiet) -> Vec<VanDe> {
    ct.nghi_van
        .iter()
        .filter(|v| !v.tra_loi.trim().is_empty() || v.trang_thai == TT_XONG)
        .cloned()
        .collect()
}

pub fn dau_vao_cap_nhat(
    ct: &ChiTiet,
    da_tra_loi: &[VanDe],
    ten_don: &str,
    cong_ty: &str,
) -> String {
    let mut s = format!("Don: {ten_don} ({cong_ty})\n\n## Cac nghi van da duoc tra loi\n");
    for (i, v) in da_tra_loi.iter().enumerate() {
        s.push_str(&format!(
            "{}. [{}] ({}) {} -> Tra loi: '{}' [{}]\n",
            i + 1,
            v.tam,
            v.nhom,
            v.noi_dung,
            v.tra_loi,
            v.trang_thai
        ));
    }
    s.push_str("\n## Danh sach tam hien tai\n");
    for t in &ct.tam {
        let ten = ten_tam(t);
        s.push_str(&format!(
            "- {ten}: M={} T={} Q={} Z={} mat={} kt={} td_x={} td_y={} ghi_chu={}\n",
            t.m, t.t, t.q, t.z, t.mat, t.kich_thuoc, t.td_x, t.td_y, t.ghi_chu_vi
        ));
    }
    s
}

pub fn schema_cap_nhat() -> Value {
    obj(&[
        (
            "cap_nhat",
            mang(obj(&[
                ("bango", kieu("string")),
                ("m", kieu("string")),
                ("t", kieu("string")),
                ("q", kieu("string")),
                ("z", kieu("string")),
                ("mat", kieu("string")),
                ("kich_thuoc", kieu("string")),
                ("td_x", kieu("string")),
                ("td_y", kieu("string")),
                ("ghi_chu_them", kieu("string")),
            ])),
        ),
        ("tom_tat", kieu("string")),
    ])
}

pub fn body_cap_nhat(dau_vao: &str, model: &str, quy_chuan: Option<&str>) -> String {
    let mut sys = vec![(LOI_DAN_CAP_NHAT, true)];
    if let Some(qc) = quy_chuan.filter(|q| !q.trim().is_empty()) {
        sys.push((qc, true));
    }
    body_claude(model, 4096, sys, vec![khoi(dau_vao, false)], schema_cap_nhat())
}

pub fn doc_phan_hoi_cap_nhat(phan_hoi_json: &str) -> (Result<KetQuaCapNhat, String>, TokenUsage) {
    let (parsed, usage) = parse_claude_envelope(phan_hoi_json);
    let root = match parsed {
        Ok(v) => v,
        Err(e) => return (Err(e), usage),
    };
    let tom_tat = root
        .get("tom_tat")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut cap_nhat = Vec::new();
    if let Some(arr) = root.get("cap_nhat").and_then(|v| v.as_array()) {
        for item in arr {
            if let Ok(t) = serde_json::from_value::<TamCapNhat>(item.clone()) {
                if !t.bango.trim().is_empty() {
                    cap_nhat.push(t);
                }
            }
        }
    }
    (Ok(KetQuaCapNhat { cap_nhat, tom_tat }), usage)
}

/// Áp dụng kết quả cập nhật vào `ChiTiet`, đồng thời đánh dấu nghi vấn đã trả lời là `xong`.
pub fn ap_dung_cap_nhat(ct: &mut ChiTiet, kq: &KetQuaCapNhat) -> usize {
    let mut by_bango: HashMap<String, &TamCapNhat> = HashMap::new();
    for item in &kq.cap_nhat {
        by_bango.insert(item.bango.trim().to_ascii_lowercase(), item);
    }
    let mut changed = 0usize;
    let mut updated_bangos: Vec<String> = Vec::new();
    for t in &mut ct.tam {
        let ten = ten_tam(t).to_ascii_lowercase();
        let sbv = t.so_ban_ve.trim().to_ascii_lowercase();
        let hit = by_bango.get(&ten).or_else(|| by_bango.get(&sbv));
        if let Some(u) = hit {
            if apply_tam(t, u) {
                changed += 1;
                updated_bangos.push(ten);
            }
        }
    }
    for v in &mut ct.nghi_van {
        if !v.tra_loi.trim().is_empty() && v.trang_thai == TT_CHUA_XONG {
            if updated_bangos
                .iter()
                .any(|b| b == &v.tam.trim().to_ascii_lowercase())
                || !kq.tom_tat.trim().is_empty()
            {
                v.trang_thai = TT_XONG.to_string();
            }
        }
    }
    let _ = json!({});
    changed
}

fn apply_field(target: &mut String, val: Option<&String>, col: &str, da_sua: &mut std::collections::HashSet<String>) -> bool {
    let Some(v) = val else { return false };
    let trim = v.trim();
    if trim.is_empty() || trim == *target {
        return false;
    }
    *target = trim.to_string();
    da_sua.insert(col.to_string());
    true
}

fn apply_tam(t: &mut TamAi, u: &TamCapNhat) -> bool {
    let mut c = false;
    c |= apply_field(&mut t.m, u.m.as_ref(), "M", &mut t.da_sua);
    c |= apply_field(&mut t.t, u.t.as_ref(), "T", &mut t.da_sua);
    c |= apply_field(&mut t.q, u.q.as_ref(), "Q", &mut t.da_sua);
    c |= apply_field(&mut t.z, u.z.as_ref(), "Z", &mut t.da_sua);
    c |= apply_field(&mut t.mat, u.mat.as_ref(), "mat", &mut t.da_sua);
    c |= apply_field(&mut t.kich_thuoc, u.kich_thuoc.as_ref(), "kich_thuoc", &mut t.da_sua);
    c |= apply_field(&mut t.td_x, u.td_x.as_ref(), "td_x", &mut t.da_sua);
    c |= apply_field(&mut t.td_y, u.td_y.as_ref(), "td_y", &mut t.da_sua);
    if let Some(ref gc) = u.ghi_chu_them {
        let trim = gc.trim();
        if !trim.is_empty() && !t.ghi_chu_vi.contains(trim) {
            if !t.ghi_chu_vi.is_empty() {
                t.ghi_chu_vi.push_str("; ");
            }
            t.ghi_chu_vi.push_str(trim);
            t.da_sua.insert("ghi_chu_vi".into());
            c = true;
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cap_nhat_tu_cau_tra_loi_hanh_dong_chuan() {
        let mut ct = ChiTiet::default();
        let mut t = TamAi::default();
        t.ten = "01".into();
        t.m = "SS400".into();
        ct.tam.push(t);
        ct.nghi_van.push(VanDe {
            tam: "01".into(),
            noi_dung: "Vật liệu SS400 hay SPHC?".into(),
            tra_loi: "Đổi sang SPHC t=3.2".into(),
            ..Default::default()
        });

        let ans = cau_da_tra_loi(&ct);
        assert_eq!(ans.len(), 1);
        let kq = KetQuaCapNhat {
            cap_nhat: vec![TamCapNhat {
                bango: "01".into(),
                m: Some("SPHC".into()),
                t: Some("3.2".into()),
                ..Default::default()
            }],
            tom_tat: "Đổi sang SPHC 3.2".into(),
        };
        let n = ap_dung_cap_nhat(&mut ct, &kq);
        assert_eq!(n, 1);
        assert_eq!(ct.tam[0].m, "SPHC");
        assert_eq!(ct.tam[0].t, "3.2");
        assert_eq!(ct.nghi_van[0].trang_thai, TT_XONG);
    }
}
