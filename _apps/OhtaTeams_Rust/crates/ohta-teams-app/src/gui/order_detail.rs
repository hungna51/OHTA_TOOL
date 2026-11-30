use crate::gui::chat_pane::ChatPane;
use crate::gui::{mo_ngoai, GuiState, Screen};
use crate::icons::{self, KoboyoIcon};
use chrono::Local;
use dioxus::prelude::*;
use ohta_teams_ai::pipeline::tao_moi_truong_ai;
use ohta_teams_core::config;
use ohta_teams_core::edit_order::{body_sua_don, phan_tich_lenh_set, CHUA_CO_MA};
use ohta_teams_core::parse_graph::{doc_don, khop_cot, url_teams_mo_don};
use ohta_teams_core::{biet_danh, mau_lua_chon};
use ohta_teams_core::parse_graph::bo_dau;
use ohta_teams_core::table_rules::{mau_trang_thai, phan_form, tach_nhan, PHAN_NHAT, PHAN_VIET};
use ohta_teams_core::{CotList, TepDinhKem};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

#[component]
pub fn OrderDetailView(don_id: String, #[props(default)] nhung: bool) -> Element {
    let mut state = use_context::<GuiState>();
    let mut tep_list = use_signal(Vec::<TepDinhKem>::new);
    let mut tep_status = use_signal(|| String::from("Đang tải danh sách tệp…"));
    let mut an_trong = use_signal(config::an_o_trong);
    let mut inline_val = use_signal(String::new);
    // Bản nháp: sửa ô chỉ ghi vào đây (tên cột → giá trị mới), bấm 💾 Lưu trên đầu đơn mới đẩy lên Teams một lần.
    // Gắn với mã đơn: sang đơn khác thì bản nháp cũ không áp vào.
    let mut nhap = use_signal(|| (String::new(), BTreeMap::<String, String>::new()));
    let mut dang_luu = use_signal(|| false);
    // bề rộng cột thông tin đơn (px); kéo thanh giữa để đổi, phần chat chiếm phần còn lại
    let mut trai_rong = use_signal(|| config::doc_reg("ct_trai_rong", "620").parse::<f64>().unwrap_or(620.0));
    let mut keo_ct = use_signal(|| None::<(f64, f64)>);

    let tick = (state.detail_tick)();
    let did_for_effect = don_id.clone();
    use_effect(use_reactive((&did_for_effect, &tick), move |(id, _)| {
        spawn(async move {
            let Some(gc) = (state.gc)() else { return; };
            let Some(cfg) = (state.tab_cfg)() else { return; };
            match gc.tep_cua_don(&cfg.list_url, &cfg.list_id, &id).await {
                Ok(ds) => {
                    if ds.is_empty() {
                        tep_status.set("Đơn chưa có tệp đính kèm.".into());
                    } else {
                        tep_status.set(String::new());
                    }
                    tep_list.set(ds);
                }
                Err(e) => tep_status.set(format!("Không tải được tệp: {e}")),
            }
        });
    }));

    let don_opt = (state.don)().into_iter().find(|d| d.id == don_id);
    let Some(d) = don_opt else {
        return rsx! {
            div { class: "card",
                button { class: "btn btn-sec btn-sm", onclick: move |_| state.screen.set(Screen::Orders), "← Danh sách" }
                p { "Không tìm thấy đơn {don_id}." }
            }
        };
    };

    let cots = (state.cots)();
    let dang_chon_pin = config::don_chon() == d.id;
    let pin_color: &'static str = if dang_chon_pin { "#102A43" } else { "#FFFFFF" };
    let tt_chu = if !d.trang_thai.is_empty() { &d.trang_thai } else { &d.status_jp };
    let mau_tt = mau_trang_thai(tt_chu.split(',').next().unwrap_or("").trim());
    let editing_col = (state.detail_editing_col)();
    let ds_nhap: BTreeMap<String, String> = {
        let n = nhap();
        if n.0 == d.id { n.1 } else { BTreeMap::new() }
    };
    let so_nhap = ds_nhap.len();
    let ds_nguoi: Vec<String> = {
        let mut v: Vec<String> = (state.danh_ba)().into_iter().map(|x| x.1).collect();
        v.sort();
        v.dedup();
        v
    };
    let id_luu = d.id.clone();
    let did_refresh = d.id.clone();
    let d_pin = d.clone();
    let d_web = d.web_url.clone();
    let d_title_tm = d.title.clone();
    let d_tm = d.clone();
    let d_id_upload = d.id.clone();

    rsx! {
        div { class: "detail-root",
            div { class: "detail-top",
                div { style: "display:flex;align-items:center;gap:10px;flex-wrap:wrap;",
                    if !nhung {
                    button {
                        class: "btn btn-sec btn-sm",
                        onclick: move |_| {
                            spawn(async move {
                                if so_nhap > 0 {
                                    let bo = tokio::task::spawn_blocking(move || {
                                        rfd::MessageDialog::new()
                                            .set_title("Chưa lưu")
                                            .set_description(format!("Còn {so_nhap} thay đổi chưa lưu lên Teams. Bỏ các thay đổi này?"))
                                            .set_buttons(rfd::MessageButtons::YesNo)
                                            .show()
                                    })
                                    .await
                                    .map(|r| r == rfd::MessageDialogResult::Yes)
                                    .unwrap_or(false);
                                    if !bo {
                                        return;
                                    }
                                    nhap.set((String::new(), BTreeMap::new()));
                                }
                                state.detail_editing_col.set(None);
                                state.screen.set(Screen::Orders);
                            });
                        },
                        KoboyoIcon { d: icons::BACK, size: 13, color: "#102A43" }
                        span { "Danh sách" }
                    }
                    }
                    span { style: "font-size:17px;font-weight:700;", "{d.title}" }
                    if !tt_chu.is_empty() {
                        {
                            let st_bg = mau_tt.map(|x| x.0).unwrap_or("#EEF2FF");
                            let st_fg = mau_tt.map(|x| x.1).unwrap_or("#3F46B5");
                            rsx! {
                                span {
                                    class: "pill",
                                    style: "background:{st_bg};color:{st_fg};",
                                    "{tt_chu}"
                                }
                            }
                        }
                    }
                    if let Some(h) = d.han {
                        {
                            let tre = !d.da_xong && h.date_naive() < Local::now().date_naive();
                            let bg = if tre { "#FFE4E8" } else { "#F1F5F9" };
                            let fg = if tre { "#B42318" } else { "#334E68" };
                            let han_s = h.format("%d/%m/%Y").to_string();
                            rsx! { span { class: "pill", style: "background:{bg};color:{fg};", "Hạn: {han_s}" } }
                        }
                    }
                    if !d.trien_khai.is_empty() {
                        span { style: "color:#52606D;font-size:11.5px;", title: "{d.trien_khai}", "TK: {biet_danh::hien_ds(&d.trien_khai)}" }
                    }
                    if !d.check.is_empty() {
                        span { style: "color:#52606D;font-size:11.5px;", title: "{d.check}", "Check: {biet_danh::hien_ds(&d.check)}" }
                    }
                }
                div { style: "display:flex;align-items:center;gap:6px;flex-wrap:wrap;",
                    if so_nhap > 0 {
                        button {
                            class: "btn btn-sm",
                            style: "background:#B54708;border-color:#B54708;",
                            disabled: dang_luu(),
                            title: "Đẩy tất cả thay đổi lên Teams",
                            onclick: move |_| {
                                let id = id_luu.clone();
                                let thay = nhap().1;
                                state.detail_editing_col.set(None);
                                dang_luu.set(true);
                                spawn(async move {
                                    if luu_chi_tiet(state, id, thay).await {
                                        nhap.set((String::new(), BTreeMap::new()));
                                    }
                                    dang_luu.set(false);
                                });
                            },
                            if dang_luu() { "Đang lưu…" } else { "💾 Lưu ({so_nhap})" }
                        }
                        button {
                            class: "btn btn-sec btn-sm",
                            disabled: dang_luu(),
                            onclick: move |_| {
                                state.detail_editing_col.set(None);
                                nhap.set((String::new(), BTreeMap::new()));
                            },
                            "Bỏ thay đổi"
                        }
                    }
                    button {
                        class: if dang_chon_pin { "btn btn-sec btn-sm" } else { "btn btn-sm" },
                        onclick: move |_| {
                            config::set_don_chon(if dang_chon_pin { "" } else { &d_pin.id });
                            let _ = state.ghi_dang_lam(&(state.don)());
                            state.detail_tick.set((state.detail_tick)().wrapping_add(1));
                        },
                        KoboyoIcon { d: icons::PIN, size: 13, color: pin_color }
                        span { if dang_chon_pin { "Bỏ đang làm" } else { "Đang làm" } }
                    }
                    if !config::thu_muc_goc().is_empty() {
                        button {
                            class: "btn btn-sec btn-sm",
                            title: "Mở thư mục đơn; tự tạo, tải tệp đính kèm về ai/goc và gộp 番号.PDF nếu chưa có",
                            onclick: move |_| {
                                let p = PathBuf::from(config::thu_muc_goc()).join(&d_title_tm);
                                // danh sách đơn: tạo luôn môi trường AI (chỉ tạo phần còn thiếu); báo giá chưa có quy trình AI
                                let kq = if (state.o_xem)() == 0 { tao_moi_truong_ai(&p).map(|_| ()) } else { std::fs::create_dir_all(&p).map_err(|e| e.to_string()) };
                                match kq {
                                    Ok(_) => {
                                        mo_ngoai(&p.display().to_string());
                                        if (state.o_xem)() == 0 {
                                            crate::gui::tai_tep_thu_muc(state, vec![(d_tm.clone(), p)]);
                                        }
                                    }
                                    Err(e) => state.bao(e, true),
                                }
                            },
                            KoboyoIcon { d: icons::FOLDER, size: 13, color: "#102A43" }
                            span { "Thư mục" }
                        }
                    }
                    if (state.o_xem)() == 0 && !nhung {{
                        let aid = d.id.clone();
                        rsx! {
                            button {
                                class: "btn btn-sm",
                                onclick: move |_| {
                                    let id = aid.clone();
                                    spawn_forever(async move { crate::gui::mo_phong_ai(state, Some(id)).await; });
                                },
                                KoboyoIcon { d: icons::ROBOT, size: 13, color: "#FFFFFF" }
                                span { "Phòng AI" }
                            }
                        }
                    }}
                    button {
                        class: "btn btn-sec btn-sm",
                        onclick: move |_| {
                            let id = did_refresh.clone();
                            spawn(async move { lam_moi_chi_tiet(state, id).await; });
                        },
                        KoboyoIcon { d: icons::REFRESH, size: 13, color: "#102A43" }
                        span { "Làm mới" }
                    }
                    if !d_web.is_empty() {
                        button {
                            class: "btn btn-sec btn-sm",
                            onclick: move |_| mo_ngoai(&d_web),
                            KoboyoIcon { d: icons::EXTERNAL, size: 13, color: "#102A43" }
                            span { "Mở trên Teams" }
                        }
                    }
                }
            }

            if let Some(ref msg) = (state.detail_banner)() {
                div { class: "banner-ok", "{msg}" }
            }

            div { class: "detail-split",
                div { class: "detail-left", style: if nhung { "flex:1;min-width:0;".to_string() } else { format!("width:{}px;flex-shrink:0;", trai_rong()) },
                    div { class: "card",
                        div { style: "display:flex;justify-content:space-between;align-items:center;margin-bottom:8px;",
                            div { style: "display:flex;align-items:center;gap:6px;font-weight:600;font-size:13.5px;",
                                KoboyoIcon { d: icons::PAPERCLIP, size: 15, color: "#3F46B5" }
                                span { "Tệp đính kèm của đơn" }
                            }
                            button {
                                class: "btn btn-sec btn-sm",
                                onclick: move |_| {
                                    let id = d_id_upload.clone();
                                    spawn(async move {
                                        let files = tokio::task::spawn_blocking(|| {
                                            rfd::FileDialog::new().set_title("Chọn tệp đính kèm lên đơn").pick_files()
                                        })
                                        .await
                                        .ok()
                                        .flatten();
                                        if let Some(paths) = files {
                                            tai_len_tep_don(state, id, paths).await;
                                        }
                                    });
                                },
                                KoboyoIcon { d: icons::PLUS, size: 13, color: "#102A43" }
                                span { "Thêm tệp…" }
                            }
                        }
                        if !(tep_status)().is_empty() {
                            div { style: "color:#52606D;font-size:12px;", "{tep_status}" }
                        }
                        div { style: "display:flex;flex-wrap:wrap;gap:6px;",
                            for t in (tep_list)() {
                                {
                                    let t_c = t.clone();
                                    let d_id_dl = d.id.clone();
                                    rsx! {
                                        button {
                                            class: "btn btn-sec btn-sm",
                                            onclick: move |_| {
                                                let tc = t_c.clone();
                                                let id = d_id_dl.clone();
                                                spawn(async move {
                                                    let Some(gc) = (state.gc)() else { return; };
                                                    let Some(cfg) = (state.tab_cfg)() else { return; };
                                                    match gc.tai_tep(&cfg.list_url, &id, &tc, None).await {
                                                        Ok(path) => mo_ngoai(&path.display().to_string()),
                                                        Err(e) => state.bao(format!("Không tải được {}: {e}", tc.ten), true),
                                                    }
                                                });
                                            },
                                            KoboyoIcon { d: icons::DOC, size: 13, color: "#3F46B5" }
                                            span { "{t.ten}" }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    for phan in [PHAN_NHAT, PHAN_VIET] {
                        {
                            let mut cot_phan: Vec<CotList> = cots.iter().filter(|c| phan_form(c) == phan).cloned().collect();
                            if (an_trong)() {
                                cot_phan.retain(|c| c.ten == "Title" || editing_col.as_deref() == Some(&c.ten) || ds_nhap.contains_key(&c.ten) || !d.gia_tri_cot(&c.tieu_de).is_empty());
                            }
                            rsx! {
                                div { class: "card",
                                    div { style: "display:flex;justify-content:space-between;align-items:center;margin-bottom:10px;",
                                        strong { style: "font-size:13.5px;", "{phan}" }
                                        if phan == PHAN_NHAT {
                                            label { class: "chk",
                                                input {
                                                    r#type: "checkbox",
                                                    checked: (an_trong)(),
                                                    onchange: move |e| {
                                                        config::set_an_o_trong(e.checked());
                                                        an_trong.set(e.checked());
                                                    }
                                                }
                                                span { "Ẩn ô trống" }
                                            }
                                        }
                                    }
                                    div { class: "fields-grid",
                                        for c in cot_phan {
                                            {
                                                let goc = if c.ten == "Title" { d.title.as_str() } else { d.gia_tri_cot(&c.tieu_de) };
                                                let da_sua = ds_nhap.get(&c.ten);
                                                let gt: &str = da_sua.map(|x| x.as_str()).unwrap_or(goc);
                                                let is_editing = editing_col.as_deref() == Some(&c.ten);
                                                let c_ten = c.ten.clone();
                                                let title_hint = if c.sua_duoc() { format!("Bấm để sửa {}", c.tieu_de) } else { String::new() };
                                                let d_id_save = d.id.clone();
                                                let goc_s = goc.to_string();
                                                let c_ten_xong = c.ten.clone();
                                                let init_gt = gt.to_string();
                                                rsx! {
                                                    div {
                                                        div { class: "field-label", "{c.tieu_de}" }
                                                        if is_editing && c.sua_duoc() {
                                                            div { style: "display:flex;flex-direction:column;gap:5px;",
                                                                if c.loai == "choice" {
                                                                    ChonMau { cot: c.ten.clone(), lua_chon: c.lua_chon.clone(), nhieu: c.chon_nhieu, gia_tri: inline_val }
                                                                } else if c.loai == "personOrGroup" {
                                                                    ChonNguoi { ds: ds_nguoi.clone(), nhieu: c.chon_nhieu, gia_tri: inline_val }
                                                                } else if c.loai == "dateTime" {
                                                                    {
                                                                        let co_gio = c.co_gio;
                                                                        let iso = ngay_sang_iso(&inline_val(), co_gio);
                                                                        rsx! {
                                                                            input {
                                                                                class: "input-ui",
                                                                                r#type: if co_gio { "datetime-local" } else { "date" },
                                                                                value: "{iso}",
                                                                                // bấm vào đâu trong ô cũng mở bảng chọn ngày, không phải bấm đúng biểu tượng lịch
                                                                                onclick: move |_| { let _ = dioxus::document::eval("document.activeElement?.showPicker?.()"); },
                                                                                oninput: move |e| inline_val.set(iso_sang_ngay(&e.value(), co_gio)),
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                    input {
                                                                        class: "input-ui",
                                                                        value: "{inline_val}",
                                                                        oninput: move |e| inline_val.set(e.value()),
                                                                    }
                                                                }
                                                                div { style: "display:flex;gap:5px;",
                                                                    button {
                                                                        class: "btn btn-sm",
                                                                        title: "Ghi vào bản nháp; bấm 💾 Lưu trên đầu đơn để đẩy lên Teams",
                                                                        onclick: move |_| {
                                                                            let val = inline_val();
                                                                            let mut n = nhap();
                                                                            if n.0 != d_id_save {
                                                                                n = (d_id_save.clone(), BTreeMap::new());
                                                                            }
                                                                            // sửa về đúng giá trị gốc = bỏ thay đổi ô này
                                                                            if val.trim() == goc_s.trim() {
                                                                                n.1.remove(&c_ten_xong);
                                                                            } else {
                                                                                n.1.insert(c_ten_xong.clone(), val);
                                                                            }
                                                                            nhap.set(n);
                                                                            state.detail_editing_col.set(None);
                                                                        },
                                                                        "Xong"
                                                                    }
                                                                    button {
                                                                        class: "btn btn-sec btn-sm",
                                                                        onclick: move |_| state.detail_editing_col.set(None),
                                                                        "Huỷ"
                                                                    }
                                                                }
                                                            }
                                                        } else {
                                                            div {
                                                                class: "field-val",
                                                                style: if da_sua.is_some() { "background:#FFF4CC;border-color:#F5B83D;" } else { "" },
                                                                title: if da_sua.is_some() { format!("Chưa lưu — giá trị cũ: {goc}") } else { title_hint.clone() },
                                                                onclick: move |_| {
                                                                    if c.sua_duoc() {
                                                                        inline_val.set(init_gt.clone());
                                                                        state.detail_editing_col.set(Some(c_ten.clone()));
                                                                    }
                                                                },
                                                                if gt.is_empty() {
                                                                    span { style: "color:#9AA5B1;", if c.sua_duoc() { "Nhập giá trị…" } else { "—" } }
                                                                } else if c.loai == "personOrGroup" {
                                                                    for x in tach_nhan(gt) {
                                                                        span { class: "pill pill-person", title: "{x}", "{biet_danh::hien(&x)}" }
                                                                    }
                                                                } else if c.loai == "choice" {
                                                                    for x in tach_nhan(gt) {
                                                                        {
                                                                            let (bg, fg) = mau_lua_chon::mau(&c.ten, &x);
                                                                            rsx! { span { class: "pill", style: "background:{bg};color:{fg};", "{x}" } }
                                                                        }
                                                                    }
                                                                } else {
                                                                    span { "{gt}" }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    BanVeGom { title: d.title.clone() }
                }

                if !nhung {
                div {
                    class: "tach-doc",
                    title: "Kéo để đổi bề rộng thông tin đơn / chat",
                    onmousedown: move |e| keo_ct.set(Some((e.client_coordinates().x, trai_rong()))),
                }
                if keo_ct().is_some() {
                    div {
                        style: "position:fixed;inset:0;z-index:2000;cursor:col-resize;",
                        onmousemove: move |e| {
                            if let Some((x0, w0)) = keo_ct() {
                                trai_rong.set((w0 + e.client_coordinates().x - x0).clamp(300.0, 2000.0));
                            }
                        },
                        onmouseup: move |_| { keo_ct.set(None); config::ghi_reg("ct_trai_rong", &format!("{:.0}", trai_rong())); },
                    }
                }
                div { class: "detail-right", style: "flex:1;min-width:260px;",
                    ChatPane { don_id: d.id.clone() }
                }
                }
            }
        }
    }
}

/// Ảnh `<mã>-s.png` do CadCraft render từ `<mã>-s.dxf` (ADR 0012). Chỉ hiện khi thư mục đơn đã có -s.dxf.
#[component]
fn BanVeGom(title: String) -> Element {
    let mut state = use_context::<GuiState>();
    let mut lan = use_signal(|| 0u32);
    let mut dang = use_signal(|| false);
    // (đường dẫn PNG, data URI, PNG cũ hơn DXF) — None khi chưa có -s.dxf
    let anh = use_memo(use_reactive((&title, &lan()), |(t, _)| {
        let goc = config::thu_muc_goc();
        if goc.is_empty() {
            return None;
        }
        let tm = PathBuf::from(goc).join(&t);
        let s = ohta_teams_ai::ai_don::file_s(&tm, &ohta_teams_ai::ai_don::ma_don_cua(&tm));
        if !s.is_file() {
            return None;
        }
        let png = s.with_extension("png");
        let sua = |p: &std::path::Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
        let cu = matches!((sua(&png), sua(&s)), (Some(a), Some(b)) if a < b);
        Some((tm, png.clone(), crate::gui::anh_data_uri(&png), cu))
    }));
    let Some((tm, png, uri, cu)) = anh() else { return rsx! {} };
    let tm_mo = tm.clone();
    let co_cadcraft = crate::lam_don::tim_cadcraft().is_some();
    rsx! {
        div { class: "card", style: "margin-top:10px;",
            div { style: "display:flex;justify-content:space-between;align-items:center;margin-bottom:8px;",
                div { style: "display:flex;align-items:center;gap:6px;font-weight:600;font-size:13.5px;",
                    KoboyoIcon { d: icons::DOC, size: 15, color: "#3F46B5" }
                    span { "Bản vẽ gom (-s.dxf)" }
                    if cu {
                        span { style: "color:#B44D12;font-size:11.5px;font-weight:400;", "ảnh cũ hơn DXF" }
                    }
                }
                div { style: "display:flex;gap:6px;",
                if co_cadcraft {
                    button {
                        class: "btn btn-sec btn-sm",
                        title: "Mở bản sao <mã>-s (2).dxf — không ghi đè -s.dxf",
                        onclick: move |_| match crate::lam_don::mo_cadcraft(&tm_mo) {
                            Ok(p) => state.bao(format!("Đã mở {} trong CadCraft", p.display()), false),
                            Err(e) => state.bao(e, true),
                        },
                        KoboyoIcon { d: icons::EXTERNAL, size: 13, color: "#102A43" }
                        span { "Mở trong CadCraft" }
                    }
                }
                button {
                    class: "btn btn-sec btn-sm",
                    disabled: dang(),
                    onclick: move |_| {
                        let tm = tm.clone();
                        dang.set(true);
                        spawn(async move {
                            let r = tokio::task::spawn_blocking(move || crate::lam_don::render_don(&tm)).await;
                            match r {
                                Ok(Ok(_)) => {}
                                Ok(Err(e)) => state.bao(e, true),
                                Err(e) => state.bao(e.to_string(), true),
                            }
                            dang.set(false);
                            lan += 1;
                        });
                    },
                    KoboyoIcon { d: icons::REFRESH, size: 13, color: "#102A43" }
                    span { if dang() { "Đang render…" } else if uri.is_some() { "Render lại" } else { "Render" } }
                }
                }
            }
            if let Some(u) = uri {
                img {
                    src: "{u}",
                    title: "Bấm để mở ảnh",
                    style: "width:100%;cursor:zoom-in;border-radius:6px;background:#212830;",
                    onclick: move |_| mo_ngoai(&png.display().to_string()),
                }
            } else {
                div { style: "color:#52606D;font-size:12px;", "Chưa có ảnh — bấm Render (CadCraft)." }
            }
        }
    }
}

/// Ô chọn của cột lựa chọn khi sửa: mỗi lựa chọn là một nút màu, bấm để chọn / bỏ. Cột chọn nhiều (Trạng thái…)
/// giữ thứ tự như danh sách lựa chọn, lưu dạng "a, b". Nút 🎨 mở bảng chỉnh màu từng lựa chọn (lưu trên máy).
#[component]
fn ChonMau(cot: String, lua_chon: Vec<String>, nhieu: bool, gia_tri: Signal<String>) -> Element {
    let mut gia_tri = gia_tri;
    let mut sua_mau = use_signal(|| false);
    // vẽ lại sau khi đổi màu (màu nằm trong bộ nhớ của mau_lua_chon, không phải signal)
    let mut lan = use_signal(|| 0u32);
    let _ = lan();
    let hien_tai = gia_tri();
    let chon: Vec<String> = if nhieu {
        hien_tai.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
    } else {
        Some(hien_tai.trim().to_string()).filter(|x| !x.is_empty()).into_iter().collect()
    };
    // giá trị đang có nhưng không còn trong danh sách lựa chọn của cột: vẫn hiện để bỏ được
    let mut ds: Vec<String> = lua_chon.clone();
    for x in &chon {
        if !ds.contains(x) {
            ds.push(x.clone());
        }
    }
    let ds_bam = ds.clone();
    rsx! {
        div { style: "display:flex;flex-wrap:wrap;gap:5px;align-items:center;",
            for lc in ds.clone() {
                {
                    let (bg, fg) = mau_lua_chon::mau(&cot, &lc);
                    let co = chon.contains(&lc);
                    let kieu = if co {
                        format!("background:{bg};color:{fg};border:1.5px solid {bg};")
                    } else {
                        format!("background:#FFFFFF;color:#52606D;border:1.5px dashed {bg};")
                    };
                    let thu_tu = ds_bam.clone();
                    let chon_c = chon.clone();
                    let lc_c = lc.clone();
                    rsx! {
                        button {
                            r#type: "button",
                            style: "{kieu}border-radius:10px;padding:2px 10px;font-size:12px;cursor:pointer;",
                            onclick: move |_| {
                                if nhieu {
                                    let mut moi: Vec<String> = chon_c.clone();
                                    match moi.iter().position(|x| *x == lc_c) {
                                        Some(i) => {
                                            moi.remove(i);
                                        }
                                        None => moi.push(lc_c.clone()),
                                    }
                                    moi.sort_by_key(|x| thu_tu.iter().position(|y| y == x).unwrap_or(usize::MAX));
                                    gia_tri.set(moi.join(", "));
                                } else if chon_c.first() == Some(&lc_c) {
                                    gia_tri.set(String::new());
                                } else {
                                    gia_tri.set(lc_c.clone());
                                }
                            },
                            if co { "✓ {lc}" } else { "{lc}" }
                        }
                    }
                }
            }
            button {
                r#type: "button",
                class: "btn btn-sec btn-sm",
                title: "Cài màu cho các lựa chọn của cột này",
                onclick: move |_| sua_mau.set(!sua_mau()),
                "🎨"
            }
        }
        if sua_mau() {
            div { style: "display:grid;grid-template-columns:minmax(0,1fr) auto auto;gap:6px 8px;align-items:center;box-sizing:border-box;width:100%;max-width:320px;padding:8px;border:1px solid #D9E2EC;border-radius:8px;background:#F8FAFC;",
                for lc in ds.clone() {
                    {
                        let (bg, fg) = mau_lua_chon::mau(&cot, &lc);
                        let hex = mau_lua_chon::hex_cho_o_mau(&cot, &lc);
                        let da_chinh = mau_lua_chon::da_chinh(&cot, &lc);
                        let (cot_a, lc_a, cot_b, lc_b) = (cot.clone(), lc.clone(), cot.clone(), lc.clone());
                        rsx! {
                            span { class: "pill", style: "background:{bg};color:{fg};min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;", title: "{lc}", "{lc}" }
                            input {
                                r#type: "color",
                                value: "{hex}",
                                title: "Chọn màu nền",
                                // onchange (đóng bảng màu) chứ không oninput: kéo trong bảng màu không ghi tệp liên tục
                                onchange: move |e| {
                                    let _ = mau_lua_chon::dat_mau(&cot_a, &lc_a, Some(&e.value()));
                                    lan += 1;
                                },
                            }
                            button {
                                r#type: "button",
                                // cùng cỡ ô màu; chưa chỉnh thì mờ nhưng vẫn thấy rõ biểu tượng
                                style: if da_chinh {
                                    "width:30px;height:30px;padding:0;display:inline-flex;align-items:center;justify-content:center;font-size:17px;line-height:1;border:1px solid #3F46B5;border-radius:6px;background:#EEF0FF;color:#3F46B5;cursor:pointer;"
                                } else {
                                    "width:30px;height:30px;padding:0;display:inline-flex;align-items:center;justify-content:center;font-size:17px;line-height:1;border:1px solid #D9E2EC;border-radius:6px;background:#FFFFFF;color:#9AA5B1;cursor:default;"
                                },
                                disabled: !da_chinh,
                                title: if da_chinh { "Về màu mặc định" } else { "Đang dùng màu mặc định" },
                                onclick: move |_| {
                                    let _ = mau_lua_chon::dat_mau(&cot_b, &lc_b, None);
                                    lan += 1;
                                },
                                "↺"
                            }
                        }
                    }
                }
            }
        }
    }
}

pub async fn lam_moi_chi_tiet(mut state: GuiState, don_id: String) {
    let Some(gc) = (state.gc)() else { return; };
    let Some(cfg) = (state.tab_cfg)() else { return; };
    state.bao("Đang làm mới chi tiết đơn…", false);
    match gc.tai_mot_don(&cfg.site_id, &cfg.list_id, &don_id).await {
        Ok(js) => {
            let cots = (state.cots)();
            let mut ten_map = HashMap::new();
            for (k, v) in (state.danh_ba_du)() {
                ten_map.insert(k, v);
            }
            if let Some(mut sau) = doc_don(&js, &cots, &khop_cot(&cots), &|id| {
                ten_map.get(id).cloned().unwrap_or_else(|| format!("#{id}"))
            })
            .into_iter()
            .next()
            {
                sau.web_url = url_teams_mo_don(
                    (state.tab_don)().as_ref(),
                    Some(&cfg.kenh_id),
                    &sau.id,
                    &sau.web_url,
                    Some(&sau.title),
                );
                let mut ds = (state.don)();
                if let Some(pos) = ds.iter().position(|x| x.id == don_id) {
                    ds[pos] = sau;
                    state.don.set(ds.clone());
                    let _ = state.ghi_dang_lam(&ds);
                }
            }
            state.detail_tick.set((state.detail_tick)().wrapping_add(1));
            state.bao(format!("Đã làm mới đơn ({})", Local::now().format("%H:%M:%S")), false);
        }
        Err(e) => state.bao(format!("Không làm mới được: {e}"), true),
    }
}

async fn tai_len_tep_don(mut state: GuiState, don_id: String, paths: Vec<PathBuf>) {
    let Some(gc) = (state.gc)() else { return; };
    let Some(cfg) = (state.tab_cfg)() else { return; };
    let mut da_co: Vec<String> = gc
        .tep_cua_don(&cfg.list_url, &cfg.list_id, &don_id)
        .await
        .map(|v| v.into_iter().map(|t| t.ten).collect())
        .unwrap_or_default();
    let mut cnt = 0usize;
    for p in paths {
        match gc.them_tep_don(&cfg.list_url, &cfg.list_id, &don_id, &p, &da_co).await {
            Ok(moi) => {
                da_co.push(moi.ten);
                cnt += 1;
            }
            Err(e) => {
                state.bao(format!("Lỗi đính kèm tệp: {e}"), true);
                return;
            }
        }
    }
    state.detail_tick.set((state.detail_tick)().wrapping_add(1));
    state.bao(format!("Đã đính kèm {cnt} tệp lên đơn."), false);
}

/// Ô chọn người khi sửa: người đã chọn hiện thành thẻ (× để bỏ), gõ để lọc theo tên thật hoặc biệt danh rồi bấm
/// một dòng để chọn. Cột 1 người thì chọn người mới sẽ thay người cũ. Giá trị vẫn là tên thật "a, b".
#[component]
fn ChonNguoi(ds: Vec<String>, nhieu: bool, gia_tri: Signal<String>) -> Element {
    let mut gia_tri = gia_tri;
    let mut loc = use_signal(String::new);
    let chon: Vec<String> = gia_tri().split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
    let tu = bo_dau(&loc());
    let goi_y: Vec<String> = ds
        .iter()
        .filter(|t| !chon.contains(t))
        .filter(|t| tu.is_empty() || bo_dau(t).contains(&tu) || bo_dau(&biet_danh::cua(t)).contains(&tu))
        .cloned()
        .collect();
    let chon_bo = chon.clone();
    rsx! {
        if !chon.is_empty() {
            div { style: "display:flex;flex-wrap:wrap;gap:4px;",
                for x in chon.clone() {
                    {
                        let ds_cu = chon_bo.clone();
                        let x_c = x.clone();
                        rsx! {
                            span { class: "pill pill-person", title: "{x}",
                                "{biet_danh::hien(&x)}"
                                span {
                                    style: "cursor:pointer;margin-left:6px;font-weight:700;",
                                    title: "Bỏ người này",
                                    onclick: move |_| {
                                        let moi: Vec<String> = ds_cu.iter().filter(|y| **y != x_c).cloned().collect();
                                        gia_tri.set(moi.join(", "));
                                    },
                                    "×"
                                }
                            }
                        }
                    }
                }
            }
        }
        input {
            class: "input-ui",
            placeholder: "Gõ để lọc tên / biệt danh…",
            value: "{loc}",
            oninput: move |e| loc.set(e.value()),
        }
        div { style: "max-height:180px;overflow:auto;border:1px solid #D9E2EC;border-radius:6px;background:#FFFFFF;",
            if goi_y.is_empty() {
                div { style: "padding:6px 8px;color:#9AA5B1;font-size:12px;", "Không có tên khớp." }
            }
            for t in goi_y {
                {
                    let bd = biet_danh::cua(&t);
                    let t_c = t.clone();
                    let ds_cu = chon_bo.clone();
                    rsx! {
                        div {
                            style: "padding:4px 8px;cursor:pointer;font-size:12.5px;border-bottom:1px solid #F0F4F8;",
                            onclick: move |_| {
                                if nhieu {
                                    let mut moi = ds_cu.clone();
                                    moi.push(t_c.clone());
                                    gia_tri.set(moi.join(", "));
                                } else {
                                    gia_tri.set(t_c.clone());
                                }
                                loc.set(String::new());
                            },
                            if bd.is_empty() {
                                span { "{t}" }
                            } else {
                                strong { "{bd}" }
                                span { style: "color:#7B8794;margin-left:6px;font-size:11.5px;", "{t}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// "dd/MM/yyyy[ HH:mm]" (dạng hiển thị) → giá trị của ô <input type=date / datetime-local>.
fn ngay_sang_iso(s: &str, co_gio: bool) -> String {
    use chrono::{NaiveDate, NaiveDateTime};
    let s = s.trim();
    if co_gio {
        if let Ok(n) = NaiveDateTime::parse_from_str(s, "%d/%m/%Y %H:%M") {
            return n.format("%Y-%m-%dT%H:%M").to_string();
        }
    }
    let ngay = s.split_whitespace().next().unwrap_or("");
    match NaiveDate::parse_from_str(ngay, "%d/%m/%Y") {
        Ok(d) if co_gio => d.format("%Y-%m-%dT00:00").to_string(),
        Ok(d) => d.format("%Y-%m-%d").to_string(),
        Err(_) => String::new(),
    }
}

/// Ngược lại: giá trị ô chọn ngày → dạng hiển thị (xoá ngày → "").
fn iso_sang_ngay(s: &str, co_gio: bool) -> String {
    use chrono::{NaiveDate, NaiveDateTime};
    if co_gio {
        if let Ok(n) = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M") {
            return n.format("%d/%m/%Y %H:%M").to_string();
        }
    }
    NaiveDate::parse_from_str(s, "%Y-%m-%d").map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ngay_qua_lai() {
        assert_eq!(ngay_sang_iso("21/11/2026", false), "2026-11-21");
        assert_eq!(iso_sang_ngay("2026-11-21", false), "21/11/2026");
        assert_eq!(ngay_sang_iso("21/11/2026 09:30", true), "2026-11-21T09:30");
        assert_eq!(iso_sang_ngay("2026-11-21T09:30", true), "21/11/2026 09:30");
        assert_eq!(ngay_sang_iso("21/11/2026", true), "2026-11-21T00:00");
        assert_eq!(ngay_sang_iso("", false), "");
        assert_eq!(iso_sang_ngay("", false), "");
    }
}

/// Đẩy mọi ô trong bản nháp lên Teams trong một lần sửa. Lỗi ở ô nào thì không gửi gì (giữ nguyên bản nháp).
async fn luu_chi_tiet(mut state: GuiState, don_id: String, thay: BTreeMap<String, String>) -> bool {
    let Some(gc) = (state.gc)() else { return false; };
    let Some(cfg) = (state.tab_cfg)() else { return false; };
    let Some(d) = (state.don)().into_iter().find(|x| x.id == don_id) else { return false; };
    let cots = (state.cots)();
    let db_du = (state.danh_ba_du)();
    let mut ds = Vec::new();
    for (cot_ten, val_txt) in &thay {
        let (cot, mut val) = match phan_tich_lenh_set(&cots, &db_du, &format!("{cot_ten}={val_txt}")) {
            Ok(x) => x,
            Err(e) => {
                state.bao(e, true);
                return false;
            }
        };
        if let ohta_teams_core::edit_order::GiaTriSua::Nguoi(ref pids) = val {
            let mut moi = Vec::new();
            for p in pids {
                if let Some(email) = p.strip_prefix(CHUA_CO_MA) {
                    match gc.ma_nguoi(&cfg.list_url, email).await {
                        Ok(m) => moi.push(m),
                        Err(e) => {
                            state.bao(e.to_string(), true);
                            return false;
                        }
                    }
                } else {
                    moi.push(p.clone());
                }
            }
            val = ohta_teams_core::edit_order::GiaTriSua::Nguoi(moi);
        }
        ds.push((cot, val));
    }
    let cap: Vec<(&CotList, &ohta_teams_core::edit_order::GiaTriSua)> = ds.iter().map(|(c, v)| (*c, v)).collect();
    let body = body_sua_don(&cap);
    state.bao("Đang lưu lên Teams…", false);
    match gc.sua_don(&cfg.site_id, &cfg.list_id, &d.id, &d.etag, &body).await {
        Ok(_) => {
            let ten: Vec<&str> = ds.iter().map(|(c, _)| c.tieu_de.as_str()).collect();
            state.detail_banner.set(Some(format!("Đã lưu {} ô lên Teams: {}.", ten.len(), ten.join(", "))));
            lam_moi_chi_tiet(state, don_id).await;
            true
        }
        Err(e) => {
            state.bao(format!("Lỗi lưu: {e}"), true);
            false
        }
    }
}
