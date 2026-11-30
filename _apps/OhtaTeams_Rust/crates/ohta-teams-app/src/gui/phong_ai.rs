//! Màn Phòng AI ba cột: thư mục đơn · thông tin đơn và ba bước · hội thoại đơn. Chỉ làm trên đơn đã có thư mục.

use std::path::PathBuf;

use crate::gui::khung_phai::KhungKeo;
use crate::gui::tro_ly_pane::{DonHoiThoai, TroLyPane};
use crate::gui::{ai_room::AiRoomPane, chat_pane::ChatPane, order_detail::OrderDetailView, GuiState, Screen};
use dioxus::prelude::*;
use ohta_teams_core::config;
use ohta_teams_core::parse_graph::bo_dau;
use ohta_teams_core::DonTeams;

/// (nhãn, bước 1–3 của Phòng AI nếu là tab bước)
const TAB: &[(&str, Option<usize>)] = &[("Thông tin", None), ("Tiếp nhận", Some(1)), ("Đọc và QC", Some(2)), ("Triển khai", Some(3)), ("Trao đổi Teams", None)];
const TAB_TEAMS: usize = 4;

/// Đơn có thư mục ngay trong Thư mục đơn, theo hạn. `xong`: cả đơn đã xong.
fn loc_don(don: &[DonTeams], co_tm: impl Fn(&str) -> bool, xong: bool, loc: &str) -> Vec<DonTeams> {
    let q = bo_dau(loc);
    let mut v: Vec<DonTeams> = don.iter().filter(|d| (xong || !d.da_xong) && bo_dau(&d.title).contains(&q) && co_tm(&d.title)).cloned().collect();
    v.sort_by_key(|d| (d.han.is_none(), d.han, d.title.clone()));
    v
}

#[component]
pub fn PhongAiView(don_id: Option<String>) -> Element {
    let mut state = use_context::<GuiState>();
    let mut loc = use_signal(String::new);
    let mut xong = use_signal(|| false);
    let mut tab = use_signal(|| 0usize);
    // tab Teams chỉ tải chuỗi trao đổi khi được mở lần đầu, sau đó giữ để không mất chữ đang gõ
    let mut teams_cua = use_signal(String::new);
    let mut mo_trai = use_signal(|| config::doc_reg("pa_trai", "1") == "1");
    let mut mo_phai = use_signal(|| config::doc_reg("pa_phai", "1") == "1");
    let rong_phai = use_signal(|| config::doc_reg("pa_phai_rong", "420").parse().unwrap_or(420u32));

    let goc = PathBuf::from(config::thu_muc_goc().trim());
    let co_tm = |t: &str| !t.trim().is_empty() && goc.join(t).is_dir();
    let don = (state.don)();
    let mut ds = loc_don(&don, co_tm, xong(), &loc());
    let tong = ds.len();
    ds.truncate(300);
    let chon = don_id.as_ref().and_then(|id| don.iter().find(|d| &d.id == id)).filter(|d| co_tm(&d.title)).cloned();
    if tab() == TAB_TEAMS {
        if let Some(d) = chon.as_ref().filter(|d| d.id != *teams_cua.peek()) {
            teams_cua.set(d.id.clone());
        }
    }
    let hoi = (state.hoi_thoai)();
    let dang_mo = chon.as_ref().map(|d| (d.id.clone(), d.title.clone()));
    let chon_don = use_callback(move |id: String| {
        // bước 1–3 chạy trong khung đang mở: đổi đơn giữa chừng là mất lượt AI
        if let Some((cu, ma)) = &dang_mo {
            let s = (state.ai_queue)().snapshot();
            if *cu != id && [s.dang_chay_p1, s.dang_chay_p2, s.dang_chay_p3].into_iter().flatten().any(|v| v.so_don == *ma) {
                state.bao(format!("Đơn {ma} đang chạy một bước AI, đợi xong rồi chuyển đơn."), true);
                return;
            }
        }
        state.detail_editing_col.set(None);
        state.screen.set(Screen::PhongAi(Some(id)));
        state.detail_tick.set((state.detail_tick)().wrapping_add(1));
    });
    rsx! {
        div { style: "flex:1;display:flex;min-height:0;min-width:0;background:#FFF;border:1px solid #D9E2EC;border-radius:8px;overflow:hidden;",
            if mo_trai() {
                div { style: "width:210px;flex-shrink:0;display:flex;flex-direction:column;border-right:1px solid #E4E7EB;min-height:0;",
                    div { style: "display:flex;align-items:center;gap:4px;padding:7px 8px;border-bottom:1px solid #E4E7EB;",
                        strong { style: "flex:1;", "Thư mục đơn" }
                        button { class: "btn btn-sec btn-sm", title: "Hàng đợi và nhật ký AI", onclick: move |_| state.show_ai_overview.set(true), "≡" }
                        button { class: "btn btn-sec btn-sm", title: "Ẩn cột", onclick: move |_| { config::ghi_reg("pa_trai", "0"); mo_trai.set(false) }, "‹" }
                    }
                    div { style: "padding:6px 8px;display:flex;flex-direction:column;gap:5px;border-bottom:1px solid #F0F4F8;",
                        input { class: "input-ui", placeholder: "Lọc mã đơn…", value: "{loc}", oninput: move |e| loc.set(e.value()) }
                        label { class: "chk", style: "font-size:11.5px;",
                            input { r#type: "checkbox", checked: xong(), onchange: move |e| xong.set(e.checked()) }
                            span { "Cả đơn đã xong" }
                        }
                    }
                    div { style: "flex:1;overflow:auto;",
                        if !goc.is_dir() {
                            div { style: "padding:12px;color:#B42318;font-size:12px;", "Chưa đặt Thư mục đơn (⚙ → Thư mục đơn)." }
                        } else if ds.is_empty() {
                            div { style: "padding:12px;color:#7B8794;font-size:12px;", "Không có đơn nào có thư mục trên máy." }
                        }
                        for d in ds {
                            {
                                let t = hoi.get(&d.id).cloned().unwrap_or_default();
                                let la = don_id.as_deref() == Some(d.id.as_str());
                                let id = d.id.clone();
                                let tk = ohta_teams_core::biet_danh::hien_ds(&d.trien_khai);
                                let phu = [tk, d.han.map(|h| h.format("%d/%m").to_string()).unwrap_or_default()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ");
                                let mau = crate::gui::khung_phai::mau_cham(&d);
                                let nen = if la { "#EEF2FF" } else { "#FFFFFF" };
                                rsx! {
                                    div {
                                        key: "{d.id}",
                                        class: "cay-dong",
                                        style: "display:flex;align-items:center;gap:6px;padding:5px 8px;cursor:pointer;border-left:3px solid {mau};background:{nen};margin:1px 0;",
                                        title: "{d.title} {d.trang_thai}",
                                        onclick: move |_| chon_don.call(id.clone()),
                                        div { style: "flex:1;min-width:0;",
                                            div { style: "font-weight:700;", "{d.title}" }
                                            div { style: "color:#7B8794;font-size:11px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;", "{phu}" }
                                        }
                                        if t.dang {
                                            span { style: "color:#B54708;", title: "AI đang làm", "●" }
                                        } else if t.cho_duyet() {
                                            span { style: "color:#B42318;", title: "Chờ bạn duyệt", "!" }
                                        } else if !t.dong.is_empty() {
                                            span { title: "Có hội thoại", "💬" }
                                        }
                                    }
                                }
                            }
                        }
                        if tong > 300 {
                            div { style: "padding:6px 10px;color:#7B8794;font-size:11.5px;", "Hiện 300 / {tong} đơn, gõ lọc để thu hẹp." }
                        }
                    }
                }
            } else {
                button { class: "btn btn-sec btn-sm", style: "border-radius:0;", title: "Hiện thư mục đơn", onclick: move |_| { config::ghi_reg("pa_trai", "1"); mo_trai.set(true) }, "›" }
            }
            if let Some(d) = chon {
                div { style: "flex:1;min-width:0;display:flex;flex-direction:column;min-height:0;",
                    div { style: "display:flex;gap:4px;padding:6px 8px;border-bottom:1px solid #E4E7EB;align-items:center;flex-wrap:wrap;",
                        for (i, (nhan, _)) in TAB.iter().enumerate() {
                            button { class: if tab() == i { "tab-btn active" } else { "tab-btn" }, onclick: move |_| tab.set(i), "{nhan}" }
                        }
                    }
                    // giữ các tab trong cây, chỉ ẩn: chuyển tab không mất bản nháp, không cắt bước AI đang chạy
                    div { style: if tab() == 0 { "flex:1;min-height:0;display:flex;flex-direction:column;padding:8px;" } else { "display:none;" },
                        OrderDetailView { don_id: d.id.clone(), nhung: true }
                    }
                    div { style: if TAB[tab()].1.is_some() { "flex:1;min-height:0;overflow:auto;padding:8px;" } else { "display:none;" },
                        AiRoomPane { key: "{d.id}", don_id: d.id.clone(), title: d.title.clone(), phong: Some(TAB[tab()].1.unwrap_or(1)) }
                    }
                    div { style: if tab() == TAB_TEAMS { "flex:1;min-height:0;display:flex;flex-direction:column;padding:8px;" } else { "display:none;" },
                        if teams_cua() == d.id {
                            ChatPane { key: "{d.id}", don_id: d.id.clone() }
                        }
                    }
                }
                if mo_phai() {
                    KhungKeo { rong: rong_phai, khoa: "pa_phai_rong",
                        TroLyPane {
                            key: "{d.id}",
                            don: Some(DonHoiThoai { id: d.id.clone(), ma: d.title.clone(), tm: goc.join(&d.title) }),
                            on_an: move |_| { config::ghi_reg("pa_phai", "0"); mo_phai.set(false) },
                        }
                    }
                } else {
                    button { class: "btn btn-sec btn-sm", style: "border-radius:0;", title: "Hiện hội thoại đơn", onclick: move |_| { config::ghi_reg("pa_phai", "1"); mo_phai.set(true) }, "‹" }
                }
            } else {
                div { style: "flex:1;display:flex;align-items:center;justify-content:center;color:#7B8794;padding:20px;text-align:center;",
                    if don_id.is_some() { "Đơn này chưa có thư mục trên máy. Mở chi tiết đơn, bấm Thư mục để tạo." } else { "Chọn một đơn ở cột trái." }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chi_don_co_thu_muc() {
        let d = |t: &str, xong: bool, ngay: Option<i64>| DonTeams {
            id: t.into(),
            title: t.into(),
            da_xong: xong,
            han: ngay.and_then(|s| chrono::DateTime::from_timestamp(s * 86400, 0)).map(|x| x.with_timezone(&chrono::Local)),
            ..Default::default()
        };
        let ds = [d("100003", false, None), d("100002", false, Some(2)), d("100001", false, Some(1)), d("100004", true, Some(1)), d("100005", false, Some(1))];
        let ten = |v: Vec<DonTeams>| v.into_iter().map(|x| x.title).collect::<Vec<_>>();
        let co = |t: &str| t != "100005";
        assert_eq!(ten(loc_don(&ds, co, false, "")), ["100001", "100002", "100003"]);
        assert_eq!(ten(loc_don(&ds, co, true, "00004")), ["100004"]);
    }
}
