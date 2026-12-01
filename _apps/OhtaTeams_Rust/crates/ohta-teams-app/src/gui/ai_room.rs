use crate::gui::{anh_data_uri, mo_ngoai, GuiState};
use crate::icons::{self, KoboyoIcon};
use dioxus::prelude::*;
use ohta_teams_ai::intake::{ten_an_toan, LOAI_DON_TAT_CA, LOAI_TEP_BAN_VE};
use ohta_teams_ai::lessons::DeXuatBaiHoc;
use ohta_teams_ai::pipeline::{
    doc_chi_tiet_don, doc_kiem_tra_don, doc_tiep_nhan_don, doc_trien_khai_don,
    cap_nhat_chu_y, luu_chi_tiet_don, luu_tiep_nhan_don, luu_trien_khai_don, tao_moi_truong_ai, AiWorkspace,
};
use ohta_teams_ai::qc_rules::{ten_tam, TT_BO_QUA, TT_CHUA_XONG, TT_XONG};
use ohta_teams_ai::queue::PhongAi;
use ohta_teams_ai::unfold::KetQuaTrienKhai;
use ohta_teams_core::config;
use ohta_teams_core::DonTeams;
use std::path::PathBuf;

#[component]
pub fn AiRoomModal(don_id: String, title: String) -> Element {
    let mut state = use_context::<GuiState>();
    rsx! {
        div { class: "modal-backdrop",
            div { class: "modal modal-xl",
                div { class: "modal-head",
                    div { style: "display:flex;align-items:center;gap:8px;",
                        KoboyoIcon { d: icons::ROBOT, size: 16, color: "#3F46B5" }
                        span { "Phòng AI — {title}" }
                    }
                    button {
                        class: "btn btn-sec btn-sm",
                        onclick: move |_| state.ai_order_modal.set(None),
                        "✕"
                    }
                }
                div { class: "modal-body",
                    AiRoomPane { don_id: don_id, title: title }
                }
            }
        }
    }
}

#[component]
pub fn AiRoomPane(don_id: String, title: String, #[props(default)] phong: Option<usize>) -> Element {
    let state = use_context::<GuiState>();
    let goc_tm = config::thu_muc_goc();
    let folder = if !goc_tm.trim().is_empty() {
        PathBuf::from(goc_tm.trim()).join(&title)
    } else {
        PathBuf::from(&title)
    };
    let ws = AiWorkspace::discover(None);

    let mut room = use_signal(move || phong.unwrap_or(1));
    // Phòng AI ba cột chọn bước bằng tab của nó
    use_effect(use_reactive!(|phong| if let Some(p) = phong { room.set(p) }));
    let mut tick = use_signal(|| 0u64);
    let mut working = use_signal(|| false);
    let mut banner = use_signal(String::new);
    let mut err = use_signal(String::new);

    let mut cty_search = use_signal(String::new);
    let mut loai_don_sel = use_signal(|| "moi".to_string());
    let mut refine_bango = use_signal(String::new);
    let mut refine_prompt = use_signal(String::new);
    let mut preview_png = use_signal(|| None::<PathBuf>);
    let mut lessons_draft = use_signal(Vec::<DeXuatBaiHoc>::new);

    let folder_load = folder.clone();
    let tn_opt = doc_tiep_nhan_don(&folder_load);
    let ct_opt = doc_chi_tiet_don(&folder_load);
    let kt_opt = doc_kiem_tra_don(&folder_load);
    let tk_opt = doc_trien_khai_don(&folder_load);
    let _ = tick();

    if let Some(ref tn) = tn_opt {
        if (cty_search)().is_empty() && !tn.cong_ty.is_empty() {
            cty_search.set(tn.cong_ty.clone());
        }
        if (loai_don_sel)() == "moi" && tn.loai_don != "moi" {
            loai_don_sel.set(tn.loai_don.clone());
        }
    }

    let cty_suggestions = ws.goi_y_cong_ty(&(cty_search)());
    let queue_snap = (state.ai_queue)().snapshot();
    let don_obj = (state.don)().into_iter().find(|d| d.id == don_id).unwrap_or(DonTeams {
        id: don_id.clone(),
        title: title.clone(),
        ..Default::default()
    });

    let folder_btn = folder.clone();
    let folder_tk = folder.clone();
    let folder_p1 = folder.clone();
    let folder_p1_pdf = folder.clone();
    let folder_p2 = folder.clone();
    let folder_p2_rule = folder.clone();
    let folder_p2_ai = folder.clone();
    let folder_p2_ans = folder.clone();
    let folder_p3_tk = folder.clone();
    let folder_p3_draw = folder.clone();
    let folder_p3_ref = folder.clone();
    let folder_p3_undo = folder.clone();
    let folder_p3_zip = folder.clone();

    let don_p1 = don_obj.clone();
    let (don_p2, don_p2_ai, don_p2_ans) = (don_obj.clone(), don_obj.clone(), don_obj.clone());
    let chu_y = ohta_teams_ai::intake::cot_chu_y(&don_obj.tat_ca);
    let title_p2 = title.clone();
    let title_p2_ai = title.clone();
    let title_p2_ans = title.clone();
    let title_p3 = title.clone();
    let title_p3_draw = title.clone();
    let title_p3_zip = title.clone();

    let bv_dir = folder.join("ai").join("ban_ve");
    let png_list: Vec<PathBuf> = if bv_dir.is_dir() {
        let mut out: Vec<PathBuf> = std::fs::read_dir(&bv_dir)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case("png"))
                    .unwrap_or(false)
            })
            .collect();
        out.sort();
        out
    } else {
        Vec::new()
    };
    if (preview_png)().is_none() && !png_list.is_empty() {
        preview_png.set(png_list.first().cloned());
    }
    if (refine_bango)().is_empty() {
        if let Some(p) = png_list.first() {
            if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                refine_bango.set(stem.to_string());
            }
        }
    }

    let play_color: &'static str = "#FFFFFF";
    let dir_color: &'static str = "#102A43";

    rsx! {
        div { style: "display:flex;flex-direction:column;gap:10px;",
            div { class: "room-tabs",
                if phong.is_none() {
                    button {
                        class: if (room)() == 1 { "tab-btn active" } else { "tab-btn" },
                        onclick: move |_| room.set(1),
                        "1. Tiếp nhận"
                    }
                    button {
                        class: if (room)() == 2 { "tab-btn active" } else { "tab-btn" },
                        onclick: move |_| room.set(2),
                        "2. Đọc & Kiểm tra QC"
                    }
                    button {
                        class: if (room)() == 3 { "tab-btn active" } else { "tab-btn" },
                        onclick: move |_| room.set(3),
                        "3. Triển khai & Bản vẽ"
                    }
                }
                div { style: "flex:1;" }
                span { class: "badge-ai", "{folder.display()}" }
                button {
                    class: "btn btn-sec btn-sm",
                    onclick: move |_| {
                        let _ = tao_moi_truong_ai(&folder_btn);
                        mo_ngoai(&folder_btn.join("ai").display().to_string());
                        tick.set(tick().wrapping_add(1));
                    },
                    KoboyoIcon { d: icons::FOLDER, size: 13, color: dir_color }
                    span { "Mở thư mục ai/" }
                }
            }

            if !chu_y.is_empty() {
                div { class: "banner-err", style: "white-space:pre-wrap;", "⚠ 注意 (Chú ý): {chu_y}" }
            }
            if !ohta_teams_ai::tham_khao::ma_tham_khao(&chu_y).is_empty() {
                DonThamKhao { tm: folder_tk, chu_y: chu_y.clone(), lan: tick() , on_doi: move |_| tick.set(tick().wrapping_add(1)) }
            }
            if !(banner)().is_empty() {
                div { class: "banner-ok", "{banner}" }
            }
            if !(err)().is_empty() {
                div { class: "banner-err", "{err}" }
            }

            if (room)() == 1 {
                div { class: "card", style: "display:flex;flex-direction:column;gap:8px;",
                    div { style: "display:flex;gap:8px;align-items:center;flex-wrap:wrap;",
                        button {
                            class: "btn btn-sm",
                            disabled: (working)(),
                            onclick: move |_| {
                                let d = don_p1.clone();
                                let f = folder_p1.clone();
                                working.set(true);
                                err.set(String::new());
                                spawn(async move {
                                    let q = (state.ai_queue)();
                                    let job = q.tao_viec(&d.id, &d.title, f.clone(), PhongAi::Phong1TiepNhan, "Tiếp nhận tệp");
                                    q.danh_dau_dang_chay(job.clone());
                                    let ws_local = AiWorkspace::discover(None);
                                    let gc = (state.gc)();
                                    let tab_cfg = (state.tab_cfg)();
                                    let tep = if let (Some(ref g), Some(ref cfg)) = (&gc, &tab_cfg) {
                                        g.tep_cua_don(&cfg.list_url, &cfg.list_id, &d.id).await.unwrap_or_default()
                                    } else {
                                        Vec::new()
                                    };
                                    let list_url = tab_cfg.map(|t| t.list_url).unwrap_or_default();
                                    match ws_local.tiep_nhan_don(&d, &f, &tep, gc.as_ref(), &list_url, Some(&q)).await {
                                        Ok(tn) => {
                                            let moi = ohta_teams_ai::pricing::canh_bao_cong_ty_moi(&ws_local.dong_cong_ty(), &ohta_teams_ai::intake::cot_cong_ty_cap1(&d.tat_ca));
                                            let moi = moi.map(|c| format!(" — ⚠ {c}")).unwrap_or_default();
                                            banner.set(format!("Đã tiếp nhận {} tệp ({}){moi}", tn.tep.len(), tn.cong_ty));
                                            q.ket_thuc_viec(job, None);
                                        }
                                        Err(e) => {
                                            err.set(e.clone());
                                            q.ket_thuc_viec(job, Some(e));
                                        }
                                    }
                                    working.set(false);
                                    tick.set(tick().wrapping_add(1));
                                });
                            },
                            KoboyoIcon { d: icons::PLAY, size: 12, color: play_color }
                            span { "Tải tệp & Tiếp nhận" }
                        }
                        button {
                            class: "btn btn-sec btn-sm",
                            disabled: (working)(),
                            onclick: move |_| {
                                let f = folder_p1_pdf.clone();
                                let tn = doc_tiep_nhan_don(&f).unwrap_or_default();
                                let pdfs: Vec<PathBuf> = tn.tep.iter()
                                    .filter(|t| t.ten.to_ascii_lowercase().ends_with(".pdf"))
                                    .map(|t| f.join("ai").join("goc").join(ten_an_toan(&t.ten)))
                                    .filter(|p| p.is_file())
                                    .collect();
                                if pdfs.is_empty() {
                                    err.set("Chưa có tệp PDF trong ai/goc để gộp.".into());
                                    return;
                                }
                                let ws_local = AiWorkspace::discover(None);
                                match ws_local.gop_bango(&f, &pdfs) {
                                    Ok(out) => banner.set(format!("Đã gộp {}", out.display())),
                                    Err(e) => err.set(e),
                                }
                                tick.set(tick().wrapping_add(1));
                            },
                            "Gộp 番号.PDF"
                        }
                        label { style: "font-size:12px;", "Loại đơn:" }
                        select {
                            class: "select-ui",
                            value: "{loai_don_sel}",
                            onchange: move |e| {
                                let v = e.value();
                                loai_don_sel.set(v.clone());
                                if let Some(mut tn) = doc_tiep_nhan_don(&folder) {
                                    tn.loai_don = v;
                                    let _ = luu_tiep_nhan_don(&folder, &tn);
                                    tick.set(tick().wrapping_add(1));
                                }
                            },
                            for l in LOAI_DON_TAT_CA {
                                option { value: "{l}", "{l}" }
                            }
                        }
                        label { style: "font-size:12px;", "Công ty:" }
                        input {
                            class: "input-ui",
                            style: "min-width:200px;",
                            placeholder: "Gõ tên công ty...",
                            value: "{cty_search}",
                            oninput: move |e| cty_search.set(e.value()),
                        }
                        select {
                            class: "select-ui",
                            onchange: move |e| {
                                let v = e.value();
                                if v == "*" {
                                    return;
                                }
                                cty_search.set(v.clone());
                                let p_cty = folder_load.clone();
                                if let Some(mut tn) = doc_tiep_nhan_don(&p_cty) {
                                    tn.cong_ty = v;
                                    let _ = luu_tiep_nhan_don(&p_cty, &tn);
                                }
                            },
                            option { value: "*", "(Chọn gợi ý công ty)" }
                            for m in cty_suggestions.iter().take(25) {
                                option { value: "{m.ten}", "{m.nhan_tam_don()}" }
                            }
                        }
                    }

                    if let Some(tn) = tn_opt.as_ref() {
                        div { style: "max-height:360px;overflow:auto;",
                            table { class: "mini-tbl",
                                thead {
                                    tr {
                                        th { "Tên tệp" }
                                        th { "Nguồn" }
                                        th { "Phân loại" }
                                        th { "SHA-256 (rút gọn)" }
                                    }
                                }
                                tbody {
                                    for t in &tn.tep {
                                        {
                                            let badge = if t.loai == LOAI_TEP_BAN_VE { "#EEF2FF" } else { "#F8FAFC" };
                                            let hash_short: String = t.ma_bam.chars().take(12).collect();
                                            rsx! {
                                                tr {
                                                    td { "{t.ten}" }
                                                    td { "{t.nguon}" }
                                                    td { style: "background:{badge};", "{t.loai}" }
                                                    td { style: "font-family:monospace;", "{hash_short}" }
                                                }
                                            }
                                        }
                                    }
                                    if tn.tep.is_empty() {
                                        tr { td { colspan: "4", style: "color:#52606D;", "Chưa có tệp nào trong ai/goc." } }
                                    }
                                }
                            }
                        }
                    } else {
                        p { style: "color:#52606D;margin:6px 0;", "Bấm \"Tải tệp & Tiếp nhận\" để khởi tạo ai/goc và tiep_nhan.json." }
                    }
                }
            } else if (room)() == 2 {
                div { style: "display:flex;flex-direction:column;gap:8px;",
                    div { class: "card", style: "display:flex;gap:8px;flex-wrap:wrap;align-items:center;",
                        button {
                            class: "btn btn-sm",
                            disabled: (working)(),
                            onclick: move |_| {
                                let f = folder_p2.clone();
                                let _ = cap_nhat_chu_y(&f, &don_p2);
                                let t_name = title_p2.clone();
                                let cty = (cty_search)();
                                working.set(true);
                                err.set(String::new());
                                spawn(async move {
                                    let q = (state.ai_queue)();
                                    let job = q.tao_viec(&t_name, &t_name, f.clone(), PhongAi::Phong2KiemTra, "Đọc bản vẽ");
                                    q.danh_dau_dang_chay(job.clone());
                                    let ws_local = AiWorkspace::discover(None);
                                    match ws_local.doc_ban_ve(&f, &t_name, &cty, Some(&q)).await {
                                        Ok(ct) => {
                                            banner.set(format!("Đọc xong {} tấm, {} nghi vấn.", ct.tam.len(), ct.nghi_van.len()));
                                            q.ket_thuc_viec(job, None);
                                        }
                                        Err(e) => {
                                            err.set(e.clone());
                                            q.ket_thuc_viec(job, Some(e));
                                        }
                                    }
                                    working.set(false);
                                    tick.set(tick().wrapping_add(1));
                                });
                            },
                            KoboyoIcon { d: icons::PLAY, size: 12, color: play_color }
                            span { "Đọc bản vẽ (AI)" }
                        }
                        button {
                            class: "btn btn-sec btn-sm",
                            disabled: (working)(),
                            onclick: move |_| {
                                let f = folder_p2_rule.clone();
                                let Some(mut ct) = doc_chi_tiet_don(&f) else {
                                    err.set("Chưa có chi_tiet.json".into());
                                    return;
                                };
                                let vd = AiWorkspace::discover(None).kiem_luat(&f, &mut ct);
                                let _ = luu_chi_tiet_don(&f, &ct);
                                banner.set(format!("Kiểm luật: {} nghi vấn.", vd.len()));
                                tick.set(tick().wrapping_add(1));
                            },
                            "Kiểm luật"
                        }
                        button {
                            class: "btn btn-sec btn-sm",
                            disabled: (working)(),
                            onclick: move |_| {
                                let f = folder_p2_ai.clone();
                                let _ = cap_nhat_chu_y(&f, &don_p2_ai);
                                let t_name = title_p2_ai.clone();
                                let cty = (cty_search)();
                                working.set(true);
                                spawn(async move {
                                    let q = (state.ai_queue)();
                                    match AiWorkspace::discover(None).kiem_lai_ai(&f, &t_name, &cty, Some(&q)).await {
                                        Ok(kt) => banner.set(format!("Kiểm lại AI: {} nghi vấn.", kt.van_de.len())),
                                        Err(e) => err.set(e),
                                    }
                                    working.set(false);
                                    tick.set(tick().wrapping_add(1));
                                });
                            },
                            "Kiểm lại AI"
                        }
                        button {
                            class: "btn btn-sec btn-sm",
                            disabled: (working)(),
                            onclick: move |_| {
                                let f = folder_p2_ans.clone();
                                let _ = cap_nhat_chu_y(&f, &don_p2_ans);
                                let t_name = title_p2_ans.clone();
                                let cty = (cty_search)();
                                working.set(true);
                                spawn(async move {
                                    let q = (state.ai_queue)();
                                    let truoc = doc_chi_tiet_don(&f).unwrap_or_default();
                                    match AiWorkspace::discover(None).cap_nhat_theo_tra_loi(&f, &t_name, &cty, Some(&q)).await {
                                        Ok(sau) => {
                                            banner.set(format!("Đã cập nhật {} tấm từ trả lời.", sau.tam.len()));
                                            if let Ok(ds_bh) = AiWorkspace::discover(None).rut_bai_hoc(&f, &t_name, &cty, &truoc, &sau, Some(&q)).await {
                                                lessons_draft.set(ds_bh);
                                            }
                                        }
                                        Err(e) => err.set(e),
                                    }
                                    working.set(false);
                                    tick.set(tick().wrapping_add(1));
                                });
                            },
                            "Cập nhật từ trả lời + Rút bài học"
                        }
                    }

                    if let Some(ct) = ct_opt.as_ref() {
                        div { style: "max-height:250px;overflow:auto;",
                            table { class: "mini-tbl",
                                thead {
                                    tr {
                                        th { "Tấm" }
                                        th { "M" }
                                        th { "T" }
                                        th { "Q" }
                                        th { "Z" }
                                        th { "KT" }
                                        th { "Kiểu TD" }
                                        th { "TD X" }
                                        th { "TD Y" }
                                        th { "Ghi chú" }
                                    }
                                }
                                tbody {
                                    for (idx, t) in ct.tam.iter().enumerate() {
                                        {
                                            let ten = ten_tam(t);
                                            rsx! {
                                                tr {
                                                    td { strong { "{ten}" } }
                                                    {tam_cell(&folder_load, idx, "M", &t.m, tick)}
                                                    {tam_cell(&folder_load, idx, "T", &t.t, tick)}
                                                    {tam_cell(&folder_load, idx, "Q", &t.q, tick)}
                                                    {tam_cell(&folder_load, idx, "Z", &t.z, tick)}
                                                    {tam_cell(&folder_load, idx, "kich_thuoc", &t.kich_thuoc, tick)}
                                                    {tam_cell(&folder_load, idx, "kieu_td", &t.kieu_td, tick)}
                                                    {tam_cell(&folder_load, idx, "td_x", &t.td_x, tick)}
                                                    {tam_cell(&folder_load, idx, "td_y", &t.td_y, tick)}
                                                    {tam_cell(&folder_load, idx, "ghi_chu_vi", &t.ghi_chu_vi, tick)}
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        div { class: "card", style: "max-height:190px;overflow:auto;",
                            strong { "Nghi vấn QC ({ct.nghi_van.len()})" }
                            for (idx, v) in ct.nghi_van.iter().enumerate() {
                                {
                                    let f_vd = folder_load.clone();
                                    let f_vd2 = folder_load.clone();
                                    rsx! {
                                        div { style: "display:flex;gap:6px;align-items:center;margin-top:5px;border-bottom:1px solid #EDF2F7;padding-bottom:4px;",
                                            span { class: "pill", "{v.tam} ({v.muc})" }
                                            span { style: "flex:1;font-size:12px;", "{v.noi_dung}" }
                                            input {
                                                class: "input-ui",
                                                style: "width:180px;",
                                                placeholder: "Trả lời...",
                                                value: "{v.tra_loi}",
                                                onchange: move |e| sua_nghi_van(&f_vd, idx, Some(e.value()), None, tick),
                                            }
                                            select {
                                                class: "select-ui",
                                                value: "{v.trang_thai}",
                                                onchange: move |e| sua_nghi_van(&f_vd2, idx, None, Some(e.value()), tick),
                                                option { value: "{TT_CHUA_XONG}", "Chưa xong" }
                                                option { value: "{TT_XONG}", "Đã xong" }
                                                option { value: "{TT_BO_QUA}", "Bỏ qua" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        p { style: "color:#52606D;", "Chưa có chi_tiet.json — bấm \"Đọc bản vẽ (AI)\"." }
                    }

                    if !(lessons_draft)().is_empty() {
                        div { class: "card",
                            strong { "Đề xuất bài học ({lessons_draft().len()})" }
                            for bh in lessons_draft() {
                                {
                                    let bh_c = bh.clone();
                                    rsx! {
                                        div { style: "display:flex;gap:8px;align-items:center;margin-top:4px;",
                                            span { class: "badge-ai", "{bh.tep} :: {bh.muc}" }
                                            span { style: "flex:1;font-size:12px;", "{bh.noi_dung}" }
                                            button {
                                                class: "btn btn-sm",
                                                onclick: move |_| {
                                                    match AiWorkspace::discover(None).them_bai_hoc(&bh_c) {
                                                        Ok(p) => banner.set(format!("Đã ghi bài học vào {}", p.display())),
                                                        Err(e) => err.set(e),
                                                    }
                                                },
                                                "Ghi bài học"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if let Some(kt) = kt_opt.as_ref() {
                        div { style: "font-size:11px;color:#52606D;", "Token KT tích lũy: vào {kt.token_vao} · ra {kt.token_ra} · ${kt.tien:.4}" }
                    }
                }
            } else {
                div { style: "display:flex;flex-direction:column;gap:8px;",
                    div { class: "card", style: "display:flex;gap:8px;flex-wrap:wrap;align-items:center;",
                        button {
                            class: "btn btn-sm",
                            disabled: (working)(),
                            onclick: move |_| {
                                let f = folder_p3_tk.clone();
                                let t_name = title_p3.clone();
                                let Some(ct) = doc_chi_tiet_don(&f) else {
                                    err.set("Chưa có chi_tiet.json".into());
                                    return;
                                };
                                let ws_local = AiWorkspace::discover(None);
                                let tk = match doc_trien_khai_don(&f) {
                                    Some(mut old) => { ws_local.tinh_lai(&ct, &mut old, &t_name); old }
                                    None => ws_local.tao_trien_khai(&f, &t_name, &ct),
                                };
                                match luu_trien_khai_don(&f, &tk) {
                                    Ok(()) => banner.set(format!("Đã tính triển khai {} tấm.", tk.tam.len())),
                                    Err(e) => err.set(e),
                                }
                                tick.set(tick().wrapping_add(1));
                            },
                            "Tính triển khai (TraV)"
                        }
                        button {
                            class: "btn btn-sec btn-sm",
                            disabled: (working)(),
                            onclick: move |_| {
                                let f = folder_p3_draw.clone();
                                let t_name = title_p3_draw.clone();
                                working.set(true);
                                spawn(async move {
                                    let q = (state.ai_queue)();
                                    let job = q.tao_viec(&t_name, &t_name, f.clone(), PhongAi::Phong3TrienKhai, "Vẽ DXF");
                                    q.danh_dau_dang_chay(job.clone());
                                    let res = tokio::task::spawn_blocking(move || {
                                        let ws_local = AiWorkspace::discover(None);
                                        let ct = doc_chi_tiet_don(&f).ok_or_else(|| "Chưa có chi_tiet.json".to_string())?;
                                        let tk = doc_trien_khai_don(&f).unwrap_or_else(|| ws_local.tao_trien_khai(&f, &t_name, &ct));
                                        let _ = luu_trien_khai_don(&f, &tk);
                                        ws_local.ve_ban_ve(&f, &t_name, &ct, &tk)
                                    }).await;
                                    match res {
                                        Ok(Ok(kq)) => {
                                            preview_png.set(kq.png_files.first().cloned());
                                            banner.set(format!("Đã vẽ {} DXF / {} PNG.", kq.dxf_files.len(), kq.png_files.len()));
                                            q.ket_thuc_viec(job, None);
                                        }
                                        Ok(Err(e)) => { err.set(e.clone()); q.ket_thuc_viec(job, Some(e)); }
                                        Err(e) => { err.set(e.to_string()); q.ket_thuc_viec(job, Some(e.to_string())); }
                                    }
                                    working.set(false);
                                    tick.set(tick().wrapping_add(1));
                                });
                            },
                            "📐 Vẽ DXF & PNG"
                        }
                        button {
                            class: "btn btn-sec btn-sm",
                            onclick: move |_| {
                                let ws_local = AiWorkspace::discover(None);
                                match ws_local.dong_goi_ban_ve(&folder_p3_zip, &title_p3_zip) {
                                    Ok(p) => banner.set(format!("Đã đóng gói {}", p.display())),
                                    Err(e) => err.set(e),
                                }
                            },
                            KoboyoIcon { d: icons::ZIP, size: 12, color: dir_color }
                            span { "Đóng gói ZIP" }
                        }
                    }

                    if let Some(tk) = tk_opt.as_ref() {
                        div { style: "max-height:190px;overflow:auto;",
                            table { class: "mini-tbl",
                                thead {
                                    tr {
                                        th { "Tấm" }
                                        th { "V chọn" }
                                        th { "Biên dạng" }
                                        th { "Phẳng X x Y" }
                                        th { "Ký hiệu" }
                                        th { "Cảnh báo" }
                                    }
                                }
                                tbody {
                                    for (idx, x) in tk.tam.iter().enumerate() {
                                        {
                                            let f_tk = folder_load.clone();
                                            let px = x.x_phang.map(|v| format!("{v:.1}")).unwrap_or_else(|| "-".into());
                                            let py = x.y_phang.map(|v| format!("{v:.1}")).unwrap_or_else(|| "-".into());
                                            rsx! {
                                                tr {
                                                    td { strong { "{x.ten}" } }
                                                    td {
                                                        select {
                                                            value: "{x.v_chon}",
                                                            onchange: move |e| sua_trien_khai(&f_tk, idx, Some(e.value()), None, tick),
                                                            for v_opt in &x.cac_v {
                                                                option { value: "{v_opt}", "{v_opt}" }
                                                            }
                                                        }
                                                    }
                                                    td { "{x.bien_dang}" }
                                                    td { "{px} x {py}" }
                                                    td { "{x.ky_hieu}" }
                                                    td { style: "color:#B42318;", "{x.canh_bao.join(\"; \")}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div { style: "display:grid;grid-template-columns:1fr 1fr;gap:10px;",
                        div { class: "card", style: "display:flex;flex-direction:column;gap:6px;",
                            strong { "Xem trước PNG ({png_list.len()})" }
                            select {
                                class: "select-ui",
                                onchange: move |e| {
                                    let p = PathBuf::from(e.value());
                                    if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                                        refine_bango.set(stem.to_string());
                                    }
                                    preview_png.set(Some(p));
                                },
                                for p in &png_list {
                                    option {
                                        value: "{p.display()}",
                                        "{p.file_name().and_then(|s| s.to_str()).unwrap_or(\"\")}"
                                    }
                                }
                            }
                            if let Some(uri) = (preview_png)().as_deref().and_then(anh_data_uri) {
                                img { class: "preview-img", src: "{uri}" }
                            } else {
                                div { style: "padding:30px;text-align:center;color:#7B8794;", "Chưa có hình PNG." }
                            }
                        }
                        div { class: "card", style: "display:flex;flex-direction:column;gap:6px;",
                            strong { "Tinh chỉnh Python (<bango>.py)" }
                            input { class: "input-ui", placeholder: "Tên bango (vd 130819-01)", value: "{refine_bango}", oninput: move |e| refine_bango.set(e.value()) }
                            textarea {
                                class: "input-ui",
                                style: "min-height:80px;",
                                placeholder: "Nhập yêu cầu sửa hình (vd: Bo góc 1 C5, thêm lỗ M6 ở tâm)...",
                                value: "{refine_prompt}",
                                oninput: move |e| refine_prompt.set(e.value()),
                            }
                            div { style: "display:flex;gap:8px;",
                                button {
                                    class: "btn btn-sm",
                                    disabled: (working)(),
                                    onclick: move |_| {
                                        let f = folder_p3_ref.clone();
                                        let bg = (refine_bango)();
                                        let pr = (refine_prompt)();
                                        if bg.trim().is_empty() || pr.trim().is_empty() {
                                            err.set("Nhập tên bango và yêu cầu tinh chỉnh.".into());
                                            return;
                                        }
                                        working.set(true);
                                        spawn(async move {
                                            let q = (state.ai_queue)();
                                            match AiWorkspace::discover(None).tinh_chinh_tam(&f, &bg, &pr, Some(&q)).await {
                                                Ok(kq) => banner.set(format!("Đã sửa {bg}.py: {}", kq.giai_thich)),
                                                Err(e) => err.set(e),
                                            }
                                            working.set(false);
                                            tick.set(tick().wrapping_add(1));
                                        });
                                    },
                                    "Tinh chỉnh AI"
                                }
                                button {
                                    class: "btn btn-sec btn-sm",
                                    onclick: move |_| {
                                        let bg = (refine_bango)();
                                        match AiWorkspace::discover(None).hoan_tac_tam(&folder_p3_undo, &bg) {
                                            Ok(true) => banner.set(format!("Đã hoàn tác {bg}.py.")),
                                            Ok(false) => err.set("Chưa có bản backup.".into()),
                                            Err(e) => err.set(e),
                                        }
                                    },
                                    KoboyoIcon { d: icons::UNDO, size: 12, color: dir_color }
                                    span { "Hoàn tác" }
                                }
                            }
                        }
                    }
                }
            }

            if !queue_snap.suy_nghi.is_empty() || !queue_snap.nhat_ky.is_empty() {
                div { class: "log-console",
                    if !queue_snap.suy_nghi.is_empty() {
                        "{queue_snap.suy_nghi}"
                    } else {
                        for d in queue_snap.nhat_ky.iter().rev().take(6).rev() {
                            div { "[{d.thoi_gian}] {d.phong} ({d.so_don}): {d.noi_dung}" }
                        }
                    }
                }
            }
        }
    }
}

fn tam_cell(
    folder: &std::path::Path,
    idx: usize,
    col: &'static str,
    val: &str,
    tick: Signal<u64>,
) -> Element {
    let f = folder.to_path_buf();
    rsx! {
        td {
            input {
                value: "{val}",
                onchange: move |e| sua_o_tam(&f, idx, col, e.value(), tick),
            }
        }
    }
}

fn sua_o_tam(folder: &std::path::Path, idx: usize, col: &str, val: String, mut tick: Signal<u64>) {
    let Some(mut ct) = doc_chi_tiet_don(folder) else { return; };
    if let Some(t) = ct.tam.get_mut(idx) {
        t.dat(col, val.trim());
        t.da_sua.insert(col.to_string());
        let _ = luu_chi_tiet_don(folder, &ct);
        tick.set(tick().wrapping_add(1));
    }
}

fn sua_nghi_van(
    folder: &std::path::Path,
    idx: usize,
    tra_loi: Option<String>,
    trang_thai: Option<String>,
    mut tick: Signal<u64>,
) {
    let Some(mut ct) = doc_chi_tiet_don(folder) else { return; };
    if let Some(v) = ct.nghi_van.get_mut(idx) {
        if let Some(tl) = tra_loi {
            v.tra_loi = tl;
        }
        if let Some(tt) = trang_thai {
            v.trang_thai = tt;
        }
        let _ = luu_chi_tiet_don(folder, &ct);
        tick.set(tick().wrapping_add(1));
    }
}

fn sua_trien_khai(
    folder: &std::path::Path,
    idx: usize,
    v_chon: Option<String>,
    _bd: Option<String>,
    mut tick: Signal<u64>,
) {
    let Some(mut tk): Option<KetQuaTrienKhai> = doc_trien_khai_don(folder) else { return; };
    if let Some(x) = tk.tam.get_mut(idx) {
        if let Some(v) = v_chon {
            x.v_chon = v;
        }
        if let Some(ct) = doc_chi_tiet_don(folder) {
            AiWorkspace::discover(None).tinh_lai(&ct, &mut tk, "");
        }
        let _ = luu_trien_khai_don(folder, &tk);
        tick.set(tick().wrapping_add(1));
    }
}

/// Khối đơn tham khảo (参考) trong phòng AI: đối chiếu với đơn gốc, người chốt từng tấm, tạo tệp repeat.
#[component]
fn DonThamKhao(tm: PathBuf, chu_y: String, lan: u64, on_doi: EventHandler<()>) -> Element {
    use ohta_teams_ai::tham_khao as tk;
    let _ = lan; // đổi thì vẽ lại từ tệp
    let mut dang = use_signal(|| false);
    let mut loi = use_signal(String::new);
    let mut xong = use_signal(String::new);
    let mut ly_do = use_signal(String::new);
    let k = tk::doc(&tm);
    let chan = tk::chan(&tm);
    let co_repeat = k.as_ref().is_some_and(|k| k.tam.iter().any(|t| t.quyet == tk::REPEAT));
    let (tm_dc, tm_tao, tm_bq, tm_xem) = (tm.clone(), tm.clone(), tm.clone(), tm.clone());
    rsx! {
        div { class: "card", style: "display:flex;flex-direction:column;gap:8px;",
            div { style: "display:flex;gap:8px;align-items:center;flex-wrap:wrap;",
                strong { "Đơn tham khảo: {tk::ma_tham_khao(&chu_y).join(\", \")}" }
                button {
                    class: "btn btn-sm",
                    disabled: dang(),
                    onclick: move |_| {
                        let (f, c) = (tm_dc.clone(), chu_y.clone());
                        dang.set(true);
                        loi.set(String::new());
                        xong.set(String::new());
                        spawn(async move {
                            let r = tokio::task::spawn_blocking(move || tk::doi_chieu(&crate::cs_cli::goc(), &f, &c, &config::ds_thu_muc_hoan_thanh())).await;
                            match r {
                                Ok(Ok(_)) => {}
                                Ok(Err(e)) => loi.set(e),
                                Err(e) => loi.set(e.to_string()),
                            }
                            dang.set(false);
                            on_doi.call(());
                        });
                    },
                    if dang() { "Đang chạy…" } else { "Đối chiếu đơn gốc" }
                }
                if co_repeat {
                    button {
                        class: "btn btn-sm",
                        disabled: dang() || chan.is_some(),
                        onclick: move |_| {
                            let f = tm_tao.clone();
                            dang.set(true);
                            loi.set(String::new());
                            xong.set(String::new());
                            spawn(async move {
                                match tokio::task::spawn_blocking(move || crate::don_tham_khao::tao_tep(&crate::cs_cli::goc(), &f)).await {
                                    Ok(Ok(r)) => xong.set(r.tep.iter().map(|p| p.file_name().unwrap_or_default().to_string_lossy().into_owned()).chain(r.canh_bao.iter().map(|c| format!("⚠ {c}"))).collect::<Vec<_>>().join("\n")),
                                    Ok(Err(e)) => loi.set(e),
                                    Err(e) => loi.set(e.to_string()),
                                }
                                dang.set(false);
                                on_doi.call(());
                            });
                        },
                        "Tạo tệp repeat"
                    }
                }
            }
            if !loi().is_empty() {
                div { class: "banner-err", style: "white-space:pre-wrap;", "{loi}" }
            }
            if !xong().is_empty() {
                div { class: "banner-ok", style: "white-space:pre-wrap;", "Đã tạo: {xong}" }
            }
            if let Some(c) = chan.as_ref() {
                div { style: "color:#B42318;", "{c}" }
            }
            if let Some(k) = k {
                for d in k.don_neu.iter().filter(|d| d.thu_muc.is_some()) {
                    {
                        let p = d.thu_muc.clone().unwrap_or_default().display().to_string();
                        rsx! {
                            div { style: "display:flex;gap:8px;align-items:center;",
                                span { if d.la_repeat { "Đơn {d.ma} là đơn repeat" } else { "Đơn {d.ma}" } }
                                button { class: "btn btn-sec btn-sm", onclick: move |_| mo_ngoai(&p), "Mở thư mục" }
                            }
                        }
                    }
                }
                if !k.can_xem.is_empty() {
                    for c in k.can_xem.iter() {
                        div { style: "color:#B42318;", "🔴 {c}" }
                    }
                    if k.bo_qua.is_empty() {
                        div { style: "display:flex;gap:8px;",
                            input { class: "input-ui", style: "flex:1;", placeholder: "Lý do bỏ qua…", value: "{ly_do}", oninput: move |e| ly_do.set(e.value()) }
                            button {
                                class: "btn btn-sec btn-sm",
                                disabled: ly_do().trim().is_empty(),
                                onclick: move |_| {
                                    if let Err(e) = tk::bo_qua(&tm_bq, &ly_do()) { loi.set(e); }
                                    on_doi.call(());
                                },
                                "Đã xem, bỏ qua"
                            }
                        }
                    } else {
                        div { "Đã bỏ qua: {k.bo_qua}" }
                    }
                }
                if !k.tam.is_empty() {
                    table { class: "mini-tbl",
                        thead { tr { th { "Tấm" } th { "Q" } th { "Tấm gốc" } th { "So sánh" } th { "Khác / cần nhìn" } th { "Chốt" } } }
                        tbody {
                            for (i, t) in k.tam.iter().enumerate() {
                                for (n, u) in t.ung_vien.iter().take(4).enumerate() {
                                    {
                                        let (f1, f2, f3, ten_goc) = (tm_xem.clone(), tm_xem.clone(), u.thu_muc.display().to_string(), u.ten.clone());
                                        let nhan = match u.ket_qua.as_str() { tk::GIONG => "✅ giống", tk::KHAC => "❌ khác", _ => "❔ không rõ" };
                                        let chi = u.khac.iter().cloned().chain(u.khong_ro.iter().map(|s| format!("xem: {s}"))).chain(u.de_xuat.iter().map(|s| format!("đề xuất {s}"))).collect::<Vec<_>>().join("; ");
                                        let da = t.quyet == tk::REPEAT && t.chon == u.ten;
                                        rsx! {
                                            tr {
                                                td { if n == 0 { "{t.ten}" } }
                                                td { if n == 0 { "{t.q}" } }
                                                td { "{u.ten}" button { class: "btn btn-sec btn-sm", title: "Mở thư mục đơn gốc", onclick: move |_| mo_ngoai(&f3), "…" } }
                                                td { "{nhan}" }
                                                td { "{chi}" }
                                                td {
                                                    button {
                                                        class: if da { "btn btn-sm" } else { "btn btn-sec btn-sm" },
                                                        onclick: move |_| { if let Err(e) = tk::chot(&f1, i, tk::REPEAT, &ten_goc) { loi.set(e); } on_doi.call(()); },
                                                        if da { "✓ Repeat" } else { "Repeat" }
                                                    }
                                                    if n == 0 {
                                                        button {
                                                            class: if t.quyet == tk::MOI { "btn btn-sm" } else { "btn btn-sec btn-sm" },
                                                            onclick: move |_| { if let Err(e) = tk::chot(&f2, i, tk::MOI, "") { loi.set(e); } on_doi.call(()); },
                                                            if t.quyet == tk::MOI { "✓ Làm mới" } else { "Làm mới" }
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
        }
    }
}
