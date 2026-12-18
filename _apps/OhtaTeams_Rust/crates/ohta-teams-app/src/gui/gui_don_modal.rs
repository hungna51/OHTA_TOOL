
use std::path::{Path, PathBuf};

use crate::gui::{mo_ngoai, GuiState, TienDoDon};
use crate::gui_don::{chay_cap_nen, chuan_bi_nhanh, cot_check, gui, KeHoach, Loai};
use crate::tu_cap::YeuCau;
use dioxus::prelude::*;
use ohta_teams_core::config;

pub type MenuDon = (f64, f64, PathBuf);

fn ma_don(tm: &std::path::Path) -> String {
    tm.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
}

fn dat_tien_do(mut state: GuiState, tm: &Path, viec: &str, buoc: &str, loi: Option<String>) {
    let mut m = (state.tien_do_don)();
    m.insert(tm.to_path_buf(), TienDoDon { viec: viec.into(), buoc: buoc.into(), loi });
    state.tien_do_don.set(m);
}

fn xoa_tien_do(mut state: GuiState, tm: &Path) {
    let mut m = (state.tien_do_don)();
    m.remove(tm);
    state.tien_do_don.set(m);
}

/// Đơn đang CAP / gửi nền (chưa lỗi): bấm lại thì bỏ qua và báo "đang chạy".
fn dang_chay(mut state: GuiState, tm: &Path) -> bool {
    let Some(t) = (state.tien_do_don)().get(tm).cloned() else { return false };
    if t.loi.is_some() {
        return false;
    }
    state.bao(format!("Đơn {} đang {}: {}", ma_don(tm), t.viec.to_lowercase(), t.buoc), false);
    true
}

/// Menu chuột phải: làm CAP / xuất CSV chạy nền, xếp hàng (mỗi lúc một đơn), tiến độ cạnh tên thư mục.
fn chay_viec(mut state: GuiState, tm: PathBuf, viec: &'static str, y: YeuCau) {
    if dang_chay(state, &tm) {
        return;
    }
    let ma = ma_don(&tm);
    dat_tien_do(state, &tm, viec, "Chờ…", None);
    spawn_forever(async move {
        let tm2 = tm.clone();
        match chay_cap_nen(&tm, y, &mut |b| dat_tien_do(state, &tm2, viec, b, None)).await {
            Ok(bao) => {
                xoa_tien_do(state, &tm);
                let them = if bao.is_empty() { String::new() } else { format!(" · {}", bao.join(" · ")) };
                state.bao(format!("Đơn {ma}: xong {viec} ({}){them}", y.ten_tep(&ma)), false);
            }
            Err(e) => {
                dat_tien_do(state, &tm, viec, "Lỗi", Some(e.clone()));
                state.bao(format!("Đơn {ma}: {e}"), true);
            }
        }
    });
}

#[component]
pub fn MenuDonCay() -> Element {
    let mut state = use_context::<GuiState>();
    let mut hoi_csv = use_signal(|| None::<PathBuf>);
    let Some((x, y, tm)) = (state.menu_don)() else { return rsx! {} };
    let mut mo = move |loai: Loai, tm: PathBuf| {
        state.menu_don.set(None);
        state.gui_don.set(Some((tm, loai)));
    };
    let ma = ma_don(&tm);
    // Đơn Guro là quy trình riêng: không làm CAP / CSV ở đây.
    let guro = std::iter::once(((state.cots)(), (state.don)()))
        .chain((state.ds_nen)().into_iter().map(|n| (n.cots, n.don)))
        .find_map(|(cots, don)| don.iter().find(|d| d.title.trim() == ma).map(|d| ohta_teams_core::gui_don::la_guro(&cots, d)))
        .unwrap_or(false);
    let csv_p = tm.join(format!("{}.csv", ohta_teams_ai::intake::ten_an_toan(&ma)));
    let hoi = hoi_csv().as_ref() == Some(&tm) && csv_p.is_file();
    let (tm1, tm2, tm3, tm4, tm5, tm6) = (tm.clone(), tm.clone(), tm.clone(), tm.clone(), tm.clone(), tm.clone());
    let rong = if hoi { 270 } else { 190 };
    let luc = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let (c, s) = (luc(&csv_p), luc(&ohta_teams_ai::ai_don::file_s(&tm, &ohta_teams_ai::ai_don::ma_don_cua(&tm))));
    let gio = c.map(|t| chrono::DateTime::<chrono::Local>::from(t).format("%d/%m %H:%M").to_string()).unwrap_or_default();
    let s_moi = matches!((s, c), (Some(s), Some(c)) if s > c);
    rsx! {
        div {
            style: "position:fixed;inset:0;z-index:40;",
            onclick: move |_| {
                hoi_csv.set(None);
                state.menu_don.set(None);
            },
            oncontextmenu: move |e| {
                e.prevent_default();
                hoi_csv.set(None);
                state.menu_don.set(None);
            },
            div {
                style: "position:fixed;left:min({x}px, calc(100vw - {rong + 10}px));top:min({y}px, calc(100vh - 190px));width:{rong}px;background:#FFF;border:1px solid #D0D5DD;border-radius:6px;box-shadow:0 4px 12px rgba(0,0,0,0.12);",
                onclick: move |e| e.stop_propagation(),
                if hoi {
                    div { style: "padding:8px 10px;font-size:12.5px;color:#3E4C59;",
                        "Đã có CSV (sửa lúc {gio})."
                        if s_moi {
                            div { style: "color:#B54708;margin-top:2px;", "-s.dxf mới hơn CSV." }
                        }
                    }
                    div { style: "display:flex;gap:6px;padding:0 10px 8px;",
                        button {
                            class: "btn btn-sm",
                            onclick: move |_| {
                                hoi_csv.set(None);
                                state.menu_don.set(None);
                                chay_viec(state, tm4.clone(), "Xuất CSV", YeuCau { csv: true, ..Default::default() });
                            },
                            "Chạy lại"
                        }
                        button {
                            class: "btn btn-sec btn-sm",
                            onclick: move |_| {
                                hoi_csv.set(None);
                                state.menu_don.set(None);
                            },
                            "Giữ nguyên"
                        }
                    }
                } else {
                    div { class: "tag-item", onclick: move |_| mo(Loai::Check, tm1.clone()), "👁 Gửi check" }
                    div { class: "tag-item", onclick: move |_| mo(Loai::HoanThanh, tm2.clone()), "📤 Gửi hoàn thành" }
                    if !guro {
                        div {
                            class: "tag-item",
                            style: "border-top:1px solid #E4E7EB;",
                            title: "Làm -A.dxf và PDF (đơn repeat: gộp lại trang repeat). Chưa có CSV thì làm cả CSV.",
                            onclick: move |_| {
                                state.menu_don.set(None);
                                let csv = !tm5.join(format!("{}.csv", ohta_teams_ai::intake::ten_an_toan(&ma_don(&tm5)))).is_file();
                                chay_viec(state, tm5.clone(), "Làm CAP", YeuCau { csv, a: true, pdf: true });
                            },
                            "🛠 Làm CAP"
                        }
                        div {
                            class: "tag-item",
                            title: "Xuất CSV có tính giá",
                            onclick: move |_| {
                                if csv_p.is_file() {
                                    hoi_csv.set(Some(tm6.clone()));
                                } else {
                                    state.menu_don.set(None);
                                    chay_viec(state, tm6.clone(), "Xuất CSV", YeuCau { csv: true, ..Default::default() });
                                }
                            },
                            "📊 Xuất CSV…"
                        }
                    }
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
}

#[component]
pub fn GuiDonModal(tm: PathBuf, loai_dau: Loai) -> Element {
    let mut state = use_context::<GuiState>();
    let mut loai = use_signal(move || loai_dau);
    let mut kh = use_signal(|| None::<Result<KeHoach, String>>);
    let mut tag = use_signal(Vec::<String>::new);
    let mut chu = use_signal(String::new);
    let mut cot = use_signal(Vec::<(String, String)>::new);
    let mut bo = use_signal(Vec::<String>::new);
    let mut tra_loi = use_signal(|| false);
    let mut chon_cu = use_signal(|| None::<bool>);
    let mut dang_gui = use_signal(|| false);
    let tm_dinh = tm.clone();
    let mut da_dinh = use_signal(move || (state.dinh_don)().get(&tm_dinh).cloned());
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
        let ma = ma_don(&tm);
        let san = {
            let tim = |tab: Option<config::TabDaChon>, cots: Vec<ohta_teams_core::CotList>, ds: Vec<ohta_teams_core::DonTeams>| {
                let tab = tab?;
                let mut khop = ds.iter().filter(|d| d.title.trim().eq_ignore_ascii_case(ma.trim()));
                let d = khop.next()?.clone();
                if khop.next().is_some() {
                    return None;
                }
                Some((tab, cots, ds, d))
            };
            let tat_ca: Vec<_> = std::iter::once(tim(state.tab_cfg.peek().clone(), state.cots.peek().clone(), state.don.peek().clone()))
                .chain(state.ds_nen.peek().iter().map(|n| tim(Some(n.cfg.clone()), n.cots.clone(), n.don.clone())))
                .flatten()
                .collect();
            let (don, bg): (Vec<_>, Vec<_>) = tat_ca.into_iter().partition(|(t, _, _, _)| !config::la_bao_gia(t));
            let nhom = if don.is_empty() { bg } else { don };
            if nhom.len() == 1 { nhom.into_iter().next() } else { None }
        };
        let db = state.danh_ba_du.peek().clone();
        spawn(async move {
            let r = match (state.gc)() {
                Some(gc) => chuan_bi_nhanh(&gc, &crate::cs_cli::goc(), &ma, l, &tm, san, &db).await,
                None => Err("Chưa đăng nhập Teams.".into()),
            };
            if *lan.peek() != nay {
                return;
            }
            if let Ok(k) = &r {
                tag.set(k.tag.clone());
                chu.set(k.noi_dung.clone());
                cot.set(k.cot.clone());
                bo.set(Vec::new());
                tra_loi.set(false);
                chon_cu.set(None);
            }
            kh.set(Some(r));
        });
    });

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
    let tm_gui = tm.clone();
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
                            if k.cap.thieu.any() {
                                div { style: "background:#EEF4FF;color:#3538CD;border-radius:6px;padding:8px 10px;",
                                    "Sẽ tự CAP khi gửi: {k.cap.thieu.ten_tep(&k.don.title)}"
                                }
                            }
                            if k.cap.cu.any() {
                                div { style: "background:#FFFAEB;color:#93370D;border-radius:6px;padding:8px 10px;display:flex;flex-direction:column;gap:6px;",
                                    span { "-s.dxf mới hơn {k.cap.cu.ten_tep(&k.don.title)}. Chạy lại phần cũ hay giữ nguyên?" }
                                    div { style: "display:flex;gap:6px;",
                                        button {
                                            class: if chon_cu() == Some(true) { "btn btn-sm" } else { "btn btn-sec btn-sm" },
                                            onclick: move |_| chon_cu.set(Some(true)),
                                            "Chạy lại"
                                        }
                                        button {
                                            class: if chon_cu() == Some(false) { "btn btn-sm" } else { "btn btn-sec btn-sm" },
                                            onclick: move |_| chon_cu.set(Some(false)),
                                            "Giữ nguyên"
                                        }
                                    }
                                }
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
                        disabled: dang_gui() || !matches!(&*kh.read(), Some(Ok(k)) if k.chan.is_none() && (!k.cap.cu.any() || chon_cu().is_some())),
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
                            let chi: Vec<String> = cot().into_iter().map(|c| c.0).filter(|c| !bo().contains(c)).collect();
                            let (tags, noi_dung, da_tl, chay_lai, dinh_dau) = (tag(), chu(), tra_loi(), chon_cu(), da_dinh());
                            if k.loai == Loai::HoanThanh {
                                // Gửi hoàn thành chạy nền: đóng hộp thoại, tiến độ hiện cạnh tên thư mục.
                                let tm = tm_gui.clone();
                                if dang_chay(state, &tm) {
                                    return;
                                }
                                state.gui_don.set(None);
                                dat_tien_do(state, &tm, "Gửi hoàn thành", "Chờ…", None);
                                spawn_forever(async move {
                                    let mut dinh = dinh_dau;
                                    let tm2 = tm.clone();
                                    let r = gui(&gc, &k, &tags, &noi_dung, &chi, da_tl, chay_lai, &mut dinh, &mut |b| dat_tien_do(state, &tm2, "Gửi hoàn thành", b, None)).await;
                                    let mut d = (state.dinh_don)();
                                    match &dinh {
                                        Some(t) if r.is_err() => d.insert(tm.clone(), t.clone()),
                                        _ => d.remove(&tm),
                                    };
                                    state.dinh_don.set(d);
                                    match r {
                                        Ok(v) => {
                                            xoa_tien_do(state, &tm);
                                            let co_loi = v.iter().any(|x| x.starts_with('⚠'));
                                            state.bao(v.join(" · "), co_loi);
                                        }
                                        Err(e) => {
                                            dat_tien_do(state, &tm, "Gửi hoàn thành", "Lỗi", Some(e.clone()));
                                            state.bao(format!("Đơn {}: {e}", ma_don(&tm)), true);
                                        }
                                    }
                                });
                                return;
                            }
                            dang_gui.set(true);
                            loi.set(String::new());
                            spawn_forever(async move {
                                let mut dinh = dinh_dau;
                                let r = gui(&gc, &k, &tags, &noi_dung, &chi, da_tl, chay_lai, &mut dinh, &mut |_| {}).await;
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
