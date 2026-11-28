use crate::gui::GuiState;
use crate::icons::{self, KoboyoIcon};
use dioxus::prelude::*;
use ohta_teams_ai::llm_client::{doc_cau_hinh_ai, doc_key_ai, doc_key_ling};
use ohta_teams_ai::pipeline::AiWorkspace;

#[component]
pub fn AiOverviewModal() -> Element {
    let mut state = use_context::<GuiState>();
    let ws = AiWorkspace::discover(None);
    let cfg = doc_cau_hinh_ai();
    let has_claude = !doc_key_ai(Some(&ws.goc_ohta), None).trim().is_empty();
    let has_ling = !doc_key_ling(Some(&ws.goc_ohta)).trim().is_empty();
    let snap = (state.ai_queue)().snapshot();

    let robot_color: &'static str = "#3F46B5";
    let term_color: &'static str = "#102A43";
    let don_open: Vec<_> = (state.don)()
        .into_iter()
        .filter(|d| !d.da_xong)
        .take(30)
        .collect();

    rsx! {
        div { class: "modal-backdrop",
            div { class: "modal modal-lg",
                div { class: "modal-head",
                    div { style: "display:flex;align-items:center;gap:8px;",
                        KoboyoIcon { d: icons::ROBOT, size: 16, color: robot_color }
                        span { "Phòng AI — Toàn cảnh 3 phòng & Hàng đợi" }
                    }
                    button { class: "btn btn-sec btn-sm", onclick: move |_| state.show_ai_overview.set(false), "✕" }
                }
                div { class: "modal-body",
                    div { style: "display:flex;gap:8px;flex-wrap:wrap;align-items:center;",
                        span { class: "badge-ai", "Nguồn: {cfg.nguon} ({cfg.model})" }
                        span { class: "badge-ai", if ws.la_may_admin() { "Máy Admin" } else { "Máy Thành viên" } }
                        span { class: "badge-ai", if has_claude { "Claude Key: OK" } else { "Claude Key: Thiếu" } }
                        span { class: "badge-ai", if has_ling { "Ling Key: OK" } else { "Ling Key: Thiếu" } }
                    }

                    div { class: "room-grid",
                        {room_card("Phòng 1 — Tiếp nhận", &snap.dang_chay_p1)}
                        {room_card("Phòng 2 — Đọc & Kiểm tra", &snap.dang_chay_p2)}
                        {room_card("Phòng 3 — Triển khai & DXF", &snap.dang_chay_p3)}
                    }

                    div { class: "card", style: "max-height:170px;overflow:auto;",
                        strong { "Mở nhanh Phòng AI theo đơn đang mở ({don_open.len()})" }
                        div { style: "display:flex;gap:6px;flex-wrap:wrap;margin-top:6px;",
                            for d in don_open {
                                {
                                    let did = d.id.clone();
                                    let dtitle = d.title.clone();
                                    rsx! {
                                        button {
                                            class: "btn btn-sec btn-sm",
                                            onclick: move |_| {
                                                state.show_ai_overview.set(false);
                                                state.ai_order_modal.set(Some((did.clone(), dtitle.clone())));
                                            },
                                            "{d.title}"
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "card", style: "display:flex;flex-direction:column;gap:6px;",
                        div { style: "display:flex;align-items:center;justify-content:space-between;",
                            div { style: "display:flex;align-items:center;gap:6px;font-weight:600;",
                                KoboyoIcon { d: icons::TERMINAL, size: 14, color: term_color }
                                span { "Nhật ký & Suy nghĩ AI ({snap.nhat_ky.len()} dòng)" }
                            }
                            button {
                                class: "btn btn-sec btn-sm",
                                onclick: move |_| (state.ai_queue)().xoa_suy_nghi(),
                                "Xoá suy nghĩ"
                            }
                        }
                        div { class: "log-console",
                            if !snap.suy_nghi.is_empty() {
                                div { style: "color:#A5B4FC;margin-bottom:6px;", "{snap.suy_nghi}" }
                            }
                            for line in snap.nhat_ky.iter().rev().take(50).rev() {
                                div {
                                    style: if line.la_loi { "color:#FCA5A5;" } else { "" },
                                    "[{line.thoi_gian}] [{line.phong}] ({line.so_don}) {line.noi_dung}"
                                }
                            }
                            if snap.nhat_ky.is_empty() && snap.suy_nghi.is_empty() {
                                "(Chưa có tác vụ AI nào chạy trong phiên này.)"
                            }
                        }
                    }
                }
            }
        }
    }
}

fn room_card(title: &str, active: &Option<ohta_teams_ai::queue::ViecAi>) -> Element {
    rsx! {
        div { class: "card", style: "display:flex;flex-direction:column;gap:4px;",
            strong { style: "font-size:12.5px;", "{title}" }
            if let Some(v) = active {
                span { class: "badge-ai", "{v.so_don} — {v.trang_thai}" }
                span { style: "font-size:11.5px;color:#52606D;", "{v.mo_ta} ({v.bat_dau_luc})" }
            } else {
                span { style: "font-size:12px;color:#7B8794;", "Đang rảnh" }
            }
        }
    }
}
