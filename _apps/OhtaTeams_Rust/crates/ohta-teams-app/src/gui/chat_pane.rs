use crate::gui::order_detail::lam_moi_chi_tiet;
use crate::gui::{mo_ngoai, GuiState};
use crate::icons::{self, KoboyoIcon};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use dioxus::prelude::*;
use ohta_teams_core::chat::{dau_van_tay_chuoi, doc_hoi_thoai, kenh_pho_bien};
use ohta_teams_core::forward::loai_anh;
use ohta_teams_core::parse_graph::bo_dau;
use ohta_teams_core::{HoiThoai, NguoiTag, TinNhan};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

#[derive(Clone, PartialEq)]
struct CotChatData {
    kenh: HoiThoai,
    chuoi: Option<HoiThoai>,
    nhom_id: String,
    nhom_ten: String,
    tin: Vec<TinNhan>,
    van_tay: String,
    loi: Option<String>,
}

#[component]
pub fn ChatPane(don_id: String) -> Element {
    let state = use_context::<GuiState>();
    let cols = use_signal(Vec::<CotChatData>::new);
    let anh_cache = use_signal(HashMap::<String, String>::new);

    let tick = (state.detail_tick)();
    let did = don_id.clone();
    use_effect(use_reactive((&did, &tick), move |(id, _)| {
        spawn(async move {
            tai_tat_ca_chuoi(state, id, cols, anh_cache).await;
        });
    }));

    // kênh của danh sách đang xem (OHTA-日本) là chat chính, đứng đầu; kênh khác (OHTA-受注) nằm dưới, thu gọn được
    let kenh_chinh = (state.tab_cfg)().map(|t| t.kenh_id).unwrap_or_default();
    let mut col_list = (cols)();
    col_list.sort_by_key(|c| c.kenh.channel_id != kenh_chinh);
    let mut mo_phu = use_signal(|| ohta_teams_core::config::doc_reg("chat_mo_phu", "0") == "1");
    let toi = (state.toi_ten)();
    let don_opt = (state.don)().into_iter().find(|d| d.id == don_id);
    let Some(don) = don_opt else { return rsx! {}; };

    rsx! {
        div { style: "display:flex;align-items:center;gap:6px;margin-bottom:8px;font-weight:600;font-size:13.5px;",
            KoboyoIcon { d: icons::CHAT, size: 16, color: "#3F46B5" }
            span { "Trao đổi trên Teams" }
        }
        div { class: "chat-cols",
            for (idx, col) in col_list.into_iter().enumerate() {
                if idx == 0 {
                    div { style: "flex:2;display:flex;flex-direction:column;min-height:0;",
                        ChatColumn { key: "{don.id}-{idx}", don_id: don.id.clone(), don_title: don.title.clone(), toi_ten: toi.clone(), col, anh_cache }
                    }
                } else {
                    {
                        let ten = col.nhom_ten.clone();
                        let so = col.tin.len();
                        let mo = mo_phu();
                        rsx! {
                            div { style: if mo { "flex:1;display:flex;flex-direction:column;min-height:0;" } else { "flex-shrink:0;" },
                                div {
                                    style: "display:flex;align-items:center;gap:8px;padding:6px 10px;border:1px solid #E2E8F0;border-radius:7px;background:#F8FAFC;cursor:pointer;user-select:none;font-size:12.5px;",
                                    title: if mo { "Thu gọn" } else { "Mở xem" },
                                    onclick: move |_| {
                                        let v = !mo_phu();
                                        ohta_teams_core::config::ghi_reg("chat_mo_phu", if v { "1" } else { "0" });
                                        mo_phu.set(v);
                                    },
                                    span { style: "color:#52606D;", if mo { "▾" } else { "▸" } }
                                    strong { style: "color:#3F46B5;", "Nhóm {ten}" }
                                    span { class: "chip-cnt", "{so} tin" }
                                    span { style: "flex:1;" }
                                    span { style: "color:#7B8794;font-size:11.5px;", if mo { "Thu gọn" } else { "Mở" } }
                                }
                                if mo {
                                    ChatColumn { key: "{don.id}-{idx}", don_id: don.id.clone(), don_title: don.title.clone(), toi_ten: toi.clone(), col, anh_cache }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ChatColumn(
    don_id: String,
    don_title: String,
    toi_ten: String,
    col: CotChatData,
    anh_cache: Signal<HashMap<String, String>>,
) -> Element {
    let mut state = use_context::<GuiState>();
    let mut text = use_signal(String::new);
    let mut da_tag = use_signal(Vec::<NguoiTag>::new);
    let mut tep_may = use_signal(Vec::<PathBuf>::new);
    let mut sending = use_signal(|| false);

    let all_tags = (state.nguoi_tag)();
    let an_nv = ohta_teams_core::config::nhan_vien_an();

    // Gợi ý @tag đơn giản ở cuối chuỗi đang gõ
    let cur_text = (text)();
    let goi_y: Vec<NguoiTag> = if let Some(at_pos) = cur_text.rfind('@') {
        let after = &cur_text[at_pos + 1..];
        let valid = at_pos == 0 || cur_text[..at_pos].chars().last().map(|c| c.is_whitespace()).unwrap_or(false);
        if valid && after.len() <= 30 && !after.contains('\n') {
            let k = bo_dau(after);
            all_tags
                .iter()
                .filter(|n| !an_nv.contains(&n.ten) && bo_dau(&n.ten).contains(&k))
                .take(8)
                .cloned()
                .collect()
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };

    let co_chuoi = col.chuoi.is_some();
    let kenh_c = col.kenh.clone();
    let chuoi_c = col.chuoi.clone();
    let nhom_id_c = col.nhom_id.clone();
    let nhom_ten_c = col.nhom_ten.clone();
    let title_c = don_title.clone();
    let did_send = don_id.clone();

    rsx! {
        div { class: "chat-col",
            div { style: "font-weight:600;color:#3F46B5;font-size:12px;margin-bottom:6px;", "Nhóm {col.nhom_ten}" }
            if let Some(ref err) = col.loi {
                div { style: "color:#B42318;font-size:12px;", "{err}" }
            }
            div { class: "chat-msgs",
                if !co_chuoi && col.loi.is_none() {
                    div { style: "padding:14px;color:#52606D;text-align:center;background:#F8FAFC;border:1px solid #E2E8F0;border-radius:7px;",
                        "Chưa có trao đổi về đơn {don_title} trong kênh này. Nhập nội dung bên dưới để tạo trao đổi."
                    }
                }
                for t in &col.tin {
                    {
                        let cua_minh = !toi_ten.is_empty() && t.nguoi.eq_ignore_ascii_case(&toi_ten);
                        let gio = t.luc.map(|l| l.format("%d/%m %H:%M").to_string()).unwrap_or_default();
                        rsx! {
                            div { class: if cua_minh { "msg mine" } else { "msg" },
                                div { class: "msg-head",
                                    span { class: "msg-author", style: if cua_minh { "color:#3F46B5;" } else { "" }, "{t.nguoi}" }
                                    span { class: "msg-time", "{gio}" }
                                }
                                if !t.chu.is_empty() {
                                    div { class: "msg-body", "{t.chu}" }
                                }
                                for url in &t.anh {
                                    if let Some(src) = (anh_cache)().get(url).cloned() {
                                        img {
                                            src: "{src}",
                                            style: "max-height:220px;max-width:100%;margin-top:4px;border-radius:5px;cursor:pointer;",
                                            onclick: {
                                                let u = url.clone();
                                                move |_| {
                                                    let u = u.clone();
                                                    spawn(async move {
                                                        if let Some(gc) = (state.gc)() {
                                                            if let Ok(bytes) = gc.tai_anh_chat(&u).await {
                                                                let f = std::env::temp_dir().join("OHTA_TOOL").join("teams").join("chat").join("anh_xem.png");
                                                                if let Some(p) = f.parent() { let _ = std::fs::create_dir_all(p); }
                                                                if std::fs::write(&f, bytes).is_ok() {
                                                                    mo_ngoai(&f.display().to_string());
                                                                }
                                                            }
                                                        }
                                                    });
                                                }
                                            }
                                        }
                                    } else {
                                        div { style: "font-size:11px;color:#52606D;margin-top:4px;", "Đang tải ảnh…" }
                                    }
                                }
                                if !t.tep.is_empty() {
                                    div { style: "display:flex;flex-wrap:wrap;gap:5px;margin-top:4px;",
                                        for f in &t.tep {
                                            {
                                                let f_c = f.clone();
                                                rsx! {
                                                    button {
                                                        class: "btn btn-sec btn-sm",
                                                        onclick: move |_| {
                                                            let fc = f_c.clone();
                                                            spawn(async move {
                                                                if let Some(gc) = (state.gc)() {
                                                                    match gc.tai_tep_chat(&fc).await {
                                                                        Ok(p) => mo_ngoai(&p.display().to_string()),
                                                                        Err(e) => state.bao(format!("Không tải được {}: {e}", fc.ten), true),
                                                                    }
                                                                }
                                                            });
                                                        },
                                                        KoboyoIcon { d: icons::DOC, size: 12, color: "#3F46B5" }
                                                        span { "{f.ten}" }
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

            div { class: "composer",
                if !goi_y.is_empty() {
                    div { class: "tag-popup",
                        for ng in goi_y {
                            {
                                let ng_c = ng.clone();
                                rsx! {
                                    div {
                                        class: "tag-item",
                                        onclick: move |_| {
                                            let cur = (text)();
                                            if let Some(pos) = cur.rfind('@') {
                                                let next = format!("{}@{} ", &cur[..pos], ng_c.ten);
                                                text.set(next);
                                                let mut tags = (da_tag)();
                                                if tags.iter().all(|x| x.id != ng_c.id) {
                                                    tags.push(ng_c.clone());
                                                    da_tag.set(tags);
                                                }
                                            }
                                        },
                                        "{ng.ten}"
                                    }
                                }
                            }
                        }
                    }
                }
                if !(tep_may)().is_empty() {
                    div { style: "display:flex;flex-wrap:wrap;gap:5px;margin-bottom:5px;",
                        for (i, p) in (tep_may)().iter().enumerate() {
                            span { class: "pill", style: "background:#F8FAFC;border:1px solid #CBD2D9;",
                                "{p.file_name().and_then(|s| s.to_str()).unwrap_or(\"tep\")}"
                                span {
                                    style: "cursor:pointer;color:#B42318;margin-left:4px;",
                                    onclick: move |_| {
                                        let mut v = (tep_may)();
                                        if i < v.len() { v.remove(i); tep_may.set(v); }
                                    },
                                    "✕"
                                }
                            }
                        }
                    }
                }
                textarea {
                    placeholder: "Nhập tin nhắn, gõ @ để tag, hoặc bấm Đính kèm tệp…",
                    value: "{text}",
                    oninput: move |e| text.set(e.value()),
                }
                div { style: "display:flex;justify-content:space-between;align-items:center;margin-top:6px;",
                    button {
                        class: "btn btn-sec btn-sm",
                        onclick: move |_| {
                            spawn(async move {
                                let files = tokio::task::spawn_blocking(|| {
                                    rfd::FileDialog::new().set_title("Chọn tệp gửi lên Teams").pick_files()
                                })
                                .await
                                .ok()
                                .flatten();
                                if let Some(ds) = files {
                                    let mut cur = (tep_may)();
                                    cur.extend(ds);
                                    tep_may.set(cur);
                                }
                            });
                        },
                        KoboyoIcon { d: icons::PAPERCLIP, size: 13, color: "#102A43" }
                        span { "Đính kèm" }
                    }
                    button {
                        class: "btn btn-sm",
                        disabled: (sending)(),
                        onclick: move |_| {
                            let body = (text)();
                            let tags = (da_tag)();
                            let files = (tep_may)();
                            if body.trim().is_empty() && files.is_empty() {
                                state.bao("Nhập nội dung hoặc đính kèm tệp trước khi gửi.", true);
                                return;
                            }
                            let did = did_send.clone();
                            let title = title_c.clone();
                            let chuoi = chuoi_c.clone();
                            let kenh = kenh_c.clone();
                            let nid = nhom_id_c.clone();
                            let nten = nhom_ten_c.clone();
                            spawn(async move {
                                let Some(gc) = (state.gc)() else { return; };
                                let Some(cfg) = (state.tab_cfg)() else { return; };
                                sending.set(true);
                                state.bao("Đang gửi tin nhắn lên Teams…", false);
                                let kq = if let Some(h) = chuoi {
                                    gc.tra_loi(&nid, &h, &body, &tags, &[], &files, &title).await.map(|_| None)
                                } else {
                                    let Some(d) = (state.don)().into_iter().find(|x| x.id == did) else {
                                        sending.set(false);
                                        return;
                                    };
                                    let mut ten_map = HashMap::new();
                                    for (k, v) in (state.danh_ba_du)() { ten_map.insert(k, v); }
                                    gc.tao_chuoi_cho_don(
                                        &cfg,
                                        (state.tab_don)().as_ref(),
                                        &d,
                                        &(state.don)(),
                                        &kenh,
                                        &nid,
                                        &nten,
                                        &body,
                                        &tags,
                                        &[],
                                        &files,
                                        &(state.cots)(),
                                        &ten_map,
                                    )
                                    .await
                                    .map(|(_, msg, _)| Some(msg))
                                };
                                sending.set(false);
                                match kq {
                                    Ok(msg_opt) => {
                                        text.set(String::new());
                                        da_tag.set(Vec::new());
                                        tep_may.set(Vec::new());
                                        if let Some(m) = msg_opt {
                                            state.detail_banner.set(Some(m));
                                        }
                                        lam_moi_chi_tiet(state, did).await;
                                    }
                                    Err(e) => state.bao(format!("Lỗi gửi tin: {e}"), true),
                                }
                            });
                        },
                        KoboyoIcon { d: icons::SEND, size: 13, color: "#FFFFFF" }
                        span { if co_chuoi { "Gửi trả lời" } else { "Tạo trao đổi" } }
                    }
                }
            }
        }
    }
}

async fn tai_tat_ca_chuoi(
    state: GuiState,
    don_id: String,
    mut cols: Signal<Vec<CotChatData>>,
    mut anh_cache: Signal<HashMap<String, String>>,
) {
    let Some(gc) = (state.gc)() else { return; };
    let don_list = (state.don)();
    let Some(d) = don_list.iter().find(|x| x.id == don_id) else { return; };
    let tab_cfg = (state.tab_cfg)();
    let cua = doc_hoi_thoai(&d.hoi_thoai_meta);
    let mut da_dung = HashSet::new();
    let mut cot_defs: Vec<(HoiThoai, Option<HoiThoai>)> = Vec::new();
    let mut pop = kenh_pho_bien(&don_list, 2);
    let kenh_chinh = tab_cfg.as_ref().map(|x| x.kenh_id.as_str()).unwrap_or("");
    pop.sort_by_key(|k| if k.channel_id == kenh_chinh { 0 } else { 1 });

    for k in pop {
        let c = cua
            .iter()
            .find(|h| {
                let key = format!("{}|{}|{}", h.conv_id, h.channel_id, h.team_internal_id);
                !da_dung.contains(&key) && h.channel_id == k.channel_id && h.team_internal_id == k.team_internal_id
            })
            .cloned();
        if let Some(ref h) = c {
            da_dung.insert(format!("{}|{}|{}", h.conv_id, h.channel_id, h.team_internal_id));
        }
        cot_defs.push((k, c));
    }
    if let Some(ref tc) = tab_cfg {
        if cot_defs.iter().all(|(k, _)| k.channel_id != tc.kenh_id) {
            let c = cua.iter().find(|h| h.channel_id == tc.kenh_id).cloned();
            cot_defs.insert(
                0,
                (
                    HoiThoai {
                        conv_id: String::new(),
                        channel_id: tc.kenh_id.clone(),
                        team_internal_id: String::new(),
                    },
                    c,
                ),
            );
        }
    }

    let old = (cols)();
    let mut out = Vec::new();
    for (idx, (kenh, chuoi)) in cot_defs.into_iter().enumerate() {
        if let Some(h) = chuoi {
            match gc.tai_chuoi(&h).await {
                Ok(Some((nhom_ten, nhom_id, tin))) => {
                    let vt = dau_van_tay_chuoi(&tin);
                    if old.get(idx).map(|x| x.van_tay == vt).unwrap_or(false) {
                        out.push(old[idx].clone());
                        continue;
                    }
                    // Tải ảnh inline nền
                    for t in &tin {
                        for u in &t.anh {
                            if !(anh_cache)().contains_key(u) {
                                if let Ok(bytes) = gc.tai_anh_chat(u).await {
                                    let mime = loai_anh(&bytes);
                                    let uri = format!("data:{mime};base64,{}", B64.encode(&bytes));
                                    let mut map = (anh_cache)();
                                    map.insert(u.clone(), uri);
                                    anh_cache.set(map);
                                }
                            }
                        }
                    }
                    out.push(CotChatData {
                        kenh,
                        chuoi: Some(h),
                        nhom_id,
                        nhom_ten,
                        tin,
                        van_tay: vt,
                        loi: None,
                    });
                }
                Ok(None) => out.push(CotChatData {
                    kenh,
                    chuoi: Some(h),
                    nhom_id: String::new(),
                    nhom_ten: "Không tham gia".into(),
                    tin: Vec::new(),
                    van_tay: String::new(),
                    loi: Some("Chuỗi chat nằm ở nhóm Teams bạn chưa tham gia.".into()),
                }),
                Err(e) => out.push(CotChatData {
                    kenh,
                    chuoi: Some(h),
                    nhom_id: String::new(),
                    nhom_ten: "Lỗi".into(),
                    tin: Vec::new(),
                    van_tay: String::new(),
                    loi: Some(e.to_string()),
                }),
            }
        } else {
            let (nid, nten) = if kenh.team_internal_id.is_empty() {
                tab_cfg
                    .as_ref()
                    .map(|tc| (tc.nhom_id.clone(), tc.nhom_ten.clone()))
                    .unwrap_or_default()
            } else {
                gc.nhom_cua_internal(&kenh.team_internal_id)
                    .await
                    .ok()
                    .flatten()
                    .unwrap_or_default()
            };
            out.push(CotChatData {
                kenh,
                chuoi: None,
                nhom_id: nid,
                nhom_ten: nten,
                tin: Vec::new(),
                van_tay: String::new(),
                loi: None,
            });
        }
    }
    cols.set(out);
}
