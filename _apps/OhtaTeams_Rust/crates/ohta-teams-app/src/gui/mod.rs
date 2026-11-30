use crate::icons::{self, KoboyoIcon};
use crate::theme::APP_CSS;
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use chrono::{DateTime, Local};
use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;
use ohta_teams_ai::queue::HangAiQueue;
use ohta_teams_core::chat::{doc_hoi_thoai, kenh_pho_bien};
use ohta_teams_core::config::{self, TabDaChon};
use ohta_teams_core::dang_lam::ghi_dang_lam_tu_don;
use ohta_teams_core::edit_order::{body_sua_don, danh_ba, gop_danh_ba, phan_tich_lenh_set};
use ohta_teams_core::forward::tin_can_chuyen;
use ohta_teams_core::parse_graph::bo_dau;
use ohta_teams_core::table_rules::{cot_mac_dinh, dau_van_tay_danh_sach};
use ohta_teams_core::thong_bao::{self, ThongBao};
use ohta_teams_core::{
    tim_thu_muc_teams, CotList, DonTeams, GraphClient, NguoiTag, TabTeams, ThoList,
};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

pub mod ai_overview;
pub mod ai_room;
pub mod chat_pane;
pub mod order_detail;
pub mod order_list;
pub mod quick_lab;
pub mod settings_modal;
pub mod template_gallery;
pub mod tro_ly_pane;
pub mod gui_don_modal;
pub mod khung_phai;
pub mod phong_ai;

pub fn anh_data_uri(path: &std::path::Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("png")
        .to_ascii_lowercase();
    let mime = match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "bmp" => "image/bmp",
        "gif" => "image/gif",
        _ => "image/png",
    };
    Some(format!("data:{mime};base64,{}", B64.encode(bytes)))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    Login,
    Groups,
    Channels(String, String),
    Tabs(String, String, String, String),
    Orders,
    Detail(String),
    /// Phòng AI (mã đơn đang mở)
    PhongAi(Option<String>),
}

#[derive(Clone, Copy)]
pub struct GuiState {
    pub gc: Signal<Option<GraphClient>>,
    pub screen: Signal<Screen>,
    pub toi_ten: Signal<String>,
    pub tab_cfg: Signal<Option<TabDaChon>>,
    pub tab_don: Signal<Option<TabTeams>>,
    pub don: Signal<Vec<DonTeams>>,
    pub cots: Signal<Vec<CotList>>,
    pub danh_ba_don: Signal<Vec<(String, String)>>,
    pub cong_ty: Signal<Option<Vec<(String, String)>>>,
    pub nguoi_site: Signal<Option<Vec<(String, String)>>>,
    pub nguoi_tag: Signal<Vec<NguoiTag>>,
    pub danh_ba_du: Signal<Vec<(String, String)>>,
    pub danh_ba: Signal<Vec<(String, String)>>,
    pub nav_items: Signal<Vec<(String, String, Option<String>)>>,
    pub device_login: Signal<Option<(String, String, String, u64)>>,
    pub status_msg: Signal<String>,
    pub status_err: Signal<bool>,
    pub busy: Signal<bool>,
    pub tu_lam_moi: Signal<bool>,
    pub chu_ky_giay: Signal<u64>,
    pub lan_chuyen_cuoi: Signal<DateTime<Local>>,
    pub show_settings: Signal<bool>,
    pub show_columns: Signal<bool>,
    pub detail_banner: Signal<Option<String>>,
    pub detail_editing_col: Signal<Option<String>>,
    pub detail_tick: Signal<u64>,
    pub bulk_edit_open: Signal<bool>,
    pub thu_muc_goc_label: Signal<String>,
    pub ai_queue: Signal<HangAiQueue>,
    pub show_ai_overview: Signal<bool>,
    pub show_quick_lab: Signal<bool>,
    pub show_templates: Signal<bool>,
    pub ai_order_modal: Signal<Option<(String, String)>>,
    /// (list_id, deltaLink) — mốc hỏi phần thay đổi của danh sách đơn
    pub moc_delta: Signal<Option<(String, String)>>,
    pub thong_bao: Signal<Vec<ThongBao>>,
    pub show_thong_bao: Signal<bool>,
    /// (ngày, "ô:mã đơn" đã nhắc hạn trong ngày đó)
    pub da_nhac: Signal<(chrono::NaiveDate, Vec<String>)>,
    /// ô danh sách đang xem (0 = danh sách đơn, 1 = danh sách báo giá)
    pub o_xem: Signal<usize>,
    /// danh sách ở ô kia, giữ ở nền: vẫn hỏi phần thay đổi và báo thông báo
    pub ds_nen: Signal<Option<DsNen>>,
    /// đang chọn danh sách (nhóm → kênh → tab) cho ô nào
    pub chon_cho_o: Signal<Option<usize>>,
    /// khung chat trợ lý (Claude Code)
    pub tro_ly: Signal<tro_ly_pane::TroLy>,
    /// hội thoại đơn theo mã đơn
    pub hoi_thoai: Signal<std::collections::BTreeMap<String, tro_ly_pane::TroLy>>,
    pub show_tro_ly: Signal<bool>,
    /// bề rộng khung trợ lý (px), kéo giãn được
    pub tro_ly_rong: Signal<u32>,
    /// chữ chèn vào ô nhập trợ lý (vd đường dẫn từ cây đơn)
    pub tro_ly_chen: Signal<Option<String>>,
    /// khung 📁 Đơn (cây thư mục đơn) và bề rộng riêng
    pub show_cay: Signal<bool>,
    pub cay_rong: Signal<u32>,
    /// menu chuột phải trên thư mục đơn / zip của khung 📁 Đơn
    pub menu_don: Signal<Option<gui_don_modal::MenuDon>>,
    /// hộp gửi đơn đang mở (thư mục đơn, loại gửi)
    pub gui_don: Signal<Option<(std::path::PathBuf, crate::gui_don::Loai)>>,
}

/// Một danh sách không đang xem nhưng vẫn chạy nền.
#[derive(Clone, PartialEq)]
pub struct DsNen {
    pub o: usize,
    pub cfg: TabDaChon,
    pub tab_don: Option<TabTeams>,
    pub don: Vec<DonTeams>,
    pub cots: Vec<CotList>,
    pub moc: Option<String>,
}

impl GuiState {
    pub fn bao(&mut self, msg: impl Into<String>, loi: bool) {
        self.status_msg.set(msg.into());
        self.status_err.set(loi);
    }

    pub fn gop_danh_ba(&mut self) {
        let tu_don = (self.danh_ba_don)();
        let du = match ((self.cong_ty)(), (self.nguoi_site)()) {
            (Some(ct), Some(site)) => gop_danh_ba(&tu_don, &ct, &site),
            _ => tu_don,
        };
        let an = config::nhan_vien_an();
        let loc: Vec<(String, String)> = du
            .iter()
            .filter(|(_, ten)| !an.contains(ten))
            .cloned()
            .collect();
        self.danh_ba_du.set(du);
        self.danh_ba.set(loc);
    }

    /// Ghi dang_lam.json (CLI / skill làm đơn đọc) — chỉ khi đang xem danh sách đơn; báo giá không ghi vào.
    pub fn ghi_dang_lam(&self, ds: &[DonTeams]) -> Result<(), String> {
        if *self.o_xem.peek() != 0 {
            return Ok(());
        }
        ghi_dang_lam_tu_don(ds)
    }

    /// Đặt danh sách đã có sẵn (đơn đã gắn đường dẫn Teams) làm danh sách đang xem.
    pub fn dat_don_san(&mut self, cots: Vec<CotList>, ds: Vec<DonTeams>) {
        let db = danh_ba(&ds, &cots);
        self.cots.set(cots);
        self.don.set(ds.clone());
        self.danh_ba_don.set(db);
        self.gop_danh_ba();
        let _ = self.ghi_dang_lam(&ds);
    }

    pub fn dat_don(&mut self, tho: &ThoList, mut ds: Vec<DonTeams>) {
        let td = (self.tab_don)();
        let tc = (self.tab_cfg)();
        let kenh_id = tc.as_ref().map(|x| x.kenh_id.as_str());
        for d in &mut ds {
            d.web_url = ohta_teams_core::parse_graph::url_teams_mo_don(
                td.as_ref(),
                kenh_id,
                &d.id,
                &d.web_url,
                Some(&d.title),
            );
        }
        let cots = ohta_teams_core::parse_graph::doc_cot(&tho.cot);
        let db = danh_ba(&ds, &cots);
        self.cots.set(cots);
        self.don.set(ds.clone());
        self.danh_ba_don.set(db);
        self.gop_danh_ba();
        if let Err(e) = self.ghi_dang_lam(&ds) {
            self.bao(format!("Đã tải đơn (chưa ghi được dang_lam.json: {e})"), true);
        }
    }

    pub fn cot_hien(&self) -> Vec<CotList> {
        let cots = (self.cots)();
        let don = (self.don)();
        let list_id = (self.tab_cfg)().map(|t| t.list_id).unwrap_or_default();
        let saved = config::cot_hien_saved(&list_id);
        let kq: Vec<CotList> = saved
            .iter()
            .filter_map(|ten| cots.iter().find(|c| c.ten == *ten).cloned())
            .collect();
        if !kq.is_empty() {
            return kq;
        }
        cot_mac_dinh(&cots, &don, 13)
            .into_iter()
            .filter_map(|ten| cots.iter().find(|c| c.ten == ten).cloned())
            .collect()
    }
}

pub fn mo_ngoai(duong_dan: &str) {
    if duong_dan.trim().is_empty() {
        return;
    }
    let target = if duong_dan.to_ascii_lowercase().starts_with("https://teams.microsoft.com/l/") {
        format!("msteams://{}", &duong_dan["https://".len()..])
    } else {
        duong_dan.to_string()
    };
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", &target])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
}

pub fn tao_graph_tu_exe() -> Option<GraphClient> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let teams_dir = tim_thu_muc_teams(&exe_dir).or_else(|| tim_thu_muc_teams(&cwd))?;
    GraphClient::new(teams_dir).ok()
}

pub fn launch_gui() {
    LaunchBuilder::desktop()
        .with_cfg(
            Config::new().with_menu(None).with_window(
                WindowBuilder::new()
                    .with_title("OHTA Teams (Rust) — Quản lý đơn Microsoft Teams")
                    .with_inner_size(LogicalSize::new(1460.0, 880.0))
                    .with_min_inner_size(LogicalSize::new(960.0, 600.0)),
            ),
        )
        .launch(ohta_teams_app_root);
}

#[component]
fn ohta_teams_app_root() -> Element {
    let gc_init = tao_graph_tu_exe();
    let da_vao = GraphClient::da_co_dang_nhap();
    // mở lại đúng ô đã xem lần trước (ô trống thì về danh sách đơn)
    let o_dau = Some(config::o_dang_xem()).filter(|o| config::o_danh_sach(*o).is_some()).unwrap_or(0);
    let mut state = use_context_provider(|| GuiState {
        gc: Signal::new(gc_init),
        screen: Signal::new(if da_vao { Screen::Groups } else { Screen::Login }),
        toi_ten: Signal::new(String::new()),
        tab_cfg: Signal::new(config::o_danh_sach(o_dau).map(|x| x.0)),
        tab_don: Signal::new(None),
        don: Signal::new(Vec::new()),
        cots: Signal::new(Vec::new()),
        danh_ba_don: Signal::new(Vec::new()),
        cong_ty: Signal::new(None),
        nguoi_site: Signal::new(None),
        nguoi_tag: Signal::new(Vec::new()),
        danh_ba_du: Signal::new(Vec::new()),
        danh_ba: Signal::new(Vec::new()),
        nav_items: Signal::new(Vec::new()),
        device_login: Signal::new(None),
        status_msg: Signal::new(if da_vao { "Đang khởi tạo…".into() } else { "Chưa đăng nhập Microsoft 365.".into() }),
        status_err: Signal::new(false),
        busy: Signal::new(false),
        tu_lam_moi: Signal::new(config::tu_lam_moi()),
        chu_ky_giay: Signal::new(config::chu_ky_lam_moi_giay()),
        lan_chuyen_cuoi: Signal::new(Local::now() - chrono::Duration::minutes(10)),
        show_settings: Signal::new(false),
        show_columns: Signal::new(false),
        detail_banner: Signal::new(None),
        detail_editing_col: Signal::new(None),
        detail_tick: Signal::new(0),
        bulk_edit_open: Signal::new(false),
        thu_muc_goc_label: Signal::new(config::thu_muc_goc()),
        ai_queue: Signal::new(HangAiQueue::new()),
        show_ai_overview: Signal::new(false),
        show_quick_lab: Signal::new(false),
        show_templates: Signal::new(false),
        ai_order_modal: Signal::new(None),
        moc_delta: Signal::new(None),
        thong_bao: Signal::new(Vec::new()),
        show_thong_bao: Signal::new(false),
        da_nhac: Signal::new((Local::now().date_naive(), Vec::new())),
        o_xem: Signal::new(o_dau),
        ds_nen: Signal::new(None),
        chon_cho_o: Signal::new(None),
        tro_ly: Signal::new(Default::default()),
        hoi_thoai: Signal::new(Default::default()),
        show_tro_ly: Signal::new(false),
        tro_ly_rong: Signal::new(config::doc_reg("tl_rong", "440").parse().unwrap_or(440)),
        tro_ly_chen: Signal::new(None),
        show_cay: Signal::new(config::doc_reg("cay_mo", "0") == "1"),
        cay_rong: Signal::new(config::doc_reg("cay_rong", "320").parse().unwrap_or(320)),
        menu_don: Signal::new(None),
        gui_don: Signal::new(None),
    });

    // Khởi động sau đăng nhập
    use_effect(move || {
        if GraphClient::da_co_dang_nhap() {
            spawn(async move {
                sau_dang_nhap(state).await;
            });
        }
    });

    // Bấm thông báo Windows → exe mới ghi mo_don.txt rồi thoát; ở đây đọc và mở đơn, đưa cửa sổ lên trước
    let cua_so = dioxus::desktop::use_window();
    use_future(move || {
        let cua_so = cua_so.clone();
        async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_millis(800)).await;
                if (state.don)().is_empty() {
                    continue;
                }
                let Some(id) = crate::thong_bao_win::lay_yeu_cau_mo() else { continue; };
                cua_so.set_minimized(false);
                cua_so.set_visible(true);
                cua_so.set_focus();
                if !id.is_empty() {
                    let (o, id) = match id.split_once('/') {
                        Some((a, b)) => (a.parse().unwrap_or(0), b.to_string()),
                        None => ((state.o_xem)(), id),
                    };
                    let mut v = (state.thong_bao)();
                    for t in v.iter_mut().filter(|t| t.don_id == id && t.o == o) {
                        t.da_doc = true;
                    }
                    state.thong_bao.set(v);
                    mo_don_o(state, o, id).await;
                }
            }
        }
    });

    // Tự cập nhật nền (màn danh sách + màn chi tiết + chuyển tiếp chat 5 phút/lần)
    use_future(move || async move {
        loop {
            let secs = (state.chu_ky_giay)().clamp(15, 300);
            tokio::time::sleep(std::time::Duration::from_secs(secs)).await;
            if !(state.tu_lam_moi)() || !GraphClient::da_co_dang_nhap() || (state.busy)() {
                continue;
            }
            let Some(gc) = (state.gc)() else { continue; };
            let Some(tab_cfg) = (state.tab_cfg)() else { continue; };
            if !(state.don)().is_empty() {
                cap_nhat_delta(state, &gc, &tab_cfg).await;
                nhac_han(state, (state.o_xem)(), &(state.don)());
            }
            cap_nhat_delta_nen(state, &gc).await;
            if let Some(n) = (state.ds_nen)() {
                nhac_han(state, n.o, &n.don);
            }
            match (state.screen)() {
                // shortcut: danh sách đơn tải lại toàn bộ chỉ khi delta chưa có mốc (lần đầu / mốc hỏng)
                Screen::Orders if (state.moc_delta)().is_none() || (state.don)().is_empty() => {
                    let cu = dau_van_tay_danh_sach(&(state.don)());
                    if let Ok(tho) = gc.tai_list(&tab_cfg.site_id, &tab_cfg.list_id).await {
                        if (state.tab_cfg)().map(|x| x.list_id).as_deref() == Some(&tab_cfg.list_id) {
                            let cots_tmp = ohta_teams_core::parse_graph::doc_cot(&tho.cot);
                            let _ = cots_tmp;
                            let (_, ds) = gc.tao_toan_bo_voi_url(&tho, (state.tab_don)().as_ref(), &tab_cfg.kenh_id);
                            let moi = dau_van_tay_danh_sach(&ds);
                            if moi != cu {
                                state.dat_don(&tho, ds);
                            } else {
                                let _ = state.ghi_dang_lam(&(state.don)());
                            }
                            if matches!((state.screen)(), Screen::Orders) {
                                let tong = (state.don)().len();
                                state.bao(format!("{tong} đơn ({})", Local::now().format("%H:%M:%S")), false);
                            }
                        }
                    }
                }
                Screen::Detail(ref id) | Screen::PhongAi(Some(ref id)) if (state.detail_editing_col)().is_none() => {
                    let id = id.clone();
                    if let Ok(js) = gc.tai_mot_don(&tab_cfg.site_id, &tab_cfg.list_id, &id).await {
                        let cots = (state.cots)();
                        let mut ten_map = HashMap::new();
                        for (k, v) in (state.danh_ba_du)() {
                            ten_map.insert(k, v);
                        }
                        if let Some(mut sau) = ohta_teams_core::parse_graph::doc_don(
                            &js,
                            &cots,
                            &ohta_teams_core::parse_graph::khop_cot(&cots),
                            &|uid| ten_map.get(uid).cloned().unwrap_or_else(|| format!("#{uid}")),
                        )
                        .into_iter()
                        .next()
                        {
                            sau.web_url = ohta_teams_core::parse_graph::url_teams_mo_don(
                                (state.tab_don)().as_ref(),
                                Some(&tab_cfg.kenh_id),
                                &sau.id,
                                &sau.web_url,
                                Some(&sau.title),
                            );
                            let mut ds = (state.don)();
                            if let Some(pos) = ds.iter().position(|x| x.id == id) {
                                let changed = dau_van_tay_danh_sach(&[ds[pos].clone()]) != dau_van_tay_danh_sach(&[sau.clone()]);
                                ds[pos] = sau;
                                state.don.set(ds.clone());
                                let _ = state.ghi_dang_lam(&ds);
                                if changed {
                                    state.bao(
                                        format!("Đã tự cập nhật đơn ({})", Local::now().format("%H:%M:%S")),
                                        false,
                                    );
                                }
                            }
                        }
                    }
                    let cur = (state.detail_tick)();
                    state.detail_tick.set(cur.wrapping_add(1));
                }
                _ => {}
            }

            let bat: Vec<usize> = (0..config::SO_O_DS).filter(|o| config::tu_chuyen_tiep(*o)).collect();
            if !bat.is_empty()
                && (Local::now() - (state.lan_chuyen_cuoi)()) >= chrono::Duration::minutes(config::doc_reg("ct_chu_ky", "2").parse::<i64>().unwrap_or(2).clamp(1, 60))
            {
                state.lan_chuyen_cuoi.set(Local::now());
                for o in bat {
                    let _ = chay_chuyen_tiep(state, o, None).await;
                }
            }
            for o in 0..config::SO_O_DS {
                if config::doc_reg(&format!("td_bat_{o}"), "0") == "1" {
                    let _ = chay_tu_dien(state, o).await;
                }
            }
        }
    });

    let cur_screen = (state.screen)();
    let toi = (state.toi_ten)();
    let tab_cur = (state.tab_cfg)();
    let tm_goc = (state.thu_muc_goc_label)();

    rsx! {
        style { {APP_CSS} }
        div { class: "shell",
            header { class: "header",
                div { class: "hd-left",
                    div { class: "logo", "OT" }
                    span { class: "hd-title", "OHTA Teams" }
                    if tab_cur.is_some() {
                        for o in 0..config::SO_O_DS {
                            if let Some((tc, ten)) = config::o_danh_sach(o) {
                                button {
                                    class: "btn-hd",
                                    // ô đang xem: nền trắng chữ chàm; ô kia: trong suốt, chữ trắng mờ
                                    style: if o == (state.o_xem)() { "background:#FFFFFF;color:#3F46B5;font-weight:700;border-color:#FFFFFF;box-shadow:0 2px 6px rgba(0,0,0,.25);" } else { "background:transparent;color:rgba(255,255,255,.78);border-color:rgba(255,255,255,.35);" },
                                    title: "{tc.nhom_ten} › {tc.kenh_ten} › {tc.tab_ten} — đổi trong Cài đặt → Danh sách",
                                    onclick: move |_| { spawn(async move { xem_o(state, o).await; }); },
                                    if o == (state.o_xem)() {
                                        KoboyoIcon { d: icons::FOLDER, size: 13, color: "#3F46B5" }
                                    } else {
                                        KoboyoIcon { d: icons::FOLDER, size: 13, color: "#FFFFFF" }
                                    }
                                    span { "{ten}" }
                                }
                            }
                        }
                    }
                }
                div { class: "hd-right",
                    {
                        let chua_doc = (state.thong_bao)().iter().filter(|t| !t.da_doc).count();
                        rsx! {
                            button {
                                class: "btn-hd",
                                title: "Thông báo đơn",
                                style: "position:relative;",
                                onclick: move |_| { let v = (state.show_thong_bao)(); state.show_thong_bao.set(!v); },
                                span { "🔔" }
                                if chua_doc > 0 {
                                    span { style: "background:#D92D20;color:#fff;border-radius:9px;padding:0 6px;font-size:11px;font-weight:700;", "{chua_doc}" }
                                }
                            }
                        }
                    }
                    button {
                        class: "btn-hd",
                        title: "Cây thư mục đơn (như Explorer của VS Code)",
                        style: if (state.show_cay)() { "background:#FFFFFF;color:#3F46B5;" } else { "" },
                        onclick: move |_| {
                            let v = !(state.show_cay)();
                            config::ghi_reg("cay_mo", if v { "1" } else { "0" });
                            state.show_cay.set(v);
                        },
                        span { "📁 Đơn" }
                    }
                    button {
                        class: "btn-hd",
                        title: "Chat với Claude Code: giao đơn, phân đơn, chỉnh ngày",
                        style: if (state.show_tro_ly)() { "background:#FFFFFF;color:#3F46B5;" } else { "" },
                        onclick: move |_| { let v = (state.show_tro_ly)(); state.show_tro_ly.set(!v); },
                        span { "💬 Trợ lý" }
                        if (state.tro_ly)().dang {
                            span { style: "font-size:10px;", "●" }
                        }
                    }
                    if !toi.is_empty() {
                        span { class: "user-pill",
                            KoboyoIcon { d: icons::USER, size: 13, color: "#FFFFFF" }
                            span { "{toi}" }
                        }
                    }
                }
            }

            if (state.show_thong_bao)() {
                BangThongBao {}
            }
            // nội dung + khung trợ lý nằm cạnh nhau (không đè lên nhau)
            div { style: "flex:1;display:flex;min-height:0;",
            nav { class: "cot-nut",
                button {
                    class: if matches!(cur_screen, Screen::PhongAi(_)) { "nut-doc active" } else { "nut-doc" },
                    title: "Phòng AI: thư mục đơn, thông tin đơn, hội thoại đơn",
                    onclick: move |_| {
                        if matches!((state.screen)(), Screen::PhongAi(_)) {
                            state.screen.set(Screen::Orders);
                        } else {
                            // đang xem chi tiết đơn nào thì mở đúng đơn đó
                            let id = match (state.screen)() { Screen::Detail(id) if (state.o_xem)() == 0 => Some(id), _ => None };
                            spawn(async move { mo_phong_ai(state, id).await; });
                        }
                    },
                    KoboyoIcon { d: icons::ROBOT, size: 20, color: "#FFFFFF" }
                    span { "Phòng AI" }
                }
                button { class: "nut-doc", title: "Thử nhanh 1 bản vẽ", onclick: move |_| state.show_quick_lab.set(true),
                    KoboyoIcon { d: icons::FLASK, size: 20, color: "#FFFFFF" }
                    span { "Thử nhanh" }
                }
                button { class: "nut-doc", title: "Thư viện mẫu vẽ ve_dxf", onclick: move |_| state.show_templates.set(true),
                    KoboyoIcon { d: icons::TEMPLATE, size: 20, color: "#FFFFFF" }
                    span { "Mẫu vẽ" }
                }
                div { style: "flex:1;" }
                button { class: "nut-doc", title: "Cài đặt Teams & AI", onclick: move |_| state.show_settings.set(true),
                    KoboyoIcon { d: icons::SETTINGS, size: 20, color: "#FFFFFF" }
                    span { "Cài đặt" }
                }
            }
            div { class: "content", style: "min-width:0;",
                if (state.gc)().is_none() {
                    div { class: "banner-err", "Không tìm thấy thư mục 06_Teams. Hãy đặt exe trong OHTA_TOOL\\_apps\\OhtaTeams_Rust\\bin." }
                }
                match cur_screen.clone() {
                    Screen::Login => rsx! { {render_login(state)} },
                    Screen::Groups => rsx! { {render_nav(state, "Chọn nhóm Teams", None::<(&'static str, fn())>)} },
                    Screen::Channels(ref _gid, ref gname) => {
                        let gname = gname.clone();
                        rsx! { {render_nav(state, &gname, Some(("Nhóm", move || { spawn(async move { mo_nhom(state).await; }); })))} }
                    }
                    Screen::Tabs(ref gid, ref gname, ref _kid, ref kname) => {
                        let gid = gid.clone();
                        let gname = gname.clone();
                        let t = format!("{gname} / {kname}");
                        rsx! { {render_nav(state, &t, Some(("Kênh", move || { let gid = gid.clone(); let gname = gname.clone(); spawn(async move { mo_kenh(state, gid, gname).await; }); })))} }
                    }
                    Screen::Orders => rsx! { order_list::OrderListView {} },
                    Screen::Detail(ref id) => {
                        let id = id.clone();
                        rsx! { order_detail::OrderDetailView { don_id: id } }
                    }
                    Screen::PhongAi(id) => {
                        rsx! { phong_ai::PhongAiView { don_id: id } }
                    }
                }
            }
            // Phòng AI đã có cột thư mục và hội thoại riêng: tạm ẩn hai khung này, ra khỏi thì hiện lại
            if (state.show_cay)() && !matches!(cur_screen, Screen::PhongAi(_)) {
                khung_phai::KhungKeo { rong: state.cay_rong, khoa: "cay_rong", khung_phai::CayDon {} }
            }
            if (state.show_tro_ly)() && !matches!(cur_screen, Screen::PhongAi(_)) {
                khung_phai::KhungKeo { rong: state.tro_ly_rong, khoa: "tl_rong",
                    tro_ly_pane::TroLyPane { don: None, on_an: move |_| state.show_tro_ly.set(false) }
                }
            }
            }

            footer { class: "footer",
                div { class: "footer-left",
                    span {
                        class: "status-dot",
                        style: if (state.status_err)() { "background:#D92D20;" } else { "background:#12B76A;" }
                    }
                    span { "{state.status_msg}" }
                }
                span {
                    style: "cursor:pointer; max-width:440px; overflow:hidden; text-overflow:ellipsis; white-space:nowrap;",
                    onclick: move |_| {
                        let tm = config::thu_muc_goc();
                        if !tm.is_empty() && std::path::Path::new(&tm).is_dir() {
                            mo_ngoai(&tm);
                        } else {
                            state.show_settings.set(true);
                        }
                    },
                    if tm_goc.is_empty() {
                        "Chưa đặt Thư mục đơn (bấm để cài đặt)"
                    } else {
                        "Thư mục đơn: {tm_goc}"
                    }
                }
            }

            if (state.show_settings)() {
                settings_modal::SettingsModal {}
            }
            gui_don_modal::MenuDonCay {}
            if let Some((tm, loai)) = (state.gui_don)() {
                gui_don_modal::GuiDonModal { tm, loai_dau: loai }
            }
            if (state.show_columns)() {
                {render_columns_modal(state)}
            }
            if (state.show_ai_overview)() {
                ai_overview::AiOverviewModal {}
            }
            if (state.show_quick_lab)() {
                quick_lab::QuickLabModal {}
            }
            if (state.show_templates)() {
                template_gallery::TemplateGalleryModal {}
            }
            if let Some((ref aid, ref atitle)) = (state.ai_order_modal)() {
                ai_room::AiRoomModal { don_id: aid.clone(), title: atitle.clone() }
            }
        }
    }
}

fn render_login(state: GuiState) -> Element {
    let ma = (state.gc)().map(|g| g.ma_teams()).unwrap_or_default();
    let co_ma = !ma.tenant_id.is_empty() && !ma.client_id.is_empty();
    let dl = (state.device_login)();
    rsx! {
        div { style: "flex:1; display:flex; align-items:center; justify-content:center;",
            div { class: "card", style: "max-width:430px; text-align:center; padding:24px;",
                div { style: "width:44px;height:44px;border-radius:22px;background:#EEF2FF;margin:0 auto 12px;display:flex;align-items:center;justify-content:center;",
                    KoboyoIcon { d: icons::CHAT, size: 22, color: "#3F46B5" }
                }
                h2 { style: "margin:0 0 8px;font-size:16px;", "Kết nối Microsoft 365" }
                p { style: "color:#52606D;margin:0 0 14px;line-height:1.45;",
                    if co_ma {
                        "Đăng nhập tài khoản Microsoft 365 công ty để xem và cập nhật đơn ở các kênh Teams."
                    } else {
                        "Chưa có file teams.json trong 06_Teams\\data — bấm Cài đặt để nhập Tenant ID & Client ID."
                    }
                }
                if let Some((ref ucode, ref url, _, _)) = dl {
                    div { style: "background:#F8FAFC;border:1px solid #CBD2D9;border-radius:7px;padding:12px;margin-bottom:10px;",
                        div { style: "font-size:12px;color:#52606D;margin-bottom:4px;", "Nhập mã này tại trang {url}:" }
                        div { style: "font-size:24px;font-weight:700;letter-spacing:2px;color:#3F46B5;", "{ucode}" }
                    }
                } else {
                    button {
                        class: "btn",
                        disabled: !co_ma || (state.busy)(),
                        onclick: move |_| {
                            spawn(async move { bat_dau_dang_nhap_ui(state).await; });
                        },
                        KoboyoIcon { d: icons::USER, size: 14, color: "#FFFFFF" }
                        span { "Đăng nhập Microsoft 365" }
                    }
                }
            }
        }
    }
}

fn render_nav<F: Fn() + 'static>(state: GuiState, title: &str, back: Option<(&'static str, F)>) -> Element {
    let items = (state.nav_items)();
    let cur = (state.screen)();
    rsx! {
        div { class: "scroll-page",
            div { style: "display:flex;align-items:center;gap:10px;margin-bottom:10px;",
                if let Some((lbl, cb)) = back {
                    button {
                        class: "btn btn-sec btn-sm",
                        onclick: move |_| cb(),
                        KoboyoIcon { d: icons::BACK, size: 13, color: "#102A43" }
                        span { "{lbl}" }
                    }
                }
                h2 { style: "margin:0;font-size:15px;", "{title}" }
            }
            for (id, ten, list_url) in items {
                {
                    let enabled = !matches!(cur, Screen::Tabs(..)) || list_url.is_some();
                    let cur_c = cur.clone();
                    let id_c = id.clone();
                    let ten_c = ten.clone();
                    let url_c = list_url.clone();
                    rsx! {
                        div {
                            class: if enabled { "nav-item" } else { "nav-item disabled" },
                            onclick: move |_| {
                                if !enabled { return; }
                                match cur_c.clone() {
                                    Screen::Groups => {
                                        let gid = id_c.clone();
                                        let gname = ten_c.clone();
                                        spawn(async move { mo_kenh(state, gid, gname).await; });
                                    }
                                    Screen::Channels(gid, gname) => {
                                        let kid = id_c.clone();
                                        let kname = ten_c.clone();
                                        spawn(async move { mo_tabs_kenh(state, gid, gname, kid, kname).await; });
                                    }
                                    Screen::Tabs(gid, gname, kid, kname) => {
                                        if let Some(lu) = url_c.clone() {
                                            let tname = ten_c.clone();
                                            spawn(async move { chon_tab_va_mo(state, gid, gname, kid, kname, tname, lu).await; });
                                        }
                                    }
                                    _ => {}
                                }
                            },
                            span { style: "font-weight:500;", "{ten}" }
                            if enabled {
                                KoboyoIcon { d: icons::CHEVRON_RIGHT, size: 14, color: "#52606D" }
                            } else {
                                span { style: "font-size:11.5px;color:#7B8794;", "chưa hỗ trợ" }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn render_columns_modal(mut state: GuiState) -> Element {
    let cots = (state.cots)();
    let hien = state.cot_hien();
    let list_id = (state.tab_cfg)().map(|t| t.list_id).unwrap_or_default();
    let initial_order: Vec<(String, String, bool)> = hien
        .iter()
        .map(|c| (c.ten.clone(), c.tieu_de.clone(), true))
        .chain(
            cots.iter()
                .filter(|c| !hien.iter().any(|h| h.ten == c.ten))
                .map(|c| (c.ten.clone(), c.tieu_de.clone(), false)),
        )
        .collect();
    let mut rows = use_signal(move || initial_order);

    rsx! {
        div { class: "modal-backdrop",
            div { class: "modal", style: "width:420px;",
                div { class: "modal-head",
                    span { "Chọn và sắp xếp cột" }
                    button { class: "btn btn-sec btn-sm", onclick: move |_| state.show_columns.set(false), "✕" }
                }
                div { class: "modal-body",
                    for (idx, (ten, tieu_de, checked)) in (rows)().into_iter().enumerate() {
                        div { style: "display:flex;align-items:center;gap:6px;",
                            button {
                                class: "btn btn-sec btn-sm",
                                disabled: idx == 0,
                                onclick: move |_| {
                                    let mut r = (rows)();
                                    if idx > 0 { r.swap(idx, idx - 1); rows.set(r); }
                                },
                                "▲"
                            }
                            button {
                                class: "btn btn-sec btn-sm",
                                disabled: idx + 1 >= (rows)().len(),
                                onclick: move |_| {
                                    let mut r = (rows)();
                                    if idx + 1 < r.len() { r.swap(idx, idx + 1); rows.set(r); }
                                },
                                "▼"
                            }
                            label { class: "chk", style: "flex:1;",
                                input {
                                    r#type: "checkbox",
                                    checked: checked,
                                    onchange: move |evt| {
                                        let mut r = (rows)();
                                        r[idx].2 = evt.checked();
                                        rows.set(r);
                                    }
                                }
                                span { "{tieu_de} ({ten})" }
                            }
                        }
                    }
                }
                div { class: "modal-foot",
                    {
                        let list_id_def = list_id.clone();
                        let list_id_save = list_id;
                        rsx! {
                            button {
                                class: "btn btn-sec",
                                onclick: move |_| {
                                    config::set_cot_hien_saved(&list_id_def, &[]);
                                    state.detail_tick.set((state.detail_tick)().wrapping_add(1));
                                    state.show_columns.set(false);
                                },
                                "Mặc định"
                            }
                            button {
                                class: "btn",
                                onclick: move |_| {
                                    let chon: Vec<String> = (rows)().into_iter().filter(|x| x.2).map(|x| x.0).collect();
                                    if !chon.is_empty() {
                                        config::set_cot_hien_saved(&list_id_save, &chon);
                                        state.detail_tick.set((state.detail_tick)().wrapping_add(1));
                                        state.show_columns.set(false);
                                    }
                                },
                                "Lưu"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Tên ngắn của ô để ghi đằng trước thông báo; rỗng khi chỉ có một danh sách.
fn ten_o_tb(o: usize) -> String {
    if (0..config::SO_O_DS).filter(|x| config::o_danh_sach(*x).is_some()).count() > 1 {
        config::o_danh_sach(o).map(|x| x.1).unwrap_or_default()
    } else {
        String::new()
    }
}

/// Kết quả hỏi phần thay đổi một danh sách.
enum KqDelta {
    /// mốc mới, danh sách mới nếu có đổi (kèm số dòng đổi), thông báo
    Xong(String, Option<(Vec<DonTeams>, usize)>, Vec<ThongBao>),
    /// lỗi giữa chừng: giữ dữ liệu và mốc cũ, lần sau hỏi lại
    ThuLai,
    /// mốc hỏng: phải tải lại cả danh sách
    MocHong,
}

/// Hỏi Teams phần thay đổi từ mốc trước; đơn đổi thì tải lại riêng đơn đó, so cũ/mới để báo.
#[allow(clippy::too_many_arguments)]
async fn delta_ds(
    gc: &GraphClient,
    tab_cfg: &TabDaChon,
    td: Option<&TabTeams>,
    moc: Option<String>,
    ds_cu: &[DonTeams],
    cots: &[CotList],
    ten_map: &HashMap<String, String>,
    toi: &str,
    o: usize,
) -> KqDelta {
    let Some(moc) = moc else {
        return match gc.delta_list(&tab_cfg.site_id, &tab_cfg.list_id, None).await {
            Ok((_, m)) => KqDelta::Xong(m, None, Vec::new()),
            Err(_) => KqDelta::ThuLai,
        };
    };
    let Ok((trang, moc_moi)) = gc.delta_list(&tab_cfg.site_id, &tab_cfg.list_id, Some(&moc)).await else {
        return KqDelta::MocHong;
    };
    let (doi, xoa) = thong_bao::doc_delta(&trang);
    let mut ds = ds_cu.to_vec();
    let ds_ten = ten_o_tb(o);
    let mut moi_tb = Vec::new();
    for id in &doi {
        let Ok(js) = gc.tai_mot_don(&tab_cfg.site_id, &tab_cfg.list_id, id).await else { return KqDelta::ThuLai; };
        let Some(mut sau) = ohta_teams_core::parse_graph::doc_don(
            &js,
            cots,
            &ohta_teams_core::parse_graph::khop_cot(cots),
            &|uid| ten_map.get(uid).cloned().unwrap_or_else(|| format!("#{uid}")),
        )
        .into_iter()
        .next() else { continue; };
        sau.web_url = ohta_teams_core::parse_graph::url_teams_mo_don(td, Some(&tab_cfg.kenh_id), &sau.id, &sau.web_url, Some(&sau.title));
        let vt = ds.iter().position(|x| x.id == *id);
        for nd in thong_bao::so_sanh(vt.map(|p| &ds[p]), &sau, toi) {
            moi_tb.push(ThongBao { don_id: sau.id.clone(), don: sau.title.clone(), noi_dung: nd, luc: Local::now(), da_doc: false, o, ds_ten: ds_ten.clone() });
        }
        match vt {
            Some(p) => ds[p] = sau,
            None => ds.insert(0, sau),
        }
    }
    let truoc = ds.len();
    ds.retain(|x| !xoa.contains(&x.id));
    let so = doi.len() + truoc - ds.len();
    if !config::thong_bao_o(o) {
        moi_tb.clear();
    }
    KqDelta::Xong(moc_moi, (so > 0).then_some((ds, so)), moi_tb)
}

/// Phần thay đổi của danh sách đang xem.
async fn cap_nhat_delta(mut state: GuiState, gc: &GraphClient, tab_cfg: &TabDaChon) {
    let moc = (state.moc_delta)().filter(|(l, _)| *l == tab_cfg.list_id).map(|x| x.1);
    let ten_map: HashMap<String, String> = (state.danh_ba_du)().into_iter().collect();
    let o = (state.o_xem)();
    let kq = delta_ds(gc, tab_cfg, (state.tab_don)().as_ref(), moc, &(state.don)(), &(state.cots)(), &ten_map, &(state.toi_ten)(), o).await;
    // người dùng vừa chuyển danh sách trong lúc hỏi → bỏ kết quả
    if (state.tab_cfg)().map(|x| x.list_id).as_deref() != Some(&tab_cfg.list_id) {
        return;
    }
    match kq {
        KqDelta::Xong(moc_moi, doi, tb) => {
            if let Some((ds, so)) = doi {
                state.don.set(ds.clone());
                let _ = state.ghi_dang_lam(&ds);
                state.bao(format!("Đã cập nhật {so} đơn thay đổi ({})", Local::now().format("%H:%M:%S")), false);
            }
            state.moc_delta.set(Some((tab_cfg.list_id.clone(), moc_moi)));
            them_thong_bao(state, tb);
        }
        KqDelta::ThuLai => {}
        KqDelta::MocHong => state.moc_delta.set(None),
    }
}

/// Phần thay đổi của danh sách chạy nền (ô không đang xem).
async fn cap_nhat_delta_nen(mut state: GuiState, gc: &GraphClient) {
    let Some(n) = (state.ds_nen)() else { return };
    let ten_map: HashMap<String, String> = (state.danh_ba_du)().into_iter().collect();
    let kq = delta_ds(gc, &n.cfg, n.tab_don.as_ref(), n.moc.clone(), &n.don, &n.cots, &ten_map, &(state.toi_ten)(), n.o).await;
    // trong lúc hỏi mà người dùng đổi chỗ 2 danh sách thì bỏ kết quả
    if (state.ds_nen)().map(|x| (x.o, x.cfg.list_id)) != Some((n.o, n.cfg.list_id.clone())) {
        return;
    }
    match kq {
        KqDelta::Xong(moc_moi, doi, tb) => {
            let mut m = n;
            m.moc = Some(moc_moi);
            if let Some((ds, _)) = doi {
                if m.o == 0 {
                    let _ = ghi_dang_lam_tu_don(&ds);
                }
                m.don = ds;
            }
            state.ds_nen.set(Some(m));
            them_thong_bao(state, tb);
        }
        KqDelta::ThuLai => {}
        KqDelta::MocHong => tai_ds_nen(state, n.o).await,
    }
}

/// Nạp danh sách ô `o` vào nền (mới nhất từ Teams, lỗi thì lấy bản lưu trên máy).
pub async fn tai_ds_nen(mut state: GuiState, o: usize) {
    let Some(gc) = (state.gc)() else { return };
    let Some((cfg, _)) = config::o_danh_sach(o) else {
        state.ds_nen.set(None);
        return;
    };
    let tab_don = gc.tab_don(&cfg.nhom_id, &cfg.kenh_id, &cfg.tab_ten, Some(&cfg.list_url)).await.ok().flatten();
    let tho = match gc.tai_list(&cfg.site_id, &cfg.list_id).await {
        Ok(t) => t,
        Err(_) => match GraphClient::doc_tam(&cfg.list_id) {
            Some((t, _)) => t,
            None => return,
        },
    };
    let (cots, ds) = gc.tao_toan_bo_voi_url(&tho, tab_don.as_ref(), &cfg.kenh_id);
    let moc = gc.delta_list(&cfg.site_id, &cfg.list_id, None).await.ok().map(|x| x.1);
    if (state.o_xem)() == o {
        return; // người dùng đã chuyển sang xem chính nó
    }
    if o == 0 {
        let _ = ghi_dang_lam_tu_don(&ds);
    }
    state.ds_nen.set(Some(DsNen { o, cfg, tab_don, don: ds, cots, moc }));
}

/// Chuyển sang xem ô `o`: danh sách đang xem cất vào nền, lấy ô `o` từ nền ra (có sẵn thì hiện ngay).
pub async fn xem_o(mut state: GuiState, o: usize) {
    let cur = (state.o_xem)();
    let Some((cfg, ten)) = config::o_danh_sach(o) else { return };
    state.detail_editing_col.set(None);
    if o == cur {
        state.screen.set(Screen::Orders);
        return;
    }
    let cat = (state.tab_cfg)().map(|c| DsNen {
        o: cur,
        cfg: c,
        tab_don: (state.tab_don)(),
        don: (state.don)(),
        cots: (state.cots)(),
        moc: (state.moc_delta)().map(|x| x.1),
    });
    let lay = (state.ds_nen)().filter(|n| n.o == o && n.cfg.list_id == cfg.list_id);
    state.o_xem.set(o);
    config::set_o_dang_xem(o);
    state.ds_nen.set(cat.filter(|c| !c.don.is_empty()));
    match lay {
        Some(n) => {
            state.tab_cfg.set(Some(n.cfg.clone()));
            state.tab_don.set(n.tab_don);
            state.moc_delta.set(n.moc.map(|m| (n.cfg.list_id.clone(), m)));
            state.dat_don_san(n.cots, n.don);
            state.screen.set(Screen::Orders);
            state.bao(format!("{ten}: {} dòng", (state.don)().len()), false);
        }
        None => {
            state.tab_cfg.set(Some(cfg.clone()));
            state.tab_don.set(None);
            state.moc_delta.set(None);
            state.don.set(Vec::new());
            tai_don_vao_state(state, cfg).await;
        }
    }
}

/// Mở một đơn ở ô `o` (chuyển danh sách trước nếu cần).
pub async fn mo_don_o(mut state: GuiState, o: usize, id: String) {
    if o != (state.o_xem)() {
        xem_o(state, o).await;
    }
    state.show_thong_bao.set(false);
    state.detail_editing_col.set(None);
    state.screen.set(Screen::Detail(id));
    state.detail_tick.set((state.detail_tick)().wrapping_add(1));
}

/// Mở Phòng AI (danh sách đơn), đứng ở đơn `id` nếu có.
pub async fn mo_phong_ai(mut state: GuiState, id: Option<String>) {
    if (state.o_xem)() != 0 {
        xem_o(state, 0).await;
    }
    state.detail_editing_col.set(None);
    state.screen.set(Screen::PhongAi(id));
}

/// Nhắc đơn của mình đến hạn hôm nay / ngày mai, mỗi đơn một lần mỗi ngày (tính trong lần chạy app này).
fn nhac_han(mut state: GuiState, o: usize, ds: &[DonTeams]) {
    if !config::thong_bao_o(o) {
        return;
    }
    let hom_nay = Local::now().date_naive();
    let (ngay, mut da) = (state.da_nhac)();
    if ngay != hom_nay {
        da.clear();
    }
    let ds_ten = ten_o_tb(o);
    let mut moi_tb = Vec::new();
    for (id, ten, loi) in thong_bao::can_nhac_han(ds, &(state.toi_ten)(), hom_nay) {
        let khoa = format!("{o}:{id}");
        if !da.contains(&khoa) {
            da.push(khoa);
            moi_tb.push(ThongBao { don_id: id, don: ten, noi_dung: loi, luc: Local::now(), da_doc: false, o, ds_ten: ds_ten.clone() });
        }
    }
    state.da_nhac.set((hom_nay, da));
    them_thong_bao(state, moi_tb);
}

fn them_thong_bao(mut state: GuiState, moi: Vec<ThongBao>) {
    if moi.is_empty() {
        return;
    }
    if config::doc_reg("thong_bao_windows", "1") != "0" {
        let ten = |t: &ThongBao| if t.ds_ten.is_empty() { t.don.clone() } else { format!("[{}] {}", t.ds_ten, t.don) };
        let (tieu_de, than) = if moi.len() == 1 {
            (ten(&moi[0]), moi[0].noi_dung.clone())
        } else {
            let dong: Vec<String> = moi.iter().take(3).map(|t| format!("{}: {}", ten(t), t.noi_dung)).collect();
            (format!("{} thông báo đơn", moi.len()), dong.join("\n"))
        };
        let mo = if moi.len() == 1 { format!("{}/{}", moi[0].o, moi[0].don_id) } else { String::new() };
        crate::thong_bao_win::hien(&tieu_de, &than, &mo);
    }
    let mut ds = (state.thong_bao)();
    for t in moi.into_iter().rev() {
        ds.insert(0, t);
    }
    ds.truncate(200);
    state.thong_bao.set(ds);
}

/// Bảng thông báo thả xuống dưới nút chuông; bấm một dòng để mở đơn.
#[component]
fn BangThongBao() -> Element {
    let mut state = use_context::<GuiState>();
    let ds = (state.thong_bao)();
    rsx! {
        div {
            style: "position:fixed;top:52px;right:16px;width:380px;max-height:70vh;overflow:auto;background:#fff;border:1px solid #D9E2EC;border-radius:10px;box-shadow:0 8px 24px rgba(0,0,0,.18);z-index:900;",
            div { style: "display:flex;justify-content:space-between;align-items:center;padding:8px 12px;border-bottom:1px solid #E4E7EB;",
                strong { "Thông báo đơn" }
                div { style: "display:flex;gap:6px;",
                    button {
                        class: "btn btn-sec btn-sm",
                        onclick: move |_| {
                            let mut v = (state.thong_bao)();
                            for t in &mut v { t.da_doc = true; }
                            state.thong_bao.set(v);
                        },
                        "Đã đọc hết"
                    }
                    button { class: "btn btn-sec btn-sm", onclick: move |_| state.thong_bao.set(Vec::new()), "Xoá" }
                    button { class: "btn btn-sec btn-sm", onclick: move |_| state.show_thong_bao.set(false), "×" }
                }
            }
            if ds.is_empty() {
                div { style: "padding:16px;color:#7B8794;font-size:12.5px;", "Chưa có thông báo. App tự hỏi Teams phần thay đổi theo chu kỳ trong Cài đặt." }
            }
            for (i, t) in ds.into_iter().enumerate() {
                {
                    let id = t.don_id.clone();
                    let o = t.o;
                    let luc = t.luc.format("%H:%M %d/%m").to_string();
                    let ten = if t.ds_ten.is_empty() { t.don.clone() } else { format!("[{}] {}", t.ds_ten, t.don) };
                    rsx! {
                        div {
                            style: if t.da_doc { "padding:8px 12px;border-bottom:1px solid #F0F4F8;cursor:pointer;" } else { "padding:8px 12px;border-bottom:1px solid #F0F4F8;cursor:pointer;background:#EEF4FF;" },
                            onclick: move |_| {
                                let mut v = (state.thong_bao)();
                                if let Some(x) = v.get_mut(i) { x.da_doc = true; }
                                state.thong_bao.set(v);
                                let id = id.clone();
                                spawn_forever(async move { mo_don_o(state, o, id).await; }); // bảng chuông đóng giữa chừng
                            },
                            div { style: "font-weight:600;font-size:12.5px;", "{ten}" }
                            div { style: "font-size:12px;color:#334E68;", "{t.noi_dung}" }
                            div { style: "font-size:11px;color:#9AA5B1;", "{luc}" }
                        }
                    }
                }
            }
        }
    }
}

pub async fn bat_dau_dang_nhap_ui(mut state: GuiState) {
    let Some(gc) = (state.gc)() else { return; };
    state.busy.set(true);
    state.bao("Đang lấy mã đăng nhập…", false);
    match gc.bat_dau_dang_nhap().await {
        Ok(m) => {
            mo_ngoai(&m.url);
            state.device_login.set(Some((m.ma_nguoi_dung.clone(), m.url.clone(), m.ma_thiet_bi.clone(), m.chu_ky)));
            state.bao(format!("Trình duyệt đã mở {} — nhập mã {}", m.url, m.ma_nguoi_dung), false);
            let res = gc.cho_dang_nhap(&m.ma_thiet_bi, m.chu_ky).await;
            state.device_login.set(None);
            state.busy.set(false);
            match res {
                Ok(_) => sau_dang_nhap(state).await,
                Err(e) => state.bao(format!("Lỗi đăng nhập: {e}"), true),
            }
        }
        Err(e) => {
            state.busy.set(false);
            state.bao(format!("Lỗi đăng nhập: {e}"), true);
        }
    }
}

pub async fn sau_dang_nhap(mut state: GuiState) {
    let Some(gc) = (state.gc)() else { return; };
    if let Ok((_, ten)) = gc.toi().await {
        state.toi_ten.set(ten);
    }
    if let Some((tab_cfg, _)) = config::o_danh_sach((state.o_xem)()) {
        state.tab_cfg.set(Some(tab_cfg.clone()));
        tai_don_vao_state(state, tab_cfg).await;
        let kia = 1 - (state.o_xem)();
        spawn(async move { tai_ds_nen(state, kia).await; });
    } else {
        mo_nhom(state).await;
    }
}

pub async fn mo_nhom(mut state: GuiState) {
    let Some(gc) = (state.gc)() else { return; };
    state.screen.set(Screen::Groups);
    state.bao("Đang tải danh sách nhóm…", false);
    match gc.nhom().await {
        Ok(mut ds) => {
            ds.sort_by(|a, b| a.1.cmp(&b.1));
            state.nav_items.set(ds.into_iter().map(|(id, ten)| (id, ten, None)).collect());
            state.bao("", false);
        }
        Err(e) => state.bao(format!("Lỗi tải nhóm: {e}"), true),
    }
}

pub async fn mo_kenh(mut state: GuiState, gid: String, gname: String) {
    let Some(gc) = (state.gc)() else { return; };
    state.screen.set(Screen::Channels(gid.clone(), gname));
    state.bao("Đang tải kênh…", false);
    match gc.kenh_cua_nhom(&gid).await {
        Ok(ds) => {
            state.nav_items.set(ds.into_iter().map(|(id, ten)| (id, ten, None)).collect());
            state.bao("", false);
        }
        Err(e) => state.bao(format!("Lỗi tải kênh: {e}"), true),
    }
}

pub async fn mo_tabs_kenh(mut state: GuiState, gid: String, gname: String, kid: String, kname: String) {
    let Some(gc) = (state.gc)() else { return; };
    state.screen.set(Screen::Tabs(gid.clone(), gname, kid.clone(), kname));
    state.bao("Đang tải tab…", false);
    match gc.tab_cua_kenh(&gid, &kid).await {
        Ok(ds) => {
            state.nav_items.set(ds.into_iter().map(|t| (t.id, t.ten, t.list_url)).collect());
            state.bao("", false);
        }
        Err(e) => state.bao(format!("Lỗi tải tab: {e}"), true),
    }
}

pub async fn chon_tab_va_mo(
    mut state: GuiState,
    gid: String,
    gname: String,
    kid: String,
    kname: String,
    tab_ten: String,
    list_url: String,
) {
    let Some(gc) = (state.gc)() else { return; };
    state.bao(format!("Đang mở danh sách {tab_ten}…"), false);
    match gc.mo_list(&list_url).await {
        Ok((site_id, list_id)) => {
            let cfg = TabDaChon {
                nhom_id: gid,
                nhom_ten: gname,
                kenh_id: kid,
                kenh_ten: kname,
                tab_ten,
                site_id,
                list_id,
                list_url,
            };
            let o = state.chon_cho_o.take().unwrap_or((state.o_xem)());
            // 2 tab Teams có thể cùng trỏ vào một danh sách SharePoint (chỉ khác dạng xem) → 2 ô giống hệt nhau
            if let Some(k) = (0..config::SO_O_DS).find(|k| *k != o && config::o_danh_sach(*k).is_some_and(|x| x.0.list_id == cfg.list_id)) {
                state.bao(format!("Tab {} cùng một danh sách SharePoint với ô {} — hãy chọn danh sách khác (vd 見積り › BÁO GIÁ 2026).", cfg.tab_ten, k + 1), true);
                return;
            }
            config::ghi_o_danh_sach(o, Some(&cfg));
            if o != (state.o_xem)() {
                // chọn cho ô kia: chuyển sang xem nó luôn (danh sách đang xem cất vào nền)
                xem_o(state, o).await;
                return;
            }
            state.tab_cfg.set(Some(cfg.clone()));
            state.tab_don.set(None);
            state.moc_delta.set(None);
            state.cong_ty.set(None);
            state.nguoi_site.set(None);
            tai_don_vao_state(state, cfg).await;
        }
        Err(e) => state.bao(format!("Lỗi mở list: {e}"), true),
    }
}

pub async fn tai_don_vao_state(mut state: GuiState, cfg: TabDaChon) {
    let Some(gc) = (state.gc)() else { return; };
    state.screen.set(Screen::Orders);
    if let Some((tho_tam, luc)) = GraphClient::doc_tam(&cfg.list_id) {
        let (_, ds) = gc.tao_toan_bo_voi_url(&tho_tam, (state.tab_don)().as_ref(), &cfg.kenh_id);
        state.dat_don(&tho_tam, ds);
        state.bao(format!("Bản lưu {} — đang cập nhật…", luc.format("%d/%m %H:%M")), false);
        spawn(async move {
            cap_nhat_danh_sach_nen(state, cfg, true).await;
        });
        return;
    }
    cap_nhat_danh_sach_nen(state, cfg, false).await;
}

pub async fn cap_nhat_danh_sach_nen(mut state: GuiState, cfg: TabDaChon, im_lang: bool) {
    let Some(gc) = (state.gc)() else { return; };
    if !im_lang {
        state.bao("Đang tải đơn từ Microsoft Teams…", false);
    }
    if (state.tab_don)().is_none() {
        if let Ok(Some(td)) = gc.tab_don(&cfg.nhom_id, &cfg.kenh_id, &cfg.tab_ten, Some(&cfg.list_url)).await {
            state.tab_don.set(Some(td));
        }
    }
    match gc.tai_list(&cfg.site_id, &cfg.list_id).await {
        Ok(tho) => {
            if (state.tab_cfg)().map(|x| x.list_id).as_deref() != Some(&cfg.list_id) {
                return;
            }
            let (_, ds) = gc.tao_toan_bo_voi_url(&tho, (state.tab_don)().as_ref(), &cfg.kenh_id);
            state.dat_don(&tho, ds);
            if (state.cong_ty)().is_none() {
                if let Ok((ct, site, tag)) = gc.nguoi_cong_ty_va_site(&cfg.list_url).await {
                    state.cong_ty.set(Some(ct));
                    state.nguoi_site.set(Some(site));
                    state.nguoi_tag.set(tag);
                    state.gop_danh_ba();
                }
            }
            state.bao(
                format!("{} đơn ({})", (state.don)().len(), Local::now().format("%H:%M:%S")),
                false,
            );
        }
        Err(e) => {
            if !im_lang {
                state.bao(format!("Lỗi tải đơn: {e}"), true);
            }
        }
    }
}

struct NguCanhChuyen {
    gc: GraphClient,
    cfg: TabDaChon,
    don: Vec<DonTeams>,
    nguon: ohta_teams_core::HoiThoai,
    dich: ohta_teams_core::HoiThoai,
    nhom_nguon: (String, String),
    nhom_dich: (String, String),
}

/// Tự điền ngày theo các quy tắc của ô `o` (vd Hạn hoàn thành = 切断スタート納期 − 1 ngày làm việc), ghi lên Teams.
/// Chỉ dòng chưa xong; quy tắc không "tính lại" thì chỉ điền ô đang trống. Trả số ô đã ghi.
pub async fn chay_tu_dien(state: GuiState, o: usize) -> Result<usize, String> {
    let gc = (state.gc)().ok_or("Chưa đăng nhập Teams")?;
    let (cfg, _, don, cots) = du_lieu_o(state, o).ok_or("Danh sách chưa tải xong")?;
    let lich = ohta_teams_core::lich::doc_lich(gc.thu_muc_teams());
    let qts: Vec<_> = ohta_teams_core::lich::doc_quy_tac(gc.thu_muc_teams()).into_iter().filter(|q| q.o == o).collect();
    if qts.is_empty() {
        return Ok(0);
    }
    let db = (state.danh_ba_du)();
    let (mut so, mut loi) = (0usize, Vec::new());
    for qt in &qts {
        for (id, ten, ngay) in ohta_teams_core::lich::can_dien(&don, &cots, qt, &lich) {
            let Some(d) = don.iter().find(|x| x.id == id) else { continue };
            let (cot, val) = match phan_tich_lenh_set(&cots, &db, &format!("{}={}", qt.dich, ngay.format("%d/%m/%Y"))) {
                Ok(x) => x,
                Err(e) => {
                    loi.push(e);
                    continue;
                }
            };
            match gc.sua_don(&cfg.site_id, &cfg.list_id, &d.id, &d.etag, &body_sua_don(&[(cot, &val)])).await {
                Ok(_) => so += 1,
                // 412: dòng vừa đổi (máy khác / lần trước đã ghi) — lượt sau đọc lại rồi tính tiếp
                Err(e) if e.to_string().contains("412") => {}
                Err(e) => loi.push(format!("{ten}: {e}")),
            }
        }
    }
    if so > 0 || !loi.is_empty() {
        let luc = Local::now().format("%d/%m %H:%M");
        let kq = if loi.is_empty() { format!("{luc} — điền {so} ô") } else { format!("{luc} — điền {so} ô, {} lỗi: {}", loi.len(), loi.join(" | ")) };
        config::ghi_reg(&format!("td_kq_{o}"), &kq);
    }
    Ok(so)
}

/// Dữ liệu của ô `o`: đang xem thì lấy từ màn hình, không thì từ danh sách nền.
/// Tải tệp đính kèm về ai\\goc và gộp 番号.PDF cho các thư mục đơn (chạy nền, từng đơn một). Đơn đã có đủ thì bỏ qua.
pub fn tai_tep_thu_muc(mut state: GuiState, viec: Vec<(DonTeams, std::path::PathBuf)>) {
    static DANG: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
    let (Some(gc), Some((cfg, ..))) = ((state.gc)(), du_lieu_o(state, 0)) else { return };
    let can: Vec<_> = {
        let mut dang = DANG.lock().unwrap_or_else(|e| e.into_inner());
        let v: Vec<_> = viec
            .into_iter()
            .filter(|(d, p)| {
                let co_tep = std::fs::read_dir(p.join("ai").join("goc")).map(|mut r| r.next().is_some()).unwrap_or(false);
                let co_bango = p.join(ohta_teams_ai::intake::ten_bango(&ohta_teams_ai::ai_don::ma_don_cua(p))).exists();
                !(co_tep && co_bango) && !dang.contains(&d.id)
            })
            .collect();
        dang.extend(v.iter().map(|x| x.0.id.clone()));
        v
    };
    if can.is_empty() {
        return;
    }
    spawn_forever(async move {
        let ws = ohta_teams_ai::pipeline::AiWorkspace::discover(None);
        let mut dong = Vec::new();
        let mut co_loi = false;
        for (d, p) in can {
            state.bao(format!("{}: đang tải tệp gốc…", d.title), false);
            match ws.tao_thu_muc_don(&d, &p, &gc, &cfg.list_url, &cfg.list_id).await {
                Ok((n, gop, loi)) => {
                    co_loi |= !loi.is_empty();
                    let gop = if gop { ", đã gộp 番号.PDF" } else { "" };
                    let loi = if loi.is_empty() { String::new() } else { format!(" — ⚠ {}", loi.join("; ")) };
                    dong.push(format!("{}: {n} tệp gốc{gop}{loi}", d.title));
                }
                Err(e) => {
                    co_loi = true;
                    dong.push(format!("{}: ⚠ {e}", d.title));
                }
            }
            DANG.lock().unwrap_or_else(|e| e.into_inner()).retain(|x| *x != d.id);
        }
        state.bao(dong.join(" · "), co_loi);
    });
}

pub fn du_lieu_o(state: GuiState, o: usize) -> Option<(TabDaChon, Option<TabTeams>, Vec<DonTeams>, Vec<CotList>)> {
    if o == (state.o_xem)() {
        Some(((state.tab_cfg)()?, (state.tab_don)(), (state.don)(), (state.cots)()))
    } else {
        (state.ds_nen)().filter(|n| n.o == o).map(|n| (n.cfg, n.tab_don, n.don, n.cots))
    }
}

/// Kênh nguồn / kênh đích (kênh của tab danh sách) của ô `o` và nhóm của chúng.
async fn ngu_canh_chuyen(state: GuiState, o: usize) -> Result<(NguCanhChuyen, Option<TabTeams>, Vec<CotList>), String> {
    let gc = (state.gc)().ok_or("Chưa đăng nhập Teams")?;
    let (cfg, tab_don, don, cots) = du_lieu_o(state, o).ok_or("Danh sách chưa tải xong")?;
    let kenh = kenh_pho_bien(&don, 2);
    let dich = kenh.iter().find(|k| k.channel_id == cfg.kenh_id).cloned().ok_or("Chưa thấy kênh đích trong các đơn")?;
    let nguon = kenh.iter().find(|k| k.channel_id != cfg.kenh_id).cloned().ok_or("Chưa thấy kênh nguồn trong các đơn")?;
    let nhom_nguon = gc.nhom_cua_internal(&nguon.team_internal_id).await.ok().flatten().ok_or("Tài khoản chưa vào nhóm nguồn")?;
    let nhom_dich = gc.nhom_cua_internal(&dich.team_internal_id).await.ok().flatten().ok_or("Tài khoản chưa vào nhóm đích")?;
    Ok((NguCanhChuyen { gc, cfg, don, nguon, dich, nhom_nguon, nhom_dich }, tab_don, cots))
}

/// Chuỗi tin gốc ở kênh nguồn → đơn có chuỗi đó.
fn don_theo_goc<'a>(nc: &'a NguCanhChuyen) -> HashMap<String, &'a DonTeams> {
    let mut m = HashMap::new();
    for d in &nc.don {
        for h in doc_hoi_thoai(&d.hoi_thoai_meta) {
            if h.channel_id == nc.nguon.channel_id && h.team_internal_id == nc.nguon.team_internal_id {
                m.insert(h.conv_id, d);
            }
        }
    }
    m
}

/// Chuyển các tin người viết ở kênh nguồn từ `tu_luc` (None = mốc đã lưu) sang chuỗi của đơn ở kênh đích.
/// Tin đã có bên đích thì bỏ qua (không chuyển trùng), nên chạy lại cùng khoảng thời gian là an toàn.
/// Có đơn chuyển lỗi thì giữ nguyên mốc để lần sau thử lại — trước đây mốc vẫn dời lên nên tin lỗi bị sót hẳn.
/// Trả (số tin đã chuyển, số đơn lỗi).
pub async fn chay_chuyen_tiep(state: GuiState, o: usize, tu_luc: Option<chrono::NaiveDateTime>) -> Result<(usize, usize), String> {
    use std::sync::atomic::{AtomicBool, Ordering};
    static DANG_CHAY: AtomicBool = AtomicBool::new(false);
    // tự động và bấm tay chạy chồng nhau thì cả hai cùng thấy "chưa có bên đích" → chuyển trùng
    if DANG_CHAY.swap(true, Ordering::SeqCst) {
        return Err("Đang chuyển tiếp, đợi lượt trước xong".into());
    }
    struct Nha;
    impl Drop for Nha {
        fn drop(&mut self) {
            DANG_CHAY.store(false, Ordering::SeqCst);
        }
    }
    let _nha = Nha;
    let bat_dau = Local::now();
    let (nc, tab_don, cots) = match ngu_canh_chuyen(state, o).await {
        Ok(x) => x,
        Err(e) => {
            config::set_ket_qua_chuyen(o, &format!("{} — {e}", bat_dau.format("%d/%m %H:%M")));
            return Err(e);
        }
    };
    let moc = tu_luc.unwrap_or_else(|| config::moc_chuyen(o).unwrap_or(bat_dau).naive_local());
    let tin = nc.gc.tin_kenh_tu_moc(&nc.nhom_nguon.0, &nc.nguon.channel_id, moc).await.map_err(|e| e.to_string())?;
    let theo_goc = don_theo_goc(&nc);
    let goc_set: HashSet<String> = theo_goc.keys().cloned().collect();
    let mut by_goc: HashMap<String, Vec<ohta_teams_core::TinNhan>> = HashMap::new();
    for t in tin_can_chuyen(&tin, moc, &goc_set) {
        by_goc.entry(t.goc_id.clone()).or_default().push(t);
    }
    let ten_map: HashMap<String, String> = (state.danh_ba_du)().into_iter().collect();
    let tags = (state.nguoi_tag)();
    let (mut so, mut loi) = (0usize, Vec::new());
    for (goc_id, msgs) in by_goc {
        let Some(d) = theo_goc.get(&goc_id) else { continue };
        match nc
            .gc
            .chuyen_tin_don(&nc.cfg, tab_don.as_ref(), d, &nc.don, &msgs, &nc.nhom_nguon.1, &nc.dich, &nc.nhom_dich.0, &nc.nhom_dich.1, &cots, &tags, &ten_map)
            .await
        {
            Ok(n) => so += n,
            Err(e) => loi.push(format!("{}: {e}", d.title)),
        }
    }
    if loi.is_empty() {
        // chỉ dời mốc khi lần này không có đơn lỗi; chuyển bù (tu_luc) không đụng mốc tự động
        if tu_luc.is_none() {
            config::set_moc_chuyen(o, Some(bat_dau - chrono::Duration::minutes(2)));
        }
        config::set_ket_qua_chuyen(o, &format!("{} — {so} tin", bat_dau.format("%d/%m %H:%M")));
    } else {
        config::set_ket_qua_chuyen(o, &format!(
            "{} — {so} tin, {} đơn lỗi (sẽ thử lại): {}",
            bat_dau.format("%d/%m %H:%M"),
            loi.len(),
            loi.join(" | ")
        ));
    }
    Ok((so, loi.len()))
}

/// Một dòng thống kê: đơn còn tin ở kênh nguồn chưa có bên kênh đích.
#[derive(Clone, PartialEq)]
pub struct DongChuaChuyen {
    pub don_id: String,
    pub title: String,
    pub so_tin: usize,
    pub tin_cuoi: Option<chrono::NaiveDateTime>,
}

/// Đếm tin người viết trong `so_ngay` ngày qua ở kênh nguồn mà chưa có bên kênh đích.
/// Trả (theo đơn, số tin ở chuỗi chưa gắn đơn nào — loại này app không tự chuyển được).
pub async fn thong_ke_chua_chuyen(state: GuiState, o: usize, so_ngay: i64) -> Result<(Vec<DongChuaChuyen>, usize), String> {
    let (nc, _, _) = ngu_canh_chuyen(state, o).await?;
    let moc = (Local::now() - chrono::Duration::days(so_ngay)).naive_local();
    let tin = nc.gc.tin_kenh_tu_moc(&nc.nhom_nguon.0, &nc.nguon.channel_id, moc).await.map_err(|e| e.to_string())?;
    let theo_goc = don_theo_goc(&nc);
    let chua_gan = tin
        .iter()
        .filter(|t| t.la_tin_nguoi && t.luc.map(|l| l > moc).unwrap_or(false) && !theo_goc.contains_key(&t.goc_id))
        .count();
    let goc_set: HashSet<String> = theo_goc.keys().cloned().collect();
    let mut by_goc: HashMap<String, Vec<ohta_teams_core::TinNhan>> = HashMap::new();
    for t in tin_can_chuyen(&tin, moc, &goc_set) {
        by_goc.entry(t.goc_id.clone()).or_default().push(t);
    }
    let mut kq = Vec::new();
    for (goc_id, msgs) in by_goc {
        let Some(d) = theo_goc.get(&goc_id) else { continue };
        let chuoi_dich = doc_hoi_thoai(&d.hoi_thoai_meta)
            .into_iter()
            .find(|h| h.channel_id == nc.dich.channel_id && h.team_internal_id == nc.dich.team_internal_id);
        let da_co = match chuoi_dich {
            Some(h) => nc.gc.tai_chuoi(&h).await.map_err(|e| e.to_string())?.map(|x| x.2).unwrap_or_default(),
            None => Vec::new(),
        };
        let thieu: Vec<_> = msgs.iter().filter(|t| !ohta_teams_core::forward::da_chuyen(&da_co, &nc.nhom_nguon.1, t)).collect();
        if !thieu.is_empty() {
            kq.push(DongChuaChuyen {
                don_id: d.id.clone(),
                title: d.title.clone(),
                so_tin: thieu.len(),
                tin_cuoi: thieu.iter().filter_map(|t| t.luc).max(),
            });
        }
    }
    kq.sort_by(|a, b| b.tin_cuoi.cmp(&a.tin_cuoi));
    Ok((kq, chua_gan))
}

pub fn loc_nhan_vien_theo_ten(danh_ba: &[(String, String)], q: &str) -> Vec<(String, String)> {
    let k = bo_dau(q);
    danh_ba
        .iter()
        .filter(|(_, ten)| k.is_empty() || bo_dau(ten).contains(&k))
        .cloned()
        .collect()
}
