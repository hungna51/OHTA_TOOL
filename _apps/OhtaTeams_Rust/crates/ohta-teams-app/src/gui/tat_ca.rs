use super::{mo_don_o, GuiState};
use dioxus::prelude::*;
use ohta_teams_core::config;
use ohta_teams_core::models::DonTeams;
use ohta_teams_core::table_rules::khop_tim;

pub fn dong_tat_ca(state: GuiState) -> Vec<(usize, String, DonTeams)> {
    let ten = |o: usize| config::o_danh_sach(o).map(|x| x.1).unwrap_or_default();
    let o_xem = (state.o_xem)();
    let mut kq: Vec<(usize, String, DonTeams)> = (state.don)().into_iter().map(|d| (o_xem, ten(o_xem), d)).collect();
    for n in (state.ds_nen)() {
        let t = ten(n.o);
        kq.extend(n.don.into_iter().map(|d| (n.o, t.clone(), d)));
    }
    kq.sort_by(|a, b| a.2.da_xong.cmp(&b.2.da_xong).then(a.2.han.cmp(&b.2.han)));
    kq
}

#[component]
pub fn TatCaKenhView() -> Element {
    let state = use_context::<GuiState>();
    let mut tim = use_signal(String::new);
    let mut ca_xong = use_signal(|| false);
    let kw = tim();
    let dong: Vec<(usize, String, DonTeams)> =
        dong_tat_ca(state).into_iter().filter(|x| (ca_xong() || !x.2.da_xong) && khop_tim(&x.2, &kw)).collect();
    let so = dong.len();
    rsx! {
        div { class: "card toolbar",
            div { class: "filter-row",
                div { class: "filter-left",
                    div { class: "search-box",
                        input { class: "input-ui", placeholder: "Tìm mã đơn / nội dung trong mọi kênh…", value: "{kw}", oninput: move |e| tim.set(e.value()) }
                    }
                    label { class: "chk",
                        input { r#type: "checkbox", checked: ca_xong(), onchange: move |e| ca_xong.set(e.checked()) }
                        span { "Hiện cả đơn đã xong" }
                    }
                }
                div { class: "filter-right", span { "{so} dòng" } }
            }
        }
        div { class: "table-wrap",
            table { class: "don-tbl",
                thead {
                    tr {
                        th { "Mã" }
                        th { "Kênh" }
                        th { "Hạn" }
                        th { "Trạng thái" }
                        th { "Triển khai" }
                        th { "Check" }
                    }
                }
                tbody {
                    for (o, kenh, d) in dong {
                        {
                            let id = d.id.clone();
                            let han = d.han.map(|h| h.format("%d/%m").to_string()).unwrap_or_default();
                            let tt = if d.trang_thai.is_empty() { d.status_jp.clone() } else { d.trang_thai.clone() };
                            rsx! {
                                tr {
                                    class: "don-row",
                                    style: "cursor:pointer;",
                                    onclick: move |_| { let id = id.clone(); spawn(async move { mo_don_o(state, o, id).await; }); },
                                    td { "{d.title}" }
                                    td { "{kenh}" }
                                    td { "{han}" }
                                    td { "{tt}" }
                                    td { "{d.trien_khai}" }
                                    td { "{d.check}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
