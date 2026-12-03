use crate::gui::{anh_data_uri, mo_ngoai, GuiState};
use crate::icons::{self, KoboyoIcon};
use dioxus::prelude::*;
use ohta_teams_ai::pipeline::{doc_chi_tiet_don, luu_trien_khai_don, AiWorkspace, ThuNhanhInfo};
use std::path::PathBuf;

#[component]
pub fn QuickLabModal() -> Element {
    let mut state = use_context::<GuiState>();
    let ws = AiWorkspace::discover(None);

    let mut tick = use_signal(|| 0u64);
    let mut selected_dir = use_signal(|| None::<PathBuf>);
    let mut busy = use_signal(|| false);
    let mut msg = use_signal(String::new);
    let mut err = use_signal(String::new);
    let mut ten_moi = use_signal(String::new);
    let mut prompt_refine = use_signal(String::new);

    let _ = tick();
    let list: Vec<ThuNhanhInfo> = ws.cac_lan_thu();
    if (selected_dir)().is_none() && !list.is_empty() {
        selected_dir.set(list.first().map(|x| x.thu_muc.clone()));
    }
    let cur = (selected_dir)()
        .and_then(|p| list.iter().find(|x| x.thu_muc == p).cloned());

    let flask_color: &'static str = "#3F46B5";
    let play_color: &'static str = "#FFFFFF";
    let sec_color: &'static str = "#102A43";

    rsx! {
        div { class: "modal-backdrop",
            div { class: "modal modal-xl",
                div { class: "modal-head",
                    div { style: "display:flex;align-items:center;gap:8px;",
                        KoboyoIcon { d: icons::FLASK, size: 16, color: flask_color }
                        span { "Thử nhanh 1 bản vẽ (05_AI/thu_nhanh)" }
                    }
                    button { class: "btn btn-sec btn-sm", onclick: move |_| state.show_quick_lab.set(false), "✕" }
                }
                div { class: "modal-body",
                    div { class: "card", style: "display:flex;gap:8px;align-items:center;flex-wrap:wrap;",
                        input {
                            class: "input-ui",
                            style: "width:210px;",
                            placeholder: "Tên lần thử (để trống = theo giờ)",
                            value: "{ten_moi}",
                            oninput: move |e| ten_moi.set(e.value()),
                        }
                        button {
                            class: "btn btn-sm",
                            disabled: (busy)(),
                            onclick: move |_| {
                                let label = (ten_moi)();
                                spawn(async move {
                                    let file = tokio::task::spawn_blocking(|| {
                                        rfd::FileDialog::new()
                                            .add_filter("Bản vẽ", &["png", "jpg", "jpeg", "pdf", "dxf"])
                                            .pick_file()
                                    }).await.ok().flatten();
                                    let ws_local = AiWorkspace::discover(None);
                                    let lbl = if label.trim().is_empty() { None } else { Some(label.as_str()) };
                                    match ws_local.tao_thu_nhanh(lbl, file.as_deref()) {
                                        Ok(info) => {
                                            selected_dir.set(Some(info.thu_muc.clone()));
                                            msg.set(format!("Đã tạo {}", info.ten));
                                            err.set(String::new());
                                        }
                                        Err(e) => err.set(e),
                                    }
                                    tick.set(tick().wrapping_add(1));
                                });
                            },
                            KoboyoIcon { d: icons::PLUS, size: 12, color: play_color }
                            span { "Tạo lần thử từ tệp..." }
                        }
                    }

                    if !(msg)().is_empty() { div { class: "banner-ok", "{msg}" } }
                    if !(err)().is_empty() { div { class: "banner-err", "{err}" } }

                    div { style: "display:grid;grid-template-columns:250px 1fr;gap:10px;flex:1;min-height:0;",
                        div { class: "card", style: "overflow:auto;display:flex;flex-direction:column;gap:4px;",
                            strong { "Danh sách ({list.len()})" }
                            for item in &list {
                                {
                                    let active = (selected_dir)().as_ref() == Some(&item.thu_muc);
                                    let dir_c = item.thu_muc.clone();
                                    let bg = if active { "#EEF2FF" } else { "transparent" };
                                    rsx! {
                                        div {
                                            style: "padding:6px 8px;border-radius:6px;cursor:pointer;background:{bg};font-size:12px;",
                                            onclick: move |_| selected_dir.set(Some(dir_c.clone())),
                                            "{item.ten}"
                                        }
                                    }
                                }
                            }
                        }

                        if let Some(info) = cur {
                            {
                                let d1 = info.thu_muc.clone();
                                let d2 = info.thu_muc.clone();
                                let d3 = info.thu_muc.clone();
                                let d4 = info.thu_muc.clone();
                                let ten1 = info.ten.clone();
                                let ten2 = info.ten.clone();
                                let mo_ta = ws.mo_ta_thu_nhanh(&info.thu_muc);
                                let bango_guess = info.py.as_ref()
                                    .and_then(|p| p.file_stem())
                                    .and_then(|s| s.to_str())
                                    .unwrap_or(&info.ten)
                                    .to_string();
                                let bango1 = bango_guess.clone();
                                let bango2 = bango_guess.clone();

                                rsx! {
                                    div { style: "display:flex;flex-direction:column;gap:8px;overflow:auto;",
                                        div { class: "card", style: "display:flex;gap:8px;flex-wrap:wrap;",
                                            button {
                                                class: "btn btn-sm",
                                                disabled: (busy)(),
                                                onclick: move |_| {
                                                    let dir = d1.clone();
                                                    let t = ten1.clone();
                                                    busy.set(true);
                                                    spawn(async move {
                                                        match AiWorkspace::discover(None).doc_ban_ve(&dir, &t, "", None).await {
                                                            Ok(ct) => msg.set(format!("Đọc xong {} tấm.", ct.tam.len())),
                                                            Err(e) => err.set(e),
                                                        }
                                                        busy.set(false);
                                                        tick.set(tick().wrapping_add(1));
                                                    });
                                                },
                                                "Đọc bản vẽ (AI)"
                                            }
                                            button {
                                                class: "btn btn-sec btn-sm",
                                                disabled: (busy)(),
                                                onclick: move |_| {
                                                    let dir = d2.clone();
                                                    let t = ten2.clone();
                                                    busy.set(true);
                                                    spawn(async move {
                                                        let res = tokio::task::spawn_blocking(move || {
                                                            let ws_l = AiWorkspace::discover(None);
                                                            let ct = doc_chi_tiet_don(&dir).ok_or_else(|| "Chưa có chi_tiet.json".to_string())?;
                                                            let tk = ws_l.tao_trien_khai(&dir, &t, &ct);
                                                            let _ = luu_trien_khai_don(&dir, &tk);
                                                            ws_l.ve_ban_ve(&dir, &t, &ct, &tk)
                                                        }).await;
                                                        match res {
                                                            Ok(Ok(kq)) => msg.set(format!("Vẽ xong {} DXF.", kq.dxf_files.len())),
                                                            Ok(Err(e)) => err.set(e),
                                                            Err(e) => err.set(e.to_string()),
                                                        }
                                                        busy.set(false);
                                                        tick.set(tick().wrapping_add(1));
                                                    });
                                                },
                                                "Triển khai & Vẽ DXF"
                                            }
                                            button {
                                                class: "btn btn-sec btn-sm",
                                                onclick: move |_| mo_ngoai(&d3.display().to_string()),
                                                KoboyoIcon { d: icons::FOLDER, size: 12, color: sec_color }
                                                span { "Mở thư mục" }
                                            }
                                        }
                                        pre { style: "background:#FFF;border:1px solid #D9E2EC;border-radius:6px;padding:8px;margin:0;font-size:12px;", "{mo_ta}" }
                                        div { style: "display:grid;grid-template-columns:1fr 1fr;gap:8px;",
                                            div { class: "card",
                                                strong { "Ảnh gốc" }
                                                if let Some(uri) = info.anh_goc.as_deref().and_then(anh_data_uri) {
                                                    img { class: "preview-img", src: "{uri}" }
                                                } else {
                                                    div { style: "color:#7B8794;padding:12px;", "(Không phải PNG/JPG hoặc chưa có)" }
                                                }
                                            }
                                            div { class: "card",
                                                strong { "DXF Render (PNG)" }
                                                if let Some(uri) = info.png.as_deref().and_then(anh_data_uri) {
                                                    img { class: "preview-img", src: "{uri}" }
                                                } else {
                                                    div { style: "color:#7B8794;padding:12px;", "Chưa render PNG." }
                                                }
                                            }
                                        }
                                        div { class: "card", style: "display:flex;gap:8px;align-items:center;",
                                            input {
                                                class: "input-ui",
                                                style: "flex:1;",
                                                placeholder: "Yêu cầu tinh chỉnh {bango1}.py...",
                                                value: "{prompt_refine}",
                                                oninput: move |e| prompt_refine.set(e.value()),
                                            }
                                            button {
                                                class: "btn btn-sm",
                                                disabled: (busy)(),
                                                onclick: move |_| {
                                                    let dir = d4.clone();
                                                    let bg = bango1.clone();
                                                    let pr = (prompt_refine)();
                                                    busy.set(true);
                                                    spawn(async move {
                                                        match AiWorkspace::discover(None).tinh_chinh_tam(&dir, &bg, &pr, None).await {
                                                            Ok(kq) => msg.set(kq.giai_thich),
                                                            Err(e) => err.set(e),
                                                        }
                                                        busy.set(false);
                                                        tick.set(tick().wrapping_add(1));
                                                    });
                                                },
                                                "Tinh chỉnh"
                                            }
                                            button {
                                                class: "btn btn-sec btn-sm",
                                                onclick: move |_| {
                                                    match AiWorkspace::discover(None).hoan_tac_tam(&info.thu_muc, &bango2) {
                                                        Ok(true) => msg.set("Đã hoàn tác.".into()),
                                                        Ok(false) => err.set("Chưa có backup.".into()),
                                                        Err(e) => err.set(e),
                                                    }
                                                },
                                                "Hoàn tác"
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            div { class: "card", "Chưa có lần thử nhanh nào. Chọn tệp để bắt đầu!" }
                        }
                    }
                }
            }
        }
    }
}
