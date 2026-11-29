use crate::gui::chat_pane::ChatPane;
use crate::gui::{mo_ngoai, GuiState, Screen};
use crate::icons::{self, KoboyoIcon};
use chrono::Local;
use dioxus::prelude::*;
use ohta_teams_ai::pipeline::tao_moi_truong_ai;
use ohta_teams_core::config;
use ohta_teams_core::dang_lam::ghi_dang_lam_tu_don;
use ohta_teams_core::edit_order::{body_sua_don, phan_tich_lenh_set, CHUA_CO_MA};
use ohta_teams_core::parse_graph::{doc_don, khop_cot, url_teams_mo_don};
use ohta_teams_core::mau_lua_chon;
use ohta_teams_core::table_rules::{mau_trang_thai, phan_form, tach_nhan, PHAN_NHAT, PHAN_VIET};
use ohta_teams_core::{CotList, TepDinhKem};
use std::collections::HashMap;
use std::path::PathBuf;

#[component]
pub fn OrderDetailView(don_id: String) -> Element {
    let mut state = use_context::<GuiState>();
    let mut tep_list = use_signal(Vec::<TepDinhKem>::new);
    let mut tep_status = use_signal(|| String::from("Đang tải danh sách tệp…"));
    let mut an_trong = use_signal(config::an_o_trong);
    let mut inline_val = use_signal(String::new);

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
    let did_refresh = d.id.clone();
    let d_pin = d.clone();
    let d_web = d.web_url.clone();
    let d_title_tm = d.title.clone();
    let d_id_upload = d.id.clone();

    rsx! {
        div { class: "detail-root",
            div { class: "detail-top",
                div { style: "display:flex;align-items:center;gap:10px;flex-wrap:wrap;",
                    button {
                        class: "btn btn-sec btn-sm",
                        onclick: move |_| {
                            state.detail_editing_col.set(None);
                            state.screen.set(Screen::Orders);
                        },
                        KoboyoIcon { d: icons::BACK, size: 13, color: "#102A43" }
                        span { "Danh sách" }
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
                        span { style: "color:#52606D;font-size:11.5px;", "TK: {d.trien_khai}" }
                    }
                    if !d.check.is_empty() {
                        span { style: "color:#52606D;font-size:11.5px;", "Check: {d.check}" }
                    }
                }
                div { style: "display:flex;align-items:center;gap:6px;flex-wrap:wrap;",
                    button {
                        class: if dang_chon_pin { "btn btn-sec btn-sm" } else { "btn btn-sm" },
                        onclick: move |_| {
                            config::set_don_chon(if dang_chon_pin { "" } else { &d_pin.id });
                            let _ = ghi_dang_lam_tu_don(&(state.don)());
                            state.detail_tick.set((state.detail_tick)().wrapping_add(1));
                        },
                        KoboyoIcon { d: icons::PIN, size: 13, color: pin_color }
                        span { if dang_chon_pin { "Bỏ đang làm" } else { "Đang làm" } }
                    }
                    if !config::thu_muc_goc().is_empty() {
                        button {
                            class: "btn btn-sec btn-sm",
                            onclick: move |_| {
                                let p = PathBuf::from(config::thu_muc_goc()).join(&d_title_tm);
                                let _ = std::fs::create_dir_all(&p);
                                mo_ngoai(&p.display().to_string());
                            },
                            KoboyoIcon { d: icons::FOLDER, size: 13, color: "#102A43" }
                            span { "Thư mục" }
                        }
                        {
                            let t_ai = d.title.clone();
                            rsx! {
                                button {
                                    class: "btn btn-sec btn-sm",
                                    onclick: move |_| {
                                        let p = PathBuf::from(config::thu_muc_goc()).join(&t_ai);
                                        match tao_moi_truong_ai(&p) {
                                            Ok(_) => {
                                                state.detail_banner.set(Some(format!("Đã tạo môi trường AI tại {}", p.join("ai").display())));
                                                mo_ngoai(&p.join("ai").display().to_string());
                                            }
                                            Err(e) => state.bao(e, true),
                                        }
                                    },
                                    KoboyoIcon { d: icons::FOLDER, size: 13, color: "#3F46B5" }
                                    span { "Môi trường AI" }
                                }
                            }
                        }
                    }
                    {
                        let aid = d.id.clone();
                        let atitle = d.title.clone();
                        rsx! {
                            button {
                                class: "btn btn-sm",
                                onclick: move |_| state.ai_order_modal.set(Some((aid.clone(), atitle.clone()))),
                                KoboyoIcon { d: icons::ROBOT, size: 13, color: "#FFFFFF" }
                                span { "Phòng AI" }
                            }
                        }
                    }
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
                div { class: "detail-left",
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
                                cot_phan.retain(|c| c.ten == "Title" || editing_col.as_deref() == Some(&c.ten) || !d.gia_tri_cot(&c.tieu_de).is_empty());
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
                                                let gt = if c.ten == "Title" { d.title.as_str() } else { d.gia_tri_cot(&c.tieu_de) };
                                                let is_editing = editing_col.as_deref() == Some(&c.ten);
                                                let c_ten = c.ten.clone();
                                                let title_hint = if c.sua_duoc() { format!("Bấm để sửa {}", c.tieu_de) } else { String::new() };
                                                let d_id_save = d.id.clone();
                                                let init_gt = gt.to_string();
                                                rsx! {
                                                    div {
                                                        div { class: "field-label", "{c.tieu_de}" }
                                                        if is_editing && c.sua_duoc() {
                                                            div { style: "display:flex;flex-direction:column;gap:5px;",
                                                                if c.loai == "choice" {
                                                                    ChonMau { cot: c.ten.clone(), lua_chon: c.lua_chon.clone(), nhieu: c.chon_nhieu, gia_tri: inline_val }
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
                                                                        onclick: move |_| {
                                                                            let id = d_id_save.clone();
                                                                            let cten = c_ten.clone();
                                                                            let val = (inline_val)();
                                                                            spawn(async move { luu_o_chi_tiet(state, id, cten, val).await; });
                                                                        },
                                                                        "Lưu"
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
                                                                title: "{title_hint}",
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
                                                                        span { class: "pill pill-person", "{x}" }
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

                div { class: "detail-right",
                    ChatPane { don_id: d.id.clone() }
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
                    let _ = ghi_dang_lam_tu_don(&ds);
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

async fn luu_o_chi_tiet(mut state: GuiState, don_id: String, cot_ten: String, val_txt: String) {
    let Some(gc) = (state.gc)() else { return; };
    let Some(cfg) = (state.tab_cfg)() else { return; };
    let Some(d) = (state.don)().into_iter().find(|x| x.id == don_id) else { return; };
    let cots = (state.cots)();
    let db_du = (state.danh_ba_du)();
    let expr = format!("{cot_ten}={val_txt}");
    let (cot, mut val) = match phan_tich_lenh_set(&cots, &db_du, &expr) {
        Ok(x) => x,
        Err(e) => {
            state.bao(e, true);
            return;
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
                        return;
                    }
                }
            } else {
                moi.push(p.clone());
            }
        }
        val = ohta_teams_core::edit_order::GiaTriSua::Nguoi(moi);
    }
    let body = body_sua_don(&[(cot, &val)]);
    state.bao("Đang lưu lên Teams…", false);
    match gc.sua_don(&cfg.site_id, &cfg.list_id, &d.id, &d.etag, &body).await {
        Ok(_) => {
            state.detail_editing_col.set(None);
            state.detail_banner.set(Some(format!("Đã lưu {} lên Teams.", cot.tieu_de)));
            lam_moi_chi_tiet(state, don_id).await;
        }
        Err(e) => state.bao(format!("Lỗi lưu: {e}"), true),
    }
}
