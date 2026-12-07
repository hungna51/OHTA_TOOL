use crate::gui::{GuiState, Screen};
use dioxus::prelude::*;
use ohta_teams_ai::llm_client::{
    co_key_ncc, doc_cau_hinh_ai, ghi_cau_hinh_ai, luu_key_ai, luu_key_ncc, ncc, CAC_NCC, NGUON_CLAUDE,
    NGUON_CLI_AGY, NGUON_CLI_CLAUDE,
};
use ohta_teams_ai::pipeline::AiWorkspace;
use ohta_teams_core::config;
use ohta_teams_core::parse_graph::bo_dau;
use ohta_teams_core::GraphClient;
use ohta_teams_core::lich::{self, Lich, QuyTacNgay};
use std::collections::HashSet;

#[component]
pub fn SettingsModal() -> Element {
    let mut state = use_context::<GuiState>();
    let gc = (state.gc)();
    let ma = gc.as_ref().map(|g| g.ma_teams()).unwrap_or_default();

    let mut tab = use_signal(|| 0usize);
    let mut tenant = use_signal(|| ma.tenant_id);
    let mut client = use_signal(|| ma.client_id);
    let mut thu_muc = use_signal(config::thu_muc_goc);
    let mut thu_muc_ht = use_signal(config::thu_muc_hoan_thanh);
    let mut tu_lm = use_signal(config::tu_lam_moi);
    let mut chu_ky = use_signal(config::chu_ky_lam_moi_giay);
    let mut tu_chuyen = use_signal(|| (0..config::SO_O_DS).map(config::tu_chuyen_tiep).collect::<Vec<bool>>());
    let mut tb_o = use_signal(|| (0..config::SO_O_DS).map(config::thong_bao_o).collect::<Vec<bool>>());
    let mut ten_o = use_signal(|| (0..config::SO_O_DS).map(|o| config::o_danh_sach(o).map(|x| x.1).unwrap_or_default()).collect::<Vec<String>>());
    let mut tk_o = use_signal(|| (state.o_xem)());
    let co_o: Vec<usize> = (0..config::SO_O_DS).filter(|o| config::o_danh_sach(*o).is_some()).collect();
    let mut ct_chu_ky = use_signal(|| config::doc_reg("ct_chu_ky", "2"));
    let thu_muc_teams = gc.as_ref().map(|g| g.thu_muc_teams().to_path_buf());
    let mut td_bat = use_signal(|| (0..config::SO_O_DS).map(|o| config::doc_reg(&format!("td_bat_{o}"), "0") == "1").collect::<Vec<bool>>());
    let mut td_kq = use_signal(|| (0..config::SO_O_DS).map(|o| config::doc_reg(&format!("td_kq_{o}"), "")).collect::<Vec<String>>());
    let tm_qt = thu_muc_teams.clone();
    let mut qts = use_signal(move || tm_qt.as_deref().map(lich::doc_quy_tac).unwrap_or_default());
    let mut f_o = use_signal(|| (state.o_xem)());
    let mut f_dich = use_signal(String::new);
    let mut f_nguon = use_signal(String::new);
    let mut f_so = use_signal(|| "-1".to_string());
    let mut f_lam = use_signal(|| true);
    let mut f_lai = use_signal(|| false);
    let mut td_dang = use_signal(|| false);
    let mut hien_lich = use_signal(|| false);
    let mut ct_kq = use_signal(|| (0..config::SO_O_DS).map(config::ket_qua_chuyen).collect::<Vec<String>>());
    let mut ct_dang = use_signal(|| false);
    let mut tk_ngay = use_signal(|| 3i64);
    let mut tk_kq = use_signal(|| None::<Result<(Vec<crate::gui::DongChuaChuyen>, usize), String>>);
    let mut nv_loc = use_signal(String::new);
    let mut err_msg = use_signal(String::new);

    let danh_ba_all: Vec<String> = {
        let mut s: Vec<String> = (state.danh_ba_du)().into_iter().map(|x| x.1).collect();
        s.sort();
        s.dedup();
        s
    };
    let danh_ba_chon = danh_ba_all.clone();
    let mut nv_an = use_signal(config::nhan_vien_an);
    let mut bd = use_signal(ohta_teams_core::biet_danh::tat_ca);
    let mut pt_loc = use_signal(String::new);
    let tm_pt = thu_muc_teams.clone();
    let pt_dau = use_signal(move || tm_pt.as_deref().map(ohta_teams_core::gui_don::doc_phu_trach).unwrap_or_else(|| Ok(Default::default())));
    let tm_luu_pt = thu_muc_teams.clone();
    let mut pt = use_signal(move || pt_dau.peek().clone().unwrap_or_default());
    let pt_khoa: Vec<String> = {
        let cots = crate::gui::du_lieu_o(state, 0).map(|x| x.3).unwrap_or_default();
        let mut v = ohta_teams_core::gui_don::cot_phu_trach(&cots).map(|c| c.lua_chon.clone()).unwrap_or_default();
        v.push(ohta_teams_core::gui_don::KHOA_GURO.to_string());
        v
    };
    let mut tb_win = use_signal(|| config::doc_reg("thong_bao_windows", "1") != "0");

    let ai_cfg0 = doc_cau_hinh_ai();
    let ws0 = AiWorkspace::discover(None);
    let mut ai_nguon = use_signal(|| match ai_cfg0.nguon.as_str() {
        NGUON_CLI_CLAUDE | "cli_claude" => NGUON_CLI_CLAUDE.to_string(),
        NGUON_CLI_AGY | "cli_agy" => NGUON_CLI_AGY.to_string(),
        _ => NGUON_CLAUDE.to_string(),
    });
    let mut ai_ncc = use_signal(|| ai_cfg0.ncc.clone());
    let mut ai_model = use_signal(|| ai_cfg0.model.clone());
    let mut ai_suy_nghi = use_signal(|| ai_cfg0.suy_nghi);
    let mut ai_bai_hoc_dir = use_signal(|| ai_cfg0.bai_hoc_dir.clone());
    let mut ai_dong_y = use_signal(|| ai_cfg0.dong_y);
    let mut ai_key_moi = use_signal(String::new);
    let tep_hd = crate::gui::tro_ly_pane::tep_huong_dan(state);
    let tep_hd_doc = tep_hd.clone();
    let mut ai_huong_dan = use_signal(move || tep_hd_doc.and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default());
    let mut py_check_msg = use_signal(String::new);
    let ncc_cur = ncc(&ai_ncc());
    let co_key = co_key_ncc(Some(&ws0.goc_ohta), ncc_cur.ma);
    let la_api = ai_nguon() == NGUON_CLAUDE;

    rsx! {
        div { class: "modal-backdrop",
            div { class: "modal",
                div { class: "modal-head",
                    span { "Cài đặt OHTA Teams" }
                    button { class: "btn btn-sec btn-sm", onclick: move |_| state.show_settings.set(false), "✕" }
                }
                div { class: "modal-body",
                    div { class: "tabs",
                        button { class: if (tab)() == 0 { "tab-btn active" } else { "tab-btn" }, onclick: move |_| tab.set(0), "Tài khoản & Đồng bộ" }
                        button { class: if (tab)() == 1 { "tab-btn active" } else { "tab-btn" }, onclick: move |_| tab.set(1), "Thư mục đơn" }
                        button { class: if (tab)() == 2 { "tab-btn active" } else { "tab-btn" }, onclick: move |_| tab.set(2), "Nhân viên" }
                        button { class: if (tab)() == 3 { "tab-btn active" } else { "tab-btn" }, onclick: move |_| tab.set(3), "⚡ Auto" }
                        button { class: if (tab)() == 4 { "tab-btn active" } else { "tab-btn" }, onclick: move |_| tab.set(4), "🤖 AI" }
                        button { class: if (tab)() == 5 { "tab-btn active" } else { "tab-btn" }, onclick: move |_| tab.set(5), "📋 Danh sách" }
                    }

                    if (tab)() == 0 {
                        div { class: "card", style: "display:flex;flex-direction:column;gap:8px;",
                            strong { "Microsoft 365 (06_Teams\\data\\teams.json)" }
                            label { class: "field-label", "Tenant ID" }
                            input { class: "input-ui", value: "{tenant}", oninput: move |e| tenant.set(e.value()) }
                            label { class: "field-label", "Client ID" }
                            input { class: "input-ui", value: "{client}", oninput: move |e| client.set(e.value()) }
                        }
                        div { class: "card", style: "display:flex;flex-direction:column;gap:8px;",
                            strong { "Tự động cập nhật nền" }
                            label { class: "chk",
                                input { r#type: "checkbox", checked: (tu_lm)(), onchange: move |e| tu_lm.set(e.checked()) }
                                span { "Tự động kiểm tra danh sách đơn, tệp đính kèm và chat Teams ở nền" }
                            }
                            div { style: "display:flex;align-items:center;gap:8px;",
                                span { "Chu kỳ:" }
                                select {
                                    class: "select-ui",
                                    disabled: !(tu_lm)(),
                                    value: "{chu_ky}",
                                    onchange: move |e| {
                                        if let Ok(v) = e.value().parse::<u64>() { chu_ky.set(v); }
                                    },
                                    option { value: "15", "15 giây" }
                                    option { value: "30", "30 giây (mặc định)" }
                                    option { value: "60", "60 giây" }
                                    option { value: "120", "120 giây" }
                                }
                            }
                            label { class: "chk",
                                input { r#type: "checkbox", checked: tb_win(), onchange: move |e| tb_win.set(e.checked()) }
                                span { "Hiện thông báo Windows ở góc màn hình (đơn mới, đơn giao cho bạn, đổi trạng thái / hạn, nhắc hạn)" }
                            }
                        }
                        div { class: "card", style: "display:flex;justify-content:space-between;align-items:center;",
                            span {
                                if GraphClient::da_co_dang_nhap() { "Tài khoản Teams đang đăng nhập trên máy này." } else { "Chưa đăng nhập." }
                            }
                            button {
                                class: "btn btn-sec",
                                disabled: !GraphClient::da_co_dang_nhap(),
                                onclick: move |_| {
                                    spawn(async move {
                                        if let Some(gc) = (state.gc)() { gc.dang_xuat().await; }
                                        state.toi_ten.set(String::new());
                                        state.don.set(Vec::new());
                                        state.screen.set(Screen::Login);
                                        state.show_settings.set(false);
                                        state.bao("Đã đăng xuất.", false);
                                    });
                                },
                                "Đăng xuất"
                            }
                        }
                    } else if (tab)() == 1 {
                        div { class: "card", style: "display:flex;flex-direction:column;gap:8px;",
                            strong { "Thư mục đơn" }
                            p { style: "margin:0;color:#52606D;", "Thư mục gốc chứa các thư mục đơn (dùng cho tab Teams trên CAD nhận diện bản vẽ)." }
                            div { style: "display:flex;gap:8px;",
                                input { class: "input-ui", style: "flex:1;", value: "{thu_muc}", oninput: move |e| thu_muc.set(e.value()) }
                                button {
                                    class: "btn btn-sec",
                                    onclick: move |_| {
                                        spawn(async move {
                                            if let Ok(Some(p)) = tokio::task::spawn_blocking(|| rfd::FileDialog::new().pick_folder()).await {
                                                thu_muc.set(p.display().to_string());
                                            }
                                        });
                                    },
                                    "Chọn…"
                                }
                            }
                            strong { "Thư mục đơn hoàn thành" }
                            p { style: "margin:0;color:#52606D;", "Kho đơn đã làm, dùng để đối chiếu đơn tham khảo (参考). App chỉ đọc. Nhiều thư mục cách nhau dấu ;" }
                            div { style: "display:flex;gap:8px;",
                                input { class: "input-ui", style: "flex:1;", value: "{thu_muc_ht}", oninput: move |e| thu_muc_ht.set(e.value()) }
                                button {
                                    class: "btn btn-sec",
                                    onclick: move |_| {
                                        spawn(async move {
                                            if let Ok(Some(p)) = tokio::task::spawn_blocking(|| rfd::FileDialog::new().pick_folder()).await {
                                                let cu = thu_muc_ht().trim().trim_end_matches(';').to_string();
                                                thu_muc_ht.set(if cu.is_empty() { p.display().to_string() } else { format!("{cu};{}", p.display()) });
                                            }
                                        });
                                    },
                                    "Thêm…"
                                }
                            }
                        }
                    } else if (tab)() == 2 {
                        div { class: "card", style: "display:flex;flex-direction:column;gap:8px;",
                            input { class: "input-ui", placeholder: "Lọc tên nhân viên / biệt danh…", value: "{nv_loc}", oninput: move |e| nv_loc.set(e.value()) }
                            div { style: "color:#52606D;font-size:11.5px;", "Bỏ tích = ẩn khỏi danh sách chọn. Biệt danh: tên ngắn chỉ để hiển thị trên máy này (Teams vẫn giữ tên thật)." }
                            div { style: "max-height:240px;overflow:auto;display:flex;flex-direction:column;gap:4px;",
                                for ten in danh_ba_all {
                                    if (nv_loc)().is_empty() || bo_dau(&ten).contains(&bo_dau(&(nv_loc)())) || bo_dau(bd().get(&ten).map(|x| x.as_str()).unwrap_or("")).contains(&bo_dau(&(nv_loc)())) {
                                        {
                                            let is_hien = !(nv_an)().contains(&ten);
                                            let ten_c = ten.clone();
                                            let ten_bd = ten.clone();
                                            let bd_hien = bd().get(&ten).cloned().unwrap_or_default();
                                            rsx! {
                                                div { style: "display:flex;align-items:center;gap:8px;",
                                                label { class: "chk", style: "flex:1;min-width:0;",
                                                    input {
                                                        r#type: "checkbox",
                                                        checked: is_hien,
                                                        onchange: move |e| {
                                                            let mut set = (nv_an)();
                                                            if e.checked() { set.remove(&ten_c); } else { set.insert(ten_c.clone()); }
                                                            nv_an.set(set);
                                                        }
                                                    }
                                                    span { "{ten}" }
                                                }
                                                input {
                                                    class: "input-ui",
                                                    style: "width:160px;padding:3px 8px;",
                                                    placeholder: "Biệt danh…",
                                                    value: "{bd_hien}",
                                                    oninput: move |e| {
                                                        let mut m = bd();
                                                        m.insert(ten_bd.clone(), e.value());
                                                        bd.set(m);
                                                    }
                                                }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "card", style: "display:flex;flex-direction:column;gap:8px;",
                            strong { "Người phụ trách" }
                            div { style: "color:#52606D;font-size:11.5px;", "Người được tag khi Gửi hoàn thành, theo lựa chọn cột 担当者. Dùng chung mọi máy." }
                            if let Err(e) = &*pt_dau.read() {
                                div { style: "color:#B42318;", "{e} — không lưu đè bảng này." }
                            }
                            input { class: "input-ui", placeholder: "Lọc tên để thêm…", value: "{pt_loc}", oninput: move |e| pt_loc.set(e.value()) }
                            for khoa in pt_khoa {
                                {
                                    let nhan = if khoa == ohta_teams_core::gui_don::KHOA_GURO { "Công ty GURO (cộng thêm)".to_string() } else { khoa.clone() };
                                    let co = pt().get(&khoa).cloned().unwrap_or_default();
                                    let loc = bo_dau(&pt_loc());
                                    let them: Vec<String> = danh_ba_chon.iter().filter(|t| !co.contains(t) && (loc.is_empty() || bo_dau(t).contains(&loc))).cloned().collect();
                                    let khoa_them = khoa.clone();
                                    rsx! {
                                        div { style: "display:flex;align-items:center;gap:6px;flex-wrap:wrap;",
                                            span { style: "width:170px;flex-shrink:0;", "{nhan}" }
                                            for n in co {
                                                {
                                                    let (k_bo, n_bo) = (khoa.clone(), n.clone());
                                                    rsx! {
                                                        span { class: "pill pill-person",
                                                            "{n}"
                                                            span {
                                                                style: "cursor:pointer;color:#B42318;",
                                                                title: "Bỏ",
                                                                onclick: move |_| {
                                                                    let mut m = pt();
                                                                    if let Some(v) = m.get_mut(&k_bo) {
                                                                        v.retain(|x| *x != n_bo);
                                                                    }
                                                                    pt.set(m);
                                                                },
                                                                "×"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            select {
                                                class: "input-ui",
                                                style: "width:150px;padding:3px 6px;",
                                                value: "",
                                                onchange: move |e| {
                                                    let v = e.value();
                                                    if !v.is_empty() {
                                                        let mut m = pt();
                                                        m.entry(khoa_them.clone()).or_default().push(v);
                                                        pt.set(m);
                                                    }
                                                },
                                                option { value: "", selected: true, "+ Thêm người" }
                                                for t in them {
                                                    option { value: "{t}", "{t}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else if (tab)() == 5 {
                        div { class: "card", style: "display:flex;flex-direction:column;gap:10px;",
                            strong { "Danh sách trên thanh đầu" }
                            div { style: "color:#52606D;font-size:11.5px;", "Mọi danh sách đã chọn (đơn ở các kênh, báo giá) cùng tự cập nhật, báo thông báo, và CLI / làm đơn tìm mã đơn trên tất cả. Danh sách có 見積 / BÁO GIÁ trong tên kênh hoặc tab được coi là báo giá." }
                            for o in (0..config::SO_O_DS).filter(|o| config::o_danh_sach(*o).is_some() || Some(*o) == (0..config::SO_O_DS).find(|k| config::o_danh_sach(*k).is_none())) {
                                {
                                    let ds = config::o_danh_sach(o);
                                    let nhan = match &ds { Some((t, _)) if config::la_bao_gia(t) => format!("Ô {} — Báo giá", o + 1), Some(_) => format!("Ô {} — Danh sách đơn", o + 1), None => format!("Ô {} — thêm danh sách", o + 1) };
                                    let duong = ds.as_ref().map(|(t, _)| format!("{} › {} › {}", t.nhom_ten, t.kenh_ten, t.tab_ten)).unwrap_or_else(|| "(chưa chọn)".into());
                                    let co = ds.is_some();
                                    let ten_hien = ten_o().get(o).cloned().unwrap_or_default();
                                    let bat_tb = tb_o().get(o).copied().unwrap_or(true);
                                    rsx! {
                                        div { style: "border:1px solid #E4E7EB;border-radius:8px;padding:8px 10px;display:flex;flex-direction:column;gap:6px;",
                                            div { style: "display:flex;align-items:center;gap:8px;",
                                                strong { style: "min-width:150px;", "{nhan}" }
                                                span { style: "flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;color:#52606D;font-size:12px;", title: "{duong}", "{duong}" }
                                                button {
                                                    class: "btn btn-sec btn-sm",
                                                    onclick: move |_| {
                                                        state.chon_cho_o.set(Some(o));
                                                        state.show_settings.set(false);
                                                        spawn_forever(async move { crate::gui::mo_nhom(state).await; });
                                                    },
                                                    "Chọn…"
                                                }
                                                if o > 0 && co {
                                                    button {
                                                        class: "btn btn-sec btn-sm",
                                                        title: "Bỏ danh sách ở ô này",
                                                        onclick: move |_| {
                                                            config::ghi_o_danh_sach(o, None);
                                                            if (state.o_xem)() == o {
                                                                spawn_forever(async move { crate::gui::xem_o(state, 0).await; let mut v = (state.ds_nen)(); v.retain(|x| x.o != o); state.ds_nen.set(v); });
                                                            } else {
                                                                let mut v = (state.ds_nen)(); v.retain(|x| x.o != o); state.ds_nen.set(v);
                                                            }
                                                            state.show_settings.set(false);
                                                        },
                                                        "Bỏ"
                                                    }
                                                }
                                            }
                                            if co {
                                                div { style: "display:flex;align-items:center;gap:8px;",
                                                    span { style: "min-width:150px;font-size:12.5px;", "Tên trên nút:" }
                                                    input {
                                                        class: "input-ui", style: "width:180px;padding:3px 8px;", value: "{ten_hien}",
                                                        oninput: move |e| { let mut v = ten_o(); if let Some(x) = v.get_mut(o) { *x = e.value(); } ten_o.set(v); }
                                                    }
                                                    label { class: "chk",
                                                        input { r#type: "checkbox", checked: bat_tb, onchange: move |e| { let mut v = tb_o(); if let Some(x) = v.get_mut(o) { *x = e.checked(); } tb_o.set(v); } }
                                                        span { "Thông báo" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else if (tab)() == 3 {
                        div { class: "card", style: "display:flex;flex-direction:column;gap:8px;",
                            strong { "Chuyển tiếp chat OHTA-受注 → OHTA-日本" }
                            for o in co_o.clone() {
                                {
                                    let ten = config::o_danh_sach(o).map(|x| x.1).unwrap_or_default();
                                    let bat = tu_chuyen().get(o).copied().unwrap_or(false);
                                    let kq = ct_kq().get(o).cloned().unwrap_or_default();
                                    rsx! {
                                        label { class: "chk",
                                            input { r#type: "checkbox", checked: bat, onchange: move |e| { let mut v = tu_chuyen(); if let Some(x) = v.get_mut(o) { *x = e.checked(); } tu_chuyen.set(v); } }
                                            span { "Máy này tự chuyển tiếp chat cho {ten}" }
                                        }
                                        div { style: "color:#52606D;font-size:11.5px;margin:-4px 0 0 24px;", "Lần gần nhất: {kq}" }
                                    }
                                }
                            }
                            div { style: "display:flex;align-items:center;gap:8px;",
                                span { "Chu kỳ:" }
                                select {
                                    class: "select-ui",
                                    value: "{ct_chu_ky}",
                                    onchange: move |e| ct_chu_ky.set(e.value()),
                                    option { value: "1", "1 phút" }
                                    option { value: "2", "2 phút (mặc định)" }
                                    option { value: "5", "5 phút" }
                                    option { value: "10", "10 phút" }
                                    option { value: "15", "15 phút" }
                                }
                                button {
                                    class: "btn btn-sm",
                                    disabled: ct_dang(),
                                    title: "Chuyển các tin mới ngay, không đợi chu kỳ",
                                    onclick: move |_| {
                                        ct_dang.set(true);
                                        spawn(async move {
                                            state.lan_chuyen_cuoi.set(chrono::Local::now());
                                            let mut ds: Vec<usize> = (0..config::SO_O_DS).filter(|o| tu_chuyen().get(*o).copied().unwrap_or(false) && config::o_danh_sach(*o).is_some()).collect();
                                            if ds.is_empty() {
                                                ds.push((state.o_xem)());
                                            }
                                            for o in ds {
                                                if let Err(e) = crate::gui::chay_chuyen_tiep(state, o, None).await {
                                                    config::set_ket_qua_chuyen(o, &format!("{} — {e}", chrono::Local::now().format("%d/%m %H:%M")));
                                                }
                                            }
                                            ct_kq.set((0..config::SO_O_DS).map(config::ket_qua_chuyen).collect());
                                            ct_dang.set(false);
                                        });
                                    },
                                    if ct_dang() { "Đang chuyển…" } else { "Chuyển ngay" }
                                }
                            }
                        }
                        {
                            let cot_ngay: Vec<ohta_teams_core::CotList> = crate::gui::du_lieu_o(state, f_o()).map(|x| x.3).unwrap_or_default().into_iter().filter(|c| c.loai == "dateTime").collect();
                            let tieu_de = move |o: usize, ten: &str| crate::gui::du_lieu_o(state, o).and_then(|x| x.3.into_iter().find(|c| c.ten == ten).map(|c| c.tieu_de)).unwrap_or_else(|| ten.to_string());
                            let tm_luu = thu_muc_teams.clone();
                            let tm_xoa = thu_muc_teams.clone();
                            rsx! {
                                div { class: "card", style: "display:flex;flex-direction:column;gap:8px;",
                                    div { style: "display:flex;justify-content:space-between;align-items:center;",
                                        strong { "Tự điền ngày" }
                                        button { class: "btn btn-sec btn-sm", onclick: move |_| hien_lich.set(true), "📅 Lịch làm việc" }
                                    }
                                    for o in co_o.clone() {
                                        {
                                            let ten = config::o_danh_sach(o).map(|x| x.1).unwrap_or_default();
                                            let bat = td_bat().get(o).copied().unwrap_or(false);
                                            let kq = td_kq().get(o).cloned().unwrap_or_default();
                                            rsx! {
                                                label { class: "chk",
                                                    input { r#type: "checkbox", checked: bat, onchange: move |e| { let mut v = td_bat(); if let Some(x) = v.get_mut(o) { *x = e.checked(); } td_bat.set(v); } }
                                                    span { "Máy này tự điền ngày cho {ten}" }
                                                }
                                                if !kq.is_empty() {
                                                    div { style: "color:#52606D;font-size:11.5px;margin:-4px 0 0 24px;", "Lần gần nhất: {kq}" }
                                                }
                                            }
                                        }
                                    }
                                    if qts().is_empty() {
                                        div { style: "color:#7B8794;font-size:12px;", "Chưa có quy tắc." }
                                    }
                                    for (i, q) in qts().into_iter().enumerate() {
                                        {
                                            let ds_ten = config::o_danh_sach(q.o).map(|x| x.1).unwrap_or_else(|| format!("Ô {}", q.o + 1));
                                            let dau = if q.so_ngay >= 0 { "+" } else { "−" };
                                            let mo_ta = format!(
                                                "{} = {} {dau} {} {}{}",
                                                tieu_de(q.o, &q.dich),
                                                tieu_de(q.o, &q.nguon),
                                                q.so_ngay.abs(),
                                                if q.ngay_lam { "ngày làm việc" } else { "ngày" },
                                                if q.tinh_lai { " · tính lại khi ô nguồn đổi" } else { " · chỉ điền ô trống" }
                                            );
                                            let tm = tm_xoa.clone();
                                            rsx! {
                                                div { style: "display:flex;align-items:center;gap:8px;font-size:12.5px;border:1px solid #E4E7EB;border-radius:6px;padding:5px 8px;",
                                                    span { class: "badge-ai", "{ds_ten}" }
                                                    span { style: "flex:1;", "{mo_ta}" }
                                                    button {
                                                        class: "btn btn-sec btn-sm",
                                                        onclick: move |_| {
                                                            let mut v = qts();
                                                            v.remove(i);
                                                            if let Some(t) = tm.as_deref() {
                                                                if let Err(e) = lich::ghi_quy_tac(t, &v) { err_msg.set(e); return; }
                                                            }
                                                            qts.set(v);
                                                        },
                                                        "Xoá"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    div { style: "display:flex;align-items:center;gap:6px;flex-wrap:wrap;font-size:12.5px;",
                                        if co_o.len() > 1 {
                                            select {
                                                class: "select-ui", value: "{f_o}",
                                                onchange: move |e| { if let Ok(v) = e.value().parse() { f_o.set(v); f_dich.set(String::new()); f_nguon.set(String::new()); } },
                                                for o in co_o.clone() {
                                                    option { value: "{o}", "{config::o_danh_sach(o).map(|x| x.1).unwrap_or_default()}" }
                                                }
                                            }
                                        }
                                        select {
                                            class: "select-ui", value: if f_dich().is_empty() { "*".to_string() } else { f_dich() },
                                            onchange: move |e| { let v = e.value(); f_dich.set(if v == "*" { String::new() } else { v }); },
                                            option { value: "*", "(Ô điền vào)" }
                                            for c in cot_ngay.clone() { option { value: "{c.ten}", "{c.tieu_de}" } }
                                        }
                                        span { "=" }
                                        select {
                                            class: "select-ui", value: if f_nguon().is_empty() { "*".to_string() } else { f_nguon() },
                                            onchange: move |e| { let v = e.value(); f_nguon.set(if v == "*" { String::new() } else { v }); },
                                            option { value: "*", "(Ô lấy ngày)" }
                                            for c in cot_ngay.clone() { option { value: "{c.ten}", "{c.tieu_de}" } }
                                        }
                                        input { class: "input-ui", r#type: "number", style: "width:64px;padding:3px 6px;", value: "{f_so}", oninput: move |e| f_so.set(e.value()) }
                                        label { class: "chk",
                                            input { r#type: "checkbox", checked: f_lam(), onchange: move |e| f_lam.set(e.checked()) }
                                            span { "ngày làm việc" }
                                        }
                                        label { class: "chk",
                                            input { r#type: "checkbox", checked: f_lai(), onchange: move |e| f_lai.set(e.checked()) }
                                            span { "tính lại khi ô nguồn đổi" }
                                        }
                                        button {
                                            class: "btn btn-sm",
                                            disabled: f_dich().is_empty() || f_nguon().is_empty() || f_dich() == f_nguon(),
                                            onclick: move |_| {
                                                let Ok(so) = f_so().trim().parse::<i64>() else { err_msg.set("Số ngày phải là số nguyên (vd -1)".into()); return; };
                                                let mut v = qts();
                                                v.push(QuyTacNgay { o: f_o(), dich: f_dich(), nguon: f_nguon(), so_ngay: so, ngay_lam: f_lam(), tinh_lai: f_lai() });
                                                if let Some(t) = tm_luu.as_deref() {
                                                    if let Err(e) = lich::ghi_quy_tac(t, &v) { err_msg.set(e); return; }
                                                }
                                                qts.set(v);
                                                f_dich.set(String::new());
                                                f_nguon.set(String::new());
                                            },
                                            "Thêm quy tắc"
                                        }
                                    }
                                    div { style: "display:flex;align-items:center;gap:8px;",
                                        button {
                                            class: "btn btn-sm",
                                            disabled: td_dang() || qts().is_empty(),
                                            title: "Điền ngay theo các quy tắc, không đợi chu kỳ",
                                            onclick: move |_| {
                                                td_dang.set(true);
                                                spawn(async move {
                                                    let mut ds: Vec<usize> = qts().iter().map(|q| q.o).collect();
                                                    ds.sort_unstable();
                                                    ds.dedup();
                                                    for o in ds {
                                                        match crate::gui::chay_tu_dien(state, o).await {
                                                            Ok(0) => config::ghi_reg(&format!("td_kq_{o}"), &format!("{} — không có ô nào cần điền", chrono::Local::now().format("%d/%m %H:%M"))),
                                                            Ok(_) => {}
                                                            Err(e) => config::ghi_reg(&format!("td_kq_{o}"), &format!("{} — {e}", chrono::Local::now().format("%d/%m %H:%M"))),
                                                        }
                                                    }
                                                    td_kq.set((0..config::SO_O_DS).map(|o| config::doc_reg(&format!("td_kq_{o}"), "")).collect());
                                                    td_dang.set(false);
                                                });
                                            },
                                            if td_dang() { "Đang điền…" } else { "Điền ngay" }
                                        }
                                        span { style: "color:#52606D;font-size:11.5px;", "Chỉ điền dòng chưa xong. Quy tắc và lịch dùng chung cho mọi máy (06_Teams\\data)." }
                                    }
                                }
                            }
                        }
                        if hien_lich() {
                            if let Some(tm) = thu_muc_teams.clone() {
                                BangLich { thu_muc: tm, hien: hien_lich }
                            }
                        }
                        div { class: "card", style: "display:flex;flex-direction:column;gap:8px;",
                            strong { "Thống kê tin chưa chuyển tiếp" }
                            div { style: "display:flex;align-items:center;gap:8px;flex-wrap:wrap;",
                                if co_o.len() > 1 {
                                    select {
                                        class: "select-ui",
                                        value: "{tk_o}",
                                        onchange: move |e| { if let Ok(v) = e.value().parse() { tk_o.set(v); tk_kq.set(None); } },
                                        for o in co_o.clone() {
                                            option { value: "{o}", "{config::o_danh_sach(o).map(|x| x.1).unwrap_or_default()}" }
                                        }
                                    }
                                }
                                span { "Trong:" }
                                select {
                                    class: "select-ui",
                                    value: "{tk_ngay}",
                                    onchange: move |e| { if let Ok(v) = e.value().parse() { tk_ngay.set(v); } },
                                    option { value: "1", "1 ngày qua" }
                                    option { value: "3", "3 ngày qua" }
                                    option { value: "7", "7 ngày qua" }
                                }
                                button {
                                    class: "btn btn-sec btn-sm",
                                    disabled: ct_dang(),
                                    onclick: move |_| {
                                        ct_dang.set(true);
                                        tk_kq.set(None);
                                        spawn(async move {
                                            tk_kq.set(Some(crate::gui::thong_ke_chua_chuyen(state, tk_o(), tk_ngay()).await));
                                            ct_dang.set(false);
                                        });
                                    },
                                    "Thống kê"
                                }
                                if matches!(tk_kq(), Some(Ok((ref v, _))) if !v.is_empty()) {
                                    button {
                                        class: "btn btn-sm",
                                        disabled: ct_dang(),
                                        title: "Chuyển lại mọi tin trong khoảng này; tin đã có bên OHTA-日本 sẽ được bỏ qua",
                                        onclick: move |_| {
                                            ct_dang.set(true);
                                            spawn(async move {
                                                let tu = (chrono::Local::now() - chrono::Duration::days(tk_ngay())).naive_local();
                                                let o = tk_o();
                                                if let Err(e) = crate::gui::chay_chuyen_tiep(state, o, Some(tu)).await {
                                                    config::set_ket_qua_chuyen(o, &format!("{} — {e}", chrono::Local::now().format("%d/%m %H:%M")));
                                                }
                                                ct_kq.set((0..config::SO_O_DS).map(config::ket_qua_chuyen).collect());
                                                tk_kq.set(Some(crate::gui::thong_ke_chua_chuyen(state, o, tk_ngay()).await));
                                                ct_dang.set(false);
                                            });
                                        },
                                        "Chuyển bù các tin này"
                                    }
                                }
                                if ct_dang() {
                                    span { style: "color:#52606D;font-size:11.5px;", "Đang đọc Teams…" }
                                }
                            }
                            match tk_kq() {
                                None => rsx! {},
                                Some(Err(e)) => rsx! { div { class: "banner-err", "{e}" } },
                                Some(Ok((ds, chua_gan))) => rsx! {
                                    if ds.is_empty() {
                                        div { style: "color:#027A48;font-size:12.5px;", "✓ Không có tin nào bị sót trong khoảng này." }
                                    } else {
                                        div { style: "font-size:12.5px;", "{ds.iter().map(|x| x.so_tin).sum::<usize>()} tin chưa chuyển ở {ds.len()} đơn:" }
                                        div { style: "max-height:220px;overflow:auto;border:1px solid #E4E7EB;border-radius:6px;",
                                            for x in ds {
                                                {
                                                    let id = x.don_id.clone();
                                                    let cuoi = x.tin_cuoi.map(|l| l.format("%d/%m %H:%M").to_string()).unwrap_or_default();
                                                    rsx! {
                                                        div {
                                                            style: "display:flex;gap:8px;padding:5px 8px;border-bottom:1px solid #F0F4F8;cursor:pointer;font-size:12.5px;",
                                                            title: "Mở đơn",
                                                            onclick: move |_| {
                                                                state.show_settings.set(false);
                                                                let (o, id) = (tk_o(), id.clone());
                                                                spawn_forever(async move { crate::gui::mo_don_o(state, o, id).await; });
                                                            },
                                                            span { style: "flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;", "{x.title}" }
                                                            strong { "{x.so_tin} tin" }
                                                            span { style: "color:#7B8794;", "{cuoi}" }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    if chua_gan > 0 {
                                        div { style: "color:#B54708;font-size:11.5px;", "Còn {chua_gan} tin ở chuỗi chưa gắn với đơn nào — app không biết chuyển vào đơn nào nên không tự chuyển." }
                                    }
                                },
                            }
                        }
                    } else {
                        div { class: "card", style: "display:flex;flex-direction:column;gap:8px;",
                            strong { "Cấu hình Phòng AI (Đọc, Kiểm tra, Triển khai & Vẽ DXF)" }
                            div { style: "display:flex;gap:8px;align-items:center;",
                                label { style: "min-width:95px;", "Chế độ:" }
                                select {
                                    class: "select-ui",
                                    style: "flex:1;",
                                    value: "{ai_nguon}",
                                    onchange: move |e| ai_nguon.set(e.value()),
                                    option { value: "{NGUON_CLAUDE}", "API — dán API key của hãng AI" }
                                    option { value: "{NGUON_CLI_CLAUDE}", "Claude Code (lệnh claude trên máy)" }
                                    option { value: "{NGUON_CLI_AGY}", "Antigravity CLI (lệnh agy trên máy)" }
                                }
                            }
                            if la_api {
                                div { style: "display:flex;gap:8px;align-items:center;",
                                    label { style: "min-width:95px;", "Nhà cung cấp:" }
                                    select {
                                        class: "select-ui",
                                        style: "flex:1;",
                                        value: "{ai_ncc}",
                                        onchange: move |e| {
                                            let ma = e.value();
                                            ai_model.set(ncc(&ma).goi_y[0].to_string());
                                            ai_key_moi.set(String::new());
                                            ai_ncc.set(ma);
                                        },
                                        for n in CAC_NCC {
                                            option { value: "{n.ma}", "{n.ten}" }
                                        }
                                    }
                                }
                                div { style: "display:flex;gap:8px;align-items:center;",
                                    label { style: "min-width:95px;", "Model:" }
                                    input { class: "input-ui", style: "flex:1;", list: "ds_model_ai", value: "{ai_model}", oninput: move |e| ai_model.set(e.value()) }
                                    datalist { id: "ds_model_ai",
                                        for m in ncc_cur.goi_y {
                                            option { value: "{m}" }
                                        }
                                    }
                                }
                                div { style: "display:flex;gap:8px;align-items:center;",
                                    label { style: "min-width:95px;", "API Key:" }
                                    input {
                                        class: "input-ui",
                                        style: "flex:1;",
                                        r#type: "password",
                                        placeholder: if co_key { format!("(Đã có key {} — dán key mới nếu muốn đổi)", ncc_cur.ten) } else { format!("Dán API key {}", ncc_cur.ten) },
                                        value: "{ai_key_moi}",
                                        oninput: move |e| ai_key_moi.set(e.value()),
                                    }
                                }
                                if ncc_cur.ma != "claude" {
                                    div { style: "color:#52606D;font-size:11.5px;", "Hãng ngoài Claude: không đọc được tệp PDF gửi kèm (chỉ chữ và ảnh); DeepSeek không đọc ảnh." }
                                }
                            } else {
                                div { style: "color:#52606D;font-size:11.5px;",
                                    if ai_nguon() == NGUON_CLI_CLAUDE { "Dùng lệnh claude đã cài và đăng nhập sẵn trên máy (không cần API key)." } else { "Dùng lệnh agy (Antigravity) đã cài và đăng nhập sẵn trên máy (không cần API key)." }
                                }
                            }
                            div { style: "display:flex;gap:8px;align-items:center;",
                                label { style: "min-width:95px;", "Thư mục bài học:" }
                                input { class: "input-ui", style: "flex:1;", placeholder: "Mặc định 05_AI\\data\\bai_hoc", value: "{ai_bai_hoc_dir}", oninput: move |e| ai_bai_hoc_dir.set(e.value()) }
                            }
                            div { style: "display:flex;flex-direction:column;gap:4px;",
                                label { "Hướng dẫn thêm cho 💬 Trợ lý (dùng chung mọi máy):" }
                                textarea {
                                    class: "input-ui",
                                    style: "min-height:70px;resize:vertical;font-size:12.5px;",
                                    placeholder: "Vd: Khi phân đơn thì chia đều theo số đơn Đang triển khai của mỗi người; không giao cho Administrator.",
                                    value: "{ai_huong_dan}",
                                    oninput: move |e| ai_huong_dan.set(e.value()),
                                }
                            }
                            label { class: "chk",
                                input { r#type: "checkbox", checked: (ai_suy_nghi)(), onchange: move |e| ai_suy_nghi.set(e.checked()) }
                                span { "Hiện luồng suy nghĩ AI trực tiếp (Streaming Thinking)" }
                            }
                            label { class: "chk",
                                input { r#type: "checkbox", checked: (ai_dong_y)(), onchange: move |e| ai_dong_y.set(e.checked()) }
                                span { "Đã xác nhận đồng ý gửi bản vẽ qua AI" }
                            }
                            div { style: "display:flex;gap:8px;align-items:center;",
                                button {
                                    class: "btn btn-sec btn-sm",
                                    onclick: move |_| {
                                        let ws_l = AiWorkspace::discover(None);
                                        match ws_l.kiem_python() {
                                            Ok((py, ok)) => py_check_msg.set(format!("Python: {py} | ezdxf={ok}")),
                                            Err(e) => py_check_msg.set(e),
                                        }
                                    },
                                    "Kiểm tra Python / ezdxf"
                                }
                                if !(py_check_msg)().is_empty() {
                                    span { style: "font-size:11.5px;color:#3F46B5;", "{py_check_msg}" }
                                }
                            }
                        }
                    }

                    if !(err_msg)().is_empty() {
                        div { class: "banner-err", "{err_msg}" }
                    }
                }
                div { class: "modal-foot",
                    button { class: "btn btn-sec", onclick: move |_| state.show_settings.set(false), "Huỷ" }
                    button {
                        class: "btn",
                        onclick: move |_| {
                            let tm = (thu_muc)().trim().trim_matches('"').to_string();
                            if !tm.is_empty() && !std::path::Path::new(&tm).is_dir() {
                                err_msg.set(format!("Thư mục đơn không tồn tại: {tm}"));
                                return;
                            }
                            if let Some(ref g) = (state.gc)() {
                                if let Err(e) = config::ghi_ma_vao_thu_muc(g.thu_muc_teams(), &(tenant)(), &(client)()) {
                                    err_msg.set(format!("Không ghi được teams.json: {e}"));
                                    return;
                                }
                            }
                            config::set_thu_muc_goc(&tm);
                            config::set_thu_muc_hoan_thanh(thu_muc_ht().trim());
                            config::set_tu_lam_moi((tu_lm)());
                            config::set_chu_ky_lam_moi_giay((chu_ky)());
                            for o in 0..config::SO_O_DS {
                                config::ghi_reg(&format!("td_bat_{o}"), if td_bat().get(o).copied().unwrap_or(false) { "1" } else { "0" });
                                config::set_tu_chuyen_tiep(o, tu_chuyen().get(o).copied().unwrap_or(false));
                                config::set_thong_bao_o(o, tb_o().get(o).copied().unwrap_or(true));
                                if config::o_danh_sach(o).is_some() {
                                    config::ghi_ten_o(o, &ten_o().get(o).cloned().unwrap_or_default());
                                }
                            }
                            config::ghi_reg("ct_chu_ky", &ct_chu_ky());
                            let an_set: HashSet<String> = (nv_an)();
                            config::set_nhan_vien_an(&an_set);
                            config::ghi_reg("thong_bao_windows", if tb_win() { "1" } else { "0" });
                            if let (Some(tm_teams), true) = (tm_luu_pt.as_deref(), pt_dau.peek().as_ref().is_ok_and(|cu| *cu != pt())) {
                                if let Err(e) = ohta_teams_core::gui_don::ghi_phu_trach(tm_teams, &pt()) {
                                    err_msg.set(format!("Không lưu được bảng Người phụ trách: {e}"));
                                    return;
                                }
                            }
                            if let Err(e) = ohta_teams_core::biet_danh::ghi(&bd()) {
                                err_msg.set(format!("Không lưu được biệt danh: {e}"));
                                return;
                            }
                            let mut ai_cfg = doc_cau_hinh_ai();
                            ai_cfg.nguon = (ai_nguon)();
                            ai_cfg.model = (ai_model)().trim().to_string();
                            ai_cfg.ncc = ai_ncc();
                            ai_cfg.suy_nghi = (ai_suy_nghi)();
                            ai_cfg.bai_hoc_dir = (ai_bai_hoc_dir)().trim().to_string();
                            ai_cfg.dong_y = (ai_dong_y)();
                            let _ = ghi_cau_hinh_ai(&ai_cfg);
                            if let Some(f) = tep_hd.as_ref() {
                                let cu = std::fs::read_to_string(f).unwrap_or_default();
                                if cu != ai_huong_dan() {
                                    if let Err(e) = std::fs::write(f, ai_huong_dan()) {
                                        err_msg.set(format!("Không lưu được hướng dẫn trợ lý: {e}"));
                                        return;
                                    }
                                }
                            }
                            let ws_save = AiWorkspace::discover(None);
                            let key = ai_key_moi();
                            if !key.trim().is_empty() {
                                if ai_ncc() == "claude" {
                                    if let Err(e) = luu_key_ai(&ws_save.goc_ohta, &key) {
                                        err_msg.set(format!("Không lưu được API key: {e}"));
                                        return;
                                    }
                                } else {
                                    luu_key_ncc(&ai_ncc(), &key);
                                }
                            }
                            state.tu_lam_moi.set((tu_lm)());
                            state.chu_ky_giay.set((chu_ky)());
                            state.thu_muc_goc_label.set(tm);
                            state.gop_danh_ba();
                            let _ = state.ghi_dang_lam(&(state.don)());
                            state.show_settings.set(false);
                            state.bao("Đã lưu cài đặt.", false);
                        },
                        "Lưu"
                    }
                }
            }
        }
    }
}

#[component]
fn BangLich(thu_muc: std::path::PathBuf, hien: Signal<bool>) -> Element {
    use chrono::{Datelike, Duration, NaiveDate};
    let mut hien = hien;
    let tm = thu_muc.clone();
    let mut l = use_signal(move || lich::doc_lich(&tm));
    let mut thang = use_signal(|| {
        let h = chrono::Local::now().date_naive();
        NaiveDate::from_ymd_opt(h.year(), h.month(), 1).unwrap()
    });
    let mut loi = use_signal(String::new);
    let tm_ghi = use_signal(|| thu_muc.clone());
    let mut ghi = move |moi: Lich| {
        match lich::ghi_lich(&tm_ghi.peek(), &moi) {
            Ok(_) => loi.set(String::new()),
            Err(e) => loi.set(format!("Không ghi được lịch: {e}")),
        }
        l.set(moi);
    };
    let dau = thang();
    let sau = if dau.month() == 12 { NaiveDate::from_ymd_opt(dau.year() + 1, 1, 1) } else { NaiveDate::from_ymd_opt(dau.year(), dau.month() + 1, 1) }.unwrap();
    let truoc = if dau.month() == 1 { NaiveDate::from_ymd_opt(dau.year() - 1, 12, 1) } else { NaiveDate::from_ymd_opt(dau.year(), dau.month() - 1, 1) }.unwrap();
    let le = dau.weekday().num_days_from_monday() as usize;
    let so_ngay = (sau - dau).num_days() as usize;
    let hom_nay = chrono::Local::now().date_naive();
    let ln = l();
    let thu = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];
    rsx! {
        div { class: "modal-backdrop", style: "z-index:1000;",
            div { class: "modal", style: "max-width:460px;",
                div { class: "modal-head",
                    span { "📅 Lịch làm việc (dùng chung mọi máy)" }
                    button { class: "btn btn-sec btn-sm", onclick: move |_| hien.set(false), "×" }
                }
                div { class: "modal-body", style: "display:flex;flex-direction:column;gap:8px;",
                    div { style: "display:flex;gap:6px;align-items:center;flex-wrap:wrap;font-size:12.5px;",
                        span { "Nghỉ cố định:" }
                        for (i, t) in thu.iter().enumerate() {
                            label { class: "chk",
                                input {
                                    r#type: "checkbox", checked: ln.nghi_tuan.contains(&(i as u32)),
                                    onchange: move |e| {
                                        let mut m = l();
                                        m.nghi_tuan.retain(|x| *x != i as u32);
                                        if e.checked() { m.nghi_tuan.push(i as u32); m.nghi_tuan.sort_unstable(); }
                                        ghi(m);
                                    }
                                }
                                span { "{t}" }
                            }
                        }
                    }
                    div { style: "display:flex;gap:6px;align-items:center;flex-wrap:wrap;font-size:12.5px;",
                        span { "Thứ Bảy vẫn đi làm (trong tháng):" }
                        for k in 1..=5u32 {
                            label { class: "chk",
                                input {
                                    r#type: "checkbox", checked: ln.t7_lam.contains(&k),
                                    onchange: move |e| {
                                        let mut m = l();
                                        m.t7_lam.retain(|x| *x != k);
                                        if e.checked() { m.t7_lam.push(k); m.t7_lam.sort_unstable(); }
                                        ghi(m);
                                    }
                                }
                                span { "thứ {k}" }
                            }
                        }
                    }
                    div { style: "display:flex;justify-content:space-between;align-items:center;",
                        button { class: "btn btn-sec btn-sm", onclick: move |_| thang.set(truoc), "‹" }
                        strong { "Tháng {dau.month()}/{dau.year()}" }
                        button { class: "btn btn-sec btn-sm", onclick: move |_| thang.set(sau), "›" }
                    }
                    div { style: "display:grid;grid-template-columns:repeat(7,1fr);gap:4px;",
                        for t in thu.iter() {
                            div { style: "text-align:center;font-size:11.5px;color:#7B8794;font-weight:600;", "{t}" }
                        }
                        for _ in 0..le {
                            div {}
                        }
                        for k in 0..so_ngay {
                            {
                                let d = dau + Duration::days(k as i64);
                                let lam = ln.lam(d);
                                let rieng = ln.rieng.contains_key(&d.format("%Y-%m-%d").to_string());
                                let nen = if lam { "#FFFFFF" } else { "#FEE2E2" };
                                let chu = if lam { "#102A43" } else { "#B42318" };
                                let vien = if rieng { "2px dashed #3F46B5" } else if d == hom_nay { "2px solid #3F46B5" } else { "1px solid #E4E7EB" };
                                rsx! {
                                    div {
                                        style: "background:{nen};color:{chu};border:{vien};border-radius:6px;padding:6px 0;text-align:center;cursor:pointer;font-size:12.5px;user-select:none;",
                                        title: if lam { "Ngày làm — bấm để thành ngày nghỉ" } else { "Ngày nghỉ — bấm để thành ngày làm" },
                                        onclick: move |_| { let mut m = l(); m.dao(d); ghi(m); },
                                        "{d.day()}"
                                    }
                                }
                            }
                        }
                    }
                    div { style: "font-size:11.5px;color:#52606D;", "Trắng = làm · Đỏ = nghỉ · Viền xanh nét đứt = ngày đặt riêng (khác quy tắc tuần)." }
                    if !loi().is_empty() {
                        div { class: "banner-err", "{loi}" }
                    }
                }
            }
        }
    }
}
