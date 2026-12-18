
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::gui::{mo_don_o, mo_ngoai, GuiState, Screen};
use dioxus::prelude::*;
use ohta_teams_core::config;
use ohta_teams_core::parse_graph::bo_dau;
use ohta_teams_core::DonTeams;

#[component]
pub fn KhungKeo(rong: Signal<u32>, khoa: &'static str, children: Element) -> Element {
    let mut rong = rong;
    let mut keo = use_signal(|| None::<(f64, u32)>);
    let w = rong();
    rsx! {
        div { style: "width:{w}px;flex-shrink:0;display:flex;background:#FAFBFF;border-left:1px solid #D9E2EC;min-height:0;",
            div {
                style: "width:5px;cursor:col-resize;flex-shrink:0;",
                title: "Kéo để đổi bề rộng",
                onmousedown: move |e| keo.set(Some((e.client_coordinates().x, rong()))),
            }
            if keo().is_some() {
                div {
                    style: "position:fixed;inset:0;z-index:2000;cursor:col-resize;",
                    onmousemove: move |e| {
                        if let Some((x0, w0)) = keo() {
                            rong.set((w0 as f64 + x0 - e.client_coordinates().x).clamp(240.0, 900.0) as u32);
                        }
                    },
                    onmouseup: move |_| {
                        keo.set(None);
                        config::ghi_reg(khoa, &rong().to_string());
                    },
                }
            }
            div { style: "flex:1;min-width:0;min-height:0;display:flex;flex-direction:column;", {children} }
        }
    }
}

fn bieu_tuong(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref() {
        Some("dxf" | "dwg") => "📐",
        Some("pdf") => "📕",
        Some("csv" | "xlsx" | "xls") => "📊",
        Some("png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "tif" | "tiff") => "🖼",
        Some("zip" | "7z" | "rar") => "🗜",
        Some("json" | "md" | "txt") => "📝",
        _ => "📄",
    }
}

pub fn mau_cham(d: &DonTeams) -> &'static str {
    match ohta_teams_core::table_rules::mau_dong(d, chrono::Local::now().date_naive()) {
        Some("hong") => "#E11D48",
        Some("do") => "#DC2626",
        Some("vang") => "#D97706",
        Some("xanh") => "#0284C7",
        _ => "#94A3B8",
    }
}

fn con_cua(p: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect();
    v.sort_by_key(|x| (!x.is_dir(), x.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default()));
    v
}

#[component]
pub fn CayDon() -> Element {
    let mut state = use_context::<GuiState>();
    let mut mo = use_signal(HashSet::<PathBuf>::new);
    let mut loc = use_signal(String::new);
    let mut tat_ca = use_signal(|| false);
    let mut tick = use_signal(|| 0u32);
    let mut last_detail = use_signal(|| None::<String>);
    let _ = tick();
    let goc = PathBuf::from(config::thu_muc_goc().trim());
    let detail_don: Option<DonTeams> = match (state.screen)() {
        Screen::Detail(id) => (state.don.peek())
            .iter()
            .find(|x| x.id == id)
            .cloned()
            .or_else(|| state.ds_nen.peek().iter().flat_map(|n| n.don.iter()).find(|x| x.id == id).cloned()),
        _ => None,
    };
    use_effect(move || {
        let cur = match (state.screen)() {
            Screen::Detail(id) => Some(id),
            _ => None,
        };
        if *last_detail.peek() == cur {
            return;
        }
        last_detail.set(cur.clone());
        match cur {
            Some(id) => {
                let d = (state.don.peek())
                    .iter()
                    .find(|x| x.id == id)
                    .cloned()
                    .or_else(|| state.ds_nen.peek().iter().flat_map(|n| n.don.iter()).find(|x| x.id == id).cloned());
                if let Some(d) = d {
                    let ma = d.title.trim().to_string();
                    loc.set(ma.clone());
                    let p = PathBuf::from(config::thu_muc_goc().trim()).join(&ma);
                    if p.is_dir() {
                        let mut m = mo.peek().clone();
                        m.insert(p);
                        mo.set(m);
                    }
                }
            }
            None => {
                loc.set(String::new());
            }
        }
    });
    let don: Vec<DonTeams> = crate::gui::du_lieu_o(state, 0).map(|x| x.2).unwrap_or_default();
    let theo_ten: HashMap<String, DonTeams> = don.iter().map(|d| (d.title.clone(), d.clone())).collect();
    let q = bo_dau(&loc());
    let mut ds: Vec<(PathBuf, Option<DonTeams>)> = if !goc.is_dir() {
        Vec::new()
    } else if tat_ca() {
        con_cua(&goc).into_iter().filter(|p| p.is_dir()).map(|p| {
            let ten = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let d = theo_ten.get(&ten).cloned();
            (p, d)
        }).collect()
    } else {
        let mut v: Vec<DonTeams> = don.iter().filter(|d| !d.da_xong).cloned().collect();
        v.sort_by_key(|d| (d.han.is_none(), d.han));
        v.into_iter().map(|d| (goc.join(&d.title), Some(d))).filter(|(p, _)| p.is_dir()).collect()
    };
    if let Some(d) = detail_don {
        let p = goc.join(d.title.trim());
        if p.is_dir() && !ds.iter().any(|(x, _)| x == &p) {
            ds.insert(0, (p, Some(d)));
        }
    }
    if !q.is_empty() {
        ds.retain(|(p, _)| bo_dau(&p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()).contains(&q));
    }
    let tong = ds.len();
    ds.truncate(500);
    rsx! {
        div { style: "display:flex;align-items:center;justify-content:space-between;padding:8px 10px;border-bottom:1px solid #E4E7EB;background:#fff;",
            strong { style: "font-size:13px;", "📁 Đơn" }
            div { style: "display:flex;gap:4px;",
                button { class: "btn btn-sec btn-sm", title: "Đọc lại thư mục", onclick: move |_| tick.set(tick() + 1), "↻" }
                button { class: "btn btn-sec btn-sm", title: "Thu gọn hết", onclick: move |_| mo.set(HashSet::new()), "⊟" }
                button { class: "btn btn-sec btn-sm", onclick: move |_| state.show_cay.set(false), "×" }
            }
        }
        div { style: "padding:6px 8px;display:flex;gap:6px;align-items:center;border-bottom:1px solid #F0F4F8;",
            input { class: "input-ui", style: "flex:1;padding:3px 8px;font-size:12.5px;", placeholder: "Lọc mã đơn…", value: "{loc}", oninput: move |e| loc.set(e.value()) }
            label { class: "chk", style: "font-size:11.5px;white-space:nowrap;",
                input { r#type: "checkbox", checked: tat_ca(), onchange: move |e| tat_ca.set(e.checked()) }
                span { "Tất cả thư mục" }
            }
        }
        div { style: "flex:1;overflow:auto;padding:4px 0;font-size:12.5px;user-select:none;",
            if !goc.is_dir() {
                div { style: "padding:12px;color:#B42318;font-size:12px;", "Chưa đặt Thư mục đơn (⚙ → Thư mục đơn)." }
            } else if ds.is_empty() {
                div { style: "padding:12px;color:#7B8794;font-size:12px;", if tat_ca() { "Không có thư mục khớp." } else { "Không có đơn chưa xong nào có thư mục trên máy." } }
            }
            for (p, d) in ds {
                {dong_don(state, mo, p, d)}
            }
            if tong > 500 {
                div { style: "padding:6px 12px;color:#7B8794;font-size:11.5px;", "Hiện 500 / {tong} thư mục — gõ lọc để thu hẹp." }
            }
        }
    }
}

fn tham_so_chon(p: &Path) -> String {
    format!("/select,\"{}\"", p.display().to_string().replace('/', "\\"))
}

fn nut_dong(mut state: GuiState, p: PathBuf) -> Element {
    let (p1, p2) = (p.clone(), p.clone());
    rsx! {
        span { class: "cay-nut",
            span {
                title: "Mở trong Explorer",
                onclick: move |e| {
                    e.stop_propagation();
                    if p1.is_dir() {
                        mo_ngoai(&p1.display().to_string());
                    } else {
                        use std::os::windows::process::CommandExt;
                        let _ = std::process::Command::new("explorer").raw_arg(tham_so_chon(&p1)).spawn();
                    }
                },
                "📂"
            }
            span {
                title: "Gửi đường dẫn sang 💬 Trợ lý",
                onclick: move |e| {
                    e.stop_propagation();
                    state.tro_ly_chen.set(Some(format!("\"{}\"", p2.display())));
                    state.show_tro_ly.set(true);
                },
                "💬"
            }
        }
    }
}

const BUOC: [&str; 5] = ["Chờ…", "CAP", "Gộp repeat", "Zip", "Gửi"];

/// Thanh tiến độ cạnh tên thư mục đơn khi đang CAP / gửi nền; lỗi thì hiện đỏ, bấm để xem.
fn thanh_tien_do(mut state: GuiState, p: PathBuf) -> Element {
    let Some(t) = (state.tien_do_don)().get(&p).cloned() else { return rsx! {} };
    if let Some(l) = t.loi.clone() {
        let p2 = p.clone();
        let viec = t.viec.clone();
        return rsx! {
            span {
                style: "color:#B42318;background:#FEF3F2;border-radius:4px;padding:0 6px;font-size:11px;white-space:nowrap;",
                title: "{l}",
                onclick: move |e| {
                    e.stop_propagation();
                    let mut m = (state.tien_do_don)();
                    m.remove(&p2);
                    state.tien_do_don.set(m);
                    if viec == "Gửi hoàn thành" {
                        state.gui_don.set(Some((p2.clone(), crate::gui_don::Loai::HoanThanh)));
                    } else {
                        state.bao(l.clone(), true);
                    }
                },
                "⚠ {t.viec} lỗi — bấm xem"
            }
        };
    }
    let i = BUOC.iter().position(|b| *b == t.buoc).unwrap_or(0);
    let pt = (i + 1) * 100 / BUOC.len();
    rsx! {
        span { style: "display:flex;align-items:center;gap:4px;font-size:11px;color:#3E4C59;white-space:nowrap;",
            span { style: "width:54px;height:6px;border-radius:3px;background:#E4E7EB;overflow:hidden;display:inline-block;",
                span { style: "display:block;height:100%;width:{pt}%;background:#3B49DF;" }
            }
            "{t.viec} · {t.buoc}"
        }
    }
}

fn dong_don(mut state: GuiState, mut mo: Signal<HashSet<PathBuf>>, p: PathBuf, d: Option<DonTeams>) -> Element {
    let dang_mo = mo().contains(&p);
    let ten = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let p_mo = p.clone();
    let p_menu = p.clone();
    let (cham, phu, id) = match &d {
        Some(d) => {
            let tk = ohta_teams_core::biet_danh::hien_ds(&d.trien_khai);
            let han = d.han.map(|h| h.format("%d/%m").to_string()).unwrap_or_default();
            let phu = [tk, han].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ");
            (mau_cham(d), phu, Some(d.id.clone()))
        }
        None => ("#CBD2D9", String::new(), None),
    };
    let tt = d.as_ref().map(|d| d.trang_thai.clone()).unwrap_or_default();
    rsx! {
        div {
            class: "cay-dong",
            style: "display:flex;align-items:center;gap:6px;padding:4px 8px;cursor:pointer;border-left:3px solid {cham};margin:1px 0;background:#FFFFFF;",
            title: "{ten} {tt}",
            oncontextmenu: move |e| {
                e.prevent_default();
                let c = e.client_coordinates();
                state.menu_don.set(Some((c.x, c.y, p_menu.clone())));
            },
            onclick: move |_| {
                let mut s = mo();
                if !s.remove(&p_mo) { s.insert(p_mo.clone()); }
                mo.set(s);
            },
            span { style: "color:#7B8794;width:10px;", if dang_mo { "▾" } else { "▸" } }
            span { style: "width:8px;height:8px;border-radius:50%;background:{cham};flex-shrink:0;" }
            span {
                style: "font-weight:700;color:#102A43;",
                title: "Mở chi tiết đơn",
                onclick: move |e| {
                    if let Some(id) = id.clone() {
                        e.stop_propagation();
                        spawn_forever(async move { mo_don_o(state, 0, id).await; });
                    }
                },
                "{ten}"
            }
            {thanh_tien_do(state, p.clone())}
            span { style: "flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;color:#7B8794;font-size:11px;", "{phu}" }
            {nut_dong(state, p.clone())}
        }
        if dang_mo {
            {cay_con(state, mo, p, 1)}
        }
    }
}

fn cay_con(mut state: GuiState, mut mo: Signal<HashSet<PathBuf>>, p: PathBuf, sau: usize) -> Element {
    let ds = con_cua(&p);
    let le = 10 + sau * 14;
    rsx! {
        if ds.is_empty() {
            div { style: "padding:2px 0 2px {le + 16}px;color:#9AA5B1;font-size:11.5px;", "(trống)" }
        }
        for c in ds {
            {
                let la_tm = c.is_dir();
                let dang_mo = la_tm && mo().contains(&c);
                let ten = c.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                let c_bam = c.clone();
                let c_con = c.clone();
                let zip_don = (sau == 1 && bieu_tuong(&c) == "🗜" && c.file_stem() == p.file_name()).then(|| p.clone());
                rsx! {
                    div {
                        class: "cay-dong",
                        style: "display:flex;align-items:center;gap:5px;padding:2px 8px 2px {le}px;cursor:pointer;",
                        title: "{c.display()}",
                        oncontextmenu: move |e| {
                            e.prevent_default();
                            if let Some(d) = zip_don.clone() {
                                let c = e.client_coordinates();
                                state.menu_don.set(Some((c.x, c.y, d)));
                            }
                        },
                        onclick: move |_| {
                            if la_tm {
                                let mut s = mo();
                                if !s.remove(&c_bam) { s.insert(c_bam.clone()); }
                                mo.set(s);
                            } else {
                                mo_ngoai(&c_bam.display().to_string());
                            }
                        },
                        span { style: "color:#9AA5B1;width:10px;font-size:11px;", if la_tm { if dang_mo { "▾" } else { "▸" } } else { "" } }
                        span { if la_tm { if dang_mo { "📂" } else { "📁" } } else { "{bieu_tuong(&c)}" } }
                        span {
                            style: if la_tm { "color:#334E68;flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;" } else { "color:#52606D;flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;" },
                            "{ten}"
                        }
                        {nut_dong(state, c.clone())}
                    }
                    if dang_mo {
                        {cay_con(state, mo, c_con, sau + 1)}
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chon_tep_duong_dan_co_khoang_trang() {
        assert_eq!(tham_so_chon(Path::new("C:/A - B/c d, e.dxf")), r#"/select,"C:\A - B\c d, e.dxf""#);
    }
}
