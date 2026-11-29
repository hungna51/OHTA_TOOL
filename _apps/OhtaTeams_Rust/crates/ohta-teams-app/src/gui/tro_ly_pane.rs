//! Khung "💬 Trợ lý" (Claude Code) gắn bên phải như bảng Claude Code trong VS Code: không đè nội dung, kéo giãn được,
//! chọn model, mức suy nghĩ, chế độ quyền và skill ("/"). Phần chạy ở crate::tro_ly.

use crate::gui::{GuiState, Screen};
use crate::tro_ly::{self, CheDo, SuKien, TuyChon};
use dioxus::prelude::*;
use ohta_teams_core::config;

/// Một dòng trong khung chat.
#[derive(Clone, PartialEq)]
pub enum DongChat {
    Nguoi(String),
    Ai(String),
    Buoc(String),
    Loi(String),
}

#[derive(Clone, Default, PartialEq)]
pub struct TroLy {
    pub dong: Vec<DongChat>,
    pub phien: Option<String>,
    pub dang: bool,
    /// AI vừa trả khối ```ke_hoach, chờ người dùng bấm Thực hiện
    pub ke_hoach: bool,
}

/// Nghe sự kiện dán trên ô nhập trợ lý; ảnh trong clipboard gửi về Rust dưới dạng data URL.
const DAN_ANH_JS: &str = r#"
if (window.__tlDan) document.removeEventListener('paste', window.__tlDan);
window.__tlDan = (e) => {
  if (!e.target || e.target.id !== 'tl-nhap') return;
  const items = (e.clipboardData && e.clipboardData.items) || [];
  for (const it of items) {
    if (it.type && it.type.startsWith('image/')) {
      e.preventDefault();
      const r = new FileReader();
      r.onload = () => dioxus.send(r.result);
      r.readAsDataURL(it.getAsFile());
    }
  }
};
document.addEventListener('paste', window.__tlDan);
await new Promise(() => {});
"#;

const MODEL: &[(&str, &str)] = &[("opus", "Opus"), ("sonnet", "Sonnet"), ("haiku", "Haiku")];
const EFFORT: &[(&str, &str)] = &[("low", "Thấp"), ("medium", "Vừa"), ("high", "Cao"), ("xhigh", "Rất cao"), ("max", "Tối đa")];
const CHE_DO: &[(&str, &str, &str)] = &[
    ("hoi", "Hỏi trước", "AI chỉ xem và đưa kế hoạch; sửa khi bạn bấm ✅ Thực hiện"),
    ("plan", "Kế hoạch", "Chỉ trả lời / lên kế hoạch, không sửa gì"),
    ("auto", "Tự động", "Claude Code tự quyết từng lệnh (chặn lệnh rủi ro) — cần cho skill ohta-* (vẽ, CAP, gửi)"),
];

/// Tệp hướng dẫn thêm (người dùng viết trong ⚙ → AI), dùng chung mọi máy.
pub fn tep_huong_dan(state: GuiState) -> Option<std::path::PathBuf> {
    (state.gc)().map(|g| g.thu_muc_teams().join("data").join("huong_dan_tro_ly.md"))
}

fn goc_ohta(state: GuiState) -> Option<std::path::PathBuf> {
    (state.gc)().and_then(|g| g.thu_muc_teams().parent().map(|p| p.to_path_buf()))
}

/// Lời dặn cố định gửi kèm mỗi lượt.
fn he_thong(state: GuiState, che_do: CheDo, cho_sua: bool) -> String {
    let bd: Vec<String> = ohta_teams_core::biet_danh::tat_ca().into_iter().map(|(ten, b)| format!("- {b} = {ten}")).collect();
    let them = tep_huong_dan(state).and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
    let quy_tac = match (che_do, cho_sua) {
        (CheDo::HoiTruoc, true) => "Người dùng ĐÃ BẤM THỰC HIỆN cho khối ke_hoach gần nhất. Chạy đúng các lệnh `orders edit` cho từng dòng của kế hoạch đó (không thêm thay đổi nào khác), rồi báo kết quả từng đơn (thành công / lỗi).",
        (CheDo::HoiTruoc, false) => "LƯỢT NÀY CHỈ XEM: mọi lệnh sửa sẽ bị CLI từ chối. Khi cần thay đổi, KHÔNG chạy lệnh sửa (được dùng `orders edit … --dry-run` để kiểm). BẮT BUỘC kết thúc câu trả lời bằng một khối (app dựa vào khối này để hiện nút Thực hiện)\n```ke_hoach\n<mã đơn>: <cột> → <giá trị mới>\n```\n(mỗi thay đổi một dòng) rồi nhắc người dùng bấm ✅ Thực hiện. Không có thay đổi thì không ghi khối này.",
        (CheDo::KeHoach, _) => "CHẾ ĐỘ KẾ HOẠCH: chỉ trả lời / lên kế hoạch, không sửa dữ liệu.",
        (CheDo::TuDong, _) => "CHẾ ĐỘ TỰ ĐỘNG: được sửa trực tiếp và dùng các skill ohta-* khi người dùng yêu cầu. Sau mỗi thay đổi báo rõ đã đổi gì ở đơn nào.",
    };
    format!(
        "Bạn là trợ lý trong ứng dụng OHTA Teams (quản lý đơn gia công kim loại tấm trên Microsoft Teams). Trả lời tiếng Việt, ngắn gọn.\n\
         Dữ liệu đơn: dùng lệnh `cli-anything-ohta-teams --json …` (đã có trong PATH; xem skill cli-anything-ohta-teams), mỗi lần MỘT lệnh, không nối lệnh bằng ; | &&.\n\
         - Xem: `orders list [--search X] [--user TÊN] [--all] [--limit N]`, `orders get <mã>`.\n\
         - Sửa: `orders edit <mã> --set \"Cột=giá trị\" [--set …]`. Người: tên thật, nhiều người cách nhau \", \". Ngày: dd/MM/yyyy.\n\
         - CLI làm trên danh sách đơn (không phải danh sách báo giá).\n\
         Người đang dùng app: {}. Hôm nay: {}.\n\
         Biệt danh → tên thật (người dùng hay gọi bằng biệt danh):\n{}\n\
         {}\n\n{}",
        (state.toi_ten)(),
        chrono::Local::now().format("%d/%m/%Y (%A)"),
        if bd.is_empty() { "(chưa có)".to_string() } else { bd.join("\n") },
        if them.trim().is_empty() { String::new() } else { format!("Hướng dẫn thêm của công ty:\n{}", them.trim()) },
        quy_tac
    )
}

/// Gửi một lượt cho trợ lý (chạy cả khi khung chat đóng). `anh`: ảnh đính kèm (đường dẫn tệp).
pub fn gui(mut state: GuiState, chu: String, cho_sua: bool, anh: Vec<std::path::PathBuf>) {
    let mut tl = (state.tro_ly)();
    if tl.dang {
        return;
    }
    let che_do = CheDo::tu_ma(&config::doc_reg("tl_che_do", "hoi"));
    let model = config::doc_reg("tl_model", "opus");
    let effort = config::doc_reg("tl_effort", "high");
    let nhan_anh = if anh.is_empty() { String::new() } else { format!("\n🖼 {} ảnh", anh.len()) };
    tl.dong.push(if cho_sua { DongChat::Nguoi("✅ Thực hiện kế hoạch".into()) } else { DongChat::Nguoi(format!("{chu}{nhan_anh}")) });
    tl.dang = true;
    tl.ke_hoach = false;
    let phien = tl.phien.clone();
    state.tro_ly.set(tl);
    // gửi kèm đơn đang mở để người dùng nói "đơn này"
    let ngu_canh = match (state.screen)() {
        Screen::Detail(id) => (state.don)().into_iter().find(|d| d.id == id).map(|d| format!("[Đang mở đơn {} (mã {})]\n", d.title, d.id)).unwrap_or_default(),
        _ => String::new(),
    };
    let kem_anh = if anh.is_empty() {
        String::new()
    } else {
        let ds: Vec<String> = anh.iter().map(|p| format!("- {}", p.display())).collect();
        format!("\n\nẢnh người dùng đính kèm (đọc bằng công cụ Read để xem):\n{}", ds.join("\n"))
    };
    let prompt = if cho_sua { "Thực hiện kế hoạch.".to_string() } else { format!("{ngu_canh}{chu}{kem_anh}") };
    let he = he_thong(state, che_do, cho_sua);
    let goc = goc_ohta(state);
    spawn_forever(async move {
        let Some(goc) = goc else {
            let mut t = (state.tro_ly)();
            t.dong.push(DongChat::Loi("Chưa có thư mục OHTA_TOOL (06_Teams).".into()));
            t.dang = false;
            state.tro_ly.set(t);
            return;
        };
        let mut cuoi_ai = String::new();
        let tc = TuyChon { phien: phien.as_deref(), cho_sua, che_do, model: &model, effort: &effort };
        let kq = tro_ly::chay(&goc, &prompt, tc, &he, |s| {
            let mut t = (state.tro_ly)();
            match s {
                SuKien::Phien(p) => t.phien = Some(p),
                SuKien::Chu(c) => {
                    cuoi_ai = c.clone();
                    t.dong.push(DongChat::Ai(c));
                }
                SuKien::Buoc(b) => t.dong.push(DongChat::Buoc(b)),
                SuKien::Xong(c, loi) => {
                    if loi {
                        t.dong.push(DongChat::Loi(c));
                    } else if !c.trim().is_empty() && c.trim() != cuoi_ai.trim() {
                        cuoi_ai = c.clone();
                        t.dong.push(DongChat::Ai(c));
                    }
                    t.ke_hoach = che_do == CheDo::HoiTruoc && !cho_sua && !loi && tro_ly::co_ke_hoach(&cuoi_ai);
                    t.dang = false;
                }
            }
            state.tro_ly.set(t);
        })
        .await;
        let mut t = (state.tro_ly)();
        if let Err(e) = kq {
            t.dong.push(DongChat::Loi(e));
        }
        t.dang = false;
        state.tro_ly.set(t);
        // có thể đã sửa đơn → cập nhật danh sách ngay
        if cho_sua || che_do == CheDo::TuDong {
            if let Some(cfg) = (state.tab_cfg)() {
                crate::gui::cap_nhat_danh_sach_nen(state, cfg, true).await;
            }
        }
    });
}

/// Nút chọn nhỏ dạng "viên" trong thanh dưới ô nhập (mở danh sách khi bấm).
fn chon_vien(ten: &'static str, mo: Signal<String>, hien: String, khoa: &'static str, ds: &'static [(&'static str, &'static str)]) -> Element {
    let mut mo = mo;
    let dang_mo = mo() == khoa;
    let cur = config::doc_reg(khoa, ds[0].0);
    rsx! {
        div { style: "position:relative;",
            span {
                style: "display:inline-block;background:#EEF2FF;color:#3F46B5;border-radius:10px;padding:2px 9px;font-size:11.5px;cursor:pointer;user-select:none;",
                title: "{ten}",
                onclick: move |_| mo.set(if dang_mo { String::new() } else { khoa.to_string() }),
                "{hien}"
            }
            if dang_mo {
                div { style: "position:absolute;bottom:26px;left:0;background:#fff;border:1px solid #D9E2EC;border-radius:8px;box-shadow:0 6px 18px rgba(0,0,0,.15);padding:4px 0;min-width:130px;z-index:10;",
                    div { style: "font-size:10.5px;color:#9AA5B1;padding:2px 10px;", "{ten}" }
                    for (ma, nhan) in ds.iter() {
                        div {
                            style: if *ma == cur { "padding:4px 10px;font-size:12.5px;cursor:pointer;background:#EEF2FF;font-weight:600;" } else { "padding:4px 10px;font-size:12.5px;cursor:pointer;" },
                            onclick: move |_| { config::ghi_reg(khoa, ma); mo.set(String::new()); },
                            "{nhan}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn TroLyPane() -> Element {
    let mut state = use_context::<GuiState>();
    let mut o_nhap = use_signal(String::new);
    // đang mở danh sách chọn nào ("tl_model" / "tl_effort" / "tl_che_do" / "skill")
    let mut mo = use_signal(String::new);
    let mut keo = use_signal(|| None::<(f64, u32)>);
    // ảnh chờ gửi: (tệp, data URI để xem nhỏ)
    let mut anh = use_signal(Vec::<(std::path::PathBuf, String)>::new);
    // Ctrl+V ảnh vào ô nhập: JS đọc ảnh trong clipboard → gửi data URL về đây → lưu tệp tạm
    use_future(move || async move {
        let mut ev = document::eval(DAN_ANH_JS);
        while let Ok(v) = ev.recv::<String>().await {
            if let Some(p) = tro_ly::luu_anh_dan(&v) {
                let mut a = anh();
                a.push((p, v));
                anh.set(a);
            }
        }
    });
    let tl = (state.tro_ly)();
    let so_dong = tl.dong.len();
    use_effect(use_reactive!(|so_dong| {
        let _ = so_dong;
        let _ = document::eval("document.getElementById('tl-cuoi')?.scrollIntoView({block:'end'})");
    }));
    let mut gui_nhap = move || {
        let c = o_nhap().trim().to_string();
        let ds_anh: Vec<std::path::PathBuf> = anh().into_iter().map(|x| x.0).collect();
        if (!c.is_empty() || !ds_anh.is_empty()) && !(state.tro_ly)().dang {
            o_nhap.set(String::new());
            anh.set(Vec::new());
            let c = if c.is_empty() { "Xem ảnh đính kèm.".to_string() } else { c };
            gui(state, c, false, ds_anh);
        }
    };
    let _ = mo(); // vẽ lại khi chọn xong (giá trị chọn nằm trong registry)
    let model = config::doc_reg("tl_model", "opus");
    let effort = config::doc_reg("tl_effort", "high");
    let che_do = config::doc_reg("tl_che_do", "hoi");
    let ten = |ds: &[(&str, &str)], ma: &str| ds.iter().find(|x| x.0 == ma).map(|x| x.1.to_string()).unwrap_or_else(|| ma.to_string());
    let (cd_nhan, cd_mo_ta) = CHE_DO.iter().find(|x| x.0 == che_do).map(|x| (x.1, x.2)).unwrap_or((CHE_DO[0].1, CHE_DO[0].2));
    let skills = if mo() == "skill" { goc_ohta(state).map(|g| tro_ly::ds_skill(&g)).unwrap_or_default() } else { Vec::new() };
    let rong = (state.tro_ly_rong)();
    let la_bao_gia = (state.o_xem)() != 0;
    rsx! {
        div {
            style: "width:{rong}px;flex-shrink:0;display:flex;background:#FAFBFF;border-left:1px solid #D9E2EC;position:relative;",
            // tay kéo đổi bề rộng
            div {
                style: "width:6px;cursor:col-resize;flex-shrink:0;background:transparent;",
                title: "Kéo để đổi bề rộng",
                onmousedown: move |e| keo.set(Some((e.client_coordinates().x, (state.tro_ly_rong)()))),
            }
            if keo().is_some() {
                // lớp phủ bắt chuột khi đang kéo
                div {
                    style: "position:fixed;inset:0;z-index:2000;cursor:col-resize;",
                    onmousemove: move |e| {
                        if let Some((x0, w0)) = keo() {
                            let w = (w0 as f64 + x0 - e.client_coordinates().x).clamp(320.0, 900.0) as u32;
                            state.tro_ly_rong.set(w);
                        }
                    },
                    onmouseup: move |_| { keo.set(None); config::ghi_reg("tl_rong", &(state.tro_ly_rong)().to_string()); },
                }
            }
            div { style: "flex:1;min-width:0;display:flex;flex-direction:column;",
                div { style: "display:flex;align-items:center;justify-content:space-between;padding:8px 12px;border-bottom:1px solid #E4E7EB;background:#fff;",
                    strong { style: "font-size:13px;", "✳ Claude Code" }
                    div { style: "display:flex;gap:6px;",
                        button { class: "btn btn-sec btn-sm", disabled: tl.dang, title: "Bắt đầu cuộc chat mới", onclick: move |_| state.tro_ly.set(TroLy::default()), "＋ Cuộc mới" }
                        button { class: "btn btn-sec btn-sm", onclick: move |_| state.show_tro_ly.set(false), "×" }
                    }
                }
                div { style: "flex:1;overflow:auto;padding:10px 12px;display:flex;flex-direction:column;gap:6px;",
                    if tl.dong.is_empty() {
                        div { style: "color:#7B8794;font-size:12.5px;line-height:1.7;margin-top:8px;",
                            div { style: "font-weight:600;color:#3F46B5;margin-bottom:4px;", "Nhờ trợ lý, ví dụ:" }
                            "• Giao các đơn chưa triển khai hạn ngày mai cho Hiếu"
                            br {}
                            "• Chia đều đơn chưa có người check cho Chiến và Nam"
                            br {}
                            "• Lùi hạn đơn này sang thứ Hai tuần sau"
                            br {}
                            "• /ohta-lamdon 131470 (chế độ Tự động)"
                            if la_bao_gia {
                                br {}
                                span { style: "color:#B54708;", "Lưu ý: lệnh sửa đơn của trợ lý làm trên danh sách đơn, không phải danh sách báo giá." }
                            }
                        }
                    }
                    for d in tl.dong.clone() {
                        match d {
                            DongChat::Nguoi(t) => rsx! {
                                div { style: "align-self:flex-end;max-width:88%;background:#3F46B5;color:#fff;border-radius:10px 10px 2px 10px;padding:6px 10px;font-size:13px;white-space:pre-wrap;", "{t}" }
                            },
                            DongChat::Ai(t) => rsx! {
                                div { style: "align-self:flex-start;max-width:96%;background:#fff;border:1px solid #E4E7EB;color:#102A43;border-radius:10px 10px 10px 2px;padding:6px 10px;font-size:13px;white-space:pre-wrap;", "{t}" }
                            },
                            DongChat::Buoc(t) => rsx! {
                                div { style: "font-size:11px;color:#7B8794;font-family:Consolas,monospace;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;", title: "{t}", "▶ {t}" }
                            },
                            DongChat::Loi(t) => rsx! {
                                div { style: "font-size:12px;color:#B42318;background:#FEE2E2;border-radius:6px;padding:5px 8px;white-space:pre-wrap;", "{t}" }
                            },
                        }
                    }
                    if tl.dang {
                        div { style: "font-size:12px;color:#3F46B5;", "✳ Đang làm…" }
                    }
                    if tl.ke_hoach && !tl.dang {
                        div { style: "display:flex;gap:6px;",
                            button { class: "btn btn-sm", style: "background:#027A48;border-color:#027A48;", onclick: move |_| gui(state, String::new(), true, Vec::new()), "✅ Thực hiện" }
                            button {
                                class: "btn btn-sec btn-sm",
                                onclick: move |_| { let mut t = (state.tro_ly)(); t.ke_hoach = false; state.tro_ly.set(t); },
                                "Bỏ kế hoạch"
                            }
                        }
                    }
                    div { id: "tl-cuoi" }
                }
                // ô nhập kiểu VS Code: khung bo tròn, thanh công cụ bên dưới
                div { style: "padding:8px 10px 10px;",
                    div { style: "border:1px solid #C7CCF5;border-radius:10px;background:#fff;box-shadow:0 1px 4px rgba(63,70,181,.10);",
                        if !anh().is_empty() {
                            div { style: "display:flex;flex-wrap:wrap;gap:6px;padding:8px 8px 0;",
                                for (i, (p, uri)) in anh().into_iter().enumerate() {
                                    div { style: "position:relative;",
                                        img { src: "{uri}", title: "{p.display()}", style: "height:56px;max-width:90px;object-fit:cover;border-radius:6px;border:1px solid #D9E2EC;" }
                                        span {
                                            style: "position:absolute;top:-6px;right:-6px;background:#102A43;color:#fff;border-radius:50%;width:16px;height:16px;font-size:11px;line-height:16px;text-align:center;cursor:pointer;",
                                            title: "Bỏ ảnh này",
                                            onclick: move |_| { let mut a = anh(); if i < a.len() { a.remove(i); } anh.set(a); },
                                            "×"
                                        }
                                    }
                                }
                            }
                        }
                        textarea {
                            id: "tl-nhap",
                            style: "width:100%;box-sizing:border-box;border:none;outline:none;resize:none;min-height:56px;max-height:160px;padding:8px 10px;font-size:13px;font-family:inherit;background:transparent;",
                            placeholder: "Nhờ trợ lý… (Enter gửi, Shift+Enter xuống dòng, / chọn skill, Ctrl+V dán ảnh)",
                            value: "{o_nhap}",
                            oninput: move |e| {
                                let v = e.value();
                                if v == "/" { mo.set("skill".into()); }
                                o_nhap.set(v);
                            },
                            onkeydown: move |e| {
                                if e.key() == Key::Enter && !e.modifiers().shift() {
                                    e.prevent_default();
                                    gui_nhap();
                                }
                            },
                        }
                        div { style: "display:flex;align-items:center;gap:6px;padding:4px 8px 6px;position:relative;",
                            span {
                                style: "display:inline-block;border:1px solid #D9E2EC;border-radius:6px;padding:0 6px;font-size:12px;cursor:pointer;color:#52606D;",
                                title: "Đính kèm ảnh (hoặc Ctrl+V để dán)",
                                onclick: move |_| {
                                    spawn(async move {
                                        let chon = tokio::task::spawn_blocking(|| {
                                            rfd::FileDialog::new().add_filter("Ảnh", &["png", "jpg", "jpeg", "gif", "webp", "bmp"]).pick_files()
                                        })
                                        .await
                                        .ok()
                                        .flatten()
                                        .unwrap_or_default();
                                        let mut a = anh();
                                        for p in chon {
                                            let uri = crate::gui::anh_data_uri(&p).unwrap_or_default();
                                            a.push((p, uri));
                                        }
                                        anh.set(a);
                                    });
                                },
                                "＋"
                            }
                            div { style: "position:relative;",
                                span {
                                    style: "display:inline-block;border:1px solid #D9E2EC;border-radius:6px;padding:0 6px;font-size:12px;cursor:pointer;color:#52606D;",
                                    title: "Chọn skill",
                                    onclick: move |_| mo.set(if mo() == "skill" { String::new() } else { "skill".into() }),
                                    "/"
                                }
                                if mo() == "skill" {
                                    div { style: "position:absolute;bottom:26px;left:0;width:340px;max-height:300px;overflow:auto;background:#fff;border:1px solid #D9E2EC;border-radius:8px;box-shadow:0 6px 18px rgba(0,0,0,.15);padding:4px 0;z-index:10;",
                                        div { style: "font-size:10.5px;color:#9AA5B1;padding:2px 10px;", "Skill (OHTA_TOOL\\.claude\\skills)" }
                                        if skills.is_empty() {
                                            div { style: "padding:6px 10px;font-size:12px;color:#7B8794;", "Không thấy skill." }
                                        }
                                        for (ten_s, mo_ta) in skills {
                                            {
                                                let t = ten_s.clone();
                                                rsx! {
                                                    div {
                                                        style: "padding:5px 10px;cursor:pointer;border-bottom:1px solid #F0F4F8;",
                                                        onclick: move |_| {
                                                            let cu = o_nhap().trim_start_matches('/').to_string();
                                                            o_nhap.set(format!("/{t} {cu}"));
                                                            mo.set(String::new());
                                                        },
                                                        div { style: "font-size:12.5px;font-weight:600;", "/{ten_s}" }
                                                        div { style: "font-size:11px;color:#7B8794;", "{mo_ta}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            {chon_vien("Model", mo, ten(MODEL, &model), "tl_model", MODEL)}
                            {chon_vien("Mức suy nghĩ", mo, ten(EFFORT, &effort), "tl_effort", EFFORT)}
                            div { style: "flex:1;" }
                            div { style: "position:relative;",
                                span {
                                    style: if che_do == "auto" { "display:inline-block;color:#B54708;font-size:12px;cursor:pointer;font-weight:600;" } else { "display:inline-block;color:#52606D;font-size:12px;cursor:pointer;" },
                                    title: "{cd_mo_ta}",
                                    onclick: move |_| mo.set(if mo() == "tl_che_do" { String::new() } else { "tl_che_do".into() }),
                                    "⚡ {cd_nhan}"
                                }
                                if mo() == "tl_che_do" {
                                    div { style: "position:absolute;bottom:24px;right:0;width:280px;background:#fff;border:1px solid #D9E2EC;border-radius:8px;box-shadow:0 6px 18px rgba(0,0,0,.15);padding:4px 0;z-index:10;",
                                        for (ma, nhan, mt) in CHE_DO.iter() {
                                            div {
                                                style: if *ma == che_do { "padding:5px 10px;cursor:pointer;background:#EEF2FF;" } else { "padding:5px 10px;cursor:pointer;" },
                                                onclick: move |_| { config::ghi_reg("tl_che_do", ma); mo.set(String::new()); },
                                                div { style: "font-size:12.5px;font-weight:600;", "{nhan}" }
                                                div { style: "font-size:11px;color:#7B8794;", "{mt}" }
                                            }
                                        }
                                    }
                                }
                            }
                            if tl.dang {
                                button { class: "btn btn-sec btn-sm", onclick: move |_| tro_ly::DUNG.store(true, std::sync::atomic::Ordering::SeqCst), "■ Dừng" }
                            } else {
                                button { class: "btn btn-sm", disabled: o_nhap().trim().is_empty() && anh().is_empty(), onclick: move |_| gui_nhap(), "↑" }
                            }
                        }
                    }
                    if che_do == "auto" {
                        div { style: "font-size:11px;color:#B54708;margin-top:4px;", "Tự động: Claude Code tự sửa đơn / chạy skill, không hỏi trước." }
                    }
                }
            }
        }
    }
}
