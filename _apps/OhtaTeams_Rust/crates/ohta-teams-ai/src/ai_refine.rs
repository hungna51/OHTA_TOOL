use crate::ai_schema::{
    anh_khoi, body_claude, kieu, khoi, mang, obj, parse_claude_envelope, TokenUsage,
};
use crate::unfold::kiem_import_va_tu_cam_python;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const API_NEN_VE: &str = "\
Thu vien ve_dxf dung trong <bango>.py:
- Moi file tam PHAI co ham `def ve(msp, cfg):` (khong tu tao Document ezdxf moi; dung `msp` truyen vao).
- Thu vien duoc phep import: `from thu_vien.khung import ve_chu_nhat, ve_duong_cat, lo_tron, lo_bau_duc, lo_vuong, goc_vat, khoet, ranh_uon, ghi_ten, ghi_chu, ...` va `from thu_vien.co_ban import *`, `import math`.
- Layer quy chuan:
  + `0` / `OUTLINE`: duong cat ngoai (kin, khong ho gap).
  + `HOLE`: cac lo cat.
  + `BEND`: duong net dut gap/uon (tuy chon, chi ghi o lop phu hop).
  + `TEXT` / `FNAME`: chu khac / thong tin tam.
- Moi kich thuoc theo mm, goc (0, 0) thuong o goc duoi-trai phoi khai trien (`L x W`).
- Tuyet doi khong mo mang, subprocess, ghi xoa file ngoai thu muc, eval/exec.";

pub const LOI_DAN_TINH_CHINH: &str = "\
Ban la ky su CAD tu dong hoa (ezdxf / Python) chuyen chinh sua ban ve khai trien kim loai tam.
Nguoi dung se cung cap:
- Ma Python `<bango>.py` hien tai (chua `def ve(msp, cfg):`)
- Thong so tam + anh ban ve goc + anh DXF da render hien tai
- Yeu cau tinh chinh cu the cua nguoi dung

Hay tra ve JSON gom:
- `ma_moi`: toan bo ma Python hoan chinh sau khi sua (phai giu nguyen `def ve(msp, cfg):`, chi dung `thu_vien.*` va `math`)
- `giai_thich`: giai thich ngan gon nhung gi da sua (tieng Viet)
- `can_chot_lai`: neu yeu cau vuot qua ve hinh don thuan (doi S, doi W, doi do day/vat lieu...) thi ghi `true`
- `nghi_van`: danh sach dieu can luu y cho nguoi dung kiem tra lai";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KetQuaTinhChinh {
    pub ma_moi: String,
    pub giai_thich: String,
    pub can_chot_lai: bool,
    pub nghi_van: Vec<String>,
}

/// Kiểm tra mã `<bango>.py` của một tấm trước khi lưu và chạy vẽ DXF.
pub fn kiem_ma_tam(ma: &str) -> Result<(), String> {
    kiem_import_va_tu_cam_python(ma, "tinh_chinh")?;
    if !ma.contains("def ve(") {
        return Err("Mã Python của tấm phải có hàm `def ve(msp, cfg):`".to_string());
    }
    Ok(())
}

pub fn dau_vao_tinh_chinh(
    bango: &str,
    yeu_cau: &str,
    ma_hien_tai: &str,
    tom_tat_tam: &str,
    huong_dan_thu_vien: Option<&str>,
) -> String {
    let mut s = format!("Tam: {bango}\nYeu cau nguoi dung:\n{yeu_cau}\n\n");
    if !tom_tat_tam.trim().is_empty() {
        s.push_str(&format!("## Thong so tam\n{tom_tat_tam}\n\n"));
    }
    s.push_str("## Ma Python hien tai\n```python\n");
    s.push_str(ma_hien_tai);
    s.push_str("\n```\n\n");
    s.push_str(API_NEN_VE);
    if let Some(hd) = huong_dan_thu_vien.filter(|h| !h.trim().is_empty()) {
        s.push_str("\n\n## Chi tiet thu_vien\n");
        s.push_str(hd);
    }
    s
}

pub fn schema_tinh_chinh() -> Value {
    obj(&[
        ("ma_moi", kieu("string")),
        ("giai_thich", kieu("string")),
        ("can_chot_lai", kieu("boolean")),
        ("nghi_van", mang(kieu("string"))),
    ])
}

pub fn body_tinh_chinh(
    dau_vao: &str,
    anh_goc_b64: Option<&str>,
    anh_dxf_b64: Option<&str>,
    model: &str,
    quy_chuan: Option<&str>,
) -> String {
    let mut sys = vec![(LOI_DAN_TINH_CHINH, true)];
    if let Some(qc) = quy_chuan.filter(|q| !q.trim().is_empty()) {
        sys.push((qc, true));
    }
    let mut user_blocks = Vec::new();
    if let Some(b64) = anh_goc_b64.filter(|s| !s.is_empty()) {
        user_blocks.push(khoi("Anh ban ve goc:", false));
        user_blocks.push(anh_khoi(b64));
    }
    if let Some(b64) = anh_dxf_b64.filter(|s| !s.is_empty()) {
        user_blocks.push(khoi("Anh DXF da render hien tai:", false));
        user_blocks.push(anh_khoi(b64));
    }
    user_blocks.push(khoi(dau_vao, false));
    body_claude(model, 8192, sys, user_blocks, schema_tinh_chinh())
}

pub fn doc_phan_hoi_tinh_chinh(phan_hoi_json: &str) -> (Result<KetQuaTinhChinh, String>, TokenUsage) {
    let (parsed, usage) = parse_claude_envelope(phan_hoi_json);
    let root = match parsed {
        Ok(v) => v,
        Err(e) => return (Err(e), usage),
    };
    let ma_moi = root
        .get("ma_moi")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if ma_moi.trim().is_empty() {
        return (Err("AI không trả về mã Python `ma_moi`".into()), usage);
    }
    if let Err(e) = kiem_ma_tam(&ma_moi) {
        return (Err(e), usage);
    }
    let giai_thich = root
        .get("giai_thich")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let can_chot_lai = root
        .get("can_chot_lai")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let nghi_van = root
        .get("nghi_van")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();

    (
        Ok(KetQuaTinhChinh {
            ma_moi,
            giai_thich,
            can_chot_lai,
            nghi_van,
        }),
        usage,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kiem_tra_ma_tam_hop_le_va_tu_cam() {
        let ok_code = "import math\nfrom moi_truong import nen\ndef ve(msp, cfg):\n    nen.vien([(0,0),(100,0),(100,50),(0,50)])\n";
        assert!(kiem_ma_tam(ok_code).is_ok());

        let bad_missing_fn = "from moi_truong import nen\nx = 1\n";
        assert!(kiem_ma_tam(bad_missing_fn).is_err());

        let bad_import = "import os\ndef ve(msp, cfg):\n    pass\n";
        assert!(kiem_ma_tam(bad_import).is_err());
    }
}
