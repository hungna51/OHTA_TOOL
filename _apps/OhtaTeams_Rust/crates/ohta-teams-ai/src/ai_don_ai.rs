//! Port 1:1 phần gọi AI của `_apps/OhtaTeams/Services/AiDon.cs` mà Thử nhanh (tab CAD 05_AI) dùng:
//! đọc kỹ & chọn mẫu (`DocPhongTo`), đọc lại, tinh chỉnh `<bango>.py`, AI viết mẫu mới, danh sách mẫu, ảnh hướng dẫn.

use crate::ai_don::{
    chay_lenh, doc_chi_tiet, ghi_chi_tiet_don, ghi_trien_khai_don, kiem_python, moi_truong_ve, tep_ho_so, tep_ma_tam,
    tep_ma_tam_backup, tep_mau_chung, thu_muc_ban_ve, thu_muc_ho_so, thu_muc_tep, thu_muc_ve_dxf, thu_vien_chung,
    thu_vien_thu, ve_thu_nhanh, cua_tam, danh_so, KetQuaThuNhanh, TEN_THU_NHANH,
};
use crate::ai_schema::{PDF_TOI_DA_BYTES, MODEL_MAC_DINH};
use crate::llm_client::{doc_cau_hinh_ai, gui_ai};
use crate::plate_spec::{ap_dung_phong_to, body_phong_to, can_buoc_2, dau_vao_phong_to, doc_phan_hoi_phong_to, nghi_van_da_ro, ChiTiet};
use crate::qc_rules::{doc_ds_van_de, VanDe};
use crate::unfold::{bango, body_mau_moi, dau_vao_mau_moi, doc_mau_moi, KetQuaTrienKhai, MauMoi};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

const THU_MUC_PHONG: [&str; 4] = ["1_tiep_nhan", "2_doc_ban_ve", "3_kiem_tra", "4_trien_khai"];

fn thu_muc_quy_chuan(goc: &Path) -> PathBuf {
    goc.join("_apps").join("OhtaTeams").join("data").join("quy_chuan")
}

/// Bộ quy chuẩn riêng của phòng (*.md trong quy_chuan\<n_ten>, trừ bai_hoc.md). Máy chưa chia bộ → *.md ở gốc quy_chuan.
pub fn quy_chuan(goc: &Path, phong: usize) -> String {
    let mut tm = thu_muc_quy_chuan(goc).join(THU_MUC_PHONG[phong - 1]);
    if !tm.is_dir() {
        tm = thu_muc_quy_chuan(goc);
    }
    let Ok(rd) = fs::read_dir(&tm) else { return String::new() };
    let mut ds: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|f| {
            f.is_file()
                && f.extension().is_some_and(|e| e.eq_ignore_ascii_case("md"))
                && !f.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("bai_hoc.md"))
        })
        .collect();
    ds.sort();
    ds.iter().filter_map(|f| fs::read_to_string(f).ok()).collect::<Vec<_>>().join("\n\n")
}

/// Model Claude: cấu hình app (`ai_model`) nếu là model Claude, không thì mặc định.
pub fn model() -> String {
    let m = doc_cau_hinh_ai().model;
    if m.starts_with("claude-") {
        m
    } else {
        MODEL_MAC_DINH.into()
    }
}

pub fn nguon_ai() -> String {
    doc_cau_hinh_ai().nguon
}

/// Một mẫu biên dạng: tên, nhóm, mô tả, tệp, thông số (tên, ý nghĩa, mặc định — None = bắt buộc), ảnh hướng dẫn.
#[derive(Debug, Clone, Default)]
pub struct MauVe {
    pub ten: String,
    pub nhom: String,
    pub mo_ta: String,
    pub tep: String,
    pub anh: Option<String>,
    pub loi: Option<String>,
    pub tham_so: Vec<(String, String, Option<String>)>,
    pub la_mau_thu: bool,
}

impl MauVe {
    /// Mô tả gửi AI chọn mẫu: kèm nhóm để AI lọc theo loại trước.
    pub fn mo_ta_ai(&self) -> String {
        if self.nhom.is_empty() {
            self.mo_ta.clone()
        } else {
            format!("[{}] {}", self.nhom, self.mo_ta)
        }
    }
    /// Thông số riêng AI cần đọc (bỏ x, y… chương trình tự tính).
    pub fn tham_so_chu(&self) -> String {
        self.tham_so
            .iter()
            .filter(|(_, _, md)| md.as_deref() != Some("tự tính"))
            .map(|(t, y, md)| match md {
                None => format!("{t} ({y}; bắt buộc)"),
                Some(m) => format!("{t} ({y}; mặc định {m})"),
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Mẫu biên dạng dùng được cho đơn: thư viện chung + mẫu thử của đơn. Python chưa sẵn sàng → rỗng.
pub fn danh_sach_mau(goc: &Path, tm: Option<&Path>) -> Vec<MauVe> {
    let tt = kiem_python(goc, false);
    let Some(py) = tt.python.clone().filter(|_| tt.san_sang()) else { return Vec::new() };
    let ve_dxf = thu_muc_ve_dxf(goc);
    let mut ts: Vec<String> = vec![ve_dxf.join("ve.py").to_string_lossy().into_owned(), "--thu-vien".into(), thu_vien_chung(goc).to_string_lossy().into_owned()];
    if let Some(t) = tm {
        ts.push(thu_vien_thu(t).to_string_lossy().into_owned());
    }
    let ts_ref: Vec<&str> = ts.iter().map(String::as_str).collect();
    let Ok(r) = chay_lenh(&py, &ve_dxf, &ts_ref, 180) else { return Vec::new() };
    let Some(Value::Array(l)) = serde_json::from_str::<Value>(r.stdout.trim().split('\n').last().unwrap_or("")).ok().filter(|_| r.ma == 0) else {
        return Vec::new();
    };
    let thu = tm.map(|t| thu_vien_thu(t).to_string_lossy().to_lowercase());
    l.iter()
        .filter(|o| o.is_object())
        .map(|o| {
            let chu = |k: &str| o.get(k).and_then(|v| v.as_str()).map(String::from);
            let tep = chu("tep").unwrap_or_default();
            MauVe {
                ten: chu("ten").unwrap_or_default(),
                nhom: chu("nhom").unwrap_or_default(),
                mo_ta: chu("mo_ta").unwrap_or_default(),
                la_mau_thu: thu.as_ref().is_some_and(|t| tep.to_lowercase().starts_with(t)),
                tep,
                anh: chu("anh"),
                loi: chu("loi"),
                tham_so: o
                    .get("tham_so")
                    .and_then(|v| v.as_array())
                    .into_iter()
                    .flatten()
                    .filter_map(|ts| ts.as_array())
                    .map(|ts| {
                        let s = |i: usize| ts.get(i).and_then(|v| v.as_str()).map(String::from);
                        (s(0).unwrap_or_default(), s(1).unwrap_or_default(), s(2))
                    })
                    .collect(),
            }
        })
        .collect()
}

/// Vẽ lại ảnh hướng dẫn `<ten>.png` cho mọi mẫu trong thư mục. Trả lỗi (rỗng = được).
pub fn tao_anh_huong_dan(goc: &Path, thu_muc: &Path) -> String {
    let tt = kiem_python(goc, false);
    if !tt.san_sang() {
        return tt.loi;
    }
    let mt = moi_truong_ve(goc);
    if !mt.is_file() {
        return format!("Thiếu môi trường vẽ {}", mt.display());
    }
    let ve_dxf = thu_muc_ve_dxf(goc);
    let r = match chay_lenh(
        &tt.python.unwrap_or_default(),
        &ve_dxf,
        &[&ve_dxf.join("ve.py").to_string_lossy(), "--huong-dan", &mt.to_string_lossy(), &thu_muc.to_string_lossy()],
        180,
    ) {
        Ok(r) => r,
        Err(e) => return e,
    };
    if r.ma != 0 {
        return format!("ve.py lỗi: {}", r.ra.trim().split('\n').last().unwrap_or("").trim());
    }
    let l: Vec<Value> = serde_json::from_str::<Value>(r.stdout.trim().split('\n').last().unwrap_or(""))
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default();
    l.iter()
        .filter_map(|x| {
            let loi = x.get("loi")?.as_str()?;
            Some(format!("{}: {loi}", x.get("ten").and_then(|v| v.as_str()).unwrap_or("")))
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// BƯỚC 2 — Đọc kỹ & chọn mẫu: mỗi tấm còn CanBuoc2 (hoặc đúng tấm chi_khoa) có ảnh cắt → AI đọc kỹ lại số, lỗ, ケガキ,
/// dim khách và CHỌN MẪU + tham_so; bỏ nghi vấn đã rõ, thêm nghi vấn mới. Trả câu báo (None = không có gì để làm).
pub async fn doc_phong_to(
    goc: &Path,
    ct: &mut ChiTiet,
    tm: &Path,
    title: &str,
    bao: &mut (dyn FnMut(&str) + Send),
    chi_khoa: Option<&str>,
) -> Result<Option<String>, String> {
    let ds: Vec<(usize, String)> = danh_so(ct, title)
        .into_iter()
        .filter(|(i, ten)| {
            let t = &ct.tam[*i];
            (match chi_khoa {
                None => can_buoc_2(t),
                Some(k) => t.khoa() == k,
            }) && tep_ho_so(tm, ten, ".png").is_file()
        })
        .collect();
    if ds.is_empty() {
        return Ok(None);
    }
    let (m, qc) = (model(), quy_chuan(goc, 2));
    let thu_vien: Vec<(String, String)> = danh_sach_mau(goc, Some(tm))
        .iter()
        .map(|m| {
            let ts = m.tham_so_chu();
            (m.ten.clone(), m.mo_ta_ai() + &if ts.is_empty() { String::new() } else { format!(" | thông số: {ts}") })
        })
        .collect();
    let (mut loi, mut sua) = (Vec::<String>::new(), 0usize);
    let n = ds.len();
    for (k, (i, ten)) in ds.iter().enumerate() {
        bao(&format!("Bước 2: AI đọc kỹ & chọn mẫu {}/{n} — {ten} (ảnh cắt vùng tấm)…", k + 1));
        // nghi vấn của tấm + nghi vấn chung của tệp (AI có thể đã trả lời được khi nhìn rõ)
        let dau_tep = format!("ai|{}|", ct.tam[*i].tep.to_lowercase());
        let nv: Vec<VanDe> = ct
            .nghi_van
            .iter()
            .filter(|v| cua_tam(v, &ct.tam[*i], ct) || (v.tam.trim().is_empty() && v.ma.starts_with(&dau_tep)))
            .cloned()
            .collect();
        let anh = tep_ho_so(tm, ten, ".png");
        let b64 = B64.encode(fs::read(&anh).map_err(|e| e.to_string())?);
        let body = body_phong_to(&m, &qc, &b64, &dau_vao_phong_to(&ct.tam[*i], &thu_vien, &nv));
        let ph = doc_phan_hoi_phong_to(&gui_ai(Some(goc), Some(2), &body, &[anh.clone()], None).await?);
        ct.token_vao += ph.usage.tong_vao();
        ct.token_ra += ph.usage.ra;
        ct.tien += ph.usage.tien_usd(&m);
        if let Some(l) = ph.loi {
            loi.push(format!("{ten}: {l}"));
            continue;
        }
        let Some(nd) = ph.nd else { continue };
        sua += ap_dung_phong_to(&mut ct.tam[*i], &nd).len();
        let da_ro = nghi_van_da_ro(&nd);
        for (j, v) in nv.iter().enumerate() {
            if da_ro.contains(&(j + 1)) {
                if let Some(p) = ct.nghi_van.iter().position(|x| x == v) {
                    ct.nghi_van.remove(p);
                }
            }
        }
        if let Some(vd) = nd.get("van_de").and_then(|v| v.as_array()) {
            for v in doc_ds_van_de(vd, &ct.tam[*i].tep.clone(), "doc") {
                if !ct.nghi_van.iter().any(|x| x.ma == v.ma) {
                    ct.nghi_van.push(v);
                }
            }
        }
        ct.tam[*i].da_phong_to = true;
    }
    ghi_chi_tiet_don(tm, ct)?;
    Ok(Some(format!(
        "Bước 2: AI đọc kỹ & chọn mẫu {} tấm, sửa {sua} ô.{}",
        n - loi.len(),
        if loi.is_empty() { String::new() } else { format!("\nChưa đọc được: {}", loi.join("; ")) }
    )))
}

/// Bước 2 trên ảnh của lần thử: AI đọc kỹ hình + chọn mẫu.
pub async fn doc_thu_nhanh(goc: &Path, tm: &Path, bao: &mut (dyn FnMut(&str) + Send)) -> Result<ChiTiet, String> {
    let mut ct = doc_chi_tiet(tm).ok_or("Lần thử không còn dữ liệu.")?;
    let pt = doc_phong_to(goc, &mut ct, tm, TEN_THU_NHANH, bao, None).await?;
    // AI lỗi (hết hạn mức, chưa đăng nhập…) thì dừng và báo rõ — đừng vẽ tiếp ra bản trống
    if !ct.tam.iter().any(|t| t.da_phong_to) {
        return Err(format!(
            "AI chưa đọc được hình — {}\nNguồn AI đang dùng: {} — đổi ở ⚙ → 🤖 AI nếu nguồn này hết hạn mức.",
            pt.as_deref().unwrap_or("không có ảnh để đọc"),
            nguon_ai()
        ));
    }
    if let Some(p) = pt {
        bao(&p);
    }
    Ok(ct)
}

/// AI đọc lại hình của lần thử (bước 2 cho đúng tấm đó, kể cả đã đọc) — ô người đã sửa giữ nguyên.
pub async fn doc_lai_thu_nhanh(goc: &Path, tm: &Path, bao: &mut (dyn FnMut(&str) + Send)) -> Result<ChiTiet, String> {
    let mut ct = doc_chi_tiet(tm).ok_or("Lần thử không còn dữ liệu.")?;
    let truoc = crate::plate_spec::ghi_chi_tiet(&ct)?;
    let khoa = ct.tam.first().map(|t| t.khoa()).unwrap_or_default();
    let pt = doc_phong_to(goc, &mut ct, tm, TEN_THU_NHANH, bao, Some(&khoa)).await?;
    match pt {
        Some(p) if !p.contains("Chưa đọc được") => {
            let khong_doi = crate::plate_spec::ghi_chi_tiet(&ct)? == truoc;
            bao(&format!("{p}{}", if khong_doi { " (không ô nào đổi)" } else { "" }));
            Ok(ct)
        }
        p => Err(format!("AI chưa đọc lại được — {}\nNguồn AI: {}", p.as_deref().unwrap_or("không có ảnh"), nguon_ai())),
    }
}

/// AI đối chiếu Ảnh gốc và Hình vừa vẽ, tinh chỉnh `<bango>.py` của lần thử rồi vẽ lại. Mã mới chạy lỗi → khôi phục .bak.py.
pub async fn tinh_chinh_thu_nhanh(goc: &Path, tm: &Path, yeu_cau: &str, bao: &mut (dyn FnMut(&str) + Send)) -> Result<KetQuaThuNhanh, String> {
    let bg = bango(TEN_THU_NHANH, 1);
    let (tep_ma, bak) = (tep_ma_tam(tm, &bg), tep_ma_tam_backup(tm, &bg));
    let anh_goc = tep_ho_so(tm, &bg, ".png");
    let mut anh_ve = thu_muc_ban_ve(tm).join(format!("{bg}.png"));
    if !tep_ma.is_file() || !anh_ve.is_file() {
        let lan0 = ve_thu_nhanh(goc, tm, bao, false)?;
        if let Some(a) = lan0.3.iter().find(|v| v.bango == bg).and_then(|v| v.anh.clone()) {
            anh_ve = PathBuf::from(a);
        }
    }
    if !anh_goc.is_file() {
        return Err("Không tìm thấy ảnh gốc của lần thử.".into());
    }
    if !anh_ve.is_file() {
        return Err("Chưa có ảnh hình đã vẽ để đối chiếu.".into());
    }
    if !tep_ma.is_file() {
        return Err(format!("Chưa có file code Python của tấm ({bg}.py)."));
    }
    let mut ct = doc_chi_tiet(tm).ok_or("Lần thử không còn dữ liệu.")?;
    if ct.tam.is_empty() {
        return Err("Chưa có dữ liệu tấm.".into());
    }
    let ma_hien_tai = fs::read_to_string(&tep_ma).map_err(|e| e.to_string())?;
    let qc_ve = fs::read_to_string(thu_muc_ve_dxf(goc).join("QUY_CHUAN_VE.md")).ok();
    let m = model();
    bao("AI đang đối chiếu Ảnh gốc & Hình vừa vẽ…");
    let dv = crate::tinh_chinh::dau_vao(ct.tam.first(), &bg, &ma_hien_tai, yeu_cau);
    let body = crate::tinh_chinh::body(
        &m,
        qc_ve.as_deref(),
        &B64.encode(fs::read(&anh_goc).map_err(|e| e.to_string())?),
        &B64.encode(fs::read(&anh_ve).map_err(|e| e.to_string())?),
        &dv,
    );
    let kq = crate::tinh_chinh::doc_phan_hoi(&gui_ai(Some(goc), Some(4), &body, &[anh_goc.clone(), anh_ve.clone()], None).await?);
    ct.token_vao += kq.usage.tong_vao();
    ct.token_ra += kq.usage.ra;
    ct.tien += kq.usage.tien_usd(&m);
    if let Some(l) = kq.loi {
        ghi_chi_tiet_don(tm, &ct)?;
        return Err(l);
    }
    if !kq.can_sua {
        ct.tam[0].nhat_ky_tinh_chinh = if kq.tom_tat.trim().is_empty() {
            "AI đã đối chiếu Ảnh gốc & Hình vừa vẽ: biên dạng và kích thước đã khớp.".into()
        } else {
            kq.tom_tat.clone()
        };
        ghi_chi_tiet_don(tm, &ct)?;
        bao(&ct.tam[0].nhat_ky_tinh_chinh.clone());
        return ve_thu_nhanh(goc, tm, bao, false);
    }
    if let Some(d) = bak.parent() {
        fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    fs::copy(&tep_ma, &bak).map_err(|e| e.to_string())?;
    fs::write(&tep_ma, &kq.ma).map_err(|e| e.to_string())?;
    bao(&format!("AI đã tinh chỉnh {bg}.py — đang vẽ lại DXF…"));
    let ve = ve_thu_nhanh(goc, tm, bao, false).and_then(|kq_ve| match kq_ve.3.iter().find(|v| v.bango == bg) {
        Some(v) if v.loi.is_none() => Ok(kq_ve),
        v => Err(v.and_then(|v| v.loi.clone()).unwrap_or_else(|| "không sinh được DXF".into())),
    });
    match ve {
        Ok(kq_ve) => {
            // ve_thu_nhanh đã đọc lại chi_tiet.json — ghi nhật ký vào bản mới nhất
            let mut ct2 = doc_chi_tiet(tm).unwrap_or_else(|| ct.clone());
            if let Some(t) = ct2.tam.first_mut() {
                t.nhat_ky_tinh_chinh = if kq.tom_tat.trim().is_empty() { format!("AI đã tinh chỉnh {bg}.py.") } else { kq.tom_tat.clone() };
                if !kq.kich_thuoc.trim().is_empty() {
                    t.kich_thuoc = kq.kich_thuoc.clone();
                }
            }
            ct2.token_vao = ct2.token_vao.max(ct.token_vao);
            ct2.token_ra = ct2.token_ra.max(ct.token_ra);
            ct2.tien = ct2.tien.max(ct.tien);
            ghi_chi_tiet_don(tm, &ct2)?;
            Ok(kq_ve)
        }
        Err(e) => {
            if bak.is_file() {
                let _ = fs::copy(&bak, &tep_ma);
            }
            ghi_chi_tiet_don(tm, &ct)?;
            Err(format!("Mã AI tinh chỉnh chạy lỗi (đã giữ bản cũ): {e}"))
        }
    }
}

/// AI viết mẫu biên dạng mới cho tấm chưa có mẫu, kiểm an toàn, lưu ai\ban_ve\mau_thu\<ten>.py và gán cho tấm.
pub async fn de_xuat_mau(
    goc: &Path,
    ct: &mut ChiTiet,
    i_tam: usize,
    kq: &mut KetQuaTrienKhai,
    tm: &Path,
    title: &str,
    bao: &mut (dyn FnMut(&str) + Send),
) -> Result<MauMoi, String> {
    let m = model();
    let da_co: Vec<String> = danh_sach_mau(goc, Some(tm)).into_iter().map(|m| m.ten).collect();
    let vi_du = tep_mau_chung(goc, "dai_lom_loi").or_else(|| tep_mau_chung(goc, "be")).and_then(|f| fs::read_to_string(f).ok()).unwrap_or_default();
    let tam = ct.tam[i_tam].clone();
    let khoa = tam.khoa();
    let tk = kq.tam.iter().find(|x| x.khoa == khoa).cloned().ok_or("Tấm chưa có dữ liệu triển khai.")?;
    let f = thu_muc_tep(tm).join(&tam.tep);
    let pdf = (tam.tep.to_lowercase().ends_with(".pdf") && fs::metadata(&f).is_ok_and(|md| md.len() <= PDF_TOI_DA_BYTES))
        .then(|| fs::read(&f).ok().map(|b| B64.encode(b)))
        .flatten();
    bao(&format!("Phòng 3: AI viết mẫu vẽ mới cho {}…", tk.ten));
    let qc_ve = fs::read_to_string(thu_muc_ve_dxf(goc).join("QUY_CHUAN_VE.md")).ok();
    // hồ sơ tấm đã xác nhận + ghi chú chung đơn
    let ten_tam = danh_so(ct, title).into_iter().find(|(j, _)| *j == i_tam).map(|(_, t)| t).unwrap_or_default();
    let ho_so: String = [tep_ho_so(tm, &ten_tam, ".md"), thu_muc_ho_so(tm).join("_don.md")]
        .iter()
        .filter_map(|p| fs::read_to_string(p).ok())
        .collect::<Vec<_>>()
        .join("\n\n");
    let mut dv = dau_vao_mau_moi(&tam, &tk, &da_co, &vi_du);
    if !ho_so.is_empty() {
        dv.push_str(&format!("\n\nHỒ SƠ TẤM ĐÃ XÁC NHẬN (dữ liệu đúng — vẽ theo đây):\n{ho_so}"));
    }
    let body = body_mau_moi(&m, qc_ve.as_deref().filter(|s| !s.trim().is_empty()), pdf.as_deref(), &dv);
    let tep_kem: Vec<PathBuf> = if pdf.is_some() { vec![f.clone()] } else { vec![] };
    let mm = doc_mau_moi(&gui_ai(Some(goc), Some(4), &body, &tep_kem, None).await?, &da_co);
    kq.token_vao += mm.usage.tong_vao();
    kq.token_ra += mm.usage.ra;
    kq.tien += mm.usage.tien_usd(&m);
    if mm.loi.is_none() {
        let thu = thu_vien_thu(tm);
        fs::create_dir_all(&thu).map_err(|e| e.to_string())?;
        fs::write(thu.join(format!("{}.py", mm.ten)), &mm.ma).map_err(|e| e.to_string())?;
        let loi_anh = tao_anh_huong_dan(goc, &thu); // ảnh hướng dẫn để kiểm ở Thư viện mẫu
        if !loi_anh.is_empty() {
            bao(&format!("Mẫu thử đã lưu, chưa vẽ được ảnh hướng dẫn: {loi_anh}"));
        }
        ct.tam[i_tam].bien_dang = mm.ten.clone(); // biên dạng nằm trong bảng tấm — trien_khai.json dựng lại từ đó
        if let Some(x) = kq.tam.iter_mut().find(|x| x.khoa == khoa) {
            x.bien_dang = mm.ten.clone();
        }
        ghi_chi_tiet_don(tm, ct)?;
    }
    ghi_trien_khai_don(tm, kq)?;
    Ok(mm)
}

/// AI viết mẫu Python cho hình chưa có mẫu của lần thử (lưu là mẫu thử của lần thử) rồi vẽ lại.
pub async fn viet_mau_thu_nhanh(goc: &Path, tm: &Path, bao: &mut (dyn FnMut(&str) + Send)) -> Result<KetQuaThuNhanh, String> {
    let (mut ct, mut kq, ds, _) = ve_thu_nhanh(goc, tm, bao, false)?;
    let Some((i, _)) = ds.first().cloned() else { return Err("Không có tấm nào để viết mẫu — Sửa thông số.".into()) };
    bao("AI đang viết mẫu vẽ cho hình này…");
    let mm = de_xuat_mau(goc, &mut ct, i, &mut kq, tm, TEN_THU_NHANH, bao).await?;
    if let Some(l) = mm.loi {
        return Err(format!("AI chưa viết được mẫu: {l}"));
    }
    bao(&format!("AI đã viết mẫu '{}' — đang vẽ & sinh code .py…", mm.ten));
    ve_thu_nhanh(goc, tm, bao, true)
}
