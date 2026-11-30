use crate::gui::{cap_nhat_danh_sach_nen, mo_ngoai, GuiState, Screen};
use crate::icons::{self, KoboyoIcon};
use chrono::Local;
use dioxus::prelude::*;
use ohta_teams_ai::pipeline::tao_moi_truong_ai;
use ohta_teams_core::config;
use ohta_teams_core::edit_order::{body_sua_don, phan_tich_lenh_set, CHUA_CO_MA};
use ohta_teams_core::parse_graph::bo_dau;
use ohta_teams_core::table_rules::{
    doi_cho, khop_loc_nhanh, khop_tim, mau_dong, nhom_nhanh,
    nhom_theo_han, tach_nhan, LOC_CAU_HOI, LOC_DANG_CHECK, LOC_DANG_TK, LOC_KHAC, LOC_QUA_HAN,
    LOC_TAT_CA,
};
use ohta_teams_core::bo_loc::{self, BoLoc};
use ohta_teams_core::{CotList, DonTeams};
use std::collections::{BTreeMap, HashSet};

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
    // bộ lọc kiểu Teams của danh sách đang xem: (list_id, bộ lọc); đổi danh sách thì nạp bộ lọc đã lưu của nó
    let mut loc_tc = use_signal(|| (String::new(), BoLoc::default()));
    let mut hien_loc = use_signal(|| false);

    // thứ tự / cột hiển thị nằm trong registry (không phải tín hiệu) → theo dõi detail_tick để vẽ lại khi đổi cột
    let _ = (state.detail_tick)();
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

    let list_id_loc = (state.tab_cfg)().map(|t| t.list_id).unwrap_or_default();
    if loc_tc.peek().0 != list_id_loc {
        loc_tc.set((list_id_loc.clone(), bo_loc::doc(&list_id_loc)));
    }
    let bl = loc_tc().1;
    let so_loc = bl.so_cot();

    let nen: Vec<&DonTeams> = don_all
        .iter()
        .filter(|d| dang_tim || xong_on || !d.da_xong)
        .filter(|d| !ct_on || d.cua_toi(&toi))
        .filter(|d| khop_tim(d, &kw))
        .filter(|d| nv_id.is_empty() || ohta_teams_core::edit_order::co_nguoi(d, &all_cots, &nv_id))
        .collect();
    // số dòng theo từng giá trị, đếm trên các dòng trước khi áp bảng lọc
    let dem_cot: Vec<Vec<(String, usize)>> = if hien_loc() { cots.iter().map(|c| bo_loc::dem(&nen, c)).collect() } else { Vec::new() };
    let co_ban: Vec<&DonTeams> = nen.iter().copied().filter(|d| bl.khop(d, &all_cots, &toi)).collect();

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
    let dong_set = (nhom_dong)();
    let mut hang: Vec<Hang> = Vec::new();
    for (han_opt, group) in nhoms {
        let khoa = han_opt.map(|h| h.format("%d/%m/%Y").to_string()).unwrap_or_default();
        let tieu_de = if khoa.is_empty() { "Chưa được gán".to_string() } else { khoa.clone() };
        let dong = dong_set.contains(&khoa);
        hang.push(Hang::Nhom { khoa, tieu_de, so: group.len(), dong });
        if !dong {
            hang.extend(group.into_iter().take(500).map(Hang::Don));
        }
    }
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
                        value: if nv_id.is_empty() { "*".to_string() } else { nv_id.clone() },
                        // giá trị rỗng bị Dioxus bỏ khỏi <option> → trình duyệt trả chữ "(Mọi nhân viên)" và lọc ra 0 đơn; dùng "*"
                        onchange: move |e| { let v = e.value(); nv_chon.set(if v == "*" { String::new() } else { v }); },
                        option { value: "*", "(Mọi nhân viên)" }
                        for (id, ten) in danh_ba {
                            option { value: "{id}", "{ohta_teams_core::biet_danh::hien(&ten)}" }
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
                        class: if so_loc > 0 { "btn btn-sm" } else { "btn btn-sec btn-sm" },
                        title: "Lọc theo từng cột như Microsoft Teams",
                        onclick: move |_| { let v = hien_loc(); hien_loc.set(!v); },
                        span { "⛛ Bộ lọc" }
                        if so_loc > 0 {
                            span { style: "background:#D92D20;color:#fff;border-radius:9px;padding:0 6px;font-size:11px;font-weight:700;", "{so_loc}" }
                        }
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

        if hien_loc() {
            BangLoc { cots: cots.clone(), dem_cot: dem_cot.clone(), so_dong: co_ban.len(), loc: loc_tc, hien: hien_loc }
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
                if (state.o_xem)() == 0 {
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
                        let mut viec = Vec::new();
                        let mut count = 0usize;
                        for d in ds.iter().filter(|x| ids.contains(&x.id)) {
                            let p = std::path::PathBuf::from(goc.trim()).join(&d.title);
                            if tao_moi_truong_ai(&p).is_ok() {
                                count += 1;
                                if first_ai.is_none() {
                                    first_ai = Some(p.join("ai"));
                                }
                                viec.push((d.clone(), p));
                            }
                        }
                        if let Some(p) = first_ai {
                            mo_ngoai(&p.display().to_string());
                        }
                        state.bao(format!("Đã tạo Môi trường AI cho {count} đơn."), false);
                        crate::gui::tai_tep_thu_muc(state, viec);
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
                    // một danh sách phẳng, mỗi dòng có key: vòng lặp lồng không key làm Dioxus ghép nhầm dòng khi danh sách
                    // tự cập nhật (nhóm hiện số đơn nhưng dòng lạc chỗ / mất)
                    for h in hang {
                        match h {
                            Hang::Nhom { khoa, tieu_de, so, dong } => {
                                let khoa_c = khoa.clone();
                                rsx! {
                                    tr {
                                        key: "n-{khoa}",
                                        class: "grp-row",
                                        onclick: move |_| {
                                            let mut set = (nhom_dong)();
                                            if !set.remove(&khoa_c) { set.insert(khoa_c.clone()); }
                                            nhom_dong.set(set);
                                        },
                                        td { colspan: "{cots.len() + 1}",
                                            div { style: "display:flex;align-items:center;gap:8px;",
                                                KoboyoIcon { d: if dong { icons::CHEVRON_RIGHT } else { icons::CHEVRON_DOWN }, size: 13, color: "#52606D" }
                                                span { "HẠN HOÀN THÀNH: {tieu_de}" }
                                                span { class: "chip-cnt", "{so}" }
                                            }
                                        }
                                    }
                                }
                            }
                            Hang::Don(d) => {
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
                                        key: "d-{d.id}",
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
                                            td { key: "{c.ten}", {render_cell(d, c, &pin_id)} }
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

/// Bảng lọc trượt bên phải: mỗi cột một mục; cột ngày lọc theo khoảng, cột khác tích giá trị.
#[component]
fn BangLoc(cots: Vec<CotList>, dem_cot: Vec<Vec<(String, usize)>>, so_dong: usize, loc: Signal<(String, BoLoc)>, hien: Signal<bool>) -> Element {
    let mut hien = hien;
    let mut mo_rong = use_signal(HashSet::<String>::new);
    let mut tim_cot = use_signal(BTreeMap::<String, String>::new);
    let bl = loc().1;
    let st = use_context::<GuiState>();
    let lech = if (st.show_tro_ly)() { (st.tro_ly_rong)() } else { 0 } + if (st.show_cay)() { (st.cay_rong)() } else { 0 };
    // ghi bộ lọc mới vào tín hiệu + tệp (closure chỉ chứa Signal nên Copy, dùng được ở nhiều nút)
    let mut dat = move |b: BoLoc| {
        let id = loc.peek().0.clone();
        let _ = bo_loc::ghi(&id, &b);
        loc.set((id, b));
    };
    rsx! {
        div {
            style: "position:fixed;top:52px;right:{lech}px;bottom:30px;width:330px;background:#fff;border-left:1px solid #D9E2EC;box-shadow:-6px 0 18px rgba(0,0,0,.10);z-index:800;display:flex;flex-direction:column;",
            div { style: "display:flex;align-items:center;justify-content:space-between;padding:10px 12px;border-bottom:1px solid #E4E7EB;",
                div {
                    strong { "Bộ lọc" }
                    div { style: "font-size:11.5px;color:#7B8794;", "{so_dong} mục" }
                }
                div { style: "display:flex;gap:6px;",
                    button { class: "btn btn-sec btn-sm", disabled: bl.so_cot() == 0, onclick: move |_| dat(BoLoc::default()), "Xoá" }
                    button { class: "btn btn-sec btn-sm", onclick: move |_| hien.set(false), "×" }
                }
            }
            div { style: "overflow:auto;flex:1;padding:4px 12px 12px;",
                for (c, ds) in cots.into_iter().zip(dem_cot.into_iter()) {
                    {
                        let ten = c.ten.clone();
                        let la_nguoi = c.loai == "personOrGroup";
                        if c.loai == "dateTime" {
                            let (tu, den) = bl.ngay.get(&ten).cloned().unwrap_or_default();
                            let (t1, t2, t3) = (ten.clone(), ten.clone(), ten.clone());
                            let dang = !tu.is_empty() || !den.is_empty();
                            rsx! {
                                div { style: "padding:8px 0;border-bottom:1px solid #F0F4F8;",
                                    div { style: "display:flex;justify-content:space-between;align-items:center;",
                                        strong { style: "font-size:12.5px;", "{c.tieu_de}" }
                                        if dang {
                                            span {
                                                style: "font-size:11.5px;color:#3F46B5;cursor:pointer;",
                                                onclick: move |_| { let mut b = loc.peek().1.clone(); b.ngay.remove(&t3); dat(b); },
                                                "Bất cứ lúc nào"
                                            }
                                        } else {
                                            span { style: "font-size:11.5px;color:#7B8794;", "Bất cứ lúc nào" }
                                        }
                                    }
                                    div { style: "display:flex;gap:6px;align-items:center;margin-top:4px;font-size:12px;",
                                        span { "Từ" }
                                        input {
                                            class: "input-ui", r#type: "date", style: "padding:2px 6px;", value: "{tu}",
                                            onchange: move |e| { let mut b = loc.peek().1.clone(); let cu = b.ngay.get(&t1).cloned().unwrap_or_default(); b.ngay.insert(t1.clone(), (e.value(), cu.1)); dat(b); }
                                        }
                                        span { "đến" }
                                        input {
                                            class: "input-ui", r#type: "date", style: "padding:2px 6px;", value: "{den}",
                                            onchange: move |e| { let mut b = loc.peek().1.clone(); let cu = b.ngay.get(&t2).cloned().unwrap_or_default(); b.ngay.insert(t2.clone(), (cu.0, e.value())); dat(b); }
                                        }
                                    }
                                }
                            }
                        } else {
                            let chon = bl.chon.get(&ten).cloned().unwrap_or_default();
                            let mut opts = ds;
                            if la_nguoi {
                                opts.insert(0, (bo_loc::TOI.to_string(), 0));
                            }
                            let tong = opts.len();
                            let rong = mo_rong().contains(&ten);
                            let tu_tim = tim_cot().get(&ten).cloned().unwrap_or_default();
                            let q = bo_dau(&tu_tim);
                            let hien_ds: Vec<(String, usize)> = opts
                                .into_iter()
                                .filter(|(v, _)| q.is_empty() || bo_dau(v).contains(&q) || bo_dau(&ohta_teams_core::biet_danh::cua(v)).contains(&q))
                                .take(if rong { 300 } else { 5 })
                                .collect();
                            let (t_mo, t_tim) = (ten.clone(), ten.clone());
                            rsx! {
                                div { style: "padding:8px 0;border-bottom:1px solid #F0F4F8;",
                                    div { style: "display:flex;justify-content:space-between;align-items:center;",
                                        strong { style: "font-size:12.5px;", "{c.tieu_de}" }
                                        if !chon.is_empty() {
                                            span { style: "background:#E0E7FF;color:#3F46B5;border-radius:9px;padding:0 7px;font-size:11px;font-weight:700;", "{chon.len()}" }
                                        }
                                    }
                                    if rong && tong > 8 {
                                        input {
                                            class: "input-ui", style: "margin-top:4px;padding:3px 8px;", placeholder: "Tìm trong cột…", value: "{tu_tim}",
                                            oninput: move |e| { let mut m = tim_cot(); m.insert(t_tim.clone(), e.value()); tim_cot.set(m); }
                                        }
                                    }
                                    for (v, n) in hien_ds {
                                        {
                                            let da = chon.contains(&v);
                                            let (tc, vc) = (ten.clone(), v.clone());
                                            let nhan = if v.is_empty() { "(Trống)".to_string() } else if la_nguoi { ohta_teams_core::biet_danh::hien(&v) } else { v.clone() };
                                            let (bg, fg) = if c.loai == "choice" && !v.is_empty() { ohta_teams_core::mau_lua_chon::mau(&c.ten, &v) } else { ("transparent".to_string(), "#102A43".to_string()) };
                                            rsx! {
                                                label { class: "chk", style: "display:flex;align-items:center;gap:6px;padding:3px 0;font-size:12.5px;",
                                                    input {
                                                        r#type: "checkbox", checked: da,
                                                        onchange: move |e| {
                                                            let mut b = loc.peek().1.clone();
                                                            let ds = b.chon.entry(tc.clone()).or_default();
                                                            ds.retain(|x| x != &vc);
                                                            if e.checked() { ds.push(vc.clone()); }
                                                            if ds.is_empty() { b.chon.remove(&tc); }
                                                            dat(b);
                                                        }
                                                    }
                                                    span { style: "flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;",
                                                        span { class: "pill", style: "background:{bg};color:{fg};", title: "{v}", "{nhan}" }
                                                    }
                                                    if n > 0 {
                                                        span { style: "color:#9AA5B1;font-size:11px;", "{n}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    if tong > 5 {
                                        span {
                                            style: "font-size:11.5px;color:#3F46B5;cursor:pointer;",
                                            onclick: move |_| { let mut s = mo_rong(); if !s.remove(&t_mo) { s.insert(t_mo.clone()); } mo_rong.set(s); },
                                            if rong { "Thu gọn" } else { "Xem tất cả ({tong})" }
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

/// Một dòng của bảng: tiêu đề nhóm hạn hoặc một đơn.
enum Hang<'a> {
    Nhom { khoa: String, tieu_de: String, so: usize, dong: bool },
    Don(&'a DonTeams),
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
                                span { class: "pill pill-person", title: "{item}",
                                    span { class: "dot-sm", style: "background:{dot};" }
                                    span { "{ohta_teams_core::biet_danh::hien(&item)}" }
                                }
                            }
                        }
                    } else {
                        {
                            // màu chung với chi tiết đơn (người dùng tự chỉnh bằng nút 🎨)
                            let (bg, fg) = ohta_teams_core::mau_lua_chon::mau(&c.ten, &item);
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
