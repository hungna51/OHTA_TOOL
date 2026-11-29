use crate::intake::{ten_an_toan, TiepNhan};
use crate::plate_spec::{ChiTiet, TamAi};
use crate::qc_rules::ten_tam;
use crate::unfold::KetQuaTrienKhai;
use std::fs;
use std::path::Path;

/// Quy đổi các tệp hồ sơ rời trong `<thu_muc_don>/ai/` sang cấu trúc chuẩn `ai/ho_so/`.
pub fn chuyen_cau_truc_cu(thu_muc_don: &Path) -> Result<bool, String> {
    let ai_dir = thu_muc_don.join("ai");
    let ho_so = ai_dir.join("ho_so");
    let goc = ai_dir.join("goc");
    let ban_ve = ai_dir.join("ban_ve");
    fs::create_dir_all(&ho_so).map_err(|e| e.to_string())?;
    fs::create_dir_all(&goc).map_err(|e| e.to_string())?;
    fs::create_dir_all(&ban_ve).map_err(|e| e.to_string())?;

    let mut moved = false;
    for legacy_name in &[
        "chi_tiet.json",
        "tiep_nhan.json",
        "kiem_tra.json",
        "trien_khai.json",
        "ho_so_don.md",
    ] {
        let src = ai_dir.join(legacy_name);
        let dst = ho_so.join(legacy_name);
        if src.is_file() && !dst.exists() && fs::rename(&src, &dst).is_ok() {
            moved = true;
        }
    }
    Ok(moved)
}

/// Đánh số / chuẩn hoá tên tấm để dùng cho file Markdown & báo cáo.
pub fn danh_so(chi_tiet: &ChiTiet) -> Vec<(String, TamAi)> {
    chi_tiet
        .tam
        .iter()
        .map(|t| (ten_tam(t), t.clone()))
        .collect()
}

fn val_or_dash(s: &str) -> &str {
    let t = s.trim();
    if t.is_empty() { "-" } else { t }
}

/// Tìm dòng bảng Markdown ngắn gọn của một tấm.
pub fn cua_tam(ten: &str, t: &TamAi) -> String {
    format!(
        "| {ten} | {} | {} | {} | {} | {} | {} | {} |",
        val_or_dash(&t.m),
        val_or_dash(&t.t),
        val_or_dash(&t.q),
        val_or_dash(&t.z),
        val_or_dash(&t.kich_thuoc),
        val_or_dash(&t.kieu_td),
        val_or_dash(&t.ghi_chu_vi),
    )
}

/// Sinh nội dung Markdown chi tiết cho một tấm (`ai/ho_so/tam/<bango>.md`).
pub fn md_tam(ten: &str, t: &TamAi, tk: Option<&KetQuaTrienKhai>) -> String {
    let mut s = format!("# Tấm `{ten}`\n\n");
    s.push_str(&format!(
        "- Vật liệu `M`: `{}` · Độ dày `T`: `{}` · Số lượng `Q`: `{}` · Ngày `Z`: `{}`\n",
        t.m, t.t, t.q, t.z
    ));
    s.push_str(&format!(
        "- Kích thước: `{}` · Bề mặt: `{}` · Kiểu TD: `{}`\n",
        t.kich_thuoc, t.mat, t.kieu_td
    ));
    if !t.td_x.is_empty() || !t.td_y.is_empty() {
        s.push_str(&format!("- Tiết diện X: `{}` · Y: `{}`\n", t.td_x, t.td_y));
    }
    if !t.goc.is_empty() || !t.khoet.is_empty() {
        s.push_str(&format!("- Góc vát: `{}` · Khoét: `{}`\n", t.goc, t.khoet));
    }
    if !t.ghi_chu_jp.is_empty() || !t.ghi_chu_vi.is_empty() || !t.ghi_chu_nguoi.is_empty() {
        s.push_str("\n## Ghi chú\n");
        if !t.ghi_chu_jp.is_empty() {
            s.push_str(&format!("- JP: {}\n", t.ghi_chu_jp));
        }
        if !t.ghi_chu_vi.is_empty() {
            s.push_str(&format!("- VI: {}\n", t.ghi_chu_vi));
        }
        if !t.ghi_chu_nguoi.is_empty() {
            s.push_str(&format!("- Người sửa: {}\n", t.ghi_chu_nguoi));
        }
    }
    if let Some(res) = tk {
        if let Some(found) = res.tam.iter().find(|x| x.ten == ten || x.khoa == t.khoa()) {
            s.push_str("\n## Triển khai\n");
            s.push_str(&format!(
                "- Dao V chọn: `{}` · Biên dạng: `{}`\n",
                found.v_chon, found.bien_dang
            ));
            s.push_str(&format!(
                "- Phẳng X x Y: `{:?}` x `{:?}` · Ký hiệu: `{}`\n",
                found.x_phang, found.y_phang, found.ky_hieu
            ));
        }
    }
    s
}

/// Sinh nội dung Markdown tổng hợp hồ sơ đơn hàng (`ai/ho_so/ho_so_don.md`).
pub fn md_don(
    ten_don: &str,
    cong_ty: &str,
    tiep_nhan: Option<&TiepNhan>,
    chi_tiet: &ChiTiet,
    tk: Option<&KetQuaTrienKhai>,
) -> String {
    let mut s = format!("# Hồ sơ đơn `{ten_don}`\n\n");
    let cty = if cong_ty.trim().is_empty() {
        tiep_nhan.map(|t| t.cong_ty.as_str()).unwrap_or("")
    } else {
        cong_ty
    };
    s.push_str(&format!("- Công ty: **{cty}**\n"));
    if !chi_tiet.xac_nhan.is_empty() {
        s.push_str(&format!("- Trạng thái xác nhận: `{}`\n", chi_tiet.xac_nhan));
    }
    if let Some(tn) = tiep_nhan {
        s.push_str(&format!(
            "- Loại đơn: `{}` · Số file gốc: `{}`\n",
            tn.loai_don,
            tn.tep.len()
        ));
        if !tn.chu_y.trim().is_empty() {
            s.push_str(&format!("- **Chú ý (注意):** {}\n", tn.chu_y.trim()));
        }
    }

    s.push_str("\n## Bảng thông số tấm\n\n");
    s.push_str("| Tấm | M | T | Q | Z | Kích thước | Kiểu TD | Ghi chú |\n");
    s.push_str("|---|---|---|---|---|---|---|---|\n");
    for (ten, t) in danh_so(chi_tiet) {
        s.push_str(&cua_tam(&ten, &t));
        s.push('\n');
    }

    if !chi_tiet.nghi_van.is_empty() {
        s.push_str("\n## Nghi vấn / Kiểm tra QC\n\n");
        for (i, v) in chi_tiet.nghi_van.iter().enumerate() {
            s.push_str(&format!(
                "{}. `[{}]` **{}** ({}) — {}{}\n",
                i + 1,
                v.trang_thai,
                v.tam,
                v.muc_qc,
                v.noi_dung,
                if v.tra_loi.is_empty() {
                    String::new()
                } else {
                    format!(" → Trả lời: *{}*", v.tra_loi)
                }
            ));
        }
    }

    if let Some(res) = tk {
        s.push_str(&format!("\n## Triển khai ({} tấm)\n\n", res.tam.len()));
        for t in &res.tam {
            s.push_str(&format!(
                "- `{}`: V=`{}` · biên dạng=`{}` · {} x {}\n",
                t.ten,
                t.v_chon,
                t.bien_dang,
                t.x_phang.map(|v| format!("{v}")).unwrap_or_else(|| "-".into()),
                t.y_phang.map(|v| format!("{v}")).unwrap_or_else(|| "-".into()),
            ));
        }
    }
    s
}

/// Ghi `ho_so_don.md` và `tam/<bango>.md` vào `<thu_muc_don>/ai/ho_so/`.
pub fn ghi_ho_so_md(
    thu_muc_ho_so: &Path,
    ten_don: &str,
    cong_ty: &str,
    tiep_nhan: Option<&TiepNhan>,
    chi_tiet: &ChiTiet,
    tk: Option<&KetQuaTrienKhai>,
) -> Result<(), String> {
    fs::create_dir_all(thu_muc_ho_so).map_err(|e| e.to_string())?;
    let don_md = md_don(ten_don, cong_ty, tiep_nhan, chi_tiet, tk);
    fs::write(thu_muc_ho_so.join("ho_so_don.md"), don_md).map_err(|e| e.to_string())?;

    let tam_dir = thu_muc_ho_so.join("tam");
    fs::create_dir_all(&tam_dir).map_err(|e| e.to_string())?;
    for (ten, t) in danh_so(chi_tiet) {
        let file = format!("{}.md", ten_an_toan(&ten));
        let body = md_tam(&ten, &t, tk);
        fs::write(tam_dir.join(file), body).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sinh_markdown_ho_so_va_tam() {
        let mut ct = ChiTiet::default();
        let mut t = TamAi::default();
        t.ten = "01".into();
        t.m = "SUS304".into();
        t.t = "1.5".into();
        t.q = "4".into();
        t.kich_thuoc = "300x200".into();
        ct.tam.push(t);

        let md = md_don("1234", "Ohta", None, &ct, None);
        assert!(md.contains("1234"));
        assert!(md.contains("| 01 | SUS304 | 1.5 | 4 |"));
    }
}
