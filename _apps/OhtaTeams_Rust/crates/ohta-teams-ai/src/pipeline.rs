use crate::intake::khoi_chu_y;
use crate::ai_refine::{body_tinh_chinh, doc_phan_hoi_tinh_chinh, kiem_ma_tam, KetQuaTinhChinh};
use crate::dossier::ghi_ho_so_md;
use crate::dxf_text::{doc_dxf_file, tom_tat};
use crate::intake::{
    doan_cong_ty, doan_loai_don, ma_bam_file, ten_an_toan,
    thu_tu_bango, xep_loai, TepDon, TiepNhan, LOAI_TEP_BAN_VE,
};
use crate::lessons::{
    ap_dung_bai_hoc, body_bai_hoc, cac_bai_hoc, cac_cho_sua, dau_vao_bai_hoc,
    doc_phan_hoi_bai_hoc, DeXuatBaiHoc,
};
use crate::llm_client::{doc_cau_hinh_ai, gui_ai};
use crate::pdf_merge::gop_pdf;
use crate::plate_spec::{
    ap_dung_phong_to, body_doc, body_phong_to, dau_vao_doc, dau_vao_phong_to, doc_phan_hoi_doc, doc_phan_hoi_phong_to, gop_tam, ChiTiet, TamAi,
    LOI_DAN_DOC,
};
use crate::pricing::{ds_cong_ty_gia, goi_y_cong_ty_gia, MucCongTy};
use crate::qa_update::{
    ap_dung_cap_nhat, body_cap_nhat, cau_da_tra_loi, dau_vao_cap_nhat, doc_phan_hoi_cap_nhat,
};
use crate::qc_rules::{
    body_kt, dau_vao_kt, doc_phan_hoi_kt, doc_tv,
    gop_van_de, KiemTra, VanDe, LOI_DAN_KT_CHU,
};
use crate::queue::{HangAiQueue, PhongAi};
use crate::tim_thu_muc_ve_dxf;
use crate::trav::TraVCalculator;
use crate::unfold::{
    body_mau_moi, dau_vao_mau_moi, doc_mau_moi,
    kiem_mau, tu_tam, KetQuaTrienKhai, MauMoi,
    TamTrienKhai,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use image::ImageReader;
use ohta_teams_core::config::thu_muc_goc;
use ohta_teams_core::graph_client::GraphClient;
use ohta_teams_core::models::{DonTeams, TepDinhKem};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use winreg::enums::HKEY_CURRENT_USER;
use winreg::RegKey;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VeBanVeKetQua {
    pub csv_path: Option<PathBuf>,
    pub dxf_files: Vec<PathBuf>,
    pub png_files: Vec<PathBuf>,
    pub py_files: Vec<PathBuf>,
    pub loi_ve: Vec<String>,
    pub stdout: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThuNhanhInfo {
    pub ten: String,
    pub thu_muc: PathBuf,
    pub anh_goc: Option<PathBuf>,
    pub dxf: Option<PathBuf>,
    pub png: Option<PathBuf>,
    pub py: Option<PathBuf>,
    pub ho_so_json: Option<PathBuf>,
}

/// Môi trường thực thi Phòng AI (`OHTA_TOOL`, `01_Fname`, `05_AI/data`, `ve_dxf`, Python).
#[derive(Debug, Clone)]
pub struct AiWorkspace {
    pub goc_ohta: PathBuf,
    pub fname_dir: PathBuf,
    pub ai_data_dir: PathBuf,
    pub bai_hoc_dir: PathBuf,
    pub ve_dxf_dir: PathBuf,
    pub cache_dir: Option<PathBuf>,
}

impl AiWorkspace {
    pub fn discover(start: Option<&Path>) -> Self {
        let mut goc = None;
        if let Some(p) = start.and_then(tim_goc_ohta) {
            goc = Some(p);
        } else if let Ok(exe) = std::env::current_exe() {
            goc = tim_goc_ohta(&exe);
        }
        if goc.is_none() {
            if let Ok(cwd) = std::env::current_dir() {
                goc = tim_goc_ohta(&cwd);
            }
        }
        if goc.is_none() {
            let tm = thu_muc_goc();
            if !tm.trim().is_empty() {
                goc = tim_goc_ohta(Path::new(tm.trim()));
            }
        }
        let goc_ohta = goc.unwrap_or_else(|| PathBuf::from("."));
        let fname_dir = goc_ohta.join("01_Fname");
        let ai_data_dir = goc_ohta.join("05_AI").join("data");
        let cfg = doc_cau_hinh_ai();
        let bai_hoc_dir = if !cfg.bai_hoc_dir.trim().is_empty() {
            PathBuf::from(cfg.bai_hoc_dir.trim())
        } else {
            ai_data_dir.join("bai_hoc")
        };
        let ve_dxf_dir = tim_thu_muc_ve_dxf(&goc_ohta)
            .unwrap_or_else(|| goc_ohta.join("_apps").join("OhtaTeams").join("ve_dxf"));

        let cache_dir = std::env::var("LOCALAPPDATA")
            .ok()
            .map(|l| PathBuf::from(l).join("OHTA_TOOL").join("fname_cache"));

        Self {
            goc_ohta,
            fname_dir,
            ai_data_dir,
            bai_hoc_dir,
            ve_dxf_dir,
            cache_dir,
        }
    }

    pub fn la_may_admin(&self) -> bool {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(k) = hkcu.open_subkey("Software\\OFT_Lisp\\OhtaTool\\Fname") {
            if k.get_value::<u32, _>("ApprovalIsAdmin").unwrap_or(0) == 1 {
                return true;
            }
        }
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let kev_py = PathBuf::from(local)
                .join("OHTA_TOOL")
                .join("kev")
                .join(".venv")
                .join("Scripts")
                .join("python.exe");
            if kev_py.is_file() {
                return true;
            }
        }
        false
    }

    pub fn python_exe(&self) -> Option<String> {
        // tìm một lần mỗi phiên: mỗi lần dò là 1–2 tiến trình Python
        static PY: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
        PY.get_or_init(Self::tim_python).clone()
    }

    fn tim_python() -> Option<String> {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let base = PathBuf::from(local).join("OHTA_TOOL");
            for sub in &["ve_dxf", "kev"] {
                let p = base.join(sub).join(".venv").join("Scripts").join("python.exe");
                if p.is_file() {
                    return Some(p.to_string_lossy().to_string());
                }
            }
        }
        for cmd in &["python", "py"] {
            if crate::lenh_an(cmd)
                .arg("--version")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
            {
                return Some((*cmd).to_string());
            }
        }
        None
    }

    pub fn quy_chuan(&self) -> String {
        doc_tep_neu_co(&self.ai_data_dir.join("quy_chuan.md"))
    }

    pub fn quy_chuan_doc(&self) -> String {
        doc_tep_neu_co(&self.ai_data_dir.join("quy_chuan_doc.md"))
    }

    pub fn doc_bai_hoc(&self, cong_ty: &str) -> String {
        let mut out = String::new();
        let chung = doc_tep_neu_co(&self.bai_hoc_dir.join("quy_chuan.md"));
        if !chung.is_empty() {
            out.push_str(&chung);
            out.push('\n');
        }
        let doc_md = doc_tep_neu_co(&self.bai_hoc_dir.join("quy_chuan_doc.md"));
        if !doc_md.is_empty() {
            out.push_str(&doc_md);
            out.push('\n');
        }
        if !cong_ty.trim().is_empty() {
            let slug = ten_an_toan(cong_ty);
            let cty_md = doc_tep_neu_co(&self.bai_hoc_dir.join("cty").join(format!("{slug}.md")));
            if !cty_md.is_empty() {
                out.push_str("\n## Quy tac rieng cong ty\n");
                out.push_str(&cty_md);
            }
        }
        out
    }

    pub fn dong_cong_ty(&self) -> Vec<MucCongTy> {
        ds_cong_ty_gia()
    }

    pub fn goi_y_cong_ty(&self, tim: &str) -> Vec<MucCongTy> {
        goi_y_cong_ty_gia(tim)
    }

    pub fn catalog_csv(&self) -> String {
        crate::fname_store::read_lines(&self.fname_dir, "catalog", None).join("
")
    }

    pub fn tv_min_rows(&self) -> Vec<crate::qc_rules::DongTvMin> {
        doc_tv(&crate::fname_store::read_lines(&self.fname_dir, "trav_90", None).join("
"))
    }

    pub fn trav(&self) -> TraVCalculator {
        TraVCalculator::load(&self.fname_dir, None)
    }

    pub fn kiem_python(&self) -> Result<(String, bool), String> {
        let py = self
            .python_exe()
            .ok_or_else(|| "Không tìm thấy Python trên máy".to_string())?;
        // ezdxf đã có thì nhớ cả phiên (import ezdxf ~0.4 s); chưa có thì kiểm lại mỗi lần (vừa cài xong)
        static CO_EZDXF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if CO_EZDXF.load(std::sync::atomic::Ordering::Relaxed) {
            return Ok((py, true));
        }
        let ok_ezdxf = crate::lenh_an(&py)
            .args(["-c", "import ezdxf; print(ezdxf.__version__)"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if ok_ezdxf {
            CO_EZDXF.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        Ok((py, ok_ezdxf))
    }

    pub fn cai_ezdxf(&self) -> Result<String, String> {
        let py = self
            .python_exe()
            .ok_or_else(|| "Không tìm thấy Python trên máy".to_string())?;
        let out = crate::lenh_an(&py)
            .args(["-m", "pip", "install", "ezdxf", "matplotlib"])
            .output()
            .map_err(|e| format!("Lỗi chạy pip: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).to_string());
        }
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    }

    pub fn thu_vien_dirs(&self) -> Vec<String> {
        let mut dirs = Vec::new();
        let tv_goc = self.ve_dxf_dir.join("thu_vien");
        if tv_goc.is_dir() {
            dirs.push(tv_goc.to_string_lossy().to_string());
        }
        let tu_ai = self.ai_data_dir.join("thu_vien");
        if tu_ai.is_dir() {
            dirs.push(tu_ai.to_string_lossy().to_string());
        }
        if dirs.is_empty() {
            dirs.push(tv_goc.to_string_lossy().to_string());
        }
        dirs
    }

    pub fn moi_truong_dxf(&self) -> String {
        let p = self
            .goc_ohta
            .join("_apps")
            .join("OhtaTeams")
            .join("data")
            .join("quy_chuan")
            .join("4_trien_khai")
            .join("moi_truong")
            .join("moi-truong-ve.dxf");
        p.to_string_lossy().to_string()
    }

    pub fn danh_sach_mau(&self) -> Result<Value, String> {
        let (py, _) = self.kiem_python()?;
        let ve_py = self.ve_dxf_dir.join("ve.py");
        if !ve_py.is_file() {
            return Err(format!("Không thấy {}", ve_py.display()));
        }
        let dirs = self.thu_vien_dirs();
        let out = crate::lenh_an(&py)
            .arg(&ve_py)
            .arg("--thu-vien")
            .args(&dirs)
            .current_dir(&self.ve_dxf_dir)
            .output()
            .map_err(|e| format!("Lỗi chạy ve.py --thu-vien: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).to_string());
        }
        let txt = String::from_utf8_lossy(&out.stdout);
        serde_json::from_str::<Value>(&txt)
            .map_err(|e| format!("ve.py --thu-vien không trả JSON: {e}"))
    }

    pub fn ten_da_co(&self) -> Vec<String> {
        let mut names = Vec::new();
        let Ok(val) = self.danh_sach_mau() else {
            return names;
        };
        let arr_opt = match &val {
            Value::Array(a) => Some(a.as_slice()),
            Value::Object(m) => m.get("mau").and_then(|v| v.as_array()).map(|v| v.as_slice()),
            _ => None,
        };
        if let Some(arr) = arr_opt {
            for item in arr {
                if let Some(t) = item.get("ten").and_then(|v| v.as_str()) {
                    names.push(t.to_string());
                }
            }
        }
        names
    }

    pub fn ve_thu_mau(
        &self,
        mau: &str,
        tham_so_json: &str,
        out_dir: &Path,
    ) -> Result<(Option<PathBuf>, Option<PathBuf>, String), String> {
        let (py, has_ezdxf) = self.kiem_python()?;
        if !has_ezdxf {
            return Err("Python chưa cài ezdxf — nhấn Cài đặt để cài tự động".into());
        }
        fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
        let params: Value = serde_json::from_str(tham_so_json)
            .map_err(|e| format!("Tham số JSON lỗi: {e}"))?;

        let x_val = params
            .get("x")
            .or_else(|| params.get("W"))
            .or_else(|| params.get("w"))
            .cloned()
            .unwrap_or_else(|| json!(300.0));
        let y_val = params
            .get("y")
            .or_else(|| params.get("H"))
            .or_else(|| params.get("h"))
            .cloned()
            .unwrap_or_else(|| json!(200.0));

        let viec = json!({
            "moi_truong": self.moi_truong_dxf(),
            "thu_muc_ra": out_dir,
            "thu_vien": self.thu_vien_dirs(),
            "chi_hinh": true,
            "tam": [{
                "bango": mau,
                "bien_dang": mau,
                "tham_so": params,
                "x": x_val,
                "y": y_val,
            }]
        });
        let viec_path = out_dir.join("VIEC.json");
        fs::write(&viec_path, serde_json::to_string_pretty(&viec).unwrap())
            .map_err(|e| e.to_string())?;

        let ve_py = self.ve_dxf_dir.join("ve.py");
        let out = crate::lenh_an(&py)
            .arg(&ve_py)
            .arg(&viec_path)
            .current_dir(&self.ve_dxf_dir)
            .output()
            .map_err(|e| format!("Lỗi chạy ve.py: {e}"))?;
        let stdout = String::from_utf8_lossy(&out.stdout).to_string();
        let stderr = String::from_utf8_lossy(&out.stderr).to_string();
        if !out.status.success() {
            return Err(format!("ve.py lỗi:\n{stderr}\n{stdout}"));
        }

        let mut dxf: Option<PathBuf> = None;
        let mut png: Option<PathBuf> = None;
        if let Ok(v) = serde_json::from_str::<Value>(&stdout) {
            if let Some(first) = v
                .get("ket_qua")
                .and_then(|k| k.as_array())
                .and_then(|a| a.first())
            {
                if let Some(loi) = first.get("loi").and_then(|x| x.as_str()) {
                    if !loi.trim().is_empty() {
                        return Err(loi.to_string());
                    }
                }
                dxf = first
                    .get("tep")
                    .and_then(|x| x.as_str())
                    .map(PathBuf::from)
                    .filter(|p| p.is_file());
                png = first
                    .get("anh")
                    .and_then(|x| x.as_str())
                    .map(PathBuf::from)
                    .filter(|p| p.is_file());
            }
        }
        if dxf.is_none() {
            dxf = find_first_with_ext(out_dir, "dxf");
        }
        if png.is_none() {
            png = find_first_with_ext(out_dir, "png");
        }
        Ok((dxf, png, stdout))
    }

    pub async fn tiep_nhan_don(
        &self,
        don: &DonTeams,
        thu_muc_don: &Path,
        tep_teams: &[TepDinhKem],
        graph: Option<&GraphClient>,
        list_url: &str,
        queue: Option<&HangAiQueue>,
    ) -> Result<TiepNhan, String> {
        crate::ai_don::chuyen_cau_truc_cu(thu_muc_don, &don.title);
        let goc_dir = thu_muc_don.join("ai").join("goc");
        let ho_so_dir = thu_muc_don.join("ai").join("ho_so");
        fs::create_dir_all(&goc_dir).map_err(|e| e.to_string())?;
        fs::create_dir_all(&ho_so_dir).map_err(|e| e.to_string())?;

        if let Some(q) = queue {
            q.ghi_nhat_ky(
                PhongAi::Phong1TiepNhan.nhan(),
                &don.title,
                &format!("Tiếp nhận {} tệp từ Teams / thư mục đơn...", tep_teams.len()),
                false,
            );
        }

        let mut tep_list: Vec<TepDon> = Vec::new();
        if let (Some(g), false) = (graph, list_url.trim().is_empty()) {
            for t in tep_teams {
                let dst = goc_dir.join(ten_an_toan(&t.ten));
                if !dst.exists() {
                    if let Err(e) = g.tai_tep(list_url, &don.id, t, Some(goc_dir.as_path())).await {
                        if let Some(q) = queue {
                            q.ghi_nhat_ky(
                                PhongAi::Phong1TiepNhan.nhan(),
                                &don.title,
                                &format!("Không tải được {}: {e}", t.ten),
                                true,
                            );
                        }
                        continue;
                    }
                }
                let hash = ma_bam_file(&dst).unwrap_or_default();
                tep_list.push(TepDon {
                    ten: t.ten.clone(),
                    nguon: "teams".into(),
                    loai: xep_loai(&t.ten).to_string(),
                    ma_bam: hash,
                });
            }
        }

        // DWG khách → DXF cạnh nó ngay khi tải (ADR 0013), để AI đọc toạ độ mà không phải tự chuyển
        if let Some(chuyen) = CHUYEN_DWG.get() {
            for c in chuyen(&goc_dir) {
                match queue {
                    Some(q) => q.ghi_nhat_ky(PhongAi::Phong1TiepNhan.nhan(), &don.title, &c, true),
                    None => eprintln!("{}: {c}", don.title),
                }
            }
        }

        if let Ok(entries) = fs::read_dir(&goc_dir) {
            for e in entries.flatten() {
                let p = e.path();
                if !p.is_file() {
                    continue;
                }
                let fname = p
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                if tep_list.iter().any(|x| ten_an_toan(&x.ten) == fname) {
                    continue;
                }
                let hash = ma_bam_file(&p).unwrap_or_default();
                tep_list.push(TepDon {
                    ten: fname.clone(),
                    nguon: "local".into(),
                    loai: xep_loai(&fname).to_string(),
                    ma_bam: hash,
                });
            }
        }

        let cty_names: Vec<String> = self.dong_cong_ty().into_iter().map(|c| c.ten).collect();
        let tn = TiepNhan {
            loai_don: doan_loai_don(&don.tat_ca).to_string(),
            cong_ty: doan_cong_ty(&don.tat_ca, &cty_names),
            ban_nhap_bango: String::new(),
            cong_ty_cot: crate::intake::cot_cong_ty(&don.tat_ca),
            cong_ty_gia: String::new(),
            chu_y: crate::intake::cot_chu_y(&don.tat_ca),
            tep: tep_list,
        };
        let mut tn = giu_phan_nguoi_sua(tn, doc_tiep_nhan_don(thu_muc_don));
        // đơn đã ghi Công ty (cấp 1) thì đó là công ty tính giá
        let cap1 = crate::intake::cot_cong_ty_cap1(&don.tat_ca);
        if !cap1.is_empty() {
            tn.cong_ty_gia = cap1;
        }
        luu_tiep_nhan_don(thu_muc_don, &tn)?;
        Ok(tn)
    }

    /// Nút "Thư mục" / "Môi trường AI" (C#: TaoMoiTruongAi): tạo thư mục đơn, tải tệp đính kèm về ai\goc,
    /// gộp `<mã>-番号.PDF` khi chưa có (bản đã có có thể đã ghi bango tay → không ghi đè). Không gọi AI.
    /// Trả (số tệp trong goc, có vừa gộp bango, các lỗi).
    pub async fn tao_thu_muc_don(&self, don: &DonTeams, tm: &Path, gc: &GraphClient, list_url: &str, list_id: &str) -> Result<(usize, bool, Vec<String>), String> {
        tao_moi_truong_ai(tm)?;
        let tep = gc.tep_cua_don(list_url, list_id, &don.id).await.map_err(|e| format!("không đọc được tệp đính kèm: {e}"))?;
        let mut tn = self.tiep_nhan_don(don, tm, &tep, Some(gc), list_url, None).await?;
        let goc = tm.join("ai").join("goc");
        let mut loi: Vec<String> = tep.iter().filter(|t| !goc.join(ten_an_toan(&t.ten)).is_file()).map(|t| format!("không tải được {}", t.ten)).collect();
        if CHUYEN_DWG.get().is_some() {
            loi.extend(dwg_chua_co_dxf(&goc).into_iter().map(|t| format!("không chuyển được {t} sang DXF")));
        }
        let ra = tm.join(crate::intake::ten_bango(&ten_thu_muc(tm)));
        let pdf: Vec<PathBuf> = thu_tu_bango(&tn.tep).iter().map(|t| goc.join(ten_an_toan(&t.ten))).filter(|p| p.is_file()).collect();
        let mut da_gop = false;
        // thiếu tệp gốc thì chưa gộp, kẻo bango thiếu trang mà lần sau không gộp lại
        if !ra.exists() && !pdf.is_empty() && loi.is_empty() {
            match self.gop_bango(tm, &pdf) {
                Ok(p) => {
                    da_gop = true;
                    tn.ban_nhap_bango = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    luu_tiep_nhan_don(tm, &tn)?;
                }
                Err(e) => loi.push(format!("không gộp được 番号.PDF: {e}")),
            }
        }
        // lúc lấy đơn: công ty mới thì báo để thêm vào database (so bằng code, không AI)
        loi.extend(crate::pricing::canh_bao_cong_ty_moi(&self.dong_cong_ty(), &crate::intake::cot_cong_ty_cap1(&don.tat_ca)));
        Ok((tn.tep.len(), da_gop, loi))
    }

    pub fn gop_bango(&self, thu_muc_don: &Path, pdfs: &[PathBuf]) -> Result<PathBuf, String> {
        let ra = thu_muc_don.join(crate::intake::ten_bango(&ten_thu_muc(thu_muc_don)));
        let py = self.python_exe();
        gop_pdf(pdfs, &ra, py.as_deref())?;
        Ok(ra)
    }

    pub async fn doc_ban_ve(
        &self,
        thu_muc_don: &Path,
        title: &str,
        cong_ty: &str,
        queue: Option<&HangAiQueue>,
    ) -> Result<ChiTiet, String> {
        let tn = doc_tiep_nhan_don(thu_muc_don).unwrap_or_default();
        let goc_dir = thu_muc_don.join("ai").join("goc");
        let mut ct = doc_chi_tiet_don(thu_muc_don).unwrap_or_default();
        let mut quy_chuan_full = self.quy_chuan();
        let qc_doc = self.quy_chuan_doc();
        if !qc_doc.is_empty() {
            quy_chuan_full.push_str("\n\n");
            quy_chuan_full.push_str(&qc_doc);
        }
        let bh = self.doc_bai_hoc(cong_ty);
        if !bh.is_empty() {
            quy_chuan_full.push_str("\n\n");
            quy_chuan_full.push_str(&bh);
        }
        let cfg = doc_cau_hinh_ai();
        let dau_vao = dau_vao_doc(cong_ty) + &khoi_chu_y(&tn.chu_y);
        let mut tam_moi: Vec<TamAi> = Vec::new();
        let mut tep_doc_lai = HashSet::new();
        let sorted_files = thu_tu_bango(&tn.tep);

        for tep in sorted_files.iter().filter(|t| t.loai == LOAI_TEP_BAN_VE) {
            let path = goc_dir.join(ten_an_toan(&tep.ten));
            if !path.is_file() {
                continue;
            }
            if ct.ma_bam_da_doc.get(&tep.ten) == Some(&tep.ma_bam) && !tep.ma_bam.is_empty() {
                continue;
            }
            tep_doc_lai.insert(tep.ten.clone());

            let ext = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if let Some(q) = queue {
                q.ghi_nhat_ky(
                    PhongAi::Phong2KiemTra.nhan(),
                    title,
                    &format!("Đang đọc tệp {}...", tep.ten),
                    false,
                );
            }

            let mut pdf_b64_owned = String::new();
            let mut dxf_sum_owned = String::new();
            if ext == "dxf" {
                let dxf = doc_dxf_file(&path)?;
                dxf_sum_owned = tom_tat(&tep.ten, &dxf);
            } else if ext == "pdf" {
                let bytes = fs::read(&path).map_err(|e| e.to_string())?;
                pdf_b64_owned = B64.encode(bytes);
            } else {
                // Ảnh rời: gửi qua phong-to / text + base64 PNG ở user block
                let img_b64 = image_to_png_b64(&path)?;
                let mut body_val: Value = serde_json::from_str(&body_doc(
                    &cfg.model,
                    LOI_DAN_DOC,
                    &quy_chuan_full,
                    &tep.ten,
                    None,
                    None,
                    Some(&dau_vao),
                ))
                .map_err(|e| e.to_string())?;
                if let Some(content) = body_val
                    .get_mut("messages")
                    .and_then(|m| m.get_mut(0))
                    .and_then(|m| m.get_mut("content"))
                    .and_then(|c| c.as_array_mut())
                {
                    content.insert(0, crate::ai_schema::anh_khoi(&img_b64));
                }
                let body_str = serde_json::to_string(&body_val).unwrap_or_default();
                let suy_cb = queue_thinking_cb(queue.cloned());
                let resp = gui_ai(Some(&self.goc_ohta), Some(2), &body_str, &[path.clone()], suy_cb).await?;
                let kq = doc_phan_hoi_doc(&resp, &tep.ten);
                if let Some(err) = kq.loi {
                    return Err(err);
                }
                ct.token_vao += kq.usage.vao;
                ct.token_ra += kq.usage.ra;
                ct.tien += kq.usage.tien_usd(&cfg.model);
                ct.ma_bam_da_doc.insert(tep.ten.clone(), tep.ma_bam.clone());
                tam_moi.extend(nhan_phan_hoi_doc(&mut ct, kq, &tep.ten));
                continue;
            }

            let body = body_doc(
                &cfg.model,
                LOI_DAN_DOC,
                &quy_chuan_full,
                &tep.ten,
                if pdf_b64_owned.is_empty() { None } else { Some(pdf_b64_owned.as_str()) },
                if dxf_sum_owned.is_empty() { None } else { Some(dxf_sum_owned.as_str()) },
                Some(&dau_vao),
            );
            let suy_cb = queue_thinking_cb(queue.cloned());
            let resp = gui_ai(Some(&self.goc_ohta), Some(2), &body, &[path.clone()], suy_cb).await?;
            let kq = doc_phan_hoi_doc(&resp, &tep.ten);
            if let Some(err) = kq.loi {
                return Err(err);
            }
            ct.token_vao += kq.usage.vao;
            ct.token_ra += kq.usage.ra;
            ct.tien += kq.usage.tien_usd(&cfg.model);
            ct.ma_bam_da_doc.insert(tep.ten.clone(), tep.ma_bam.clone());
            tam_moi.extend(nhan_phan_hoi_doc(&mut ct, kq, &tep.ten));
        }

        ct.tam = gop_tam(&ct.tam, tam_moi, &tep_doc_lai);
        let _ = self.kiem_luat(thu_muc_don, &mut ct);
        luu_chi_tiet_don(thu_muc_don, &ct)?;
        ghi_ho_so_md(
            &thu_muc_don.join("ai").join("ho_so"),
            title,
            cong_ty,
            Some(&tn),
            &ct,
            doc_trien_khai_don(thu_muc_don).as_ref(),
        )?;
        Ok(ct)
    }

    /// Luật + hồ sơ md đúng bản C# (`ai_don::kiem_luat`). Trả vấn đề sau khi gộp.
    pub fn kiem_luat(&self, thu_muc_don: &Path, ct: &mut ChiTiet) -> Vec<VanDe> {
        crate::ai_don::kiem_luat(&self.goc_ohta, ct, thu_muc_don, &ten_thu_muc(thu_muc_don))
            .map(|kt| kt.van_de)
            .unwrap_or_default()
    }

    pub async fn doc_phong_to(
        &self,
        thu_muc_don: &Path,
        tam_idx: usize,
        png_path: &Path,
        queue: Option<&HangAiQueue>,
    ) -> Result<ChiTiet, String> {
        let mut ct = doc_chi_tiet_don(thu_muc_don)
            .ok_or_else(|| "Chưa có chi_tiet.json".to_string())?;
        if tam_idx >= ct.tam.len() {
            return Err("Chỉ số tấm vượt quá danh sách".into());
        }
        let b64 = image_to_png_b64(png_path)?;
        let cfg = doc_cau_hinh_ai();
        let dau_vao = dau_vao_phong_to(&ct.tam[tam_idx], &[], &ct.nghi_van) + &chu_y_don(thu_muc_don);
        let body = body_phong_to(&cfg.model, &self.quy_chuan_doc(), &b64, &dau_vao);
        let suy_cb = queue_thinking_cb(queue.cloned());
        let resp = gui_ai(
            Some(&self.goc_ohta),
            Some(2),
            &body,
            &[png_path.to_path_buf()],
            suy_cb,
        )
        .await?;
        let ph = doc_phan_hoi_phong_to(&resp);
        if let Some(err) = ph.loi {
            return Err(err);
        }
        ct.token_vao += ph.usage.vao;
        ct.token_ra += ph.usage.ra;
        ct.tien += ph.usage.tien_usd(&cfg.model);
        if let Some(ref map) = ph.nd {
            let _ = ap_dung_phong_to(&mut ct.tam[tam_idx], map);
        }
        luu_chi_tiet_don(thu_muc_don, &ct)?;
        Ok(ct)
    }

    pub async fn cap_nhat_theo_tra_loi(
        &self,
        thu_muc_don: &Path,
        title: &str,
        cong_ty: &str,
        queue: Option<&HangAiQueue>,
    ) -> Result<ChiTiet, String> {
        let mut ct = doc_chi_tiet_don(thu_muc_don)
            .ok_or_else(|| "Chưa có chi_tiet.json".to_string())?;
        let da_tl = cau_da_tra_loi(&ct);
        if da_tl.is_empty() {
            return Ok(ct);
        }
        let cfg = doc_cau_hinh_ai();
        let dau_vao = dau_vao_cap_nhat(&ct, &da_tl, title, cong_ty) + &chu_y_don(thu_muc_don);
        let body = body_cap_nhat(&dau_vao, &cfg.model, Some(&self.quy_chuan()));
        let suy_cb = queue_thinking_cb(queue.cloned());
        let resp = gui_ai(Some(&self.goc_ohta), Some(2), &body, &[], suy_cb).await?;
        let (res, usage) = doc_phan_hoi_cap_nhat(&resp);
        ct.token_vao += usage.vao;
        ct.token_ra += usage.ra;
        ct.tien += usage.tien_usd(&cfg.model);
        let kq = res?;
        ap_dung_cap_nhat(&mut ct, &kq);
        let _ = self.kiem_luat(thu_muc_don, &mut ct);
        luu_chi_tiet_don(thu_muc_don, &ct)?;
        Ok(ct)
    }

    pub async fn kiem_lai_ai(
        &self,
        thu_muc_don: &Path,
        title: &str,
        cong_ty: &str,
        queue: Option<&HangAiQueue>,
    ) -> Result<KiemTra, String> {
        let mut ct = doc_chi_tiet_don(thu_muc_don)
            .ok_or_else(|| "Chưa có chi_tiet.json".to_string())?;
        let cfg = doc_cau_hinh_ai();
        let refs: Vec<&TamAi> = ct.tam.iter().collect();
        let dau_vao = dau_vao_kt(title, cong_ty, &refs, &ct.nghi_van, &ct.nghi_van) + &chu_y_don(thu_muc_don);
        let body = body_kt(
            &cfg.model,
            &self.quy_chuan(),
            None,
            &dau_vao,
            None,
            Some(LOI_DAN_KT_CHU),
        );
        let suy_cb = queue_thinking_cb(queue.cloned());
        let resp = gui_ai(Some(&self.goc_ohta), Some(2), &body, &[], suy_cb).await?;
        let kq = doc_phan_hoi_kt(&resp, "kiem_lai");
        if let Some(err) = kq.loi {
            return Err(err);
        }
        ct.nghi_van = gop_van_de(&ct.nghi_van, kq.van_de.clone());
        luu_chi_tiet_don(thu_muc_don, &ct)?;
        let mut kt = doc_kiem_tra_don(thu_muc_don).unwrap_or_default();
        kt.van_de = ct.nghi_van.clone();
        kt.token_vao += kq.usage.vao;
        kt.token_ra += kq.usage.ra;
        kt.tien += kq.usage.tien_usd(&cfg.model);
        luu_kiem_tra_don(thu_muc_don, &kt)?;
        Ok(kt)
    }

    pub async fn rut_bai_hoc(
        &self,
        thu_muc_don: &Path,
        title: &str,
        cong_ty: &str,
        truoc: &ChiTiet,
        sau: &ChiTiet,
        queue: Option<&HangAiQueue>,
    ) -> Result<Vec<DeXuatBaiHoc>, String> {
        let sua = cac_cho_sua(truoc, sau);
        if sua.is_empty() {
            return Ok(Vec::new());
        }
        let existing_md = self.doc_bai_hoc(cong_ty);
        let da_co = cac_bai_hoc(&existing_md, None);
        let cfg = doc_cau_hinh_ai();
        let dau_vao = dau_vao_bai_hoc(title, sau, &sua, &da_co, cong_ty);
        let body = body_bai_hoc(&dau_vao, &cfg.model, Some(&self.quy_chuan()));
        let suy_cb = queue_thinking_cb(queue.cloned());
        let resp = gui_ai(Some(&self.goc_ohta), Some(2), &body, &[], suy_cb).await?;
        let (res, _) = doc_phan_hoi_bai_hoc(&resp);
        let ds = res?;
        if let Some(mut ct) = doc_chi_tiet_don(thu_muc_don) {
            ct.bai_hoc.extend(ds.clone());
            let _ = luu_chi_tiet_don(thu_muc_don, &ct);
        }
        Ok(ds)
    }

    pub fn them_bai_hoc(&self, bh: &DeXuatBaiHoc) -> Result<PathBuf, String> {
        let rel = bh.tep.trim().replace('/', "\\");
        let path = if rel.is_empty() {
            self.bai_hoc_dir.join("quy_chuan.md")
        } else {
            self.bai_hoc_dir.join(rel)
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let old = doc_tep_neu_co(&path);
        let next = ap_dung_bai_hoc(&old, &bh.muc, &bh.noi_dung);
        fs::write(&path, next).map_err(|e| e.to_string())?;
        Ok(path)
    }

    /// Triển khai + trải phẳng đúng bản C# (`ai_don::tao_trien_khai` rồi `tinh_lai`); ghi trien_khai.json, `ai\<đơn>-ai.csv`.
    pub fn tao_trien_khai(&self, thu_muc_don: &Path, title: &str, ct: &ChiTiet) -> KetQuaTrienKhai {
        let mut ct = ct.clone();
        let mut kq = crate::ai_don::tao_trien_khai(&mut ct, thu_muc_don).unwrap_or_default();
        crate::ai_don::tinh_lai(&self.goc_ohta, &ct, &mut kq, title, thu_muc_don);
        kq
    }

    /// Tính lại trải phẳng (giữ V / biên dạng người đã chọn trong `tk`).
    pub fn tinh_lai(&self, ct: &ChiTiet, tk: &mut KetQuaTrienKhai, _title: &str) {
        crate::ai_don::tinh_lai_khong_ghi(&self.goc_ohta, ct, tk);
    }

    /// Vẽ DXF (`ve.py`) rồi gom `<đơn>-s.dxf` (`gom_s.py`) như phòng 3 bản C#.
    pub fn ve_ban_ve(
        &self,
        thu_muc_don: &Path,
        title: &str,
        ct: &ChiTiet,
        tk: &KetQuaTrienKhai,
    ) -> Result<VeBanVeKetQua, String> {
        let ds: Vec<(usize, TamTrienKhai)> = ct
            .tam
            .iter()
            .enumerate()
            .filter(|(_, t)| t.moi)
            .filter_map(|(i, t)| tk.tam.iter().find(|x| x.khoa == t.khoa()).map(|x| (i, x.clone())))
            .collect();
        let mut nhat_ky = String::new();
        let ve = crate::ai_don::ve_ban_ve(
            &self.goc_ohta,
            ct,
            &ds,
            title,
            thu_muc_don,
            &mut |s: &str| {
                nhat_ky.push_str(s);
                nhat_ky.push('\n');
            },
            false,
            false,
        )?;
        let mut loi_ve: Vec<String> = ve.iter().filter_map(|k| k.loi.as_ref().map(|l| format!("{}: {l}", k.bango))).collect();
        match crate::ai_don::gom_s(&self.goc_ohta, thu_muc_don, title) {
            Ok(s) => nhat_ky.push_str(&format!("Gom: {s}\n")),
            Err(e) => loi_ve.push(e),
        }
        Ok(VeBanVeKetQua {
            csv_path: Some(crate::ai_don::file_csv(thu_muc_don, title)),
            dxf_files: ve.iter().filter_map(|k| k.tep.as_ref().map(PathBuf::from)).collect(),
            png_files: ve.iter().filter_map(|k| k.anh.as_ref().map(PathBuf::from)).collect(),
            py_files: ve.iter().map(|k| crate::ai_don::tep_ma_tam(thu_muc_don, &k.bango)).filter(|p| p.is_file()).collect(),
            loi_ve,
            stdout: nhat_ky,
        })
    }

    /// Gom ai\ban_ve\*.dxf → `<đơn>-s.dxf` (bản sửa tay → "(2)").
    pub fn gom_s(
        &self,
        thu_muc_don: &Path,
        title: &str,
        _ds: &[(&TamAi, &TamTrienKhai)],
    ) -> Result<PathBuf, String> {
        crate::ai_don::gom_s(&self.goc_ohta, thu_muc_don, title).map(PathBuf::from)
    }

    pub async fn tinh_chinh_tam(
        &self,
        thu_muc_don: &Path,
        bango_ten: &str,
        yeu_cau: &str,
        queue: Option<&HangAiQueue>,
    ) -> Result<KetQuaTinhChinh, String> {
        let bv_dir = crate::ai_don::thu_muc_ban_ve(thu_muc_don);
        let py_path = crate::ai_don::tep_ma_tam(thu_muc_don, bango_ten);
        let ma_hien_tai = doc_tep_neu_co(&py_path);
        if ma_hien_tai.is_empty() {
            return Err(format!("Chưa có file mã {}", py_path.display()));
        }
        let bak_path = crate::ai_don::tep_ma_tam_backup(thu_muc_don, bango_ten);
        let _ = fs::write(&bak_path, &ma_hien_tai);

        let dxf_png = bv_dir.join(format!("{bango_ten}.png"));
        let dxf_b64 = if dxf_png.is_file() {
            image_to_png_b64(&dxf_png).ok()
        } else {
            None
        };
        let cfg = doc_cau_hinh_ai();
        let dau_vao =
            crate::ai_refine::dau_vao_tinh_chinh(bango_ten, yeu_cau, &ma_hien_tai, "", None) + &chu_y_don(thu_muc_don);
        let body = body_tinh_chinh(
            &dau_vao,
            None,
            dxf_b64.as_deref(),
            &cfg.model,
            Some(&self.quy_chuan()),
        );
        let suy_cb = queue_thinking_cb(queue.cloned());
        let resp = gui_ai(Some(&self.goc_ohta), Some(3), &body, &[], suy_cb).await?;
        let (res, _) = doc_phan_hoi_tinh_chinh(&resp);
        let kq = res?;
        kiem_ma_tam(&kq.ma_moi)?;
        fs::write(&py_path, crate::ai_don::giu_dau_so_lieu(&ma_hien_tai, &kq.ma_moi)).map_err(|e| e.to_string())?;
        Ok(kq)
    }

    pub fn hoan_tac_tam(&self, thu_muc_don: &Path, bango_ten: &str) -> Result<bool, String> {
        let py_path = crate::ai_don::tep_ma_tam(thu_muc_don, bango_ten);
        let bak_path = crate::ai_don::tep_ma_tam_backup(thu_muc_don, bango_ten);
        if !bak_path.is_file() {
            return Ok(false);
        }
        fs::copy(&bak_path, &py_path).map_err(|e| e.to_string())?;
        let _ = fs::remove_file(&bak_path);
        Ok(true)
    }

    pub async fn de_xuat_mau(
        &self,
        thu_muc_don: &Path,
        tam: &TamAi,
        tk: &TamTrienKhai,
        queue: Option<&HangAiQueue>,
    ) -> Result<MauMoi, String> {
        let cfg = doc_cau_hinh_ai();
        let da_co = self.ten_da_co();
        let mau_vd = doc_tep_neu_co(&self.ve_dxf_dir.join("thu_vien").join("4canh.py"));
        let dau_vao = dau_vao_mau_moi(tam, tk, &da_co, &mau_vd) + &chu_y_don(thu_muc_don);
        let qc = self.quy_chuan();
        let qc_opt = if qc.trim().is_empty() { None } else { Some(qc.as_str()) };
        let body = body_mau_moi(&cfg.model, qc_opt, None, &dau_vao);
        let suy_cb = queue_thinking_cb(queue.cloned());
        let resp = gui_ai(Some(&self.goc_ohta), Some(3), &body, &[], suy_cb).await?;
        Ok(doc_mau_moi(&resp, &da_co))
    }

    pub fn them_vao_thu_vien(&self, ten_mau: &str, ma_py: &str) -> Result<PathBuf, String> {
        kiem_mau(ten_mau, ma_py, &self.ten_da_co())?;
        let dst_dir = self.ve_dxf_dir.join("thu_vien").join("tu_ai");
        fs::create_dir_all(&dst_dir).map_err(|e| e.to_string())?;
        let dst = dst_dir.join(format!("{}.py", ten_an_toan(ten_mau)));
        fs::write(&dst, ma_py).map_err(|e| e.to_string())?;
        Ok(dst)
    }

    /// Đóng gói `<mã>.zip` ở thư mục đơn (trừ ai\, bản "(2)", zip cũ) như lệnh gửi check.
    pub fn dong_goi_ban_ve(&self, thu_muc_don: &Path, title: &str) -> Result<PathBuf, String> {
        crate::tin_chuoi_don::dong_goi(thu_muc_don, &ten_an_toan(title))
    }

    // ==================== Thử nhanh (Quick Lab) — chung thư mục với bản C# / tab CAD 05_AI ====================

    pub fn thu_muc_thu_nhanh_goc(&self) -> PathBuf {
        crate::ai_don::thu_muc_thu_nhanh()
    }

    pub fn cac_lan_thu(&self) -> Vec<ThuNhanhInfo> {
        let bg = crate::unfold::bango(crate::ai_don::TEN_THU_NHANH, 1);
        crate::ai_don::cac_lan_thu()
            .into_iter()
            .map(|dir| {
                let bv = crate::ai_don::thu_muc_ban_ve(&dir);
                let dxf = fs::read_dir(&bv)
                    .ok()
                    .into_iter()
                    .flat_map(|rd| rd.flatten().map(|e| e.path()))
                    .filter(|p| {
                        let n = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
                        n.starts_with(&bg.to_lowercase()) && n.ends_with(".dxf")
                    })
                    .max_by_key(|p| fs::metadata(p).and_then(|m| m.modified()).ok());
                let png = dxf.as_ref().map(|d| d.with_extension("png")).filter(|p| p.is_file());
                let co = |p: PathBuf| p.is_file().then_some(p);
                ThuNhanhInfo {
                    ten: dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
                    anh_goc: co(crate::ai_don::tep_ho_so(&dir, &bg, ".png")),
                    dxf,
                    png,
                    py: co(crate::ai_don::tep_ma_tam(&dir, &bg)),
                    ho_so_json: co(crate::ai_don::file_chi_tiet(&dir)),
                    thu_muc: dir,
                }
            })
            .collect()
    }

    /// Lần thử mới từ một tệp PNG / PDF / DXF (tên lần thử = giờ tạo như bản C#; `_ten` bỏ qua).
    pub fn tao_thu_nhanh(
        &self,
        _ten: Option<&str>,
        tep_goc: Option<&Path>,
    ) -> Result<ThuNhanhInfo, String> {
        let tep = tep_goc.ok_or("Chọn tệp PNG / PDF / DXF để thử nhanh.")?;
        let dir = crate::ai_don::tao_thu_nhanh(&self.goc_ohta, tep)?;
        Ok(self
            .cac_lan_thu()
            .into_iter()
            .find(|x| x.thu_muc == dir)
            .unwrap_or(ThuNhanhInfo { ten: String::new(), thu_muc: dir, ..Default::default() }))
    }

    pub fn mo_ta_thu_nhanh(&self, dir: &Path) -> String {
        let Some(ct) = doc_chi_tiet_don(dir) else {
            return "Chưa đọc bản vẽ thử.".into();
        };
        let mut s = format!("Số tấm: {}\n", ct.tam.len());
        for t in &ct.tam {
            s.push_str(&format!(
                "- {} | M={} T={} Q={} KT={}\n",
                crate::qc_rules::ten_tam(t),
                t.m,
                t.t,
                t.q,
                t.kich_thuoc
            ));
        }
        s
    }
}

/// Đoạn 注意 của đơn để ghép vào đầu vào AI (chưa tiếp nhận / thử nhanh → "").
fn chu_y_don(thu_muc_don: &Path) -> String {
    khoi_chu_y(&doc_tiep_nhan_don(thu_muc_don).unwrap_or_default().chu_y)
}

/// Cột 注意 có thể sửa trên Teams sau khi tiếp nhận: lấy bản mới nhất trước khi gọi AI. Đơn chưa nạp (không có cột) thì giữ bản cũ.
pub fn cap_nhat_chu_y(thu_muc_don: &Path, don: &DonTeams) -> Result<(), String> {
    let moi = crate::intake::cot_chu_y(&don.tat_ca);
    match doc_tiep_nhan_don(thu_muc_don) {
        Some(mut tn) if !don.tat_ca.is_empty() && tn.chu_y != moi => {
            tn.chu_y = moi;
            luu_tiep_nhan_don(thu_muc_don, &tn)
        }
        _ => Ok(()),
    }
}

/// Nghi vấn + ghi chú chung của tệp vừa đọc thay bản cũ của tệp đó (mã nghi vấn = "ai|<tệp>|…"); trả các tấm đã gắn tên tệp.
fn nhan_phan_hoi_doc(ct: &mut ChiTiet, kq: crate::plate_spec::PhanHoiDoc, ten_tep: &str) -> Vec<TamAi> {
    let dau = format!("ai|{}|", ten_tep.to_lowercase());
    ct.nghi_van.retain(|v| !v.ma.starts_with(&dau));
    ct.nghi_van.extend(kq.van_de);
    ct.ghi_chu_don.insert(ten_tep.into(), kq.ghi_chu_don);
    let mut tam = kq.tam;
    for t in &mut tam {
        t.tep = ten_tep.into();
    }
    tam
}

pub fn doc_tiep_nhan_don(thu_muc_don: &Path) -> Option<TiepNhan> {
    crate::ai_don::doc_tiep_nhan(thu_muc_don)
}

/// Hàm chuyển mọi DWG trong `ai\goc` sang DXF (trả các cảnh báo). Exe có CadCraft cắm vào lúc khởi động
/// (`ohta_teams_cad::chuyen_dxf::tu_chuyen_thu_muc`); crate này không phụ thuộc CadCraft nên không gọi thẳng.
pub static CHUYEN_DWG: std::sync::OnceLock<fn(&Path) -> Vec<String>> = std::sync::OnceLock::new();

/// Tên các DWG trong `tm` chưa có `.dxf` cùng tên.
fn dwg_chua_co_dxf(tm: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(tm)
        .map(|r| r.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("dwg")) && !p.with_extension("dxf").is_file()).filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())).collect())
        .unwrap_or_default();
    v.sort();
    v
}

pub fn luu_tiep_nhan_don(thu_muc_don: &Path, tn: &TiepNhan) -> Result<(), String> {
    crate::ai_don::ghi_tiep_nhan_don(thu_muc_don, tn)
}

pub fn doc_chi_tiet_don(thu_muc_don: &Path) -> Option<ChiTiet> {
    crate::ai_don::doc_chi_tiet(thu_muc_don)
}

pub fn luu_chi_tiet_don(thu_muc_don: &Path, ct: &ChiTiet) -> Result<(), String> {
    crate::ai_don::ghi_chi_tiet_don(thu_muc_don, ct)
}

pub fn doc_kiem_tra_don(thu_muc_don: &Path) -> Option<KiemTra> {
    crate::ai_don::doc_kiem_tra(thu_muc_don)
}

pub fn luu_kiem_tra_don(thu_muc_don: &Path, kt: &KiemTra) -> Result<(), String> {
    crate::ai_don::ghi_kiem_tra_don(thu_muc_don, kt)
}

pub fn doc_trien_khai_don(thu_muc_don: &Path) -> Option<KetQuaTrienKhai> {
    crate::ai_don::doc_trien_khai(thu_muc_don)
}

pub fn luu_trien_khai_don(thu_muc_don: &Path, tk: &KetQuaTrienKhai) -> Result<(), String> {
    crate::ai_don::ghi_trien_khai_don(thu_muc_don, tk)
}

fn ten_thu_muc(thu_muc_don: &Path) -> String {
    crate::ai_don::ma_don_cua(thu_muc_don)
}

/// Tải lại tệp không xoá phần người đã chọn: công ty, công ty tính giá, loại đơn, loại từng tệp, 番号 đã gộp.
fn giu_phan_nguoi_sua(mut moi: TiepNhan, cu: Option<TiepNhan>) -> TiepNhan {
    let Some(cu) = cu else { return moi };
    if !cu.tep.is_empty() {
        moi.loai_don = cu.loai_don.clone(); // bản ghi trống do tạo thư mục sinh ra thì chưa ai chọn loại đơn
    }
    if !cu.cong_ty.is_empty() {
        moi.cong_ty = cu.cong_ty.clone();
    }
    if moi.cong_ty_cot.is_empty() {
        moi.cong_ty_cot = cu.cong_ty_cot.clone();
    }
    moi.cong_ty_gia = cu.cong_ty_gia.clone();
    moi.ban_nhap_bango = cu.ban_nhap_bango.clone();
    for t in &mut moi.tep {
        if let Some(c) = cu.tep.iter().find(|c| c.ten == t.ten) {
            t.loai = c.loai.clone();
        }
    }
    moi
}

pub fn tao_moi_truong_ai(thu_muc_don: &Path) -> Result<TiepNhan, String> {
    crate::ai_don::chuyen_cau_truc_cu(thu_muc_don, &ten_thu_muc(thu_muc_don));
    fs::create_dir_all(thu_muc_don.join("ai").join("goc")).map_err(|e| e.to_string())?;
    fs::create_dir_all(thu_muc_don.join("ai").join("ho_so")).map_err(|e| e.to_string())?;
    fs::create_dir_all(thu_muc_don.join("ai").join("ban_ve")).map_err(|e| e.to_string())?;
    if let Some(existing) = doc_tiep_nhan_don(thu_muc_don) {
        return Ok(existing);
    }
    let tn = TiepNhan::default();
    luu_tiep_nhan_don(thu_muc_don, &tn)?;
    Ok(tn)
}

/// Chuyển ảnh (PNG/JPG/BMP/TIFF) sang base64 PNG; giúp ảnh lớn tự thu nhỏ <= 1600px để tối ưu token AI.
pub fn image_to_png_b64(path: &Path) -> Result<String, String> {
    let img = ImageReader::open(path)
        .map_err(|e| format!("Không mở được ảnh {}: {e}", path.display()))?
        .decode()
        .map_err(|e| format!("Lỗi giải mã ảnh {}: {e}", path.display()))?;
    let resized = if img.width() > 1600 || img.height() > 1600 {
        img.thumbnail(1600, 1600)
    } else {
        img
    };
    let mut buf = std::io::Cursor::new(Vec::new());
    resized
        .write_to(&mut buf, image::ImageFormat::Png)
        .map_err(|e| format!("Lỗi nén PNG: {e}"))?;
    Ok(B64.encode(buf.into_inner()))
}

fn queue_thinking_cb(q: Option<HangAiQueue>) -> Option<Arc<dyn Fn(&str) + Send + Sync>> {
    q.map(|queue| -> Arc<dyn Fn(&str) + Send + Sync> {
        Arc::new(move |chunk: &str| {
            queue.them_suy_nghi(chunk);
        })
    })
}

fn doc_tep_neu_co(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

fn tim_goc_ohta(bat_dau: &Path) -> Option<PathBuf> {
    let mut cur = Some(bat_dau);
    while let Some(d) = cur {
        if d.join("01_Fname").is_dir() && d.join("_apps").join("OhtaTeams").is_dir() {
            return Some(d.to_path_buf());
        }
        cur = d.parent();
    }
    None
}

fn find_first_with_ext(dir: &Path, ext: &str) -> Option<PathBuf> {
    list_files_with_ext(dir, ext).into_iter().next()
}

fn list_files_with_ext(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let want = ext.to_ascii_lowercase();
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_file()
                && p.extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case(&want))
                    .unwrap_or(false)
            {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

pub fn kiem_nhanh_tam_co_ban(t: &TamAi) -> TamTrienKhai {
    tu_tam(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_xong_giu_nghi_van_va_ghi_chu_chung() {
        let vd = |ma: &str| crate::qc_rules::VanDe { ma: ma.into(), ..Default::default() };
        let mut ct = ChiTiet { nghi_van: vec![vd("ai|a.pdf||cu"), vd("ai|b.pdf||giu")], ..Default::default() };
        let kq = crate::plate_spec::PhanHoiDoc {
            tam: vec![TamAi::default()],
            van_de: vec![vd("ai|a.pdf||moi")],
            ghi_chu_don: "gc".into(),
            ..Default::default()
        };
        assert_eq!(nhan_phan_hoi_doc(&mut ct, kq, "A.pdf")[0].tep, "A.pdf");
        assert_eq!(ct.nghi_van.iter().map(|v| v.ma.as_str()).collect::<Vec<_>>(), ["ai|b.pdf||giu", "ai|a.pdf||moi"]);
        assert_eq!(ct.ghi_chu_don["A.pdf"], "gc");
    }

    #[test]
    fn chu_y_sua_sau_khi_tiep_nhan() {
        let dir = std::env::temp_dir().join(format!("ohta_chu_y_{}", std::process::id()));
        let don = |cot: &[(&str, &str)]| DonTeams { tat_ca: cot.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), ..Default::default() };
        tao_moi_truong_ai(&dir).unwrap();
        cap_nhat_chu_y(&dir, &don(&[("注意 (Chú Ý)", "参考130852-1")])).unwrap();
        cap_nhat_chu_y(&dir, &don(&[])).unwrap(); // đơn chưa nạp: giữ
        assert!(chu_y_don(&dir).contains("参考130852-1"));
        cap_nhat_chu_y(&dir, &don(&[("Title", "1")])).unwrap(); // người xoá chú ý
        assert_eq!(chu_y_don(&dir), "");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn tim_duoc_ai_workspace_trong_repo() {
        let ws = AiWorkspace::discover(Some(Path::new(env!("CARGO_MANIFEST_DIR"))));
        assert!(ws.fname_dir.is_dir(), "Phai thay 01_Fname");
        assert!(ws.ve_dxf_dir.join("ve.py").is_file(), "Phai thay ve.py");
    }
}

#[cfg(test)]
mod test_thu_muc_don {
    use super::*;

    fn t(ten: &str, loai: &str) -> TepDon {
        TepDon { ten: ten.into(), nguon: "teams".into(), loai: loai.into(), ma_bam: String::new() }
    }

    #[test]
    fn tai_lai_giu_phan_nguoi_chon() {
        let moi = || TiepNhan { loai_don: "moi".into(), cong_ty: "X".into(), tep: vec![t("a.pdf", "ban_ve")], ..Default::default() };
        let cu = TiepNhan { loai_don: "repeat".into(), cong_ty: "Y".into(), cong_ty_gia: "OTK".into(), ban_nhap_bango: "1-番号.PDF".into(), tep: vec![t("a.pdf", "khac")], ..Default::default() };
        let k = giu_phan_nguoi_sua(moi(), Some(cu));
        assert_eq!((k.loai_don.as_str(), k.cong_ty.as_str(), k.cong_ty_gia.as_str(), k.tep[0].loai.as_str()), ("repeat", "Y", "OTK", "khac"));
        assert_eq!(k.ban_nhap_bango, "1-番号.PDF");
        // bản ghi trống lúc tạo thư mục không lấn phần đoán từ đơn
        let k = giu_phan_nguoi_sua(moi(), Some(TiepNhan { loai_don: "khac".into(), ..Default::default() }));
        assert_eq!((k.loai_don.as_str(), k.cong_ty.as_str()), ("moi", "X"));
    }
}
