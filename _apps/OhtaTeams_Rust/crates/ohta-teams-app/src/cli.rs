use clap::{Args, Parser, Subcommand};
use ohta_teams_ai::llm_client::{
    co_key_ncc, doc_cau_hinh_ai, doc_key_ai, ghi_cau_hinh_ai, mo_ta_nguon, tim_cli, CAC_NCC,
    NGUON_CLI_AGY, NGUON_CLI_CLAUDE, NGUON_CLAUDE,
};
use ohta_teams_ai::pipeline::{
    doc_chi_tiet_don, doc_kiem_tra_don, doc_tiep_nhan_don, doc_trien_khai_don,
    luu_trien_khai_don, tao_moi_truong_ai, AiWorkspace,
};
use ohta_teams_ai::qc_rules::ten_tam;
use ohta_teams_core::chat::{doc_hoi_thoai, kenh_pho_bien};
use ohta_teams_core::config::{self, TabDaChon};
use ohta_teams_core::dang_lam::{doc_dang_lam, file_dang_lam_mac_dinh, ghi_dang_lam_tu_don};
use ohta_teams_core::edit_order::{
    body_sua_don, danh_ba, gop_danh_ba, phan_tich_lenh_set, CHUA_CO_MA,
};
use ohta_teams_core::forward::tin_can_chuyen;
use ohta_teams_core::parse_graph::{
    bo_dau, doc_don, khop_cot, url_teams_mo_don,
};
use ohta_teams_core::table_rules::{khop_loc_nhanh, khop_tim, phan_form, PHAN_NHAT, PHAN_VIET};
use ohta_teams_core::{
    tim_thu_muc_teams, CotList, DonTeams, GraphClient, HoiThoai, NguoiTag, TabTeams,
    ThoList,
};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "cli-anything-ohta-teams",
    version,
    about = "Agent-Native CLI Harness (HKUDS/CLI-Anything) cho OHTA Teams (Microsoft Lists, Tệp & Hội thoại Teams)"
)]
pub struct CliRoot {
    #[arg(long, global = true)]
    pub json: bool,

    /// Chỉ tìm đơn trong danh sách có tên kênh/tab chứa chuỗi này (khi một mã có ở nhiều kênh).
    #[arg(long, global = true)]
    pub kenh: Option<String>,

    #[command(subcommand)]
    pub command: Option<Cmd>,
}

#[derive(Subcommand, Debug)]
pub enum Cmd {
    Status,
    Auth(AuthArgs),
    Nav(NavArgs),
    Orders(OrdersArgs),
    Files(FilesArgs),
    Chat(ChatArgs),
    Ai(AiArgs),
    Lab(LabArgs),
    Templates(TemplatesArgs),
    #[command(name = "lamdon")]
    LamDon(crate::lam_don::OrderArgs),
    Cad(CadArgs),
}

#[derive(Args, Debug)]
pub struct AiArgs {
    #[command(subcommand)]
    pub action: AiAction,
}

#[derive(Subcommand, Debug)]
pub enum AiAction {
    Status,
    ConfigSet {
        #[arg(long)]
        source: Option<String>,
        #[arg(long)]
        provider: Option<String>,
        #[arg(long)]
        model: Option<String>,
        #[arg(long)]
        thinking: Option<bool>,
        #[arg(long)]
        lessons_dir: Option<PathBuf>,
        #[arg(long)]
        consent: Option<bool>,
    },
    Init {
        id_or_title_or_dir: String,
        #[arg(long)]
        dir: Option<PathBuf>,
    },
    Intake {
        id_or_title: String,
        #[arg(long)]
        dir: Option<PathBuf>,
        #[arg(long)]
        merge_bango: bool,
    },
    Read {
        id_or_title: String,
        #[arg(long)]
        dir: Option<PathBuf>,
        #[arg(long)]
        company: Option<String>,
    },
    Rules {
        id_or_title: String,
        #[arg(long)]
        dir: Option<PathBuf>,
    },
    Unfold {
        id_or_title: String,
        #[arg(long)]
        dir: Option<PathBuf>,
    },
    Draw {
        id_or_title: String,
        #[arg(long)]
        dir: Option<PathBuf>,
    },
    Refine {
        id_or_title: String,
        #[arg(long)]
        bango: String,
        #[arg(long)]
        prompt: String,
        #[arg(long)]
        dir: Option<PathBuf>,
    },
    Undo {
        id_or_title: String,
        #[arg(long)]
        bango: String,
        #[arg(long)]
        dir: Option<PathBuf>,
    },
    Dossier {
        id_or_title: String,
        #[arg(long)]
        dir: Option<PathBuf>,
    },
    Pack {
        id_or_title: String,
        #[arg(long)]
        dir: Option<PathBuf>,
    },
}

#[derive(Args, Debug)]
pub struct LabArgs {
    #[command(subcommand)]
    pub action: LabAction,
}

#[derive(Subcommand, Debug)]
pub enum LabAction {
    List,
    New {
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        file: Option<PathBuf>,
    },
    Read {
        name_or_dir: String,
        #[arg(long)]
        company: Option<String>,
    },
    Draw { name_or_dir: String },
    Refine {
        name_or_dir: String,
        #[arg(long)]
        bango: String,
        #[arg(long)]
        prompt: String,
    },
    Undo {
        name_or_dir: String,
        #[arg(long)]
        bango: String,
    },
}

#[derive(Args, Debug)]
pub struct TemplatesArgs {
    #[command(subcommand)]
    pub action: TemplatesAction,
}

#[derive(Subcommand, Debug)]
pub enum TemplatesAction {
    List,
    CheckPython,
    InstallEzdxf,
    Test {
        mau: String,
        #[arg(long)]
        x: Option<f64>,
        #[arg(long)]
        y: Option<f64>,
        #[arg(long)]
        params: Option<String>,
        #[arg(long)]
        out_dir: Option<PathBuf>,
    },
}

#[derive(Args, Debug)]
pub struct AuthArgs {
    #[command(subcommand)]
    pub action: AuthAction,
}

#[derive(Subcommand, Debug)]
pub enum AuthAction {
    Whoami,
    LoginStart,
    LoginPoll {
        device_code: String,
        #[arg(long, default_value_t = 5)]
        interval: u64,
    },
    Logout,
}

#[derive(Args, Debug)]
pub struct NavArgs {
    #[command(subcommand)]
    pub action: NavAction,
}

#[derive(Subcommand, Debug)]
pub enum NavAction {
    Groups,
    Channels { group_id: String },
    Tabs { group_id: String, channel_id: String },
    SelectTab {
        group_id: String,
        channel_id: String,
        tab_name: String,
        /// Thêm vào các danh sách đã chọn thay vì thay danh sách đầu tiên.
        #[arg(long)]
        add: bool,
    },
}

#[derive(Args, Debug)]
pub struct OrdersArgs {
    #[command(subcommand)]
    pub action: OrdersAction,
}

#[derive(Subcommand, Debug)]
pub enum OrdersAction {
    List {
        #[arg(long)]
        refresh: bool,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        mine: bool,
        #[arg(long)]
        user: Option<String>,
        #[arg(long)]
        quick: Option<String>,
        #[arg(long)]
        search: Option<String>,
        #[arg(long, default_value_t = 100)]
        limit: usize,
    },
    Get {
        id_or_title: String,
        #[arg(long)]
        refresh: bool,
    },
    Edit {
        id_or_title: String,
        #[arg(long = "set", required = true)]
        sets: Vec<String>,
        #[arg(long)]
        etag: Option<String>,
        #[arg(long)]
        dry_run: bool,
    },
    Assign {
        #[arg(required = true)]
        ids: Vec<String>,
        #[arg(long = "do")]
        trien_khai: Option<String>,
        #[arg(long)]
        check: Option<String>,
        #[arg(long)]
        dry_run: bool,
    },
    Pin {
        id_or_title: Option<String>,
        #[arg(long)]
        clear: bool,
    },
}

#[derive(Args, Debug)]
pub struct FilesArgs {
    #[command(subcommand)]
    pub action: FilesAction,
}

#[derive(Subcommand, Debug)]
pub enum FilesAction {
    List { id_or_title: String },
    Download {
        id_or_title: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        out_dir: Option<PathBuf>,
    },
    Upload {
        id_or_title: String,
        #[arg(required = true)]
        paths: Vec<PathBuf>,
    },
}

#[derive(Args, Debug)]
pub struct ChatArgs {
    #[command(subcommand)]
    pub action: ChatAction,
}

#[derive(Args, Debug)]
pub struct CadArgs {
    #[command(subcommand)]
    pub action: CadAction,
}

#[derive(Subcommand, Debug)]
pub enum CadAction {
    ToDxf {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        #[arg(long)]
        out_dir: Option<PathBuf>,
    },
}

#[derive(Subcommand, Debug)]
pub enum ChatAction {
    Read { id_or_title: String },
    /// Tải lại chat của đơn vào ai\chat + ai\chat.md, in tin mới so với lần trước.
    Sync { id_or_title: String },
    Download {
        id_or_title: String,
        #[arg(long = "message")]
        messages: Vec<String>,
        #[arg(long, conflicts_with = "messages")]
        latest: bool,
        #[arg(long)]
        all_channels: bool,
        #[arg(long)]
        out_dir: Option<PathBuf>,
    },
    Reply {
        id_or_title: String,
        #[arg(long)]
        text: String,
        #[arg(long)]
        channel: Option<String>,
        #[arg(long = "tag")]
        tags: Vec<String>,
        #[arg(long = "file")]
        files: Vec<PathBuf>,
        #[arg(long = "image")]
        images: Vec<PathBuf>,
    },
    Create {
        id_or_title: String,
        #[arg(long)]
        text: String,
        #[arg(long)]
        channel: Option<String>,
        #[arg(long = "tag")]
        tags: Vec<String>,
        #[arg(long = "file")]
        files: Vec<PathBuf>,
        #[arg(long = "image")]
        images: Vec<PathBuf>,
    },
    Forward {
        #[arg(long)]
        since: Option<String>,
    },
}

pub fn tao_graph_client() -> Result<GraphClient, String> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let teams_dir = tim_thu_muc_teams(&exe_dir)
        .or_else(|| tim_thu_muc_teams(&cwd))
        .ok_or_else(|| "Không tìm thấy thư mục 06_Teams".to_string())?;
    GraphClient::new(teams_dir).map_err(|e| e.to_string())
}

pub fn ket_qua_json(ok: bool, data: Value, loi: Option<&str>) -> String {
    if ok {
        serde_json::to_string_pretty(&json!({ "ok": true, "data": data })).unwrap_or_default()
    } else {
        serde_json::to_string_pretty(&json!({ "ok": false, "error": loi.unwrap_or("Lỗi không rõ") }))
            .unwrap_or_default()
    }
}

pub async fn nap_danh_sach(
    gc: &GraphClient,
    tab_cfg: &TabDaChon,
    refresh: bool,
) -> Result<(Vec<CotList>, Vec<DonTeams>, Option<TabTeams>, String), String> {
    let tho: ThoList;
    let nguon: String;
    if !refresh {
        if let Some((tam, luc)) = GraphClient::doc_tam(&tab_cfg.list_id) {
            tho = tam;
            nguon = format!("cache ({})", luc.format("%d/%m %H:%M"));
        } else {
            tho = gc.tai_list(&tab_cfg.site_id, &tab_cfg.list_id).await.map_err(|e| e.to_string())?;
            nguon = "graph".into();
        }
    } else {
        tho = gc.tai_list(&tab_cfg.site_id, &tab_cfg.list_id).await.map_err(|e| e.to_string())?;
        nguon = "graph".into();
    }
    let tab_don = gc
        .tab_don(&tab_cfg.nhom_id, &tab_cfg.kenh_id, &tab_cfg.tab_ten, Some(&tab_cfg.list_url))
        .await
        .ok()
        .flatten();
    let (cots, ds) = gc.tao_toan_bo_voi_url(&tho, tab_don.as_ref(), &tab_cfg.kenh_id);
    Ok((cots, ds, tab_don, nguon))
}

#[derive(Debug)]
pub struct DsKenh {
    pub tab: TabDaChon,
    pub cots: Vec<CotList>,
    pub ds: Vec<DonTeams>,
    pub tab_don: Option<TabTeams>,
    pub nguon: String,
}

static KENH_CHI_DINH: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

pub fn dat_kenh(k: Option<String>) {
    *KENH_CHI_DINH.lock().unwrap() = k;
}

pub async fn nap_tat_ca(gc: &GraphClient, refresh: bool) -> Result<Vec<DsKenh>, String> {
    let cac = config::cac_o();
    if cac.is_empty() {
        return Err("Chưa chọn tab Lists (dùng nav select-tab trước)".into());
    }
    let mut kq = Vec::new();
    for (_, tab, _) in cac {
        match nap_danh_sach(gc, &tab, refresh).await {
            Ok((cots, ds, tab_don, nguon)) => kq.push(DsKenh { tab, cots, ds, tab_don, nguon }),
            Err(e) => eprintln!("Bỏ qua danh sách {} › {}: {e}", tab.kenh_ten, tab.tab_ten),
        }
    }
    if kq.is_empty() {
        return Err("Không tải được danh sách nào.".into());
    }
    if kq.iter().any(|k| k.nguon == "graph") {
        ghi_dang_lam_gop(&kq);
    }
    Ok(kq)
}

pub fn ghi_dang_lam_gop(kq: &[DsKenh]) {
    let ds: Vec<DonTeams> = kq.iter().filter(|k| !config::la_bao_gia(&k.tab)).flat_map(|k| k.ds.iter().cloned()).collect();
    let _ = ghi_dang_lam_tu_don(&ds);
}

fn ten_ds(t: &TabDaChon) -> String {
    format!("{} › {}", t.kenh_ten, t.tab_ten)
}

pub fn chon_ds<'a>(kq: &'a [DsKenh], ma: &str) -> Result<&'a DsKenh, String> {
    let kenh = KENH_CHI_DINH.lock().unwrap().clone().map(|k| bo_dau(&k));
    let trong: Vec<&DsKenh> = kq
        .iter()
        .filter(|k| kenh.as_deref().map(|c| bo_dau(&ten_ds(&k.tab)).contains(c)).unwrap_or(true))
        .collect();
    if trong.is_empty() {
        return Err(format!("Không có danh sách nào khớp --kenh. Đang có: {}", kq.iter().map(|k| ten_ds(&k.tab)).collect::<Vec<_>>().join("; ")));
    }
    let mut co = Vec::new();
    let mut loi_trung = None;
    for k in &trong {
        match tim_don(&k.ds, ma) {
            Ok(_) => co.push(*k),
            Err(e) if e.starts_with("Có ") => loi_trung = Some(format!("{e} (danh sách {})", ten_ds(&k.tab))),
            Err(_) => {}
        }
    }
    if co.is_empty() {
        let tat_ca: Vec<DonTeams> = trong.iter().flat_map(|k| k.ds.iter().cloned()).collect();
        return Err(loi_trung.unwrap_or_else(|| {
            format!("Không tìm thấy đơn '{ma}' trong {} danh sách.{}", trong.len(), crate::cs_cli::goi_y_ma(&tat_ca, ma))
        }));
    }
    let (bg, don): (Vec<&DsKenh>, Vec<&DsKenh>) = co.into_iter().partition(|k| config::la_bao_gia(&k.tab));
    if !don.is_empty() && !bg.is_empty() {
        return Err(format!(
            "Dữ liệu lỗi: mã '{ma}' có ở cả danh sách đơn ({}) và danh sách báo giá ({}).",
            don.iter().map(|k| ten_ds(&k.tab)).collect::<Vec<_>>().join(", "),
            bg.iter().map(|k| ten_ds(&k.tab)).collect::<Vec<_>>().join(", ")
        ));
    }
    let nhom = if don.is_empty() { bg } else { don };
    let sua_luc = |k: &DsKenh| {
        tim_don(&k.ds, ma).ok().and_then(|d| d.tho.get("Modified").and_then(|v| v.as_str()).map(String::from)).unwrap_or_default()
    };
    let chon = *nhom.iter().max_by_key(|k| sua_luc(k)).unwrap();
    if nhom.len() > 1 {
        eprintln!(
            "Cảnh báo: mã '{ma}' có ở {} danh sách ({}); lấy dòng sửa gần nhất ở {}. Dùng --kenh để chỉ rõ.",
            nhom.len(),
            nhom.iter().map(|k| ten_ds(&k.tab)).collect::<Vec<_>>().join(", "),
            ten_ds(&chon.tab)
        );
    }
    Ok(chon)
}

pub async fn nap_cho_ma(gc: &GraphClient, ma: &str, refresh: bool) -> Result<(Vec<DsKenh>, usize), String> {
    let kq = nap_tat_ca(gc, refresh).await?;
    let k = chon_ds(&kq, ma)?;
    let i = kq.iter().position(|x| std::ptr::eq(x, k)).unwrap();
    Ok((kq, i))
}

pub fn tim_don<'a>(ds: &'a [DonTeams], id_or_title: &str) -> Result<&'a DonTeams, String> {
    if let Some(d) = ds.iter().find(|d| d.id == id_or_title) {
        return Ok(d);
    }
    let matches: Vec<&DonTeams> = ds
        .iter()
        .filter(|d| d.title.eq_ignore_ascii_case(id_or_title))
        .collect();
    if matches.len() == 1 {
        return Ok(matches[0]);
    }
    if matches.len() > 1 {
        return Err(format!(
            "Có {} đơn trùng Title '{}' — dùng id cụ thể: {}",
            matches.len(),
            id_or_title,
            matches.iter().map(|d| d.id.as_str()).collect::<Vec<_>>().join(", ")
        ));
    }
    Err(format!("Không tìm thấy đơn '{id_or_title}'.{}", crate::cs_cli::goi_y_ma(ds, id_or_title)))
}

fn don_tom_tat(d: &DonTeams, pinned: &str) -> Value {
    json!({
        "id": d.id,
        "title": d.title,
        "pinned": !pinned.is_empty() && d.id == pinned,
        "trang_thai": d.trang_thai,
        "status_jp": d.status_jp,
        "han": d.han.map(|h| h.format("%Y-%m-%d").to_string()),
        "trien_khai": d.trien_khai,
        "check": d.check,
        "da_xong": d.da_xong,
        "co_tep": d.co_tep,
        "so_chuoi_chat": doc_hoi_thoai(&d.hoi_thoai_meta).len(),
        "etag": d.etag,
        "web_url": d.web_url,
    })
}

fn doc_anh_va_tep_cli(images: &[PathBuf], files: &[PathBuf]) -> Result<(Vec<Vec<u8>>, Vec<PathBuf>), String> {
    let mut anh = Vec::new();
    for p in images {
        let b = std::fs::read(p).map_err(|e| format!("Không đọc được ảnh {}: {e}", p.display()))?;
        anh.push(b);
    }
    for f in files {
        if !f.is_file() {
            return Err(format!("Không tìm thấy tệp {}", f.display()));
        }
    }
    Ok((anh, files.to_vec()))
}

fn chon_tag_theo_ten(danh_ba: &[NguoiTag], names: &[String]) -> Result<Vec<NguoiTag>, String> {
    let mut out = Vec::new();
    for raw in names {
        let q = bo_dau(raw);
        let hits: Vec<&NguoiTag> = danh_ba
            .iter()
            .filter(|n| bo_dau(&n.ten) == q || bo_dau(&n.ten).contains(&q))
            .collect();
        if hits.is_empty() {
            return Err(format!("Không tìm thấy người '{raw}' để @tag"));
        }
        let exact = hits.iter().find(|n| bo_dau(&n.ten) == q).copied();
        if let Some(e) = exact {
            out.push(e.clone());
        } else if hits.len() == 1 {
            out.push(hits[0].clone());
        } else {
            return Err(format!("Tên tag '{raw}' khớp nhiều người — hãy ghi đầy đủ hơn"));
        }
    }
    Ok(out)
}

pub(crate) fn them_at_thieu(text: &str, tags: &[NguoiTag]) -> String {
    let thieu: Vec<String> = tags.iter().map(|t| format!("@{}", t.ten)).filter(|a| !text.contains(a.as_str())).collect();
    if thieu.is_empty() {
        text.to_string()
    } else {
        format!("{}\n{text}", thieu.join(" "))
    }
}

fn la_lenh_xem(c: &Cmd) -> bool {
    matches!(
        c,
        Cmd::Status
            | Cmd::Auth(AuthArgs { action: AuthAction::Whoami })
            | Cmd::Nav(NavArgs { action: NavAction::Groups | NavAction::Channels { .. } | NavAction::Tabs { .. } })
            | Cmd::Orders(OrdersArgs { action: OrdersAction::List { .. } | OrdersAction::Get { .. } | OrdersAction::Edit { dry_run: true, .. } | OrdersAction::Assign { dry_run: true, .. } })
            | Cmd::Files(FilesArgs { action: FilesAction::List { .. } | FilesAction::Download { .. } })
            | Cmd::Chat(ChatArgs { action: ChatAction::Read { .. } | ChatAction::Download { .. } })
            | Cmd::Ai(AiArgs { action: AiAction::Status })
            | Cmd::Templates(TemplatesArgs { action: TemplatesAction::List })
    )
}

#[cfg(not(feature = "cadcraft"))]
fn chay_cad(_: CadArgs) -> Result<(Value, String), String> {
    Err("Bản này build không có CadCraft.".into())
}

#[cfg(feature = "cadcraft")]
fn chay_cad(c: CadArgs) -> Result<(Value, String), String> {
    let CadAction::ToDxf { paths, out_dir } = c.action;
    let la_dwg = |p: &PathBuf| p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("dwg"));
    let mut tep = Vec::new();
    for p in paths {
        if p.is_dir() {
            let mut v: Vec<PathBuf> = std::fs::read_dir(&p).map_err(|e| e.to_string())?.flatten().map(|e| e.path()).filter(la_dwg).collect();
            v.sort();
            tep.extend(v);
        } else {
            tep.push(p);
        }
    }
    if tep.is_empty() {
        return Err("Không có tệp .dwg nào.".into());
    }
    let (mut kq, mut dong, mut loi) = (Vec::new(), Vec::new(), 0);
    for p in &tep {
        match ohta_teams_cad::chuyen_dxf::chuyen(p, out_dir.as_deref()) {
            Ok(k) => {
                let bo = k.bo_qua.iter().map(|(l, n)| format!("{l} ×{n}")).collect::<Vec<_>>().join(", ");
                dong.push(format!("{} ({} thực thể){}", k.dxf.display(), k.so_thuc_the, if bo.is_empty() { String::new() } else { format!(" — ⚠ bỏ qua: {bo}") }));
                dong.extend(k.ghi_chu.iter().map(|g| format!("  ghi chú: {g}")));
                kq.push(json!({ "dwg": p, "ok": true, "ket_qua": k }));
            }
            Err(e) => {
                loi += 1;
                dong.push(format!("LỖI {}: {e}", p.display()));
                kq.push(json!({ "dwg": p, "ok": false, "loi": e }));
            }
        }
    }
    if loi > 0 {
        return Err(dong.join("\n"));
    }
    Ok((json!({ "tep": kq }), dong.join("\n")))
}

pub async fn chay_lenh(cmd: Cmd) -> Result<(Value, String), String> {
    let chi_xem = std::env::var("OHTA_CHI_XEM").ok();
    let duoc_giao = chi_xem.as_deref() == Some("giao") && matches!(&cmd, Cmd::Orders(OrdersArgs { action: OrdersAction::Assign { .. } }));
    let da_duyet = chi_xem.as_deref() != Some("1") && crate::duyet_gui::kiem(&cmd)?;
    if chi_xem.is_some() && !duoc_giao && !da_duyet && !la_lenh_xem(&cmd) {
        return Err("Chế độ chỉ xem: lệnh này sửa dữ liệu nên chưa được chạy. Hãy ghi nó vào khối ke_hoach để người dùng bấm Thực hiện.".into());
    }
    match cmd {
        Cmd::Ai(a) => return chay_ai(a).await,
        Cmd::Lab(l) => return chay_lab(l).await,
        Cmd::Templates(t) => return chay_templates(t),
        Cmd::Cad(c) => return tokio::task::spawn_blocking(move || chay_cad(c)).await.map_err(|e| e.to_string())?,
        Cmd::LamDon(o) => return tokio::task::spawn_blocking(move || crate::lam_don::chay_order(o)).await.map_err(|e| e.to_string())?,
        _ => {}
    }
    let gc = tao_graph_client()?;
    match cmd {
        Cmd::Status => {
            let ma = gc.ma_teams();
            let co_token = GraphClient::da_co_dang_nhap();
            let toi = if co_token && std::env::var_os("OHTA_OFFLINE").is_none() {
                gc.toi().await.ok()
            } else {
                None
            };
            let tab = config::tab_chon();
            let dl_info = file_dang_lam_mac_dinh()
                .and_then(|p| std::fs::read_to_string(p).ok())
                .and_then(|s| doc_dang_lam(&s).ok());
            let data = json!({
                "thu_muc_teams": gc.thu_muc_teams().display().to_string(),
                "co_teams_json": !ma.tenant_id.is_empty() && !ma.client_id.is_empty(),
                "da_dang_nhap": co_token,
                "tai_khoan": toi.as_ref().map(|x| json!({ "id": x.0, "ten": x.1 })),
                "tab_chon": tab,
                "cac_danh_sach": config::cac_o().into_iter().map(|(o, t, ten)| json!({ "o": o, "ten": ten, "bao_gia": config::la_bao_gia(&t), "tab": t })).collect::<Vec<_>>(),
                "don_chon": config::don_chon(),
                "thu_muc_goc": config::thu_muc_goc(),
                "tu_lam_moi": config::tu_lam_moi(),
                "chu_ky_lam_moi_giay": config::chu_ky_lam_moi_giay(),
                "dang_lam": dl_info.as_ref().map(|d| json!({ "luc": d.luc, "so_don": d.don.len() })),
            });
            let human = format!(
                "06_Teams: {}\nĐăng nhập: {} ({})\nTab chọn: {}\nĐơn ghim 📌: {}\nĐang làm: {}",
                gc.thu_muc_teams().display(),
                co_token,
                toi.map(|x| x.1).unwrap_or_else(|| "chưa xác minh".into()),
                {
                    let v: Vec<String> = config::cac_o().iter().map(|(_, t, _)| format!("{} › {} › {}", t.nhom_ten, t.kenh_ten, t.tab_ten)).collect();
                    if v.is_empty() { "chưa chọn".into() } else { v.join("; ") }
                },
                config::don_chon(),
                dl_info.map(|d| format!("{} đơn ({})", d.don.len(), d.luc)).unwrap_or_else(|| "chưa có".into())
            );
            Ok((data, human))
        }
        Cmd::Auth(AuthArgs { action }) => match action {
            AuthAction::Whoami => {
                let (id, ten) = gc.toi().await.map_err(|e| e.to_string())?;
                Ok((json!({ "id": id, "ten": ten }), format!("{ten} ({id})")))
            }
            AuthAction::LoginStart => {
                let m = gc.bat_dau_dang_nhap().await.map_err(|e| e.to_string())?;
                Ok((
                    json!({
                        "user_code": m.ma_nguoi_dung,
                        "verification_uri": m.url,
                        "device_code": m.ma_thiet_bi,
                        "interval": m.chu_ky,
                    }),
                    format!("Mở {} và nhập mã: {} (device_code={})", m.url, m.ma_nguoi_dung, m.ma_thiet_bi),
                ))
            }
            AuthAction::LoginPoll { device_code, interval } => {
                gc.cho_dang_nhap(&device_code, interval).await.map_err(|e| e.to_string())?;
                let (id, ten) = gc.toi().await.map_err(|e| e.to_string())?;
                Ok((json!({ "id": id, "ten": ten }), format!("Đăng nhập thành công: {ten}")))
            }
            AuthAction::Logout => {
                gc.dang_xuat().await;
                Ok((json!({ "logged_out": true }), "Đã đăng xuất.".into()))
            }
        },
        Cmd::Nav(NavArgs { action }) => match action {
            NavAction::Groups => {
                let ds = gc.nhom().await.map_err(|e| e.to_string())?;
                let v: Vec<Value> = ds.iter().map(|(id, ten)| json!({ "id": id, "ten": ten })).collect();
                let human = ds.iter().map(|(id, ten)| format!("{id}\t{ten}")).collect::<Vec<_>>().join("\n");
                Ok((Value::Array(v), human))
            }
            NavAction::Channels { group_id } => {
                let ds = gc.kenh_cua_nhom(&group_id).await.map_err(|e| e.to_string())?;
                let v: Vec<Value> = ds.iter().map(|(id, ten)| json!({ "id": id, "ten": ten })).collect();
                let human = ds.iter().map(|(id, ten)| format!("{id}\t{ten}")).collect::<Vec<_>>().join("\n");
                Ok((Value::Array(v), human))
            }
            NavAction::Tabs { group_id, channel_id } => {
                let ds = gc.tab_cua_kenh(&group_id, &channel_id).await.map_err(|e| e.to_string())?;
                let v: Vec<Value> = ds.iter().map(|t| json!({ "id": t.id, "ten": t.ten, "list_url": t.list_url })).collect();
                let human = ds
                    .iter()
                    .map(|t| format!("{}\t{}", t.ten, t.list_url.as_deref().unwrap_or("(chưa hỗ trợ)")))
                    .collect::<Vec<_>>()
                    .join("\n");
                Ok((Value::Array(v), human))
            }
            NavAction::SelectTab { group_id, channel_id, tab_name, add } => {
                let nhoms = gc.nhom().await.map_err(|e| e.to_string())?;
                let nhom_ten = nhoms.into_iter().find(|x| x.0 == group_id).map(|x| x.1).unwrap_or_else(|| group_id.clone());
                let kenhs = gc.kenh_cua_nhom(&group_id).await.map_err(|e| e.to_string())?;
                let kenh_ten = kenhs.into_iter().find(|x| x.0 == channel_id).map(|x| x.1).unwrap_or_else(|| channel_id.clone());
                let tabs = gc.tab_cua_kenh(&group_id, &channel_id).await.map_err(|e| e.to_string())?;
                let tab = tabs
                    .into_iter()
                    .find(|t| t.ten.eq_ignore_ascii_case(&tab_name))
                    .ok_or_else(|| format!("Không thấy tab '{tab_name}'"))?;
                let list_url = tab.list_url.ok_or("Tab này không phải tab Microsoft Lists")?;
                let (site_id, list_id) = gc.mo_list(&list_url).await.map_err(|e| e.to_string())?;
                let saved = TabDaChon {
                    nhom_id: group_id,
                    nhom_ten,
                    kenh_id: channel_id,
                    kenh_ten,
                    tab_ten: tab.ten,
                    site_id,
                    list_id,
                    list_url,
                };
                let cac = config::cac_o();
                let o = if !add {
                    0
                } else if let Some((o, _, _)) = cac.iter().find(|x| x.1.list_id == saved.list_id) {
                    *o
                } else {
                    (0..config::SO_O_DS).find(|o| !cac.iter().any(|x| x.0 == *o)).ok_or("Đã đủ số danh sách tối đa")?
                };
                config::ghi_o_danh_sach(o, Some(&saved));
                let msg = format!("Đã chọn tab (ô {}): {} › {} › {}", o + 1, saved.nhom_ten, saved.kenh_ten, saved.tab_ten);
                Ok((serde_json::to_value(&saved).unwrap(), msg))
            }
        },
        Cmd::Orders(OrdersArgs { action }) => {
            match action {
                OrdersAction::List { refresh, all, mine, user, quick, search, limit } => {
                    let kq = nap_tat_ca(&gc, refresh).await?;
                    let nguon = kq.iter().map(|k| k.nguon.as_str()).collect::<HashSet<_>>().into_iter().collect::<Vec<_>>().join(", ");
                    let kenh_cua: Vec<(&DonTeams, String, bool)> =
                        kq.iter().flat_map(|k| k.ds.iter().map(move |d| (d, ten_ds(&k.tab), config::la_bao_gia(&k.tab)))).collect();
                    let ds: Vec<DonTeams> = kq.iter().flat_map(|k| k.ds.iter().cloned()).collect();
                    let toi_ten = if mine { gc.toi().await.ok().map(|x| x.1) } else { None };
                    let hom_nay = chrono::Local::now().date_naive();
                    let kw = search.as_deref().unwrap_or("");
                    let dang_tim = !kw.trim().is_empty();
                    let user_norm = user.as_deref().map(bo_dau);
                    let ma_loc = quick.as_deref().unwrap_or("");
                    let pinned = config::don_chon();

                    let mut loc: Vec<&DonTeams> = ds
                        .iter()
                        .filter(|d| dang_tim || all || !d.da_xong)
                        .filter(|d| !mine || toi_ten.as_deref().map(|t| d.cua_toi(t)).unwrap_or(true))
                        .filter(|d| khop_tim(d, kw))
                        .filter(|d| {
                            user_norm.as_deref().map(|u| bo_dau(&d.trien_khai).contains(u) || bo_dau(&d.check).contains(u)).unwrap_or(true)
                        })
                        .filter(|d| khop_loc_nhanh(d, ma_loc, hom_nay))
                        .collect();
                    let total_matched = loc.len();
                    loc.truncate(limit);

                    let nhan = |d: &DonTeams| kenh_cua.iter().find(|x| std::ptr::eq(x.0, d) || (x.0.id == d.id && x.0.web_url == d.web_url)).map(|x| (x.1.clone(), x.2)).unwrap_or_default();
                    let items: Vec<Value> = loc
                        .iter()
                        .map(|d| {
                            let mut v = don_tom_tat(d, &pinned);
                            let (kenh, bg) = nhan(d);
                            v["kenh"] = json!(kenh);
                            v["bao_gia"] = json!(bg);
                            v
                        })
                        .collect();
                    let human = format!(
                        "Hiển thị {} / {} đơn khớp (tổng {}, nguồn: {})\n{}",
                        loc.len(),
                        total_matched,
                        ds.len(),
                        nguon,
                        loc.iter()
                            .map(|d| format!(
                                "{}\t{}\t{}\t{}\t{}",
                                d.id,
                                d.title,
                                nhan(d).0,
                                d.han.map(|h| h.format("%d/%m").to_string()).unwrap_or_else(|| "--".into()),
                                if d.trang_thai.is_empty() { &d.status_jp } else { &d.trang_thai }
                            ))
                            .collect::<Vec<_>>()
                            .join("\n")
                    );
                    Ok((
                        json!({
                            "source": nguon,
                            "total": ds.len(),
                            "matched": total_matched,
                            "items": items,
                        }),
                        human,
                    ))
                }
                OrdersAction::Get { id_or_title, refresh } => {
                    let (mut kq, i) = nap_cho_ma(&gc, &id_or_title, refresh).await?;
                    let DsKenh { tab: tab_cfg, cots, ds, .. } = kq.swap_remove(i);
                    let d = tim_don(&ds, &id_or_title)?;
                    let mut nhat = serde_json::Map::new();
                    let mut viet = serde_json::Map::new();
                    for c in &cots {
                        let gt = if c.ten == "Title" {
                            d.title.as_str()
                        } else {
                            d.gia_tri_cot(&c.tieu_de)
                        };
                        if phan_form(c) == PHAN_NHAT {
                            nhat.insert(c.tieu_de.clone(), Value::String(gt.to_string()));
                        } else {
                            viet.insert(c.tieu_de.clone(), Value::String(gt.to_string()));
                        }
                    }
                    let chains = doc_hoi_thoai(&d.hoi_thoai_meta);
                    let data = json!({
                        "kenh": ten_ds(&tab_cfg),
                        "bao_gia": config::la_bao_gia(&tab_cfg),
                        "summary": don_tom_tat(d, &config::don_chon()),
                        PHAN_NHAT: nhat,
                        PHAN_VIET: viet,
                        "hoi_thoai": chains.iter().map(|h| json!({
                            "conv_id": h.conv_id,
                            "channel_id": h.channel_id,
                            "team_internal_id": h.team_internal_id,
                        })).collect::<Vec<_>>(),
                    });
                    let human = format!(
                        "{} (ID: {}, Trạng thái: {}, Hạn: {})\nTK: {} | Check: {}\n{}",
                        d.title,
                        d.id,
                        d.trang_thai,
                        d.han.map(|h| h.format("%d/%m/%Y").to_string()).unwrap_or_else(|| "Chưa gán".into()),
                        d.trien_khai,
                        d.check,
                        d.tat_ca.iter().map(|(k, v)| format!("  - {k}: {v}")).collect::<Vec<_>>().join("\n")
                    );
                    Ok((data, human))
                }
                OrdersAction::Assign { ids, trien_khai, check, dry_run } => {
                    let kq = nap_tat_ca(&gc, true).await?;
                    let mut nhom: Vec<(usize, Vec<DonTeams>)> = Vec::new();
                    for ma in &ids {
                        let k = chon_ds(&kq, ma)?;
                        let i = kq.iter().position(|x| std::ptr::eq(x, k)).unwrap();
                        let d = tim_don(&k.ds, ma)?.clone();
                        match nhom.iter_mut().find(|x| x.0 == i) {
                            Some(x) => x.1.push(d),
                            None => nhom.push((i, vec![d])),
                        }
                    }
                    let mut data = Vec::new();
                    let mut human = Vec::new();
                    for (i, don) in nhom {
                        let (v, h) = crate::giao_don::chay(&gc, &kq[i].tab, &don, trien_khai.as_deref(), check.as_deref(), dry_run).await?;
                        data.push(v);
                        human.push(h);
                    }
                    Ok((if data.len() == 1 { data.remove(0) } else { Value::Array(data) }, human.join("\n")))
                }
                OrdersAction::Edit { id_or_title, sets, etag, dry_run } => {
                    let (mut kq, i) = nap_cho_ma(&gc, &id_or_title, false).await?;
                    let tab_cfg = kq[i].tab.clone();
                    let (cots, tab_don) = (kq[i].cots.clone(), kq[i].tab_don.clone());
                    let ds = &mut kq[i].ds;
                    let d = tim_don(ds, &id_or_title)?.clone();
                    let tu_don = danh_ba(ds, &cots);
                    let danh_ba_du = match gc.nguoi_cong_ty_va_site(&tab_cfg.list_url).await {
                        Ok((ct, site, _)) => gop_danh_ba(&tu_don, &ct, &site),
                        Err(_) => tu_don,
                    };

                    let mut pairs = Vec::new();
                    for expr in &sets {
                        let (cot, val) = phan_tich_lenh_set(&cots, &danh_ba_du, expr)?;
                        pairs.push((cot, val));
                    }
                    let mut resolved = Vec::new();
                    for (cot, val) in pairs {
                        if let ohta_teams_core::edit_order::GiaTriSua::Nguoi(ids) = val {
                            let mut moi_ids = Vec::new();
                            for id in ids {
                                if let Some(email) = id.strip_prefix(CHUA_CO_MA) {
                                    if dry_run {
                                        moi_ids.push(id);
                                    } else {
                                        moi_ids.push(gc.ma_nguoi(&tab_cfg.list_url, email).await.map_err(|e| e.to_string())?);
                                    }
                                } else {
                                    moi_ids.push(id);
                                }
                            }
                            resolved.push((cot, ohta_teams_core::edit_order::GiaTriSua::Nguoi(moi_ids)));
                        } else {
                            resolved.push((cot, val));
                        }
                    }
                    let refs: Vec<(&CotList, &ohta_teams_core::edit_order::GiaTriSua)> =
                        resolved.iter().map(|(c, v)| (*c, v)).collect();
                    let body = body_sua_don(&refs);
                    let use_etag = etag.unwrap_or_else(|| d.etag.clone());
                    if dry_run {
                        let v_body: Value = serde_json::from_str(&body).unwrap_or(Value::String(body));
                        return Ok((
                            json!({ "dry_run": true, "id": d.id, "title": d.title, "etag": use_etag, "patch_body": v_body }),
                            format!("[DRY RUN] Patch đơn {} ({}): {}", d.title, d.id, v_body),
                        ));
                    }
                    gc.sua_don(&tab_cfg.site_id, &tab_cfg.list_id, &d.id, &use_etag, &body)
                        .await
                        .map_err(|e| e.to_string())?;
                    let js = gc.tai_mot_don(&tab_cfg.site_id, &tab_cfg.list_id, &d.id).await.map_err(|e| e.to_string())?;
                    let mut updated = doc_don(&js, &cots, &khop_cot(&cots), &|id| format!("#{id}"))
                        .into_iter()
                        .next()
                        .unwrap_or(d);
                    updated.web_url = url_teams_mo_don(tab_don.as_ref(), Some(&tab_cfg.kenh_id), &updated.id, &updated.web_url, Some(&updated.title));
                    if let Some(pos) = ds.iter().position(|x| x.id == updated.id) {
                        ds[pos] = updated.clone();
                    }
                    ghi_dang_lam_gop(&kq);
                    Ok((don_tom_tat(&updated, &config::don_chon()), format!("Đã lưu đơn {} ({}).", updated.title, updated.id)))
                }
                OrdersAction::Pin { id_or_title, clear } => {
                    let kq = nap_tat_ca(&gc, false).await?;
                    if clear || id_or_title.is_none() {
                        config::set_don_chon("");
                        ghi_dang_lam_gop(&kq);
                        return Ok((json!({ "don_chon": "" }), "Đã bỏ ghim đơn đang làm.".into()));
                    }
                    let ma = id_or_title.as_deref().unwrap();
                    let target = tim_don(&chon_ds(&kq, ma)?.ds, ma)?;
                    config::set_don_chon(&target.id);
                    ghi_dang_lam_gop(&kq);
                    Ok((
                        json!({ "don_chon": target.id, "title": target.title }),
                        format!("Đã ghim 📌 đơn đang làm: {} ({})", target.title, target.id),
                    ))
                }
            }
        }
        Cmd::Files(FilesArgs { action }) => {
            let ma = match &action {
                FilesAction::List { id_or_title } | FilesAction::Download { id_or_title, .. } | FilesAction::Upload { id_or_title, .. } => id_or_title.clone(),
            };
            let (mut kq, i) = nap_cho_ma(&gc, &ma, false).await?;
            let DsKenh { tab: tab_cfg, ds, .. } = kq.swap_remove(i);
            match action {
                FilesAction::List { id_or_title } => {
                    let d = tim_don(&ds, &id_or_title)?;
                    let tep = gc.tep_cua_don(&tab_cfg.list_url, &tab_cfg.list_id, &d.id).await.map_err(|e| e.to_string())?;
                    let v: Vec<Value> = tep.iter().map(|t| json!({ "ten": t.ten, "duong_dan": t.duong_dan })).collect();
                    let human = if tep.is_empty() {
                        format!("Đơn {} chưa có tệp đính kèm.", d.title)
                    } else {
                        tep.iter().map(|t| t.ten.clone()).collect::<Vec<_>>().join("\n")
                    };
                    Ok((json!({ "id": d.id, "title": d.title, "files": v }), human))
                }
                FilesAction::Download { id_or_title, name, out_dir } => {
                    let d = tim_don(&ds, &id_or_title)?;
                    let tep = gc.tep_cua_don(&tab_cfg.list_url, &tab_cfg.list_id, &d.id).await.map_err(|e| e.to_string())?;
                    let can_tai: Vec<_> = if let Some(ref n) = name {
                        tep.into_iter().filter(|t| t.ten.eq_ignore_ascii_case(n)).collect()
                    } else {
                        tep
                    };
                    if can_tai.is_empty() {
                        return Err("Không tìm thấy tệp phù hợp để tải".into());
                    }
                    let mut saved = Vec::new();
                    for t in &can_tai {
                        let p = gc.tai_tep(&tab_cfg.list_url, &d.id, t, out_dir.as_deref()).await.map_err(|e| e.to_string())?;
                        saved.push(json!({ "ten": t.ten, "path": p.display().to_string() }));
                    }
                    let mut human = saved.iter().map(|x| x["path"].as_str().unwrap_or("").to_string()).collect::<Vec<_>>().join("\n");
                    let (dxf, canh_bao) = if out_dir.is_some() { tu_chuyen_dwg(saved.iter().filter_map(|x| x["path"].as_str()).map(PathBuf::from)) } else { (Vec::new(), Vec::new()) };
                    for l in dxf.iter().map(|p| format!("→ DXF: {}", p.display())).chain(canh_bao.iter().cloned()) {
                        human.push_str(&format!("\n{l}"));
                    }
                    Ok((json!({ "downloaded": saved, "dxf": dxf, "canh_bao": canh_bao }), human))
                }
                FilesAction::Upload { id_or_title, paths } => {
                    let d = tim_don(&ds, &id_or_title)?;
                    let mut da_co: Vec<String> = gc
                        .tep_cua_don(&tab_cfg.list_url, &tab_cfg.list_id, &d.id)
                        .await
                        .map_err(|e| e.to_string())?
                        .into_iter()
                        .map(|t| t.ten)
                        .collect();
                    let mut uploaded = Vec::new();
                    for p in &paths {
                        let moi = gc
                            .them_tep_don(&tab_cfg.list_url, &tab_cfg.list_id, &d.id, p, &da_co)
                            .await
                            .map_err(|e| e.to_string())?;
                        da_co.push(moi.ten.clone());
                        uploaded.push(json!({ "ten": moi.ten, "duong_dan": moi.duong_dan }));
                    }
                    Ok((
                        json!({ "id": d.id, "title": d.title, "uploaded": uploaded }),
                        format!("Đã đính kèm {} tệp lên đơn {}.", uploaded.len(), d.title),
                    ))
                }
            }
        }
        Cmd::Chat(ChatArgs { action }) => {
            if let ChatAction::Forward { since } = action {
                return chuyen_tiep_moi_ds(&gc, since).await;
            }
            let ma = match &action {
                ChatAction::Read { id_or_title }
                | ChatAction::Sync { id_or_title }
                | ChatAction::Download { id_or_title, .. }
                | ChatAction::Reply { id_or_title, .. }
                | ChatAction::Create { id_or_title, .. } => id_or_title.clone(),
                ChatAction::Forward { .. } => unreachable!(),
            };
            let (mut kq, i) = nap_cho_ma(&gc, &ma, false).await?;
            let DsKenh { tab: tab_cfg, cots, ds, tab_don, .. } = kq.swap_remove(i);
            match action {
                ChatAction::Read { id_or_title } => {
                    let d = tim_don(&ds, &id_or_title)?;
                    let chains = gc.hoi_thoai_don(d, &tab_cfg.nhom_id, &tab_cfg.kenh_id).await;
                    let mut kq = Vec::new();
                    let mut lines = Vec::new();
                    for h in &chains {
                        match gc.tai_chuoi(h).await.map_err(|e| e.to_string())? {
                            Some((nhom_ten, nhom_id, tin)) => {
                                for t in &tin {
                                    lines.push(format!(
                                        "[{}] {} ({}): {}",
                                        nhom_ten,
                                        t.nguoi,
                                        t.luc.map(|l| l.format("%d/%m %H:%M").to_string()).unwrap_or_default(),
                                        t.chu
                                    ));
                                }
                                kq.push(json!({
                                    "nhom_id": nhom_id,
                                    "nhom_ten": nhom_ten,
                                    "channel_id": h.channel_id,
                                    "conv_id": h.conv_id,
                                    "messages": tin,
                                }));
                            }
                            None => kq.push(json!({
                                "channel_id": h.channel_id,
                                "conv_id": h.conv_id,
                                "error": "Chưa tham gia nhóm Teams này"
                            })),
                        }
                    }
                    Ok((json!({ "id": d.id, "title": d.title, "threads": kq }), lines.join("\n")))
                }
                ChatAction::Sync { id_or_title } => {
                    let d = tim_don(&ds, &id_or_title)?;
                    let tm = ohta_teams_ai::intake::thu_muc_don(&config::thu_muc_goc(), &d.title)
                        .ok_or_else(|| format!("Chưa có thư mục đơn {}.", d.title))?;
                    let (tong, moi, canh_bao) = ohta_teams_ai::chat_don::lay_chat(d, &tm, &gc).await?;
                    let dong = if moi.is_empty() { "Không có tin mới.".to_string() } else { format!("{} tin mới:\n{}", moi.len(), moi.join("\n")) };
                    Ok((json!({ "id": d.id, "tong": tong, "moi": moi, "canh_bao": canh_bao }), dong))
                }
                ChatAction::Download { id_or_title, messages, latest, all_channels, out_dir } => {
                    let d = tim_don(&ds, &id_or_title)?;
                    crate::tai_chat::chay(&gc, d, &tab_cfg.kenh_id, &messages, latest, all_channels, out_dir).await
                }
                ChatAction::Reply { id_or_title, text, channel, tags, files, images } => {
                    let d = tim_don(&ds, &id_or_title)?;
                    let (anh, tep) = doc_anh_va_tep_cli(&images, &files)?;
                    let chains = doc_hoi_thoai(&d.hoi_thoai_meta);
                    let h = if let Some(ref ch) = channel {
                        chains.into_iter().find(|x| x.channel_id == *ch).ok_or("Không thấy chuỗi ở kênh chỉ định")?
                    } else {
                        chains
                            .iter()
                            .find(|x| x.channel_id == tab_cfg.kenh_id)
                            .cloned()
                            .or_else(|| chains.into_iter().next())
                            .ok_or("Đơn chưa có chuỗi chat nào — dùng `chat create`")?
                    };
                    let (nhom_id, nhom_ten) = gc
                        .nhom_cua_internal(&h.team_internal_id)
                        .await
                        .map_err(|e| e.to_string())?
                        .ok_or("Tài khoản chưa vào nhóm của chuỗi chat này")?;
                    chan_kenh_nhan_don(&nhom_ten, &tab_cfg.kenh_id)?;
                    let nguoi_tags = if tags.is_empty() {
                        Vec::new()
                    } else {
                        let (_, _, all_tags) = gc.nguoi_cong_ty_va_site(&tab_cfg.list_url).await.map_err(|e| e.to_string())?;
                        chon_tag_theo_ten(&all_tags, &tags)?
                    };
                    let text = them_at_thieu(&text, &nguoi_tags);
                    gc.tra_loi(&nhom_id, &h, &text, &nguoi_tags, &anh, &tep, &d.title)
                        .await
                        .map_err(|e| e.to_string())?;
                    Ok((
                        json!({ "id": d.id, "title": d.title, "nhom": nhom_ten, "conv_id": h.conv_id }),
                        format!("Đã gửi trả lời vào chuỗi đơn {} trong nhóm {nhom_ten}.", d.title),
                    ))
                }
                ChatAction::Create { id_or_title, text, channel, tags, files, images } => {
                    let d = tim_don(&ds, &id_or_title)?;
                    let (anh, tep) = doc_anh_va_tep_cli(&images, &files)?;
                    let kenh_id = channel.unwrap_or_else(|| tab_cfg.kenh_id.clone());
                    let kenh = kenh_pho_bien(&ds, 5)
                        .into_iter()
                        .find(|k| k.channel_id == kenh_id)
                        .unwrap_or(HoiThoai {
                            conv_id: String::new(),
                            channel_id: kenh_id.clone(),
                            team_internal_id: String::new(),
                        });
                    let (nhom_id, nhom_ten) = if !kenh.team_internal_id.is_empty() {
                        gc.nhom_cua_internal(&kenh.team_internal_id)
                            .await
                            .map_err(|e| e.to_string())?
                            .ok_or("Tài khoản chưa vào nhóm của kênh này")?
                    } else {
                        (tab_cfg.nhom_id.clone(), tab_cfg.nhom_ten.clone())
                    };
                    chan_kenh_nhan_don(&nhom_ten, &tab_cfg.kenh_id)?;
                    let nguoi_tags = if tags.is_empty() {
                        Vec::new()
                    } else {
                        let (_, _, all_tags) = gc.nguoi_cong_ty_va_site(&tab_cfg.list_url).await.map_err(|e| e.to_string())?;
                        chon_tag_theo_ten(&all_tags, &tags)?
                    };
                    let text = them_at_thieu(&text, &nguoi_tags);
                    let mut ten_nguoi = HashMap::new();
                    for (id, ten) in danh_ba(&ds, &cots) {
                        ten_nguoi.insert(id, ten);
                    }
                    let (chuoi, tb, _) = gc
                        .tao_chuoi_cho_don(
                            &tab_cfg,
                            tab_don.as_ref(),
                            d,
                            &ds,
                            &kenh,
                            &nhom_id,
                            &nhom_ten,
                            &text,
                            &nguoi_tags,
                            &anh,
                            &tep,
                            &cots,
                            &ten_nguoi,
                        )
                        .await
                        .map_err(|e| e.to_string())?;
                    Ok((
                        json!({ "id": d.id, "title": d.title, "conv_id": chuoi.conv_id, "message": tb }),
                        tb,
                    ))
                }
                ChatAction::Forward { .. } => unreachable!(),
            }
        }
        Cmd::Ai(_) | Cmd::Lab(_) | Cmd::Templates(_) | Cmd::LamDon(_) | Cmd::Cad(_) => unreachable!(),
    }
}

/// AI gửi nhầm vào kênh nhận đơn OHTA-受注 nhiều lần (19/12/2026): chat reply/create chỉ gửi vào kênh đơn.
fn chan_kenh_nhan_don(nhom_ten: &str, kenh_don: &str) -> Result<(), String> {
    if nhom_ten.contains("受注") {
        return Err(format!("Không gửi vào kênh nhận đơn {nhom_ten}. Dùng kênh đơn OHTA-日本: --channel {kenh_don} (hoặc bỏ --channel)."));
    }
    Ok(())
}

#[cfg(test)]
mod test_chan_kenh {
    #[test]
    fn chan_kenh_nhan_don() {
        assert!(super::chan_kenh_nhan_don("OHTA-受注", "x").is_err());
        assert!(super::chan_kenh_nhan_don("OHTA-日本", "x").is_ok());
    }
}

async fn chuyen_tiep_ds(gc: &GraphClient, k: &DsKenh, since: Option<&str>) -> Result<(usize, String), String> {
    let (tab_cfg, cots, ds, tab_don) = (&k.tab, &k.cots, &k.ds, &k.tab_don);
    let kenh = kenh_pho_bien(&ds, 2);
    let dich = kenh.iter().find(|k| k.channel_id == tab_cfg.kenh_id).ok_or("chưa xác định được kênh đích")?;
    let nguon = kenh.iter().find(|k| k.channel_id != tab_cfg.kenh_id).ok_or("chưa xác định được kênh nguồn")?;
    let nhom_nguon = gc.nhom_cua_internal(&nguon.team_internal_id).await.map_err(|e| e.to_string())?.ok_or("Chưa vào nhóm nguồn")?;
    let nhom_dich = gc.nhom_cua_internal(&dich.team_internal_id).await.map_err(|e| e.to_string())?.ok_or("Chưa vào nhóm đích")?;
    let moc = since
        .and_then(|s| ohta_teams_core::parse_graph::doc_ngay(s))
        .or_else(|| config::moc_chuyen(0))
        .unwrap_or_else(|| {
            let today = chrono::Local::now().date_naive().and_hms_opt(0, 0, 0).unwrap();
            chrono::TimeZone::from_local_datetime(&chrono::Local, &today).unwrap()
        })
        .naive_local();
    let tin = gc.tin_kenh_tu_moc(&nhom_nguon.0, &nguon.channel_id, moc).await.map_err(|e| e.to_string())?;
    let mut don_theo_goc: HashMap<String, &DonTeams> = HashMap::new();
    let mut goc_set = HashSet::new();
    for d in ds.iter() {
        for h in doc_hoi_thoai(&d.hoi_thoai_meta) {
            if h.channel_id == nguon.channel_id && h.team_internal_id == nguon.team_internal_id {
                goc_set.insert(h.conv_id.clone());
                don_theo_goc.insert(h.conv_id, d);
            }
        }
    }
    let can = tin_can_chuyen(&tin, moc, &goc_set);
    let mut by_goc: HashMap<String, Vec<ohta_teams_core::TinNhan>> = HashMap::new();
    for t in can {
        by_goc.entry(t.goc_id.clone()).or_default().push(t);
    }
    let all_tags = match gc.nguoi_cong_ty_va_site(&tab_cfg.list_url).await {
        Ok((_, _, t)) => t,
        Err(_) => Vec::new(),
    };
    let mut ten_nguoi = HashMap::new();
    for (id, ten) in danh_ba(&ds, &cots) {
        ten_nguoi.insert(id, ten);
    }
    let mut so = 0usize;
    for (goc_id, msgs) in by_goc {
        if let Some(d) = don_theo_goc.get(&goc_id) {
            so += gc
                .chuyen_tin_don(
                    &tab_cfg,
                    tab_don.as_ref(),
                    d,
                    &ds,
                    &msgs,
                    &nhom_nguon.1,
                    dich,
                    &nhom_dich.0,
                    &nhom_dich.1,
                    &cots,
                    &all_tags,
                    &ten_nguoi,
                )
                .await
                .map_err(|e| e.to_string())?;
        }
    }
    Ok((so, nhom_dich.1))
}

async fn chuyen_tiep_moi_ds(gc: &GraphClient, since: Option<String>) -> Result<(Value, String), String> {
    let kq = nap_tat_ca(gc, false).await?;
    let mut tong = 0;
    let mut dong = Vec::new();
    for k in kq.iter().filter(|k| !config::la_bao_gia(&k.tab)) {
        match chuyen_tiep_ds(gc, k, since.as_deref()).await {
            Ok((so, nhom)) => {
                tong += so;
                dong.push(format!("{}: {so} tin sang {nhom}", ten_ds(&k.tab)));
            }
            Err(e) => dong.push(format!("{}: bỏ qua — {e}", ten_ds(&k.tab))),
        }
    }
    Ok((json!({ "forwarded": tong, "chi_tiet": dong }), format!("Đã chuyển tiếp {tong} tin.
{}", dong.join("
"))))
}

async fn giai_quyet_don_ai(
    id_or_title_or_dir: &str,
    dir_override: Option<PathBuf>,
    tai_teams_neu_thieu: bool,
) -> Result<(PathBuf, String, Option<(GraphClient, TabDaChon, DonTeams)>), String> {
    if let Some(d) = dir_override {
        let ten = d
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(id_or_title_or_dir)
            .to_string();
        return Ok((d, ten, None));
    }

    let p = PathBuf::from(id_or_title_or_dir);
    if p.is_dir() && (id_or_title_or_dir.contains('\\') || id_or_title_or_dir.contains('/')) {
        let ten = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(id_or_title_or_dir)
            .to_string();
        return Ok((p, ten, None));
    }

    let goc = config::thu_muc_goc();
    if !tai_teams_neu_thieu && !goc.trim().is_empty() {
        let candidate = PathBuf::from(goc.trim()).join(id_or_title_or_dir);
        if candidate.is_dir() {
            return Ok((candidate, id_or_title_or_dir.to_string(), None));
        }
    }

    if let Ok(gc) = tao_graph_client() {
        if let Ok((mut kq, i)) = nap_cho_ma(&gc, id_or_title_or_dir, false).await {
            let DsKenh { tab: tab_cfg, ds, .. } = kq.swap_remove(i);
            {
                if let Ok(don) = tim_don(&ds, id_or_title_or_dir).cloned() {
                    let dir = if !goc.trim().is_empty() {
                        PathBuf::from(goc.trim()).join(&don.title)
                    } else {
                        return Err("Chưa cấu hình Thư mục đơn (thu_muc_goc) — truyền thêm --dir <thư_mục>".into());
                    };
                    let title = don.title.clone();
                    return Ok((dir, title, Some((gc, tab_cfg, don))));
                }
            }
        }
    }

    if !goc.trim().is_empty() {
        let candidate = PathBuf::from(goc.trim()).join(id_or_title_or_dir);
        return Ok((candidate, id_or_title_or_dir.to_string(), None));
    }
    Err(format!(
        "Không xác định được thư mục cho '{id_or_title_or_dir}' — hãy cài ThuMucGoc hoặc truyền --dir"
    ))
}

async fn chay_ai(args: AiArgs) -> Result<(Value, String), String> {
    let ws = AiWorkspace::discover(None);
    match args.action {
        AiAction::Status => {
            let cfg = doc_cau_hinh_ai();
            let has_claude_key = !doc_key_ai(Some(&ws.goc_ohta), None).trim().is_empty();
            let has_ncc_key = co_key_ncc(Some(&ws.goc_ohta), &cfg.ncc);
            let cli_claude = tim_cli(NGUON_CLI_CLAUDE);
            let cli_agy = tim_cli(NGUON_CLI_AGY);
            let py = ws.kiem_python().ok();
            let mau_res = ws.danh_sach_mau().ok();
            let so_mau = match mau_res.as_ref() {
                Some(Value::Array(a)) => a.len(),
                Some(Value::Object(m)) => m.get("mau").and_then(|v| v.as_array()).map(|a| a.len()).unwrap_or(0),
                _ => 0,
            };
            let data = json!({
                "goc_ohta": ws.goc_ohta,
                "fname_dir": ws.fname_dir,
                "ai_data_dir": ws.ai_data_dir,
                "bai_hoc_dir": ws.bai_hoc_dir,
                "ve_dxf_dir": ws.ve_dxf_dir,
                "la_may_admin": ws.la_may_admin(),
                "cau_hinh": cfg,
                "co_claude_key": has_claude_key,
                "co_key_nha_cung_cap": has_ncc_key,
                "cli_claude": cli_claude,
                "cli_agy": cli_agy,
                "python": py.as_ref().map(|(exe, ezdxf)| json!({"exe": exe, "ezdxf": ezdxf})),
                "so_mau_ve_dxf": so_mau,
            });
            let human = format!(
                "OHTA Root: {}\nAdmin: {}\nNguồn AI: {}\nKey Claude: {} | Key nhà cung cấp: {}\nPython: {} | Mẫu vẽ DXF: {}",
                ws.goc_ohta.display(),
                ws.la_may_admin(),
                mo_ta_nguon(&cfg),
                has_claude_key,
                has_ncc_key,
                py.map(|(e, ok)| format!("{e} (ezdxf={ok})")).unwrap_or_else(|| "không có".into()),
                so_mau
            );
            Ok((data, human))
        }
        AiAction::ConfigSet {
            source,
            provider,
            model,
            thinking,
            lessons_dir,
            consent,
        } => {
            let mut cfg = doc_cau_hinh_ai();
            if let Some(s) = source {
                let norm = match s.as_str() {
                    "cli_claude" | "claude_cli" => NGUON_CLI_CLAUDE.to_string(),
                    "cli_agy" | "antigravity" => NGUON_CLI_AGY.to_string(),
                    "api" | "claude" => NGUON_CLAUDE.to_string(),
                    _ => return Err("Nguồn AI hợp lệ: api | claude_cli | antigravity".into()),
                };
                cfg.nguon = norm;
            }
            if let Some(p) = provider {
                if !CAC_NCC.iter().any(|n| n.ma == p) {
                    let ds: Vec<&str> = CAC_NCC.iter().map(|n| n.ma).collect();
                    return Err(format!("Nhà cung cấp hợp lệ: {}", ds.join(" | ")));
                }
                cfg.ncc = p;
            }
            if let Some(m) = model {
                cfg.model = m;
            }
            if let Some(t) = thinking {
                cfg.suy_nghi = t;
            }
            if let Some(d) = lessons_dir {
                cfg.bai_hoc_dir = d.to_string_lossy().to_string();
            }
            if let Some(c) = consent {
                cfg.dong_y = c;
            }
            ghi_cau_hinh_ai(&cfg)?;
            Ok((
                json!(cfg),
                format!("Đã lưu cấu hình AI: {}", mo_ta_nguon(&cfg)),
            ))
        }
        AiAction::Init {
            id_or_title_or_dir,
            dir,
        } => {
            let (folder, title, teams) =
                giai_quyet_don_ai(&id_or_title_or_dir, dir, true).await?;
            tao_moi_truong_ai(&folder)?;
            let tai = match &teams {
                Some((gc, tab, don)) => Some(ws.tao_thu_muc_don(don, &folder, gc, &tab.list_url, &tab.list_id).await?),
                None => None,
            };
            let (n, gop, loi) = tai.unwrap_or_default();
            let tn = doc_tiep_nhan_don(&folder);
            Ok((
                json!({ "title": title, "thu_muc": folder, "tiep_nhan": tn, "so_tep": n, "da_gop_bango": gop, "loi": loi }),
                format!("Đã tạo môi trường AI tại {}: {n} tệp gốc{}{}", folder.join("ai").display(), if gop { ", đã gộp 番号.PDF" } else { "" }, loi.iter().map(|l| format!("\n⚠ {l}")).collect::<String>()),
            ))
        }
        AiAction::Intake {
            id_or_title,
            dir,
            merge_bango,
        } => {
            let (folder, title, teams) =
                giai_quyet_don_ai(&id_or_title, dir, true).await?;
            let tn = if let Some((gc, tab_cfg, don)) = teams {
                let tep = gc
                    .tep_cua_don(&tab_cfg.list_url, &tab_cfg.list_id, &don.id)
                    .await
                    .unwrap_or_default();
                ws.tiep_nhan_don(&don, &folder, &tep, Some(&gc), &tab_cfg.list_url, None)
                    .await?
            } else {
                let don = DonTeams {
                    title: title.clone(),
                    ..Default::default()
                };
                ws.tiep_nhan_don(&don, &folder, &[], None, "", None).await?
            };
            let mut merged_pdf = None;
            if merge_bango {
                let pdfs: Vec<PathBuf> = tn
                    .tep
                    .iter()
                    .filter(|t| t.ten.to_ascii_lowercase().ends_with(".pdf"))
                    .map(|t| {
                        folder
                            .join("ai")
                            .join("goc")
                            .join(ohta_teams_ai::intake::ten_an_toan(&t.ten))
                    })
                    .filter(|p| p.is_file())
                    .collect();
                if !pdfs.is_empty() {
                    merged_pdf = Some(ws.gop_bango(&folder, &pdfs)?);
                }
            }
            Ok((
                json!({ "title": title, "thu_muc": folder, "tiep_nhan": tn, "bango_pdf": merged_pdf }),
                format!("Tiếp nhận {} tệp cho đơn {title}.", tn.tep.len()),
            ))
        }
        AiAction::Read {
            id_or_title,
            dir,
            company,
        } => {
            let (folder, title, _) =
                giai_quyet_don_ai(&id_or_title, dir, false).await?;
            let tn = doc_tiep_nhan_don(&folder).unwrap_or_default();
            let cty = company
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(tn.cong_ty);
            let ct = ws.doc_ban_ve(&folder, &title, &cty, None).await?;
            Ok((
                json!({ "title": title, "thu_muc": folder, "so_tam": ct.tam.len(), "so_nghi_van": ct.nghi_van.len(), "chi_tiet": ct }),
                format!("Đã đọc {} tấm, {} nghi vấn cho đơn {title}.", ct.tam.len(), ct.nghi_van.len()),
            ))
        }
        AiAction::Rules { id_or_title, dir } => {
            let (folder, title, _) =
                giai_quyet_don_ai(&id_or_title, dir, false).await?;
            let mut ct = doc_chi_tiet_don(&folder)
                .ok_or_else(|| "Chưa có chi_tiet.json".to_string())?;
            let vd = ws.kiem_luat(&folder, &mut ct);
            ohta_teams_ai::pipeline::luu_chi_tiet_don(&folder, &ct)?;
            Ok((
                json!({ "title": title, "so_van_de": vd.len(), "van_de": vd }),
                format!("Kiểm luật cho {title}: {} vấn đề.", vd.len()),
            ))
        }
        AiAction::Unfold { id_or_title, dir } => {
            let (folder, title, _) =
                giai_quyet_don_ai(&id_or_title, dir, false).await?;
            let ct = doc_chi_tiet_don(&folder)
                .ok_or_else(|| "Chưa có chi_tiet.json".to_string())?;
            let tk = ws.tao_trien_khai(&folder, &title, &ct);
            luu_trien_khai_don(&folder, &tk)?;
            Ok((
                json!({ "title": title, "so_tam": tk.tam.len(), "trien_khai": tk }),
                format!("Đã tính triển khai {} tấm cho đơn {title}.", tk.tam.len()),
            ))
        }
        AiAction::Draw { id_or_title, dir } => {
            let (folder, title, _) =
                giai_quyet_don_ai(&id_or_title, dir, false).await?;
            let ct = doc_chi_tiet_don(&folder)
                .ok_or_else(|| "Chưa có chi_tiet.json".to_string())?;
            let tk = match doc_trien_khai_don(&folder) {
                Some(t) => t,
                None => {
                    let t = ws.tao_trien_khai(&folder, &title, &ct);
                    luu_trien_khai_don(&folder, &t)?;
                    t
                }
            };
            let res = ws.ve_ban_ve(&folder, &title, &ct, &tk)?;
            Ok((
                json!(res),
                format!("Đã vẽ {} DXF / {} PNG cho đơn {title}.", res.dxf_files.len(), res.png_files.len()),
            ))
        }
        AiAction::Refine {
            id_or_title,
            bango,
            prompt,
            dir,
        } => {
            let (folder, title, _) =
                giai_quyet_don_ai(&id_or_title, dir, false).await?;
            let res = ws.tinh_chinh_tam(&folder, &bango, &prompt, None).await?;
            Ok((
                json!({ "title": title, "bango": bango, "ket_qua": res }),
                format!("Đã tinh chỉnh {bango}.py: {}", res.giai_thich),
            ))
        }
        AiAction::Undo {
            id_or_title,
            bango,
            dir,
        } => {
            let (folder, title, _) =
                giai_quyet_don_ai(&id_or_title, dir, false).await?;
            let ok = ws.hoan_tac_tam(&folder, &bango)?;
            Ok((
                json!({ "title": title, "bango": bango, "reverted": ok }),
                if ok {
                    format!("Đã hoàn tác {bango}.py.")
                } else {
                    format!("Chưa có bản sao lưu cho {bango}.py.")
                },
            ))
        }
        AiAction::Dossier { id_or_title, dir } => {
            let (folder, title, _) =
                giai_quyet_don_ai(&id_or_title, dir, false).await?;
            let tn = doc_tiep_nhan_don(&folder);
            let ct = doc_chi_tiet_don(&folder);
            let kt = doc_kiem_tra_don(&folder);
            let tk = doc_trien_khai_don(&folder);
            let md_path = folder.join("ai").join("ho_so").join("ho_so_don.md");
            let tom_tat_tam: Vec<Value> = ct
                .as_ref()
                .map(|c| {
                    c.tam
                        .iter()
                        .map(|t| json!({"ten": ten_tam(t), "M": t.m, "T": t.t, "Q": t.q, "KT": t.kich_thuoc}))
                        .collect()
                })
                .unwrap_or_default();
            Ok((
                json!({
                    "title": title,
                    "thu_muc": folder,
                    "ho_so_md": md_path.is_file().then_some(md_path),
                    "tiep_nhan": tn,
                    "tom_tat_tam": tom_tat_tam,
                    "kiem_tra": kt,
                    "trien_khai": tk,
                }),
                format!("Hồ sơ đơn {title}: {} tấm", tom_tat_tam.len()),
            ))
        }
        AiAction::Pack { id_or_title, dir } => {
            let (folder, title, _) =
                giai_quyet_don_ai(&id_or_title, dir, false).await?;
            let zip_path = ws.dong_goi_ban_ve(&folder, &title)?;
            Ok((
                json!({ "title": title, "zip": zip_path }),
                format!("Đã đóng gói {}", zip_path.display()),
            ))
        }
    }
}

fn thu_muc_lab(ws: &AiWorkspace, name_or_dir: &str) -> PathBuf {
    let p = PathBuf::from(name_or_dir);
    if p.is_dir() && (name_or_dir.contains('\\') || name_or_dir.contains('/')) {
        p
    } else {
        ws.thu_muc_thu_nhanh_goc().join(name_or_dir)
    }
}

async fn chay_lab(args: LabArgs) -> Result<(Value, String), String> {
    let ws = AiWorkspace::discover(None);
    match args.action {
        LabAction::List => {
            let ds = ws.cac_lan_thu();
            Ok((
                json!({ "thu_nhanh_dir": ws.thu_muc_thu_nhanh_goc(), "count": ds.len(), "items": ds }),
                format!("{} lần thử nhanh.", ds.len()),
            ))
        }
        LabAction::New { name, file } => {
            let info = ws.tao_thu_nhanh(name.as_deref(), file.as_deref())?;
            Ok((
                json!(info),
                format!("Đã tạo lần thử nhanh tại {}", info.thu_muc.display()),
            ))
        }
        LabAction::Read {
            name_or_dir,
            company,
        } => {
            let dir = thu_muc_lab(&ws, &name_or_dir);
            let ten = dir
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("thu")
                .to_string();
            let ct = ws
                .doc_ban_ve(&dir, &ten, company.as_deref().unwrap_or(""), None)
                .await?;
            Ok((
                json!({ "ten": ten, "thu_muc": dir, "chi_tiet": ct }),
                ws.mo_ta_thu_nhanh(&dir),
            ))
        }
        LabAction::Draw { name_or_dir } => {
            let dir = thu_muc_lab(&ws, &name_or_dir);
            let ten = dir
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("thu")
                .to_string();
            let ct = doc_chi_tiet_don(&dir)
                .ok_or_else(|| "Chưa có chi_tiet.json — hãy chạy `lab read` trước".to_string())?;
            let tk = ws.tao_trien_khai(&dir, &ten, &ct);
            luu_trien_khai_don(&dir, &tk)?;
            let res = ws.ve_ban_ve(&dir, &ten, &ct, &tk)?;
            Ok((
                json!(res),
                format!("Đã vẽ {} DXF / {} PNG thử nhanh.", res.dxf_files.len(), res.png_files.len()),
            ))
        }
        LabAction::Refine {
            name_or_dir,
            bango,
            prompt,
        } => {
            let dir = thu_muc_lab(&ws, &name_or_dir);
            let res = ws.tinh_chinh_tam(&dir, &bango, &prompt, None).await?;
            Ok((json!(res), format!("Đã tinh chỉnh {bango}.py: {}", res.giai_thich)))
        }
        LabAction::Undo { name_or_dir, bango } => {
            let dir = thu_muc_lab(&ws, &name_or_dir);
            let ok = ws.hoan_tac_tam(&dir, &bango)?;
            Ok((
                json!({ "bango": bango, "reverted": ok }),
                if ok { format!("Đã hoàn tác {bango}.py.") } else { "Không có bản backup.".into() },
            ))
        }
    }
}

fn chay_templates(args: TemplatesArgs) -> Result<(Value, String), String> {
    let ws = AiWorkspace::discover(None);
    match args.action {
        TemplatesAction::CheckPython => {
            let (py, ezdxf) = ws.kiem_python()?;
            Ok((
                json!({ "python": py, "ezdxf": ezdxf }),
                format!("Python: {py} | ezdxf={ezdxf}"),
            ))
        }
        TemplatesAction::InstallEzdxf => {
            let out = ws.cai_ezdxf()?;
            Ok((json!({ "installed": true, "output": out }), "Đã cài đặt ezdxf & matplotlib.".into()))
        }
        TemplatesAction::List => {
            let js = ws.danh_sach_mau()?;
            let arr = match &js {
                Value::Array(a) => a.clone(),
                Value::Object(m) => m
                    .get("mau")
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default(),
                _ => Vec::new(),
            };
            let n = arr.len();
            Ok((
                json!({ "count": n, "mau": arr }),
                format!("Thư viện ve_dxf có {n} mẫu biên dạng."),
            ))
        }
        TemplatesAction::Test {
            mau,
            x,
            y,
            params,
            out_dir,
        } => {
            let mut map = serde_json::Map::new();
            if let Some(raw) = params {
                if let Value::Object(m) = serde_json::from_str::<Value>(&raw)
                    .map_err(|e| format!("--params JSON lỗi: {e}"))?
                {
                    map.extend(m);
                }
            }
            if let Some(xv) = x {
                map.insert("W".into(), json!(xv));
                map.insert("x".into(), json!(xv));
            }
            if let Some(yv) = y {
                map.insert("H".into(), json!(yv));
                map.insert("y".into(), json!(yv));
            }
            let dir = out_dir.unwrap_or_else(|| {
                std::env::temp_dir().join(format!("ohta_tpl_{}_{}", mau, std::process::id()))
            });
            let param_str = serde_json::to_string(&Value::Object(map)).unwrap_or_else(|_| "{}".into());
            let (dxf, png, stdout) = ws.ve_thu_mau(&mau, &param_str, &dir)?;
            let dxf_ok = dxf.as_ref().map(|p| p.is_file()).unwrap_or(false);
            Ok((
                json!({
                    "mau": mau,
                    "out_dir": dir,
                    "dxf": dxf,
                    "png": png,
                    "ok": dxf_ok,
                    "stdout": stdout,
                }),
                format!("Vẽ thử mẫu `{mau}` -> dxf_ok={dxf_ok} tại {}", dir.display()),
            ))
        }
    }
}

pub(crate) fn tu_chuyen_dwg(tep: impl IntoIterator<Item = PathBuf>) -> (Vec<PathBuf>, Vec<String>) {
    #[cfg(feature = "cadcraft")]
    return ohta_teams_cad::chuyen_dxf::tu_chuyen(tep);
    #[cfg(not(feature = "cadcraft"))]
    {
        drop(tep);
        (Vec::new(), Vec::new())
    }
}

#[cfg(test)]
mod tests_nhieu_ds {
    use super::*;

    fn ds(kenh: &str, tab: &str, don: &[(&str, &str)]) -> DsKenh {
        DsKenh {
            tab: TabDaChon { kenh_ten: kenh.into(), tab_ten: tab.into(), ..Default::default() },
            cots: Vec::new(),
            ds: don
                .iter()
                .map(|(ma, luc)| {
                    let mut d = DonTeams { id: format!("id-{ma}-{luc}"), title: (*ma).into(), ..Default::default() };
                    d.tho.insert("Modified".into(), json!(luc));
                    d
                })
                .collect(),
            tab_don: None,
            nguon: "cache".into(),
        }
    }

    #[test]
    fn chon_ds_theo_ma_qua_nhieu_kenh() {
        let kq = vec![
            ds("注文書 - 新規", "注文書2026.1-VN", &[("131540", "2026-11-01T00:00:00Z")]),
            ds("注文書 - 追加", "注文書2026.2-VN", &[("131600", "2026-12-01T00:00:00Z"), ("131540", "2026-12-05T00:00:00Z")]),
            ds("見積り", "BÁO GIÁ 2026", &[("M2026-01", "2026-12-01T00:00:00Z"), ("131700", "2026-12-01T00:00:00Z")]),
        ];
        dat_kenh(None);
        assert_eq!(chon_ds(&kq, "131600").unwrap().tab.tab_ten, "注文書2026.2-VN");
        assert_eq!(chon_ds(&kq, "131540").unwrap().tab.tab_ten, "注文書2026.2-VN");
        assert_eq!(chon_ds(&kq, "M2026-01").unwrap().tab.kenh_ten, "見積り");
        assert!(chon_ds(&kq, "999999").unwrap_err().contains("Không tìm thấy"));
        let mut loi = kq;
        loi[2].ds[1].title = "131600".into();
        assert!(chon_ds(&loi, "131600").unwrap_err().contains("Dữ liệu lỗi"));
        dat_kenh(Some("新規".into()));
        assert_eq!(chon_ds(&loi, "131540").unwrap().tab.tab_ten, "注文書2026.1-VN");
        dat_kenh(None);
    }
}
