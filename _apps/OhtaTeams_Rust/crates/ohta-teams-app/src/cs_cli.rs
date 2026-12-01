//! Port 1:1 `_apps/OhtaTeams/Services/ThuNhanhCli.cs`: các cờ dòng lệnh của OhtaTeams.exe mà tab CAD (05_AI Photo-to-DXF),
//! xuất đơn và skill ohta-lamdon gọi. Giao thức stdout UTF-8, mỗi dòng:
//!   "@ chữ" tiến độ · "#TM thư mục" lần thử vừa tạo · "#KQ json" kết quả · "#LOI chữ" lỗi (mã thoát 1).
//! Lệnh: --thu-nhanh-moi TEP [--ghi-chu-tep F] [--tu-kiem] · --thu-nhanh-doc-lai TM [--ghi-chu-tep F] · --thu-nhanh-ve TM ·
//!       --thu-nhanh-dung-lai TM · --thu-nhanh-viet-mau TM · --thu-nhanh-tinh-chinh TM [--ghi-chu-tep F] · --thu-nhanh-hoan-tac TM ·
//!       --thu-nhanh-ds · --ve-lai TM · --xuat-don TM [công ty] · --nhan-don MÃ [--nguoi TÊN] [--thu] ·
//!       --gui-chuoi-don MÃ [--chu-tep F | --ai "<model>(<mức>)" [--tm TM]] [--tag TÊN]… [--tep TỆP]… [--thu] ·
//!       --gui-hoan-thanh MÃ [--tm TM] [--tag TÊN]… [--chu-tep F] [--da-tra-loi] [--thu]

use ohta_teams_ai::ai_don::{self, KetQuaVe, TEN_THU_NHANH};
use ohta_teams_ai::ai_don_ai;
use ohta_teams_ai::plate_spec::{can_xac_nhan, mau_thuan, TamAi};
use ohta_teams_ai::tin_chuoi_don;
use ohta_teams_ai::unfold::{bango, TamTrienKhai, CHUA_CO_MAU};
use ohta_teams_core::chat::doc_hoi_thoai;
use ohta_teams_core::config::{self, TabDaChon};
use ohta_teams_core::gui_don::{dang_stop, la_guro, trang_thai};
use ohta_teams_core::moc_don::{cap_nhat_moc_don, BAT_DAU, GUI_CHECK};
use ohta_teams_core::parse_graph::bo_dau;
use ohta_teams_core::{tim_thu_muc_teams, CotList, DonTeams, GraphClient, HoiThoai, NguoiTag};
use serde_json::{json, Map, Value};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Cờ của bản C# mà exe này nhận thay (`--thu-nhanh` không có hậu tố là mở cửa sổ, không thuộc đây).
pub fn la_lenh(args: &[String]) -> bool {
    args.first().is_some_and(|a| {
        a.starts_with("--thu-nhanh-") || matches!(a.as_str(), "--xuat-don" | "--ve-lai" | "--gui-chuoi-don" | "--gui-hoan-thanh" | "--nhan-don")
    })
}

fn in_dong(s: &str) {
    let mut o = std::io::stdout().lock();
    let _ = writeln!(o, "{s}");
    let _ = o.flush();
}

fn bao(s: &str) {
    in_dong(&format!("@ {}", s.replace('\r', "").replace('\n', " — ")));
}

fn tham_so<'a>(args: &'a [String], ten: &str) -> Option<&'a str> {
    let i = args.iter().position(|a| a == ten)?;
    (i > 0).then(|| args.get(i + 1).map(String::as_str)).flatten()
}

fn can_ts(ts: Option<&str>) -> Result<&str, String> {
    ts.filter(|s| !s.trim().is_empty()).ok_or_else(|| "Thiếu tham số (tệp / thư mục lần thử).".into())
}

/// Gốc OHTA_TOOL: thư mục cha của 06_Teams tìm ngược từ exe (giống AiDon.Goc), dự phòng thư mục hiện tại.
pub(crate) fn goc() -> PathBuf {
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)).unwrap_or_else(|| PathBuf::from("."));
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    tim_thu_muc_teams(&exe_dir)
        .or_else(|| tim_thu_muc_teams(&cwd))
        .and_then(|t| t.parent().map(PathBuf::from))
        .unwrap_or(cwd)
}

/// Chạy một lệnh, in giao thức, trả mã thoát.
pub fn chay(args: &[String]) -> i32 {
    match chay_lenh(args) {
        Ok(ma) => ma,
        Err(e) => {
            in_dong(&format!("#LOI {}", e.replace('\r', "").replace('\n', " — ")));
            1
        }
    }
}

fn ket_qua(kq: Value) -> i32 {
    in_dong(&format!("#KQ {kq}"));
    0
}

fn runtime() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Builder::new_multi_thread().enable_all().build().map_err(|e| e.to_string())
}

fn chay_lenh(args: &[String]) -> Result<i32, String> {
    let lenh = args[0].as_str();
    let ts = args.get(1).map(String::as_str);
    let ghi_chu = match tham_so(args, "--ghi-chu-tep") {
        Some(f) => Some(std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?),
        None => None, // giữ ghi chú đã lưu
    };
    let tu_kiem = args.iter().skip(1).any(|a| a == "--tu-kiem");
    let g = goc();
    let mut b = |s: &str| bao(s);
    match lenh {
        "--thu-nhanh-ds" => {
            let ds: Vec<Value> = ai_don::cac_lan_thu().iter().map(|tm| mo_ta(&g, tm, None)).collect();
            Ok(ket_qua(Value::Array(ds)))
        }
        "--thu-nhanh-moi" => {
            let tep = can_ts(ts)?;
            bao(&format!("Đang chuẩn bị {}…", Path::new(tep).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
            let tm = ai_don::tao_thu_nhanh(&g, &ve_png(Path::new(tep))?)?;
            in_dong(&format!("#TM {}", tm.display()));
            ai_don::dat_ghi_chu_thu_nhanh(&tm, ghi_chu.as_deref())?;
            runtime()?.block_on(ai_don_ai::doc_thu_nhanh(&g, &tm, &mut b))?;
            bao("AI đã đọc hình — đang vẽ & sinh code .py…");
            let mut kq = ve(&g, &tm, true)?;
            if tu_kiem && kq.get("dxf").is_some_and(|v| !v.is_null()) {
                kq = tinh_chinh(&g, &tm, ghi_chu.as_deref().unwrap_or(""))?;
            }
            Ok(ket_qua(kq))
        }
        "--thu-nhanh-doc-lai" => {
            let tm = PathBuf::from(can_ts(ts)?);
            ai_don::dat_ghi_chu_thu_nhanh(&tm, ghi_chu.as_deref())?;
            runtime()?.block_on(ai_don_ai::doc_lai_thu_nhanh(&g, &tm, &mut b))?;
            Ok(ket_qua(ve(&g, &tm, true)?))
        }
        "--thu-nhanh-ve" => Ok(ket_qua(ve(&g, Path::new(can_ts(ts)?), false)?)),
        "--thu-nhanh-dung-lai" => Ok(ket_qua(ve(&g, Path::new(can_ts(ts)?), true)?)),
        "--thu-nhanh-viet-mau" => {
            let tm = PathBuf::from(can_ts(ts)?);
            let (_, _, ds, v) = runtime()?.block_on(ai_don_ai::viet_mau_thu_nhanh(&g, &tm, &mut b))?;
            Ok(ket_qua(tao_ket_qua_ve(&g, &tm, &ds, &v)))
        }
        "--thu-nhanh-tinh-chinh" => Ok(ket_qua(tinh_chinh(&g, Path::new(can_ts(ts)?), ghi_chu.as_deref().unwrap_or(""))?)),
        "--thu-nhanh-hoan-tac" => {
            let tm = PathBuf::from(can_ts(ts)?);
            let (_, _, ds, v) = ai_don::hoan_tac_thu_nhanh(&g, &tm, &mut b)?;
            Ok(ket_qua(tao_ket_qua_ve(&g, &tm, &ds, &v)))
        }
        "--ve-lai" => ve_lai(&g, Path::new(can_ts(ts)?)),
        "--xuat-don" => xuat_don(&g, Path::new(can_ts(ts)?), args.get(2).map(String::as_str).unwrap_or("")),
        "--nhan-don" => runtime()?.block_on(nhan_don(args)),
        "--gui-chuoi-don" => runtime()?.block_on(gui_chuoi_don(&g, args)),
        "--gui-hoan-thanh" => runtime()?.block_on(gui_hoan_thanh(&g, args)),
        _ => {
            in_dong(&format!("#LOI Lệnh không hiểu: {lenh}"));
            Ok(1)
        }
    }
}

/// Ảnh khác PNG / PDF / DXF → %TEMP%\OHTA_TOOL\thu_nhanh_anh.png (như ThuNhanhWindow.VePng).
fn ve_png(f: &Path) -> Result<PathBuf, String> {
    let ext = f.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if matches!(ext.as_str(), "png" | "pdf" | "dxf") {
        return Ok(f.to_path_buf());
    }
    let ra = std::env::temp_dir().join("OHTA_TOOL").join("thu_nhanh_anh.png");
    std::fs::create_dir_all(ra.parent().unwrap_or(Path::new("."))).map_err(|e| e.to_string())?;
    image::open(f).map_err(|e| format!("Không đọc được ảnh {}: {e}", f.display()))?.save(&ra).map_err(|e| e.to_string())?;
    Ok(ra)
}

fn ve(g: &Path, tm: &Path, dung_lai_ma: bool) -> Result<Value, String> {
    let (_, _, ds, v) = ai_don::ve_thu_nhanh(g, tm, &mut |s: &str| bao(s), dung_lai_ma)?;
    Ok(tao_ket_qua_ve(g, tm, &ds, &v))
}

fn tinh_chinh(g: &Path, tm: &Path, yeu_cau: &str) -> Result<Value, String> {
    let (_, _, ds, v) = runtime()?.block_on(ai_don_ai::tinh_chinh_thu_nhanh(g, tm, yeu_cau, &mut |s: &str| bao(s)))?;
    Ok(tao_ket_qua_ve(g, tm, &ds, &v))
}

fn tao_ket_qua_ve(g: &Path, tm: &Path, ds: &[(usize, TamTrienKhai)], ve: &[KetQuaVe]) -> Value {
    let bg = bango(TEN_THU_NHANH, 1);
    let kv = ve.iter().find(|v| v.bango == bg);
    let mut kq = mo_ta(g, tm, kv);
    if ds.is_empty() {
        kq["loi"] = json!("Không có tấm nào để vẽ — Sửa thông số.");
    } else if kv.is_none() && kq.get("loi").is_none() {
        kq["loi"] = json!(if ds[0].1.lam_tay {
            "Hình làm tay (lam_tay) — không có mẫu vẽ."
        } else {
            "Chưa có kích thước trải phẳng (kich_thuoc / td_x, td_y trống) — Sửa thông số rồi Vẽ lại."
        });
    }
    kq
}

/// Biên dạng của tấm chưa có mẫu vẽ: chua_co, trống, hoặc tên không có trong thư viện chung lẫn mẫu thử của lần thử.
fn can_mau(g: &Path, tm: &Path, t: Option<&TamAi>) -> bool {
    let Some(t) = t.filter(|t| t.da_phong_to) else { return false };
    let bd = t.bien_dang.as_str();
    bd.is_empty() || bd == CHUA_CO_MAU || (ai_don::tep_mau_chung(g, bd).is_none() && !ai_don::thu_vien_thu(tm).join(format!("{bd}.py")).is_file())
}

fn duong_dan(p: Option<PathBuf>) -> Value {
    p.filter(|p| p.is_file()).map(|p| json!(p.to_string_lossy())).unwrap_or(Value::Null)
}

/// Một lần thử dạng JSON cho CAD: thư mục, giờ, mô tả, ảnh gửi vào, ảnh hình vẽ, DXF, file .py riêng, lỗi / cảnh báo.
pub fn mo_ta(g: &Path, tm: &Path, kv: Option<&KetQuaVe>) -> Value {
    let ct = ai_don::doc_chi_tiet(tm); // tệp hỏng: vẫn liệt kê để xoá được
    let t = ct.as_ref().and_then(|c| c.tam.first());
    let ten = tm.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let gio = chrono::NaiveDateTime::parse_from_str(&ten, "%y%m%d-%H%M%S").map(|l| l.format("%d/%m %H:%M").to_string()).unwrap_or_else(|_| ten.clone());
    let bg = bango(TEN_THU_NHANH, 1);
    let mut anh = ai_don::tep_ho_so(tm, &bg, ".png");
    if !anh.is_file() {
        anh = ai_don::thu_muc_ho_so(tm).join(format!("{bg}.png")); // lần thử trước 18/11
    }
    let dxf: Option<PathBuf> = kv.and_then(|k| k.tep.as_ref().map(PathBuf::from)).or_else(|| {
        std::fs::read_dir(ai_don::thu_muc_ban_ve(tm))
            .ok()?
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                let n = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
                n.starts_with(&bg.to_lowercase()) && n.ends_with(".dxf")
            })
            .max_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok())
    });
    let xem = kv.and_then(|k| k.anh.as_ref().map(PathBuf::from)).or_else(|| dxf.as_ref().map(|d| d.with_extension("png")));
    let ma_py = ai_don::tep_ma_tam(tm, &bg);
    let mut o = Map::new();
    o.insert("thu_muc".into(), json!(tm.to_string_lossy()));
    o.insert("gio".into(), json!(gio));
    o.insert(
        "mo_ta".into(),
        json!(match t {
            None => "(chưa đọc)".to_string(),
            Some(t) if !t.da_phong_to => "AI chưa đọc được".into(),
            Some(t) => format!(
                "{}{}",
                if t.bien_dang.is_empty() { "chưa có mẫu" } else { &t.bien_dang },
                if t.kich_thuoc.is_empty() { String::new() } else { format!(" · {}", t.kich_thuoc) }
            ),
        }),
    );
    o.insert(
        "chi_tiet".into(),
        json!(t.map(|t| format!("{} t{}{}", t.m, t.t, if t.mo_ta.is_empty() { String::new() } else { format!(" · {}", t.mo_ta) }).trim().to_string()).unwrap_or_default()),
    );
    o.insert("anh".into(), duong_dan(Some(anh)));
    o.insert("xem".into(), duong_dan(xem));
    o.insert("dxf".into(), duong_dan(dxf));
    o.insert("chi_tiet_json".into(), json!(ai_don::file_chi_tiet(tm).to_string_lossy()));
    o.insert("ma_py".into(), duong_dan(Some(ma_py)));
    o.insert("co_hoan_tac".into(), json!(ai_don::tep_ma_tam_backup(tm, &bg).is_file()));
    o.insert("nhat_ky_tinh_chinh".into(), json!(t.map(|t| t.nhat_ky_tinh_chinh.clone()).unwrap_or_default()));
    o.insert("ghi_chu_nguoi".into(), json!(t.map(|t| t.ghi_chu_nguoi.clone()).unwrap_or_default()));
    o.insert("mau_thuan".into(), json!(t.map(mau_thuan).unwrap_or_default()));
    o.insert("can_xac_nhan".into(), json!(t.map(can_xac_nhan).unwrap_or_default())); // phần vẽ vàng
    let cm = can_mau(g, tm, t);
    o.insert("can_mau".into(), json!(cm));
    if let Some(l) = kv.and_then(|k| k.loi.clone()) {
        o.insert("loi".into(), json!(l));
    } else if o["dxf"].is_null() && cm {
        // danh sách (chưa vẽ lần này) vẫn phải nói vì sao không có hình
        o.insert("loi".into(), json!("Chưa có mẫu biên dạng cho hình này — bấm AI viết mẫu (hoặc Sửa thông số: bien_dang)."));
    }
    let mut cb: Vec<String> = kv.map(|k| k.thieu_dim.iter().map(|s| format!("Thiếu dim khách: {s}")).collect()).unwrap_or_default();
    cb.extend(kv.map(|k| k.canh_bao.clone()).unwrap_or_default());
    o.insert("canh_bao".into(), json!(cb));
    Value::Object(o)
}

/// --ve-lai <thư mục đơn>: luật (chuẩn hoá M / Z theo bảng Fname), trải phẳng, vẽ ai\ban_ve, gom <đơn>-s.dxf. Không gọi AI.
fn ve_lai(g: &Path, tm: &Path) -> Result<i32, String> {
    let tm = std::path::absolute(tm).map_err(|e| e.to_string())?;
    let title = ai_don::ma_don_cua(&tm);
    if let Some(l) = ohta_teams_ai::tham_khao::chan(&tm) {
        return Err(l);
    }
    if ohta_teams_ai::tham_khao::repeat_het(&tm) {
        bao("Đơn repeat hoàn toàn: không có tấm mới để vẽ — lamdon ref-build để tạo tệp.");
        return Ok(0);
    }
    let mut ct = ai_don::doc_chi_tiet(&tm).ok_or("Chưa có ai\\chi_tiet.json (đơn chưa đọc).")?;
    let kt = ai_don::kiem_luat(g, &mut ct, &tm, &title)?;
    bao(&format!("Luật: {} vấn đề ({} đỏ).", kt.van_de.len(), kt.do_con_mo()));
    let mut ct = ai_don::doc_chi_tiet(&tm).ok_or("Chưa có ai\\chi_tiet.json (đơn chưa đọc).")?;
    let mut kq = ai_don::tao_trien_khai(&mut ct, &tm)?;
    let ds = ai_don::tinh_lai(g, &ct, &mut kq, &title, &tm);
    let ve = ai_don::ve_ban_ve(g, &ct, &ds, &title, &tm, &mut |s: &str| bao(s), false, false)?;
    for k in &ve {
        bao(&format!("{}: {}", k.bango, k.loi.clone().or_else(|| k.tep.clone()).unwrap_or_default()));
    }
    bao(&format!("Gom: {}", ai_don::gom_s(g, &tm, &title)?));
    Ok(if ve.iter().all(|k| k.loi.is_none()) { 0 } else { 1 })
}

/// --xuat-don <thư mục đơn> [công ty]: gom ai\ban_ve → <đơn>-s.dxf (nếu có DXF) rồi CAD riêng xuất CSV có giá + file A + PDF.
fn xuat_don(g: &Path, tm: &Path, cong_ty: &str) -> Result<i32, String> {
    let tm = std::path::absolute(tm).map_err(|e| e.to_string())?;
    let title = ai_don::ma_don_cua(&tm);
    let gom = std::fs::read_dir(ai_don::thu_muc_ban_ve(&tm))
        .map(|rd| rd.flatten().any(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("dxf"))))
        .unwrap_or(false);
    // công ty người đã xác nhận ở phòng 1
    let cty = if cong_ty.trim().is_empty() { ai_don::doc_tiep_nhan(&tm).map(|tn| tn.cong_ty_gia).unwrap_or_default() } else { cong_ty.to_string() };
    let (kq, ghi_chu) = ai_don::xuat_don(g, &tm, &title, &cty, gom, &mut |s: &str| bao(s))?;
    if let Some(gc) = ghi_chu {
        bao(&gc);
    }
    let chu = std::fs::read_to_string(ai_don::file_xuat_don(&tm)).map_err(|e| e.to_string())?;
    in_dong(&format!("#KQ {}", chu.trim_start_matches('\u{feff}').replace('\n', " ")));
    Ok(if kq.thanh_cong { 0 } else { 1 })
}

// ---------- Teams: nhận đơn, gửi check ----------

fn graph() -> Result<GraphClient, String> {
    crate::cli::tao_graph_client()
}

/// Đơn tên đúng mã trong danh sách đang chọn trên app (cần đúng 1). Trả (tab, cột, cả danh sách, đơn).
/// Mã gõ sai → " Mã gần giống: …" (đơn con `ma-…`, đảo chữ số, sai 1 chữ số) để người chọn lại, không tự đoán
/// (đơn 131498 bị gõ thành 131489 → AI tự lấy nhầm 131489-A).
pub(crate) fn goi_y_ma(ds: &[DonTeams], ma: &str) -> String {
    let ma = ma.trim();
    let sap = |s: &str| {
        let mut c: Vec<char> = s.chars().collect();
        c.sort_unstable();
        c
    };
    let gan = |t: &str| {
        let t = t.trim();
        if t.eq_ignore_ascii_case(ma) {
            return false;
        }
        let con = t.get(..ma.len()).is_some_and(|d| d.eq_ignore_ascii_case(ma)) && t.get(ma.len()..).is_some_and(|s| s.starts_with('-'));
        let cung_dai = t.chars().count() == ma.chars().count();
        let khac = t.chars().zip(ma.chars()).filter(|(a, b)| a != b).count();
        con || (cung_dai && (sap(t) == sap(ma) || khac == 1))
    };
    let ds: Vec<&str> = ds.iter().map(|d| d.title.trim()).filter(|t| gan(t)).take(8).collect();
    if ds.is_empty() {
        String::new()
    } else {
        format!(" Mã gần giống: {} — hỏi lại người dùng, đừng tự chọn.", ds.join(", "))
    }
}

pub(crate) async fn tim_don(gc: &GraphClient, ma: &str) -> Result<(TabDaChon, Vec<CotList>, Vec<DonTeams>, DonTeams), String> {
    let tab = config::tab_chon().ok_or("App chưa chọn kênh / danh sách đơn (mở OhtaTeams chọn tab trước).")?;
    bao("Đang tải danh sách đơn…");
    let (cots, ds, _, _) = crate::cli::nap_danh_sach(gc, &tab, true).await?;
    let khop: Vec<&DonTeams> = ds.iter().filter(|x| x.title.trim().eq_ignore_ascii_case(ma.trim())).collect();
    if khop.len() != 1 {
        return Err(format!("Tìm thấy {} đơn tên {ma} trong danh sách {} (cần đúng 1).{}", khop.len(), tab.tab_ten, goi_y_ma(&ds, ma)));
    }
    let d = khop[0].clone();
    Ok((tab, cots, ds, d))
}

/// Cập nhật cột đơn theo mốc, in từng dòng cũ → mới. Lỗi chỉ báo (tin đã gửi thì không tính là hỏng).
async fn cot_don(gc: &GraphClient, tab: &TabDaChon, d: &DonTeams, moc: &str, ten_nguoi: Option<&str>, thu: bool) -> bool {
    match cap_nhat_moc_don(gc, tab, &d.id, moc, ten_nguoi, thu, None).await {
        Ok(ds) => {
            for b in &ds {
                bao(&format!("{}Cột đơn — {b}", if thu { "[THỬ] " } else { "" }));
            }
            if ds.is_empty() {
                bao("Cột đơn đã đúng, không đổi.");
            }
            true
        }
        Err(e) => {
            bao(&format!("Không cập nhật được cột đơn: {e}"));
            false
        }
    }
}

/// --nhan-don <mã> [--nguoi <tên>] [--thu]: mốc bắt đầu làm — Người triển khai = người đăng nhập (hoặc --nguoi), Đang triển khai.
async fn nhan_don(args: &[String]) -> Result<i32, String> {
    let gc = graph()?;
    let (tab, _, _, d) = tim_don(&gc, can_ts(args.get(1).map(String::as_str))?).await?;
    let thu = args.iter().any(|a| a == "--thu");
    let chu_y = ohta_teams_ai::intake::cot_chu_y(&d.tat_ca);
    bao(&format!("注意 (Chú ý) của đơn: {}", if chu_y.is_empty() { "(trống)" } else { &chu_y }));
    let cty = ohta_teams_ai::intake::cot_cong_ty_cap1(&d.tat_ca);
    bao(&format!("Công ty (cấp 1): {}", if cty.is_empty() { "(trống) — không xuất CSV khi gửi check" } else { &cty }));
    if let Some(c) = ohta_teams_ai::pricing::canh_bao_cong_ty_moi(&ohta_teams_ai::pricing::ds_cong_ty_gia(), &cty) {
        bao(&format!("⚠ {c}"));
    }
    Ok(if cot_don(&gc, &tab, &d, BAT_DAU, tham_so(args, "--nguoi"), thu).await { 0 } else { 1 })
}

/// Tag theo tên: khớp bỏ dấu (cả tên hoặc một từ của tên), phải ra đúng 1 người.
pub(crate) fn chon_tag(danh_ba: &[NguoiTag], ten: &[String]) -> Result<Vec<NguoiTag>, String> {
    let mut ra = Vec::new();
    for t in ten {
        let q = bo_dau(t);
        let mut khop: Vec<&NguoiTag> = Vec::new();
        for n in danh_ba {
            let bd = bo_dau(&n.ten);
            if (bd.split(' ').any(|w| w == q) || bd == q) && !khop.iter().any(|k| k.id == n.id) {
                khop.push(n);
            }
        }
        if khop.len() != 1 {
            let ds = if khop.is_empty() { String::new() } else { format!(": {}", khop.iter().map(|n| n.ten.as_str()).collect::<Vec<_>>().join(", ")) };
            return Err(format!("Tag \"{t}\" khớp {} người{ds} — ghi tên đầy đủ hơn.", khop.len()));
        }
        ra.push(khop[0].clone());
    }
    Ok(ra)
}

/// --gui-chuoi-don: tin theo mau_tin_don.txt + <mã>.zip vào chuỗi đơn ở kênh đơn (chưa có chuỗi thì mở trao đổi mới
/// và gắn vào đơn — không bao giờ lấy chuỗi ở kênh nhận đơn); gửi thật xong: Người check = người tag đầu, Đang check.
async fn gui_chuoi_don(g: &Path, args: &[String]) -> Result<i32, String> {
    crate::duyet_gui::chan_goi_thang(args.iter().any(|a| a == "--thu"))?;
    let ma = can_ts(args.get(1).map(String::as_str))?.to_string();
    let f_chu = tham_so(args, "--chu-tep");
    if let Some(f) = f_chu {
        if !Path::new(f).is_file() {
            return Err(format!("Không thấy tệp nội dung {f}"));
        }
    }
    let mut tep: Vec<PathBuf> = Vec::new();
    let mut ten_tag: Vec<String> = Vec::new();
    for i in 2..args.len().saturating_sub(1) {
        match args[i].as_str() {
            "--tep" => {
                let p = Path::new(&args[i + 1]);
                if !p.is_file() {
                    return Err(format!("Không thấy tệp {}", args[i + 1]));
                }
                tep.push(std::path::absolute(p).map_err(|e| e.to_string())?);
            }
            "--tag" => ten_tag.push(args[i + 1].clone()),
            _ => {}
        }
    }
    let thu = args.iter().any(|a| a == "--thu");
    // không --tep thì kiểm tệp và tự đóng gói <mã>.zip (kể cả khi --chu-tep thay nội dung tin)
    let tu_goi = tep.is_empty();
    let tm = if tu_goi || f_chu.is_none() {
        let tm = tham_so(args, "--tm").map(PathBuf::from).or_else(|| ohta_teams_ai::intake::thu_muc_don(&config::thu_muc_goc(), &ma));
        let tm = tm
            .filter(|t| t.is_dir())
            .ok_or_else(|| format!("Không thấy thư mục đơn {ma} (⚙ Thư mục đơn của app) — truyền --tm <thư mục đơn>."))?;
        Some(std::path::absolute(&tm).map_err(|e| e.to_string())?)
    } else {
        None
    };
    let chu = match f_chu {
        Some(f) => std::fs::read_to_string(f).map_err(|e| e.to_string())?.replace('\r', "").trim().to_string(),
        None => crate::gui_don::tin_check(g, tm.as_deref().ok_or("Thiếu thư mục đơn.")?, &ma, tham_so(args, "--ai").unwrap_or("")),
    };
    let gc = graph()?;
    let (tab, cots, ds, d) = tim_don(&gc, &ma).await?;
    if dang_stop(&trang_thai(&cots, &d)) {
        return Err("Đơn đang STOP, không gửi được.".into());
    }
    if let Some(tm) = tm.filter(|_| tu_goi) {
        let guro = la_guro(&cots, &d);
        let cty = ohta_teams_ai::intake::cot_cong_ty_cap1(&d.tat_ca);
        if let Some(l) = crate::gui_don::kiem_check(&tm, &ma, guro, &cty) {
            let moi = ohta_teams_ai::pricing::canh_bao_cong_ty_moi(&ohta_teams_ai::pricing::ds_cong_ty_gia(), &cty);
            return Err(moi.map_or(l.clone(), |c| format!("{l} {c}")));
        }
        let trong_goi = tin_chuoi_don::tep_gui_check(&tm, &ma, guro);
        let zip = tin_chuoi_don::dong_goi_tep(&tm, &ma, &trong_goi)?;
        let kb = std::fs::metadata(&zip).map(|m| m.len() / 1024).unwrap_or(0);
        bao(&format!(
            "Đã đóng gói {} ({} tệp, {kb} KB).",
            zip.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            trong_goi.len()
        ));
        for f in &trong_goi {
            bao(&format!("{}Trong gói — {}", if thu { "[THỬ] " } else { "" }, f.strip_prefix(&tm).unwrap_or(f).display()));
        }
        let csv = format!("{}.csv", ohta_teams_ai::intake::ten_an_toan(&ma)).to_lowercase();
        let co_csv = trong_goi.iter().any(|f| f.file_name().is_some_and(|n| n.to_string_lossy().to_lowercase() == csv));
        if !guro && !co_csv && cty.is_empty() && !ohta_teams_ai::tham_khao::repeat_het(&tm) {
            bao("Đơn chưa ghi Công ty (cấp 1): không kèm CSV.");
        }
        tep.push(zip);
    }
    // chỉ chuỗi ở kênh đơn (kênh có tab danh sách) — không lấy chuỗi ở kênh nhận đơn
    let chuoi: Option<HoiThoai> = doc_hoi_thoai(&d.hoi_thoai_meta).into_iter().find(|h| h.channel_id == tab.kenh_id);
    let mut nhom: (String, String) = (tab.nhom_id.clone(), tab.nhom_ten.clone());
    if let Some(c) = chuoi.as_ref().filter(|c| !c.team_internal_id.is_empty()) {
        if let Some(n) = gc.nhom_cua_internal(&c.team_internal_id).await.map_err(|e| e.to_string())? {
            nhom = n;
        }
    }
    let tags = if ten_tag.is_empty() {
        Vec::new()
    } else {
        let (_, _, db) = gc.nguoi_cong_ty_va_site(&tab.list_url).await.map_err(|e| e.to_string())?;
        chon_tag(&db, &ten_tag)?
    };
    let noi_dung = if tags.is_empty() { chu } else { format!("{}\n{chu}", tags.iter().map(|n| format!("@{}", n.ten)).collect::<Vec<_>>().join(" ")) };
    let ten_tep: Vec<String> = tep.iter().map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()).collect();
    bao(&format!(
        "Đơn {} · nhóm {} · {} · tag {} · tệp {}",
        d.title,
        nhom.1,
        chuoi.as_ref().map(|c| format!("chuỗi {}", c.conv_id)).unwrap_or_else(|| "chưa có chuỗi ở kênh đơn → tạo trao đổi mới".into()),
        if tags.is_empty() { "(không)".into() } else { tags.iter().map(|n| n.ten.as_str()).collect::<Vec<_>>().join(", ") },
        if ten_tep.is_empty() { "(không)".into() } else { ten_tep.join(", ") }
    ));
    let nguoi_check = tags.first().map(|n| n.ten.clone()).unwrap_or_default();
    if thu {
        in_dong(&format!("@ [THỬ — chưa gửi]\n{noi_dung}"));
        cot_don(&gc, &tab, &d, GUI_CHECK, Some(&nguoi_check), true).await;
        return Ok(0);
    }
    bao(&crate::gui_don::gui_chuoi(&gc, &tab, &cots, &ds, &d, &noi_dung, &tags, &tep).await?);
    cot_don(&gc, &tab, &d, GUI_CHECK, Some(&nguoi_check), false).await; // Người check = người tag đầu, Trạng thái → Đang check
    Ok(0)
}

/// --gui-hoan-thanh: đính <mã>.zip vào đơn rồi gửi tin tag người phụ trách; xong thì Đã hoàn thành, ngày, số tấm.
async fn gui_hoan_thanh(g: &Path, args: &[String]) -> Result<i32, String> {
    crate::duyet_gui::chan_goi_thang(args.iter().any(|a| a == "--thu"))?;
    let ma = can_ts(args.get(1).map(String::as_str))?;
    let tm = tham_so(args, "--tm")
        .map(PathBuf::from)
        .or_else(|| ohta_teams_ai::intake::thu_muc_don(&config::thu_muc_goc(), ma))
        .filter(|t| t.is_dir())
        .ok_or_else(|| format!("Không thấy thư mục đơn {ma} (⚙ Thư mục đơn của app) — truyền --tm <thư mục đơn>."))?;
    let tm = std::path::absolute(&tm).map_err(|e| e.to_string())?;
    let gc = graph()?;
    let k = crate::gui_don::chuan_bi(&gc, g, ma, crate::gui_don::Loai::HoanThanh, &tm).await?;
    let tag: Vec<String> = args.windows(2).filter(|w| w[0] == "--tag").map(|w| w[1].clone()).collect();
    let tag = if tag.is_empty() { k.tag.clone() } else { tag };
    let chu = match tham_so(args, "--chu-tep") {
        Some(f) => std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?.replace('\r', "").trim().to_string(),
        None => k.noi_dung.clone(),
    };
    let da_tra_loi = args.iter().any(|a| a == "--da-tra-loi");
    bao(&format!("Đơn {} · đính {} vào đơn · tag {}", k.don.title, k.goi, if tag.is_empty() { "(chưa có — ⚙ Nhân viên, Người phụ trách hoặc --tag)".into() } else { tag.join(", ") }));
    if args.iter().any(|a| a == "--thu") {
        in_dong(&format!("@ [THỬ — chưa gửi]\n{chu}"));
        for (_, b) in &k.cot {
            bao(&format!("[THỬ] Cột đơn — {b}"));
        }
        for f in tin_chuoi_don::tep_dong_goi(&tm) {
            bao(&format!("[THỬ] Trong gói — {}", f.strip_prefix(&tm).unwrap_or(&f).display()));
        }
        if let Some(l) = &k.chan {
            bao(&format!("[THỬ] Chưa gửi được: {l}"));
        }
        if k.can_xac_nhan && !da_tra_loi {
            bao("[THỬ] Đơn còn Câu hỏi - xác nhận: cần --da-tra-loi.");
        }
        return Ok(0);
    }
    if let Some(l) = k.chan.clone() {
        return Err(l);
    }
    let chi: Vec<String> = k.cot.iter().map(|c| c.0.clone()).collect();
    for b in crate::gui_don::gui(&gc, &k, &tag, &chu, &chi, da_tra_loi, &mut None).await? {
        bao(&b);
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nhan_dung_co_csharp() {
        let a = |s: &str| vec![s.to_string()];
        assert!(la_lenh(&a("--thu-nhanh-ds")) && la_lenh(&a("--ve-lai")) && la_lenh(&a("--gui-chuoi-don")) && la_lenh(&a("--nhan-don")));
        assert!(!la_lenh(&a("--thu-nhanh")) && !la_lenh(&a("--check")) && !la_lenh(&[]));
    }

    #[test]
    fn goi_y_ma_gan_giong() {
        let ds: Vec<DonTeams> = ["131498", "131489-A", "131488", "130000", "ベトナム"].iter().map(|t| DonTeams { title: (*t).into(), ..Default::default() }).collect();
        let g = goi_y_ma(&ds, "131489");
        assert!(g.contains("131498") && g.contains("131489-A") && g.contains("131488") && !g.contains("130000"), "{g}");
        assert_eq!(goi_y_ma(&ds, "999999"), "");
        assert_eq!(goi_y_ma(&ds, "ベ"), ""); // tên không phải ASCII không panic
    }

    #[test]
    fn tin_thieu_at_duoc_them() {
        let t = vec![NguoiTag { id: "1".into(), ten: "ドー・フー・チャック".into() }];
        assert_eq!(crate::cli::them_at_thieu("Q2 …", &t), "@ドー・フー・チャック\nQ2 …");
        assert_eq!(crate::cli::them_at_thieu("@ドー・フー・チャック Q2", &t), "@ドー・フー・チャック Q2");
    }

    #[test]
    fn tag_khop_dung_mot_nguoi() {
        let n = |id: &str, ten: &str| NguoiTag { id: id.into(), ten: ten.into(), ..Default::default() };
        let db = vec![n("1", "Lê Gia Vinh"), n("2", "Lê Hoàng Nam"), n("2", "Lê Hoàng Nam")];
        assert_eq!(chon_tag(&db, &["Vinh".into()]).unwrap()[0].id, "1");
        assert_eq!(chon_tag(&db, &["nam".into()]).unwrap()[0].id, "2"); // trùng id đếm 1
        assert!(chon_tag(&db, &["Lê".into()]).unwrap_err().contains("khớp 2 người"));
        assert!(chon_tag(&db, &["An".into()]).unwrap_err().contains("khớp 0 người"));
    }

    #[test]
    fn mo_ta_lan_thu_rong() {
        let tm = std::env::temp_dir().join(format!("ohta_mt_{}", uuid_like())).join("261128-093000");
        std::fs::create_dir_all(&tm).unwrap();
        let o = mo_ta(Path::new("."), &tm, None);
        assert_eq!((o["gio"].as_str(), o["mo_ta"].as_str(), o["dxf"].is_null(), o["can_mau"].as_bool()), (Some("28/11 09:30"), Some("(chưa đọc)"), true, Some(false)));
        assert!(o.get("loi").is_none());
        let _ = std::fs::remove_dir_all(tm.parent().unwrap());
    }

    fn uuid_like() -> u128 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
    }
}
