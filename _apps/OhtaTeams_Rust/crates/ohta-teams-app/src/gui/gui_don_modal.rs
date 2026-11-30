//! Menu chuột phải ở khung 📁 Đơn và hộp gửi đơn (gửi check / gửi hoàn thành): xem trước, sửa, rồi mới gửi.

use std::path::PathBuf;

use crate::gui::{mo_ngoai, GuiState};
use crate::gui_don::{chuan_bi, cot_check, gui, KeHoach, Loai};
use dioxus::prelude::*;
use ohta_teams_core::config;

/// Menu chuột phải: (x, y, thư mục đơn).
pub type MenuDon = (f64, f64, PathBuf);

fn ma_don(tm: &std::path::Path) -> String {
    tm.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
}

#[component]
pub fn MenuDonCay() -> Element {
    let mut state = use_context::<GuiState>();
    let Some((x, y, tm)) = (state.menu_don)() else { return rsx! {} };
    let mut mo = move |loai: Loai, tm: PathBuf| {
        state.menu_don.set(None);
        state.gui_don.set(Some((tm, loai)));
    };
    let (tm1, tm2, tm3) = (tm.clone(), tm.clone(), tm.clone());
    rsx! {
        div {
            style: "position:fixed;inset:0;z-index:40;",
            onclick: move |_| state.menu_don.set(None),
            oncontextmenu: move |e| {
                e.prevent_default();
                state.menu_don.set(None);
            },
            div {
                style: "position:fixed;left:min({x}px, calc(100vw - 200px));top:min({y}px, calc(100vh - 120px));width:190px;background:#FFF;border:1px solid #D0D5DD;border-radius:6px;box-shadow:0 4px 12px rgba(0,0,0,0.12);",
                onclick: move |e| e.stop_propagation(),
                div { class: "tag-item", onclick: move |_| mo(Loai::Check, tm1.clone()), "👁 Gửi check" }
                div { class: "tag-item", onclick: move |_| mo(Loai::HoanThanh, tm2.clone()), "📤 Gửi hoàn thành" }
                div {
                    class: "tag-item",
                    style: "border-top:1px solid #E4E7EB;",
                    onclick: move |_| {
                        state.menu_don.set(None);
                        mo_ngoai(&tm3.display().to_string());
                    },
                    "📂 Mở thư mục"
                }
            }
        }
    }
}

#[component]
pub fn GuiDonModal(tm: PathBuf, loai_dau: Loai) -> Element {
    let mut state = use_context::<GuiState>();
    let mut loai = use_signal(move || loai_dau);
    let mut kh = use_signal(|| None::<Result<KeHoach, String>>);
    let mut tag = use_signal(Vec::<String>::new);
    let mut chu = use_signal(String::new);
    let mut cot = use_signal(Vec::<(String, String)>::new);
    let mut bo = use_signal(Vec::<String>::new); // cột người dùng bỏ tích
    let mut tra_loi = use_signal(|| false);
    let mut dang_gui = use_signal(|| false);
    let mut da_dinh = use_signal(|| None::<String>);
    let mut loi = use_signal(String::new);
    let mut lan = use_signal(|| 0u32);

    let tm_nap = tm.clone();
    use_effect(move || {
        let l = loai();
        let tm = tm_nap.clone();
        let nay = *lan.peek() + 1;
        lan.set(nay);
        kh.set(None);
        loi.set(String::new());
        spawn(async move {
            let r = match (state.gc)() {
                Some(gc) => chuan_bi(&gc, &crate::cs_cli::goc(), &ma_don(&tm), l, &tm).await,
                None => Err("Chưa đăng nhập Teams.".into()),
            };
            if *lan.peek() != nay {
                return; // đã đổi loại gửi trong lúc tải
            }
            if let Ok(k) = &r {
                tag.set(k.tag.clone());
                chu.set(k.noi_dung.clone());
                cot.set(k.cot.clone());
                bo.set(Vec::new());
                tra_loi.set(false);
            }
            kh.set(Some(r));
        });
    });

    // gửi check: cột Người check theo người tag đầu
    let mut dat_tag = move |v: Vec<String>| {
        if let Some(Ok(k)) = &*kh.peek() {
            if k.loai == Loai::Check {
                cot.set(cot_check(&k.cots, &k.don, v.first().map(String::as_str).unwrap_or("")));
            }
        }
        loi.set(String::new());
        tag.set(v);
    };
    let danh_ba: Vec<String> = {
        let an = config::nhan_vien_an();
        let mut v: Vec<String> = (state.danh_ba_du)().into_iter().map(|x| x.1).filter(|t| !an.contains(t)).collect();
        v.sort();
        v.dedup();
        v
    };
    let l = loai();
    let nhan = if l == Loai::Check { "Gửi check" } else { "Gửi hoàn thành" };
    let ma = ma_don(&tm);
    rsx! {
        div { class: "modal-backdrop",
            div { class: "modal", style: "max-width:640px;",
                div { class: "modal-head",
                    span { style: "flex:1;", "Đơn {ma}" }
                    div { style: "display:flex;gap:4px;",
                        for (v, t) in [(Loai::Check, "Gửi check"), (Loai::HoanThanh, "Gửi hoàn thành")] {
                            button {
                                class: if v == l { "btn btn-sm" } else { "btn btn-sec btn-sm" },
                                disabled: dang_gui() || da_dinh().is_some(),
                                onclick: move |_| if loai() != v { loai.set(v) },
                                "{t}"
                            }
                        }
                        button { class: "btn btn-sec btn-sm", disabled: dang_gui(), onclick: move |_| state.gui_don.set(None), "✕" }
                    }
                }
                div { class: "modal-body", style: "display:flex;flex-direction:column;gap:8px;",
                    match kh() {
                        None => rsx! { div { style: "color:#52606D;", "Đang đọc đơn và tệp…" } },
                        Some(Err(e)) => rsx! { div { style: "color:#B42318;", "{e}" } },
                        Some(Ok(k)) => rsx! {
                            if let Some(c) = &k.chan {
                                div { style: "background:#FEF3F2;color:#B42318;border-radius:6px;padding:8px 10px;", "{c}" }
                            }
                            if k.can_xac_nhan {
                                label { class: "chk", style: "background:#FFFAEB;color:#93370D;border-radius:6px;padding:8px 10px;",
                                    input { r#type: "checkbox", checked: tra_loi(), onchange: move |e| tra_loi.set(e.checked()) }
                                    span { "Đơn còn Câu hỏi - xác nhận. Tích nếu câu hỏi đã được trả lời." }
                                }
                            }
                            div { class: "field-label", "Tag" }
                            div { style: "display:flex;flex-wrap:wrap;gap:4px;align-items:center;",
                                for n in tag() {
                                    span { class: "pill pill-person",
                                        "@{n}"
                                        span {
                                            style: "cursor:pointer;color:#B42318;",
                                            title: "Bỏ tag",
                                            onclick: move |_| dat_tag(tag().into_iter().filter(|x| *x != n).collect()),
                                            "×"
                                        }
                                    }
                                }
                                if tag().is_empty() {
                                    span { style: "color:#B42318;font-size:12px;", "Chưa có người tag (bảng ở ⚙ → Nhân viên → Người phụ trách)" }
                                }
                                select {
                                    class: "input-ui",
                                    style: "width:170px;padding:3px 6px;",
                                    value: "",
                                    onchange: move |e| {
                                        let v = e.value();
                                        let mut t = tag();
                                        if !v.is_empty() && !t.contains(&v) {
                                            t.push(v);
                                            dat_tag(t);
                                        }
                                    },
                                    option { value: "", selected: true, "+ Thêm người" }
                                    for n in danh_ba {
                                        option { value: "{n}", "{n}" }
                                    }
                                }
                            }
                            div { class: "field-label", "Nội dung tin (người tag tự thêm ở đầu tin)" }
                            textarea { class: "input-ui", style: "min-height:110px;resize:vertical;", value: "{chu}", oninput: move |e| { loi.set(String::new()); chu.set(e.value()) } }
                            div { class: "field-label", if l == Loai::Check { "Đính vào chuỗi trao đổi ở kênh đơn" } else { "Đính vào đơn (phần đính kèm)" } }
                            div { style: "font-size:12.5px;", "🗜 {k.goi} " span { style: "color:#7B8794;", "— đóng gói lại khi bấm gửi" } }
                            div { class: "field-label", "Cột sẽ đổi trên đơn" }
                            if cot().is_empty() {
                                div { style: "color:#7B8794;font-size:12px;", "Cột đơn đã đúng, không đổi." }
                            }
                            for (ten, dong) in cot() {
                                {
                                    let chon = !bo().contains(&ten);
                                    rsx! {
                                        label { class: "chk",
                                            input {
                                                r#type: "checkbox",
                                                checked: chon,
                                                onchange: move |e| {
                                                    let mut b = bo();
                                                    b.retain(|x| *x != ten);
                                                    if !e.checked() { b.push(ten.clone()); }
                                                    bo.set(b);
                                                }
                                            }
                                            span { "{dong}" }
                                        }
                                    }
                                }
                            }
                        },
                    }
                    if !loi().is_empty() {
                        div { style: "color:#B42318;", "{loi}" }
                    }
                }
                div { class: "modal-foot",
                    button { class: "btn btn-sec", disabled: dang_gui(), onclick: move |_| state.gui_don.set(None), "Huỷ" }
                    button {
                        class: "btn",
                        disabled: dang_gui() || !matches!(&*kh.read(), Some(Ok(k)) if k.chan.is_none()),
                        onclick: move |_| {
                            let Some(Ok(k)) = kh() else { return };
                            let Some(gc) = (state.gc)() else { return };
                            if dang_gui() {
                                return;
                            }
                            if k.can_xac_nhan && !tra_loi() {
                                loi.set("Tích \"câu hỏi đã được trả lời\" trước khi gửi.".into());
                                return;
                            }
                            dang_gui.set(true);
                            loi.set(String::new());
                            // spawn_forever: đóng hộp hay chuyển màn không cắt ngang lúc đang gửi
                            spawn_forever(async move {
                                let chi: Vec<String> = cot().into_iter().map(|c| c.0).filter(|c| !bo().contains(c)).collect();
                                let mut dinh = da_dinh();
                                let r = gui(&gc, &k, &tag(), &chu(), &chi, tra_loi(), &mut dinh).await;
                                da_dinh.set(dinh);
                                dang_gui.set(false);
                                match r {
                                    Ok(v) => {
                                        let co_loi = v.iter().any(|x| x.starts_with('⚠'));
                                        state.bao(v.join(" · "), co_loi);
                                        state.gui_don.set(None);
                                    }
                                    Err(e) => loi.set(e),
                                }
                            });
                        },
                        if dang_gui() { "Đang gửi…" } else { "{nhan}" }
                    }
                }
            }
        }
    }
}
