use crate::gui::{cap_nhat_danh_sach_nen, mo_ngoai, GuiState, Screen};
use crate::icons::{self, KoboyoIcon};
use chrono::Local;
use dioxus::prelude::*;
use ohta_teams_ai::pipeline::tao_moi_truong_ai;
use ohta_teams_core::config;
use ohta_teams_core::edit_order::{body_sua_don, phan_tich_lenh_set, CHUA_CO_MA};
use ohta_teams_core::parse_graph::bo_dau;
use ohta_teams_core::table_rules::{
    doi_cho, khop_loc_nhanh, khop_tim, mau_dong, mau_nhan, mau_trang_thai, nhom_nhanh,
    nhom_theo_han, tach_nhan, LOC_CAU_HOI, LOC_DANG_CHECK, LOC_DANG_TK, LOC_KHAC, LOC_QUA_HAN,
    LOC_TAT_CA,
};
use ohta_teams_core::{CotList, DonTeams};
use std::collections::{BTreeMap, HashSet};

const MAU_NEN: &[&str] = &[
    "#DCEBFF", "#FFE3D6", "#DDF3DC", "#F1E1FF", "#FFF0C2", "#D6F2F2", "#FFDDE8", "#E6E6F5",
];
const MAU_CHU: &[&str] = &[
    "#1F4E99", "#9A3B10", "#1F6B2A", "#6B2C91", "#7A5B00", "#0F6466", "#9B1E4A", "#3D3D7A",
];

#[component]
pub fn OrderListView() -> Element {
    let mut state = use_context::<GuiState>();
    let mut tim = use_signal(String::new);
    let mut nv_chon = use_signal(String::new);
    let mut cua_toi = use_signal(|| false);
    let mut ca_da_xong = use_signal(|| false);
    let loc_nhanh = use_signal(|| LOC_TAT_CA.to_string());
    let mut nhom_dong = use_signal(HashSet::<String>::new);
    let mut chon_ids = use_signal(HashSet::<String>::new);
    let mut drag_col = use_signal(|| None::<String>);
    let mut bulk_cot = use_signal(String::new);
    let mut bulk_val = use_signal(String::new);

    let don_all = (state.don)();
    let cots = state.cot_hien();
    let all_cots = (state.cots)();
    let danh_ba = (state.danh_ba)();
    let toi = (state.toi_ten)();
    let hom_nay = Local::now().date_naive();
    let pin_id = config::don_chon();

    let kw = (tim)();
    let dang_tim = !kw.trim().is_empty();
    let nv_id = (nv_chon)();
    let ct_on = (cua_toi)();
    let xong_on = (ca_da_xong)();

    let co_ban: Vec<&DonTeams> = don_all
        .iter()
        .filter(|d| dang_tim || xong_on || !d.da_xong)
        .filter(|d| !ct_on || d.cua_toi(&toi))
        .filter(|d| khop_tim(d, &kw))
        .filter(|d| nv_id.is_empty() || ohta_teams_core::edit_order::co_nguoi(d, &all_cots, &nv_id))
        .collect();

    let mut dem_nhom: BTreeMap<&str, usize> = BTreeMap::new();
    for d in &co_ban {
        *dem_nhom.entry(nhom_nhanh(d, hom_nay)).or_insert(0) += 1;
    }
    let ma_cur = (loc_nhanh)();
    let loc: Vec<&DonTeams> = co_ban
        .iter()
        .copied()
        .filter(|d| khop_loc_nhanh(d, &ma_cur, hom_nay))
        .collect();
    let nhoms = nhom_theo_han(&loc);
    let list_id = (state.tab_cfg)().map(|t| t.list_id).unwrap_or_default();

    let cot_sua: Vec<CotList> = all_cots
        .iter()
        .filter(|c| c.sua_duoc() && c.ten != "Title")
        .cloned()
        .collect();
    if (bulk_cot)().is_empty() && !cot_sua.is_empty() {
        let def = cot_sua
            .iter()
            .find(|c| bo_dau(&c.tieu_de).contains("han hoan thanh"))
            .unwrap_or(&cot_sua[0]);
        bulk_cot.set(def.ten.clone());
    }

    rsx! {
        div { class: "card toolbar",
            div { class: "filter-row",
                div { class: "filter-left",
                    div { class: "search-box",
                        KoboyoIcon { d: icons::SEARCH, size: 14, color: "#7B8794" }
                        input {
                            placeholder: "Tìm mã, tên, ghi chú…",
                            value: "{tim}",
                            oninput: move |e| tim.set(e.value()),
                            onkeydown: move |e| {
                                if e.key() == Key::Escape { tim.set(String::new()); }
                            }
                        }
                        if !kw.is_empty() {
                            span {
                                style: "cursor:pointer;color:#7B8794;font-size:11px;",
                                onclick: move |_| tim.set(String::new()),
                                "✕"
                            }
                        }
                    }
                    select {
                        class: "select-ui",
                        value: "{nv_chon}",
                        onchange: move |e| nv_chon.set(e.value()),
                        option { value: "", "(Mọi nhân viên)" }
                        for (id, ten) in danh_ba {
                            option { value: "{id}", "{ten}" }
                        }
                    }
                    label { class: "chk",
                        input { r#type: "checkbox", checked: ct_on, onchange: move |e| cua_toi.set(e.checked()) }
                        span { "Chỉ đơn của tôi" }
                    }
                    label { class: "chk",
                        input { r#type: "checkbox", checked: xong_on, onchange: move |e| ca_da_xong.set(e.checked()) }
                        span { "Xem cả đơn xong" }
                    }
                }
                div { class: "filter-right",
                    label { class: "chk",
                        input {
                            r#type: "checkbox",
                            checked: (state.tu_lam_moi)(),
                            onchange: move |e| {
                                let v = e.checked();
                                config::set_tu_lam_moi(v);
                                state.tu_lam_moi.set(v);
                            }
                        }
                        span { "Tự cập nhật" }
                    }
                    button {
                        class: "btn btn-sec btn-sm",
                        onclick: move |_| state.show_columns.set(true),
                        KoboyoIcon { d: icons::COLUMNS, size: 13, color: "#102A43" }
                        span { "Cột" }
                    }
                    button {
                        class: "btn btn-sm",
                        onclick: move |_| {
                            if let Some(cfg) = (state.tab_cfg)() {
                                spawn(async move { cap_nhat_danh_sach_nen(state, cfg, false).await; });
                            }
                        },
                        KoboyoIcon { d: icons::REFRESH, size: 13, color: "#FFFFFF" }
                        span { "Làm mới" }
                    }
                }
            }

            div { class: "chips",
                {chip(loc_nhanh, LOC_TAT_CA, "Tất cả", co_ban.len(), "#F1F5F9", "#102A43", "#CBD2D9")}
                {chip(loc_nhanh, LOC_QUA_HAN, "Quá hạn", *dem_nhom.get(LOC_QUA_HAN).unwrap_or(&0), "#FFE4E8", "#B42318", "#FECDD3")}
                {chip(loc_nhanh, LOC_CAU_HOI, "Câu hỏi - Xác nhận", *dem_nhom.get(LOC_CAU_HOI).unwrap_or(&0), "#FEE2E2", "#B91C1C", "#FECACA")}
                {chip(loc_nhanh, LOC_DANG_CHECK, "Đang check", *dem_nhom.get(LOC_DANG_CHECK).unwrap_or(&0), "#FEF3C7", "#92400E", "#FDE68A")}
                {chip(loc_nhanh, LOC_DANG_TK, "Đang triển khai", *dem_nhom.get(LOC_DANG_TK).unwrap_or(&0), "#E0F2FE", "#0369A1", "#BAE6FD")}
                {chip(loc_nhanh, LOC_KHAC, "Chưa triển khai / Khác", *dem_nhom.get(LOC_KHAC).unwrap_or(&0), "#F8FAFC", "#475569", "#E2E8F0")}
            }
        }

        if !(chon_ids)().is_empty() {
            div { class: "bulk-bar",
                strong { "Đã chọn {(chon_ids)().len()} đơn — gán" }
                select {
                    class: "select-ui",
                    value: "{bulk_cot}",
                    onchange: move |e| bulk_cot.set(e.value()),
                    for c in &cot_sua {
                        option { value: "{c.ten}", "{c.tieu_de}" }
                    }
                }
                span { "=" }
                input {
                    class: "input-ui",
                    style: "min-width:190px;",
                    placeholder: "Giá trị mới (vd tên / ngày dd/MM/yyyy)…",
                    value: "{bulk_val}",
                    oninput: move |e| bulk_val.set(e.value()),
                }
                button {
                    class: "btn btn-sm",
                    onclick: move |_| {
                        let ids: Vec<String> = (chon_ids)().into_iter().collect();
                        let cot_ten = (bulk_cot)();
                        let val_txt = (bulk_val)();
                        spawn(async move { ap_dung_sua_nhanh(state, ids, cot_ten, val_txt).await; });
                    },
                    KoboyoIcon { d: icons::CHECK, size: 13, color: "#FFFFFF" }
                    span { "Áp dụng" }
                }
                button {
                    class: "btn btn-sec btn-sm",
                    onclick: move |_| {
                        let goc = config::thu_muc_goc();
                        if goc.trim().is_empty() {
                            state.bao("Hãy cài đặt Thư mục đơn trước khi tạo Môi trường AI.", true);
                            return;
                        }
                        let ids = (chon_ids)();
                        let ds = (state.don)();
                        let mut first_ai = None;
                        let mut count = 0usize;
                        for d in ds.iter().filter(|x| ids.contains(&x.id)) {
                            let p = std::path::PathBuf::from(goc.trim()).join(&d.title);
                            if tao_moi_truong_ai(&p).is_ok() {
                                count += 1;
                                if first_ai.is_none() {
                                    first_ai = Some(p.join("ai"));
                                }
                            }
                        }
                        if let Some(p) = first_ai {
                            mo_ngoai(&p.display().to_string());
                        }
                        state.bao(format!("Đã tạo Môi trường AI cho {count} đơn."), false);
                    },
                    KoboyoIcon { d: icons::FOLDER, size: 13, color: "#102A43" }
                    span { "Môi trường AI" }
                }
                button {
                    class: "btn btn-sec btn-sm",
                    onclick: move |_| {
                        let ids = (chon_ids)();
                        if let Some(d) = (state.don)().into_iter().find(|x| ids.contains(&x.id)) {
                            state.ai_order_modal.set(Some((d.id, d.title)));
                        }
                    },
                    KoboyoIcon { d: icons::ROBOT, size: 13, color: "#3F46B5" }
                    span { "Phòng AI" }
                }
                button {
                    class: "btn btn-sec btn-sm",
                    onclick: move |_| chon_ids.set(HashSet::new()),
                    KoboyoIcon { d: icons::CLOSE, size: 13, color: "#102A43" }
                    span { "Bỏ chọn" }
                }
            }
        }

        div { class: "table-wrap",
            table { class: "don-tbl",
                thead {
                    tr {
                        th { style: "width:34px;cursor:default;",
                            input {
                                r#type: "checkbox",
                                checked: !loc.is_empty() && loc.iter().all(|d| (chon_ids)().contains(&d.id)),
                                onchange: move |e| {
                                    let all_set = if e.checked() {
                                        (state.don)().iter().map(|d| d.id.clone()).collect()
                                    } else {
                                        HashSet::new()
                                    };
                                    chon_ids.set(all_set);
                                }
                            }
                        }
                        for c in &cots {
                            {
                                let c_ten = c.ten.clone();
                                let c_ten2 = c.ten.clone();
                                let lid = list_id.clone();
                                let cots_names: Vec<String> = cots.iter().map(|x| x.ten.clone()).collect();
                                rsx! {
                                    th {
                                        draggable: true,
                                        title: "{c.tieu_de} — kéo để đổi vị trí cột",
                                        ondragstart: move |_| drag_col.set(Some(c_ten.clone())),
                                        ondragover: move |e| e.prevent_default(),
                                        ondrop: move |_| {
                                            if let Some(from) = (drag_col)() {
                                                if let Some(moi) = doi_cho(&cots_names, &from, &c_ten2) {
                                                    config::set_cot_hien_saved(&lid, &moi);
                                                    state.detail_tick.set((state.detail_tick)().wrapping_add(1));
                                                }
                                            }
                                            drag_col.set(None);
                                        },
                                        "{c.tieu_de}"
                                    }
                                }
                            }
                        }
                    }
                }
                tbody {
                    for (han_opt, group) in nhoms {
                        {
                            let khoa = han_opt.map(|h| h.format("%d/%m/%Y").to_string()).unwrap_or_default();
                            let khoa_title = if khoa.is_empty() { "Chưa được gán".to_string() } else { khoa.clone() };
                            let dong = (nhom_dong)().contains(&khoa);
                            let khoa_c = khoa.clone();
                            rsx! {
                                tr {
                                    class: "grp-row",
                                    onclick: move |_| {
                                        let mut set = (nhom_dong)();
                                        if !set.remove(&khoa_c) { set.insert(khoa_c.clone()); }
                                        nhom_dong.set(set);
                                    },
                                    td { colspan: "{cots.len() + 1}",
                                        div { style: "display:flex;align-items:center;gap:8px;",
                                            KoboyoIcon { d: if dong { icons::CHEVRON_RIGHT } else { icons::CHEVRON_DOWN }, size: 13, color: "#52606D" }
                                            span { "HẠN HOÀN THÀNH: {khoa_title}" }
                                            span { class: "chip-cnt", "{group.len()}" }
                                        }
                                    }
                                }
                                if !dong {
                                    for d in group.into_iter().take(500) {
                                        {
                                            let mau_bg = match mau_dong(d, hom_nay) {
                                                Some("hong") => "#FFE4E8",
                                                Some("do") => "#FEE2E2",
                                                Some("vang") => "#FEF3C7",
                                                Some("xanh") => "#E0F2FE",
                                                _ => "#FFFFFF",
                                            };
                                            let did = d.id.clone();
                                            let did_chk = d.id.clone();
                                            let is_chk = (chon_ids)().contains(&d.id);
                                            rsx! {
                                                tr {
                                                    class: "don-row",
                                                    style: "background:{mau_bg};",
                                                    onclick: move |_| {
                                                        state.detail_banner.set(None);
                                                        state.detail_editing_col.set(None);
                                                        state.screen.set(Screen::Detail(did.clone()));
                                                    },
                                                    td {
                                                        onclick: move |e| e.stop_propagation(),
                                                        input {
                                                            r#type: "checkbox",
                                                            checked: is_chk,
                                                            onchange: move |e| {
                                                                let mut s = (chon_ids)();
                                                                if e.checked() { s.insert(did_chk.clone()); } else { s.remove(&did_chk); }
                                                                chon_ids.set(s);
                                                            }
                                                        }
                                                    }
                                                    for c in &cots {
                                                        td { {render_cell(d, c, &pin_id)} }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if loc.is_empty() {
                        tr { td { colspan: "{cots.len() + 1}", style: "padding:18px;color:#52606D;", "Không có đơn nào khớp bộ lọc hiện tại." } }
                    }
                }
            }
        }
    }
}

fn chip(
    mut loc_nhanh: Signal<String>,
    ma: &'static str,
    nhan: &'static str,
    so: usize,
    nen: &'static str,
    chu: &'static str,
    vien: &'static str,
) -> Element {
    let chon = (loc_nhanh)() == ma;
    let border = if chon { chu } else { vien };
    rsx! {
        div {
            class: if chon { "chip active" } else { "chip" },
            style: "background:{nen};color:{chu};border-color:{border};",
            onclick: move |_| {
                let next = if chon && !ma.is_empty() { "" } else { ma };
                loc_nhanh.set(next.to_string());
            },
            span { "{nhan}" }
            span { class: "chip-cnt", "{so}" }
        }
    }
}

fn render_cell(d: &DonTeams, c: &CotList, pin_id: &str) -> Element {
    let gt = if c.ten == "Title" { d.title.as_str() } else { d.gia_tri_cot(&c.tieu_de) };
    if c.ten == "Title" && !pin_id.is_empty() && d.id == pin_id {
        return rsx! {
            div { style: "display:inline-flex;align-items:center;gap:4px;font-weight:600;color:#3F46B5;",
                KoboyoIcon { d: icons::PIN, size: 12, color: "#3F46B5" }
                span { "{gt}" }
            }
        };
    }
    if !gt.is_empty() && (c.loai == "personOrGroup" || c.loai == "choice") {
        let items = tach_nhan(gt);
        return rsx! {
            div { style: "display:flex;flex-wrap:wrap;",
                for item in items {
                    if c.loai == "personOrGroup" {
                        {
                            let dot = if bo_dau(&c.tieu_de).contains("trien khai") { "#C13B76" } else { "#1F8A65" };
                            rsx! {
                                span { class: "pill pill-person",
                                    span { class: "dot-sm", style: "background:{dot};" }
                                    span { "{item}" }
                                }
                            }
                        }
                    } else {
                        {
                            let tt = mau_trang_thai(&item);
                            let idx = mau_nhan(&item, MAU_NEN.len());
                            let bg = tt.map(|x| x.0).unwrap_or(MAU_NEN[idx]);
                            let fg = tt.map(|x| x.1).unwrap_or(MAU_CHU[idx]);
                            rsx! {
                                span { class: "pill", style: "background:{bg};color:{fg};", "{item}" }
                            }
                        }
                    }
                }
            }
        };
    }
    let fw = if c.ten == "Title" { "font-weight:600;" } else { "" };
    let clean = gt.replace('\n', " ");
    rsx! { span { style: "{fw}", "{clean}" } }
}

async fn ap_dung_sua_nhanh(mut state: GuiState, ids: Vec<String>, cot_ten: String, val_txt: String) {
    let Some(gc) = (state.gc)() else { return; };
    let Some(cfg) = (state.tab_cfg)() else { return; };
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
    let don_list = (state.don)();
    let mut ok_cnt = 0usize;
    let mut errs = Vec::new();
    for id in &ids {
        if let Some(d) = don_list.iter().find(|x| x.id == *id) {
            state.bao(format!("Đang lưu {}/{}…", ok_cnt + errs.len() + 1, ids.len()), false);
            match gc.sua_don(&cfg.site_id, &cfg.list_id, &d.id, &d.etag, &body).await {
                Ok(_) => ok_cnt += 1,
                Err(e) => errs.push(format!("{}: {e}", d.title)),
            }
        }
    }
    cap_nhat_danh_sach_nen(state, cfg, false).await;
    if errs.is_empty() {
        state.bao(format!("Đã cập nhật {} / {} đơn.", ok_cnt, ids.len()), false);
    } else {
        state.bao(format!("Cập nhật {ok_cnt}/{} đơn. Lỗi: {}", ids.len(), errs.join("; ")), true);
    }
}
