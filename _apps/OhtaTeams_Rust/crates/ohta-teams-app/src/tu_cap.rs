//! Tự CAP khi gửi hoàn thành / menu "Làm CAP": chỉ bù phần thiếu, hỏi khi file S mới hơn.
//! Chạy bằng CadCraft trong app (đường A), không cần ZWCAD.

use ohta_teams_ai::ai_don;
use ohta_teams_ai::intake::ten_an_toan;
use std::path::Path;
use std::sync::Mutex;

/// Hàng đợi: mỗi lúc chỉ một đơn CAP (chưa kiểm chứng chạy song song thật).
static HANG: Mutex<()> = Mutex::new(());

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct YeuCau {
    pub csv: bool,
    pub a: bool,
    pub pdf: bool,
}

impl YeuCau {
    pub fn any(self) -> bool {
        self.csv || self.a || self.pdf
    }

    pub fn hop(self, o: Self) -> Self {
        Self { csv: self.csv || o.csv, a: self.a || o.a, pdf: self.pdf || o.pdf }
    }

    pub fn ten_tep(self, ma: &str) -> String {
        let ten = ten_an_toan(ma);
        [(self.csv, format!("{ten}.csv")), (self.a, format!("{ten}-A.dxf")), (self.pdf, format!("{ten}.pdf"))]
            .into_iter()
            .filter_map(|(c, t)| c.then_some(t))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhanTich {
    /// Chưa có file: tự làm, không hỏi.
    pub thieu: YeuCau,
    /// Có file nhưng cũ hơn -s.dxf: hỏi người dùng chạy lại hay giữ nguyên.
    pub cu: YeuCau,
}

/// Đơn thường (không Guro, không repeat hoàn toàn): xem thiếu / cũ file nào.
pub fn phan_tich(tm: &Path, ma: &str) -> PhanTich {
    let ten = ten_an_toan(ma);
    let luc = |p: std::path::PathBuf| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let s = luc(ai_don::file_s(tm, ma));
    let xet = |t: String| -> (bool, bool) {
        match luc(tm.join(t)) {
            None => (true, false),
            Some(f) => (false, s.is_some_and(|s| s > f)),
        }
    };
    let (tc, cc) = xet(format!("{ten}.csv"));
    let (ta, ca) = xet(format!("{ten}-A.dxf"));
    let (tp, cp) = xet(format!("{ten}.pdf"));
    PhanTich { thieu: YeuCau { csv: tc, a: ta, pdf: tp }, cu: YeuCau { csv: cc, a: ca, pdf: cp } }
}

/// Làm các file theo `y`. `tien_do` nhận nhãn từng bước ("Chờ…", "CAP", "Gộp repeat").
/// Trả về các dòng báo (cảnh báo). Lỗi thì không tạo file thiếu nào bị bỏ qua.
pub fn chay(tm: &Path, y: YeuCau, tien_do: &mut dyn FnMut(&str)) -> Result<Vec<String>, String> {
    if !y.any() {
        return Ok(Vec::new());
    }
    tien_do("Chờ…");
    let _luot = HANG.lock().unwrap_or_else(|e| e.into_inner());
    chay_cap(tm, y, tien_do)
}

#[cfg(feature = "cadcraft")]
fn chay_cap(tm: &Path, y: YeuCau, tien_do: &mut dyn FnMut(&str)) -> Result<Vec<String>, String> {
    use crate::lam_don::{cap_csv, TuyChonCap};
    tien_do("CAP");
    let tn = ai_don::doc_tiep_nhan(tm).unwrap_or_default();
    let cty = if tn.cong_ty_gia.trim().is_empty() { tn.cong_ty.trim() } else { tn.cong_ty_gia.trim() }.to_string();
    let tc = TuyChonCap { tinh_gia: y.csv, tao_file_a: y.a, in_pdf: y.pdf, pdf_mau: true, ghi_csv: y.csv, gia_bao_gia: Vec::new() };
    let kq = cap_csv(tm, &cty, &tc)?;
    let hong = (y.csv && kq.csv.is_none()) || (y.a && kq.file_a.is_none()) || (y.pdf && kq.pdf.is_none());
    if hong {
        let chi_tiet: Vec<String> = std::iter::once(kq.trang_thai.clone()).chain(kq.loi.iter().cloned()).chain(kq.canh_bao.iter().cloned()).chain(kq.canh_bao_gia.iter().cloned()).filter(|x| !x.is_empty()).collect();
        return Err(format!("CAP lỗi: {}", chi_tiet.join(" | ")));
    }
    let mut bao: Vec<String> = kq.canh_bao.iter().chain(&kq.canh_bao_gia).cloned().collect();
    if y.pdf && ohta_teams_ai::tham_khao::co_repeat(tm) {
        tien_do("Gộp repeat");
        let r = crate::don_tham_khao::tao_tep(&crate::cs_cli::goc(), tm).map_err(|e| format!("Gộp PDF repeat lỗi: {e}"))?;
        bao.extend(r.canh_bao);
    }
    Ok(bao)
}

#[cfg(not(feature = "cadcraft"))]
fn chay_cap(_: &Path, _: YeuCau, _: &mut dyn FnMut(&str)) -> Result<Vec<String>, String> {
    Err("Bản build này không có CadCraft (feature cadcraft).".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    fn ghi(tm: &Path, ten: &str, giay: u64) {
        std::fs::write(tm.join(ten), b"x").unwrap();
        let f = std::fs::File::options().write(true).open(tm.join(ten)).unwrap();
        f.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000 + giay)).unwrap();
    }

    #[test]
    fn phan_tich_thieu_va_cu() {
        let tm = std::env::temp_dir().join(format!("ohta_tu_cap_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tm);
        std::fs::create_dir_all(&tm).unwrap();
        ghi(&tm, "999999-s.dxf", 10);
        let p = phan_tich(&tm, "999999");
        assert_eq!(p.thieu, YeuCau { csv: true, a: true, pdf: true });
        assert!(!p.cu.any());
        ghi(&tm, "999999.csv", 20);
        let p = phan_tich(&tm, "999999");
        assert_eq!(p.thieu, YeuCau { csv: false, a: true, pdf: true });
        ghi(&tm, "999999-A.dxf", 5);
        ghi(&tm, "999999.pdf", 20);
        let p = phan_tich(&tm, "999999");
        assert_eq!(p.thieu, YeuCau::default());
        assert_eq!(p.cu, YeuCau { csv: false, a: true, pdf: false });
        assert_eq!(p.cu.ten_tep("999999"), "999999-A.dxf");
        std::fs::remove_dir_all(&tm).unwrap();
    }
}
