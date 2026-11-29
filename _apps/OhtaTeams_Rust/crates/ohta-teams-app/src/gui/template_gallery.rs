use crate::gui::{anh_data_uri, mo_ngoai, GuiState};
use crate::icons::{self, KoboyoIcon};
use dioxus::prelude::*;
use ohta_teams_ai::pipeline::AiWorkspace;
use serde_json::{json, Map, Value};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
struct MauItem {
    ten: String,
    mo_ta: String,
    nguon: String,
    /// tên + mô tả viết thường, để lọc khi gõ không phải tính lại
    khoa_tim: String,
}

/// Kiểm Python + danh sách mẫu. Mỗi bước chạy Python (~0.4 s / lần), nên chỉ gọi ở luồng nền, một lần khi mở
/// cửa sổ và sau khi cài ezdxf — không gọi trong thân component (thân component chạy lại ở từng phím gõ).
fn nap_thu_vien() -> (Result<(String, bool), String>, Vec<MauItem>) {
    let ws = AiWorkspace::discover(None);
    let py = ws.kiem_python();
    let mau = ws
        .danh_sach_mau()
        .ok()
        .and_then(|v| match v {
            Value::Array(a) => Some(a),
            Value::Object(ref m) => m.get("mau").and_then(|a| a.as_array()).cloned(),
            _ => None,
        })
        .unwrap_or_default()
        .into_iter()
        .filter_map(|item| {
            let ten = item.get("ten")?.as_str()?.to_string();
            let mo_ta = item.get("mo_ta").and_then(|v| v.as_str()).unwrap_or("").to_string();
            Some(MauItem {
                khoa_tim: format!("{ten} {mo_ta}").to_lowercase(),
                ten,
                mo_ta,
                nguon: item.get("nhom").or_else(|| item.get("nguon")).and_then(|v| v.as_str()).unwrap_or("thu_vien").to_string(),
            })
        })
        .collect();
    (py, mau)
}

#[component]
pub fn TemplateGalleryModal() -> Element {
    let mut state = use_context::<GuiState>();

    let mut loc = use_signal(String::new);
    let mut chon = use_signal(|| "4canh".to_string());
    let mut x_val = use_signal(|| "300".to_string());
    let mut y_val = use_signal(|| "200".to_string());
    let mut extra_json = use_signal(|| "{}".to_string());
    let mut anh = use_signal(|| None::<String>);
    let mut out_dir_cur = use_signal(|| None::<PathBuf>);
    let mut msg = use_signal(String::new);
    let mut err = use_signal(String::new);
    let mut dang_ve = use_signal(|| false);
    let mut dang_cai = use_signal(|| false);
    let mut lan_nap = use_signal(|| 0u64);

    // nạp ở luồng nền: chỉ chạy lại khi lan_nap đổi (mở cửa sổ, cài xong ezdxf)
    let thu_vien = use_resource(move || async move {
        let _ = lan_nap();
        tokio::task::spawn_blocking(nap_thu_vien).await.unwrap_or_else(|e| (Err(e.to_string()), Vec::new()))
    });

    let tpl_color: &'static str = "#3F46B5";
    let play_color: &'static str = "#FFFFFF";
    let du_lieu = thu_vien.read().clone();
    let tu_khoa = loc().trim().to_lowercase();
    let (py_info, templates): (Option<Result<(String, bool), String>>, Vec<MauItem>) = match du_lieu {
        Some((py, mau)) => (Some(py), mau),
        None => (None, Vec::new()),
    };
    let hien: Vec<&MauItem> = templates.iter().filter(|t| tu_khoa.is_empty() || t.khoa_tim.contains(&tu_khoa)).collect();

    rsx! {
        div { class: "modal-backdrop",
            div { class: "modal modal-xl",
                div { class: "modal-head",
                    div { style: "display:flex;align-items:center;gap:8px;",
                        KoboyoIcon { d: icons::TEMPLATE, size: 16, color: tpl_color }
                        span { "Thư viện mẫu vẽ ve_dxf ({templates.len()} mẫu)" }
                    }
                    button { class: "btn btn-sec btn-sm", onclick: move |_| state.show_templates.set(false), "✕" }
                }
                div { class: "modal-body",
                    div { class: "card", style: "display:flex;gap:10px;align-items:center;flex-wrap:wrap;",
                        match &py_info {
                            None => rsx! { span { style: "color:#52606D;", "Đang kiểm Python và nạp thư viện mẫu…" } },
                            Some(Ok((py, true))) => rsx! { span { class: "badge-ai", "Python OK ({py}) · ezdxf sẵn sàng" } },
                            Some(Ok((py, false))) => rsx! {
                                span { style: "color:#B42318;", "Python ({py}) chưa có ezdxf" }
                                button {
                                    class: "btn btn-sm",
                                    disabled: dang_cai(),
                                    onclick: move |_| {
                                        dang_cai.set(true);
                                        spawn(async move {
                                            let r = tokio::task::spawn_blocking(|| AiWorkspace::discover(None).cai_ezdxf()).await.unwrap_or_else(|e| Err(e.to_string()));
                                            match r {
                                                Ok(_) => {
                                                    msg.set("Đã cài xong ezdxf.".into());
                                                    lan_nap.set(lan_nap().wrapping_add(1));
                                                }
                                                Err(e) => err.set(e),
                                            }
                                            dang_cai.set(false);
                                        });
                                    },
                                    if dang_cai() { "Đang cài ezdxf…" } else { "Cài ezdxf" }
                                }
                            },
                            Some(Err(e)) => rsx! { span { style: "color:#B42318;", "{e}" } },
                        }
                        input {
                            class: "input-ui",
                            style: "flex:1;min-width:180px;",
                            placeholder: "Tìm tên / mô tả mẫu...",
                            value: "{loc}",
                            oninput: move |e| loc.set(e.value()),
                        }
                    }

                    if !(msg)().is_empty() { div { class: "banner-ok", "{msg}" } }
                    if !(err)().is_empty() { div { class: "banner-err", "{err}" } }

                    div { style: "display:grid;grid-template-columns:1.2fr 1fr;gap:10px;flex:1;min-height:0;",
                        div { style: "overflow:auto;",
                            div { class: "template-grid",
                                for t in hien {
                                    {
                                        let active = (chon)() == t.ten;
                                        let ten_c = t.ten.clone();
                                        rsx! {
                                            div {
                                                key: "{t.ten}",
                                                class: if active { "template-card active" } else { "template-card" },
                                                onclick: move |_| chon.set(ten_c.clone()),
                                                strong { style: "font-size:12.5px;", "{t.ten}" }
                                                span { class: "badge-ai", "{t.nguon}" }
                                                span { style: "font-size:11.5px;color:#52606D;", "{t.mo_ta}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        div { class: "card", style: "display:flex;flex-direction:column;gap:8px;overflow:auto;",
                            strong { "Vẽ thử mẫu: {(chon)()}" }
                            div { style: "display:flex;gap:8px;align-items:center;",
                                label { "W/X:" }
                                input { class: "input-ui", style: "width:90px;", value: "{x_val}", oninput: move |e| x_val.set(e.value()) }
                                label { "H/Y:" }
                                input { class: "input-ui", style: "width:90px;", value: "{y_val}", oninput: move |e| y_val.set(e.value()) }
                            }
                            label { class: "field-label", "Tham số JSON bổ sung" }
                            input { class: "input-ui", value: "{extra_json}", oninput: move |e| extra_json.set(e.value()) }
                            div { style: "display:flex;gap:8px;",
                                button {
                                    class: "btn btn-sm",
                                    disabled: dang_ve(),
                                    onclick: move |_| {
                                        let mut map: Map<String, Value> = serde_json::from_str::<Value>(&(extra_json)())
                                            .ok()
                                            .and_then(|v| v.as_object().cloned())
                                            .unwrap_or_default();
                                        if let Ok(xv) = (x_val)().trim().parse::<f64>() {
                                            map.insert("W".into(), json!(xv));
                                            map.insert("x".into(), json!(xv));
                                        }
                                        if let Ok(yv) = (y_val)().trim().parse::<f64>() {
                                            map.insert("H".into(), json!(yv));
                                            map.insert("y".into(), json!(yv));
                                        }
                                        let mau = (chon)();
                                        let dir = std::env::temp_dir().join(format!("ohta_tpl_ui_{mau}"));
                                        let json_str = serde_json::to_string(&Value::Object(map)).unwrap_or_else(|_| "{}".into());
                                        dang_ve.set(true);
                                        err.set(String::new());
                                        spawn(async move {
                                            // Python vẽ DXF + PNG (vài giây): luồng nền, ảnh đọc + mã hoá một lần ở đây
                                            let d2 = dir.clone();
                                            let r = tokio::task::spawn_blocking(move || {
                                                AiWorkspace::discover(None)
                                                    .ve_thu_mau(&mau, &json_str, &d2)
                                                    .map(|(dxf, png, _)| (dxf, png.as_deref().and_then(anh_data_uri)))
                                            })
                                            .await
                                            .unwrap_or_else(|e| Err(e.to_string()));
                                            match r {
                                                Ok((dxf, uri)) => {
                                                    anh.set(uri);
                                                    out_dir_cur.set(Some(dir));
                                                    msg.set(format!("Vẽ thử xong: {}", dxf.map(|p| p.display().to_string()).unwrap_or_default()));
                                                }
                                                Err(e) => err.set(e),
                                            }
                                            dang_ve.set(false);
                                        });
                                    },
                                    KoboyoIcon { d: icons::PLAY, size: 12, color: play_color }
                                    span { if dang_ve() { "Đang vẽ…" } else { "Vẽ thử mẫu" } }
                                }
                                if let Some(ref dir) = (out_dir_cur)() {
                                    {
                                        let d = dir.display().to_string();
                                        rsx! {
                                            button {
                                                class: "btn btn-sec btn-sm",
                                                onclick: move |_| mo_ngoai(&d),
                                                "Mở thư mục kết quả"
                                            }
                                        }
                                    }
                                }
                            }
                            if let Some(uri) = anh() {
                                img { class: "preview-img", src: "{uri}" }
                            } else {
                                div { style: "padding:24px;text-align:center;color:#7B8794;", "Bấm \"Vẽ thử mẫu\" để xem trước hình DXF." }
                            }
                        }
                    }
                }
            }
        }
    }
}
