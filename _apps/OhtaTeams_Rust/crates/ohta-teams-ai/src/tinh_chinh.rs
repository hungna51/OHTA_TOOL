//! Port 1:1 `06_Teams/plugin/TeamsTool.Plugin/Core/TinhChinh.cs` (PhongTinhChinh): AI đối chiếu Ảnh 1 (bản vẽ gốc) với
//! Ảnh 2 (hình phần mềm vừa vẽ) và tinh chỉnh file code Python riêng của tấm (`<bango>.py`, hàm `def ve_tam(nen):`).

use crate::ai_schema::{anh_khoi, body_claude, khoi, kieu, obj, parse_claude_envelope, TokenUsage};
use crate::plate_spec::TamAi;
use regex::Regex;
use serde_json::Value;

pub const MAX_TOKENS: u32 = 16000;

pub const LOI_DAN: &str = r#"Bạn là kỹ sư triển khai kim loại tấm của OHTA. Đầu vào gồm:
- Ảnh 1: ảnh bản vẽ gốc của khách.
- Ảnh 2: ảnh hình phần mềm vừa vẽ từ file Python riêng của tấm (<bango>.py).
- Mã Python hiện tại của tấm (<bango>.py) và yêu cầu chỉnh sửa của người dùng (nếu có).

Nhiệm vụ:
1. Đối chiếu thật kỹ Ảnh 1 và Ảnh 2: hình dáng viền ngoài, hướng/bán kính cung lồi lõm, góc vát/bo, số lượng/đường kính/vị trí lỗ, khoét trong, đường bẻ, đường tâm, dấu ケガキ, và kích thước dim.
2. Nếu có "YÊU CẦU NGƯỜI DÙNG", ưu tiên làm đúng tuyệt đối theo yêu cầu đó (kể cả khi ảnh gốc mờ hoặc khác).
3. Nếu Ảnh 2 đã khớp hoàn toàn với Ảnh 1 (và không có yêu cầu sửa gì thêm) → trả can_sua = false, tom_tat nêu ngắn gọn đã khớp, ma = "".
4. Nếu có điểm sai/thiếu/lệch hoặc người dùng yêu cầu sửa → trả can_sua = true, tom_tat 1-2 câu tiếng Việt nêu rõ đã sửa những gì, kich_thuoc "rộng x dài" mới (nếu đổi, không đổi thì để chuỗi hiện tại), và ma = TOÀN BỘ file Python hoàn chỉnh mới (có def ve_tam(nen):).
5. Quy tắc viết ma:
   - Chỉ được import math và moi_truong (vd: import moi_truong as mt). Tuyệt đối không dùng open, os, sys, subprocess, eval, exec...
   - Đặt gốc (0, 0) ở góc trái dưới khung bao viền cắt 0-KAKOU; mọi nét vẽ đi qua các hàm của nen (moi_truong.NenVe).
   - Viền cắt 0-KAKOU phải kín; giữ đầy đủ dim tổng và dim chi tiết đúng quy chuẩn. Nét nào AI vẫn tự suy mà chưa chắc có thể giữ mau=2 (vàng); nét đã sửa theo người dùng bỏ mau=2."#;

pub const API_NEN_VE: &str = r#"nen.dat_ti_le(w, h)                                  # đặt tỉ lệ dim theo cỡ tấm (mm)
nen.vien([(x, y), ...], mau=None)                    # viền cắt kín (0-KAKOU), không lặp đỉnh đầu
nen.chu_nhat(x0, y0, x1, y1, mau=None)               # viền chữ nhật (0-KAKOU)
nen.duong(a, b, mau=None)                            # cạnh viền rời LINE (0-KAKOU)
nen.cung(tam, r, goc_dau, goc_cuoi, dim=False, mau=None)  # cung ARC (0-KAKOU), độ ngược chiều kim đồng hồ
nen.lo_tron(x, y, d, mau=None)                       # lỗ tròn CIRCLE (0-KAKOU)
nen.duong_be(a, b, mau=None)                         # đường bẻ DASHED (0-KAKOU)
nen.slit(a, b, mau=None)                             # nét cắt slit (4-SHT)
nen.duong_tam(a, b)                                  # đường tâm CENTER (1-SUNPOU)
nen.dau_tam(x, y, nua_x, nua_y=None)                 # dấu tâm chữ thập (1-SUNPOU)
nen.ke_gaki(x, y, canh=0, goc=90, cao=0, bo_day=False, mau=None)  # dấu ケガキ (3-KEGAKI)
nen.duong_lop(lop, a, b, net=None, mau=None)         # vẽ đoạn thẳng trên layer chỉ định
nen.cung_lop(lop, tam, r, goc_dau, goc_cuoi, net=None, mau=None)
nen.tron_lop(lop, x, y, d, net=None, mau=None)
nen.leader(diem, noi_dung)                           # leader mũi tên + chữ trên gạch chân
nen.chu(x, y, noi_dung, cao=None, lop=mt.LOP_DIM)    # chữ TEXT
nen.dim_ngang(x0, x1, y, y_dim, lop=mt.LOP_DIM, chu="<>", y_a=None, y_b=None, vi_tri_chu=None)
nen.dim_doc(y0, y1, x, x_dim, lop=mt.LOP_DIM, vi_tri_chu=None, chu="<>", x_a=None, x_b=None)
nen.dim_xien(p1, p2, qua, lop=mt.LOP_DIM)
nen.dim_goc(dinh, p1, p2, qua, lop=mt.LOP_DIM)
nen.dim_r(tam, r, goc=45.0, le=None, lop=mt.LOP_DIM, chu="<>")
nen.dim_phi(x, y, d, goc=60.0, le=mt.LE_DIM, chu="<>", chu_ngang=False, lop=mt.LOP_DIM)"#;

pub fn schema() -> Value {
    obj(&[("can_sua", kieu("boolean")), ("tom_tat", kieu("string")), ("kich_thuoc", kieu("string")), ("ma", kieu("string"))])
}

pub fn dau_vao(t: Option<&TamAi>, bango: &str, ma_hien_tai: &str, yeu_cau_nguoi: &str) -> String {
    let mut sb = format!("Tấm: {bango}");
    if let Some(t) = t {
        if !t.kich_thuoc.trim().is_empty() {
            sb.push_str(&format!(" · kích thước: {}", t.kich_thuoc));
        }
        if !t.mo_ta.trim().is_empty() {
            sb.push_str(&format!("\nMô tả lần đọc trước: {}", t.mo_ta));
        }
        if !t.ghi_chu_nguoi.trim().is_empty() {
            sb.push_str(&format!("\nGhi chú người dùng đã nhập: {}", t.ghi_chu_nguoi));
        }
    }
    if !yeu_cau_nguoi.trim().is_empty() {
        sb.push_str(&format!("\n\nYÊU CẦU CHỈNH SỬA CỦA NGƯỜI DÙNG (ƯU TIÊN TUYỆT ĐỐI):\n{}", yeu_cau_nguoi.trim()));
    } else {
        sb.push_str("\n\nYÊU CẦU: Tự kiểm tra thật kỹ xem Ảnh 2 (hình phần mềm vẽ) có sai lệch, thiếu sót hoặc khác Ảnh 1 (bản vẽ gốc) ở đâu không; nếu có hãy sửa lại mã Python cho chuẩn xác.");
    }
    sb.push_str(&format!("\n\nAPI NenVe (moi_truong.py):\n{API_NEN_VE}"));
    sb.push_str(&format!("\n\nMÃ PYTHON HIỆN TẠI ({bango}.py):\n```python\n{ma_hien_tai}\n```"));
    sb
}

pub fn body(model: &str, quy_chuan_ve: Option<&str>, anh_goc_b64: &str, anh_ve_b64: &str, dau_vao: &str) -> String {
    let mut sys = vec![(LOI_DAN, false)];
    if let Some(qc) = quy_chuan_ve.filter(|q| !q.trim().is_empty()) {
        sys.push((qc, true));
    }
    body_claude(
        model,
        MAX_TOKENS,
        sys,
        vec![
            khoi("Ảnh 1 — Bản vẽ gốc của khách:", false),
            anh_khoi(anh_goc_b64),
            khoi("Ảnh 2 — Hình phần mềm vừa vẽ từ file Python hiện tại:", false),
            anh_khoi(anh_ve_b64),
            khoi(dau_vao, false),
        ],
        schema(),
    )
}

const TU_CAM: [&str; 21] = [
    "open(", "exec(", "eval(", "compile(", "__import__", "globals(", "locals(", "getattr(", "setattr(", "delattr(", "subprocess",
    "socket", "shutil", "ctypes", "os.", "sys.", "pathlib", "urllib", "requests", "input(", "breakpoint(",
];

/// Kiểm tra an toàn mã Python riêng của tấm trước khi lưu & chạy. None = được.
pub fn kiem_ma_tam(ma: &str) -> Option<String> {
    if ma.trim().is_empty() {
        return Some("Mã Python trả về đang trống.".into());
    }
    if !Regex::new(r"(?m)^def\s+ve_tam\s*\(\s*nen\s*\)\s*:").map(|r| r.is_match(ma)).unwrap_or(false) {
        return Some("Mã thiếu hàm def ve_tam(nen):".into());
    }
    let re_im = Regex::new(r"^(?:from\s+([\w.]+)\s+import\b|import\s+([\w.,\s]+))").ok()?;
    for dong in ma.replace('\r', "").split('\n') {
        let d = dong.trim();
        if d.starts_with('#') {
            continue;
        }
        if let Some(c) = re_im.captures(d) {
            let mods: Vec<String> = match (c.get(1), c.get(2)) {
                (Some(m), _) => vec![m.as_str().to_string()],
                (_, Some(m)) => m.as_str().split(',').map(|x| x.trim().split(' ').next().unwrap_or("").to_string()).collect(),
                _ => vec![],
            };
            if let Some(la) = mods.iter().find(|m| *m != "math" && *m != "moi_truong") {
                return Some(format!("Mã import '{la}' — chỉ được import math, moi_truong."));
            }
        }
        if let Some(cam) = TU_CAM.iter().find(|c| d.contains(*c)) {
            return Some(format!("Mã dùng '{}' — không được phép trong code tấm.", cam.trim_end_matches('(')));
        }
    }
    None
}

#[derive(Debug, Clone, Default)]
pub struct KetQuaTinhChinh {
    pub can_sua: bool,
    pub tom_tat: String,
    pub kich_thuoc: String,
    pub ma: String,
    pub loi: Option<String>,
    pub usage: TokenUsage,
}

pub fn doc_phan_hoi(json: &str) -> KetQuaTinhChinh {
    let (nd, usage) = parse_claude_envelope(json);
    let mut kq = KetQuaTinhChinh { usage, ..Default::default() };
    let nd = match nd {
        Ok(v) if v.is_object() => v,
        Ok(_) => {
            kq.loi = Some("Phản hồi AI không đúng mẫu tinh chỉnh".into());
            return kq;
        }
        Err(e) => {
            kq.loi = Some(e);
            return kq;
        }
    };
    let chu = |k: &str| nd.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    kq.can_sua = nd.get("can_sua").and_then(|v| v.as_bool()).unwrap_or(false);
    kq.tom_tat = chu("tom_tat").trim().to_string();
    kq.kich_thuoc = chu("kich_thuoc").trim().to_string();
    kq.ma = chu("ma");
    if kq.can_sua {
        kq.loi = kiem_ma_tam(&kq.ma);
    }
    kq
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kiem_ma_tam_nhu_csharp() {
        assert_eq!(kiem_ma_tam(""), Some("Mã Python trả về đang trống.".into()));
        assert_eq!(kiem_ma_tam("def ve(msp):\n  pass"), Some("Mã thiếu hàm def ve_tam(nen):".into()));
        assert_eq!(kiem_ma_tam("import math\nimport moi_truong as mt\ndef ve_tam(nen):\n  nen.vien([])"), None);
        assert_eq!(kiem_ma_tam("import os\ndef ve_tam(nen):\n  pass"), Some("Mã import 'os' — chỉ được import math, moi_truong.".into()));
        assert_eq!(kiem_ma_tam("def ve_tam(nen):\n  open('x')"), Some("Mã dùng 'open' — không được phép trong code tấm.".into()));
        assert_eq!(kiem_ma_tam("# os.remove\ndef ve_tam(nen):\n  pass"), None);
    }

    #[test]
    fn doc_phan_hoi_can_sua() {
        let text = serde_json::json!({"can_sua": true, "tom_tat": " Sửa lỗ ", "kich_thuoc": "300x200", "ma": "def ve_tam(nen):\n  pass"}).to_string();
        let env = serde_json::json!({"content": [{"type": "text", "text": text}], "usage": {"input_tokens": 10, "output_tokens": 5}}).to_string();
        let k = doc_phan_hoi(&env);
        assert!(k.can_sua && k.loi.is_none());
        assert_eq!((k.tom_tat.as_str(), k.kich_thuoc.as_str(), k.usage.vao, k.usage.ra), ("Sửa lỗ", "300x200", 10, 5));
    }
}
