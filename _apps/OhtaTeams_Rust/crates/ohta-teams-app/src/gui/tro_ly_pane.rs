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
    /// lệnh Claude Code chặn ở lượt vừa rồi, chờ người dùng cho phép
    pub bi_chan: Vec<tro_ly::LenhChan>,
    /// lệnh gửi lên Teams chờ duyệt: (mã, mô tả)
    pub cho_gui: Vec<(String, String)>,
    /// số token cuộc chat đang mang
    pub token: u64,
    /// lựa chọn riêng của hội thoại đơn (Trợ lý dùng cài đặt chung)
    pub chon: std::collections::BTreeMap<String, String>,
}

impl TroLy {
    pub fn cho_duyet(&self) -> bool {
        self.ke_hoach || !self.bi_chan.is_empty() || !self.cho_gui.is_empty()
    }
}

/// Đơn của một hội thoại đơn (None = Trợ lý chung).
#[derive(Clone, PartialEq)]
pub struct DonHoiThoai {
    pub id: String,
    pub ma: String,
    pub tm: std::path::PathBuf,
}

/// Số hội thoại đơn được chạy cùng lúc.
const SO_CHAY: usize = 2;

fn khoa(don: &Option<DonHoiThoai>) -> String {
    don.as_ref().map(|d| d.id.clone()).unwrap_or_default()
}

fn lay(state: GuiState, don: &Option<DonHoiThoai>) -> TroLy {
    match don {
        None => (state.tro_ly)(),
        Some(d) => (state.hoi_thoai)().get(&d.id).cloned().unwrap_or_default(),
    }
}

fn dat(mut state: GuiState, don: &Option<DonHoiThoai>, t: TroLy) {
    match don {
        None => state.tro_ly.set(t),
        Some(d) => {
            state.hoi_thoai.write().insert(d.id.clone(), t);
        }
    }
}

/// Lựa chọn model / mức suy nghĩ / chế độ: Trợ lý theo cài đặt chung của máy, hội thoại đơn nhớ riêng từng đơn.
fn doc_chon(state: GuiState, don: &Option<DonHoiThoai>, k: &str) -> String {
    let md = |k: &str| match k {
        "tl_model" => if don.is_some() { "sonnet" } else { "opus" },
        "tl_effort" => if don.is_some() { "medium" } else { "high" },
        _ => if don.is_some() { "auto" } else { "hoi" },
    };
    match don {
        None => config::doc_reg(k, md(k)),
        Some(_) => lay(state, don).chon.get(k).cloned().unwrap_or_else(|| md(k).to_string()),
    }
}

fn ghi_chon(state: GuiState, don: &Option<DonHoiThoai>, k: &str, v: &str) {
    match don {
        None => config::ghi_reg(k, v),
        Some(_) => {
            let mut t = lay(state, don);
            t.chon.insert(k.to_string(), v.to_string());
            dat(state, don, t);
        }
    }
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
fn he_thong(state: GuiState, don: &Option<DonHoiThoai>, che_do: CheDo, cho_sua: bool) -> String {
    let bd: Vec<String> = ohta_teams_core::biet_danh::tat_ca().into_iter().map(|(ten, b)| format!("- {b} = {ten}")).collect();
    let them = tep_huong_dan(state).and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
    let quy_tac = match (che_do, cho_sua) {
        (CheDo::HoiTruoc, true) => "Người dùng ĐÃ BẤM THỰC HIỆN cho khối ke_hoach gần nhất. Chạy đúng các lệnh `orders edit` cho từng dòng của kế hoạch đó (không thêm thay đổi nào khác), rồi báo kết quả từng đơn (thành công / lỗi).",
        (CheDo::HoiTruoc, false) => "GIAO ĐƠN (đổi người triển khai / người check) thì chạy NGAY `orders assign`, KHÔNG hỏi lại, KHÔNG ghi khối ke_hoach, KHÔNG nhắc bấm Thực hiện; xong báo dòng cũ → mới. Chỉ hỏi khi lệnh báo tên khớp nhiều người. Mọi thay đổi KHÁC: lượt này chỉ xem, lệnh sửa sẽ bị CLI từ chối. Khi cần thay đổi khác, KHÔNG chạy lệnh sửa (được dùng `orders edit … --dry-run` để kiểm). BẮT BUỘC kết thúc câu trả lời bằng một khối (app dựa vào khối này để hiện nút Thực hiện)\n```ke_hoach\n<mã đơn>: <cột> → <giá trị mới>\n```\n(mỗi thay đổi một dòng) rồi nhắc người dùng bấm ✅ Thực hiện. Không có thay đổi thì không ghi khối này.",
        (CheDo::KeHoach, _) => "CHẾ ĐỘ KẾ HOẠCH: chỉ trả lời / lên kế hoạch, không sửa dữ liệu.",
        (CheDo::TuDong, _) => "CHẾ ĐỘ TỰ ĐỘNG: được sửa trực tiếp và dùng các skill ohta-* khi người dùng yêu cầu. Sau mỗi thay đổi báo rõ đã đổi gì ở đơn nào.",
    };
    format!(
        "Bạn là trợ lý trong ứng dụng OHTA Teams (quản lý đơn gia công kim loại tấm trên Microsoft Teams). Trả lời tiếng Việt, ngắn gọn.\n\
         Dữ liệu đơn: dùng công cụ Bash chạy `cli-anything-ohta-teams --json …` (đã có trong PATH): gọi đúng tên trần này, không đường dẫn, không cd, mỗi lần MỘT lệnh, không nối lệnh bằng ; | &&. Không cần mở skill cho các lệnh dưới đây.\n\
         - Xem: `orders list [--search X] [--user TÊN] [--all] [--limit N]`, `orders get <mã>`.\n\
         - Giao đơn: `orders assign <mã> [<mã>…] [--do \"người triển khai\"] [--check \"người check\"]` (tên gọi / biệt danh cũng được; \"làm\", \"triển khai\" = --do). Không nói ai thì bỏ cờ đó. Vd \"131507 Khắc Chiến làm Trường check\" → `orders assign 131507 --do \"Khắc Chiến\" --check \"Trường\"`. Chạy NGAY ở mọi chế độ trừ Kế hoạch: không xem đơn trước, không hỏi lại, không ghi khối ke_hoach; lệnh tự tra tên và báo nếu trùng người.\n\
         - Lệnh bị từ chối quyền: nói ngắn gọn lệnh nào chưa chạy; app tự hiện nút cho phép. Không viết \"chờ phê duyệt\", không thử cách gọi khác.\n\
         - Gửi lên Teams (chat reply / create / forward, files upload, lamdon send-check / send-done): chạy lệnh như thường, app sẽ dừng lại và hiện nguyên lệnh cho người dùng duyệt. Lệnh trả \"Chưa gửi\" thì dừng và báo người dùng xem nút duyệt; khi được cho phép thì chạy lại đúng từng ký tự.\n\
         - Sửa cột khác: `orders edit <mã> --set \"Cột=giá trị\" [--set …]`. Người: tên thật, nhiều người cách nhau \", \". Ngày: dd/MM/yyyy.\n\
         - CLI làm trên danh sách đơn (không phải danh sách báo giá).\n\
         Người đang dùng app: {}. Hôm nay: {}.\n\
         Biệt danh → tên thật (người dùng hay gọi bằng biệt danh):\n{}\n\
         {}\n\n{}\n\n{}",
        (state.toi_ten)(),
        chrono::Local::now().format("%d/%m/%Y (%A)"),
        if bd.is_empty() { "(chưa có)".to_string() } else { bd.join("\n") },
        if them.trim().is_empty() { String::new() } else { format!("Hướng dẫn thêm của công ty:\n{}", them.trim()) },
        quy_tac,
        don.as_ref().map(|d| format!("Đây là HỘI THOẠI RIÊNG của đơn {} (mã {}), thư mục đơn: {}. \"đơn này\" là đơn đó; chỉ làm việc trên đơn và thư mục này. Làm đơn bằng các skill ohta-* (đọc, vẽ, CAP, sửa, gửi).", d.ma, d.id, d.tm.display())).unwrap_or_default()
    )
}

/// Gửi một lượt cho trợ lý (chạy cả khi khung chat đóng). `anh`: ảnh đính kèm (đường dẫn tệp).
pub fn gui(state: GuiState, don: Option<DonHoiThoai>, chu: String, cho_sua: bool, anh: Vec<std::path::PathBuf>) {
    gui_voi(state, don, chu, cho_sua, anh, Vec::new(), None);
}

/// `cho_phep`: quy tắc của đúng các lệnh người dùng vừa bấm cho phép.
fn gui_voi(state: GuiState, don: Option<DonHoiThoai>, chu: String, cho_sua: bool, anh: Vec<std::path::PathBuf>, cho_phep: Vec<String>, cho_gui: Option<String>) {
    let mut tl = lay(state, &don);
    if tl.dang {
        return;
    }
    if don.is_some() && (state.hoi_thoai)().values().filter(|t| t.dang).count() >= SO_CHAY {
        tl.dong.push(DongChat::Loi(format!("Đang có {SO_CHAY} đơn chạy. Đợi một đơn xong rồi gửi lại.")));
        dat(state, &don, tl);
        return;
    }
    let che_do = CheDo::tu_ma(&doc_chon(state, &don, "tl_che_do"));
    let model = doc_chon(state, &don, "tl_model");
    let effort = doc_chon(state, &don, "tl_effort");
    let nhan_anh = if anh.is_empty() { String::new() } else { format!("\n🖼 {} ảnh", anh.len()) };
    tl.dong.push(if cho_sua { DongChat::Nguoi("✅ Thực hiện kế hoạch".into()) } else { DongChat::Nguoi(format!("{chu}{nhan_anh}")) });
    tl.dang = true;
    tl.ke_hoach = false;
    tl.bi_chan.clear();
    tl.cho_gui.clear();
    let phien = tl.phien.clone();
    dat(state, &don, tl);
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
    let he = he_thong(state, &don, che_do, cho_sua);
    let goc = goc_ohta(state);
    spawn_forever(async move {
        let Some(goc) = goc else {
            let mut t = lay(state, &don);
            t.dong.push(DongChat::Loi("Chưa có thư mục OHTA_TOOL (06_Teams).".into()));
            t.dang = false;
            dat(state, &don, t);
            return;
        };
        let mut cuoi_ai = String::new();
        let k = khoa(&don);
        let tc = TuyChon { khoa: &k, thu_muc: don.as_ref().map(|d| d.tm.as_path()), cho_gui: cho_gui.as_deref(), phien: phien.as_deref(), cho_sua, che_do, model: &model, effort: &effort, cho_phep: &cho_phep };
        let kq = tro_ly::chay(&goc, &prompt, tc, &he, |s| {
            let mut t = lay(state, &don);
            match s {
                SuKien::Phien(p) => t.phien = Some(p),
                SuKien::Chu(c) => {
                    cuoi_ai = c.clone();
                    t.dong.push(DongChat::Ai(c));
                }
                SuKien::BiChan(c) => t.bi_chan = c,
                SuKien::Token(n) => t.token = n,
                SuKien::ChoGui(ma, mt) => {
                    if !t.cho_gui.iter().any(|x| x.0 == ma) {
                        t.cho_gui.push((ma, mt));
                    }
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
            dat(state, &don, t);
        })
        .await;
        let mut t = lay(state, &don);
        if let Err(e) = kq {
            t.dong.push(DongChat::Loi(e));
        }
        t.dang = false;
        dat(state, &don, t);
        // có thể đã sửa đơn → cập nhật danh sách ngay
        if cho_sua || cho_gui.is_some() || che_do == CheDo::TuDong {
            if let Some(cfg) = (state.tab_cfg)() {
                crate::gui::cap_nhat_danh_sach_nen(state, cfg, true).await;
            }
        }
    });
}

/// Nút chọn nhỏ dạng "viên" trong thanh dưới ô nhập (mở danh sách khi bấm).
fn chon_vien(state: GuiState, don: Option<DonHoiThoai>, ten: &'static str, mo: Signal<String>, hien: String, khoa: &'static str, ds: &'static [(&'static str, &'static str)]) -> Element {
    let mut mo = mo;
    let dang_mo = mo() == khoa;
    let cur = doc_chon(state, &don, khoa);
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
                    for (ma, nhan, don) in ds.iter().map(|x| (x.0, x.1, don.clone())) {
                        div {
                            style: if ma == cur { "padding:4px 10px;font-size:12.5px;cursor:pointer;background:#EEF2FF;font-weight:600;" } else { "padding:4px 10px;font-size:12.5px;cursor:pointer;" },
                            onclick: move |_| { ghi_chon(state, &don, khoa, ma); mo.set(String::new()); },
                            "{nhan}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn TroLyPane(don: Option<DonHoiThoai>, on_an: EventHandler<()>) -> Element {
    let mut state = use_context::<GuiState>();
    let mut o_nhap = use_signal(String::new);
    // đang mở danh sách chọn nào ("tl_model" / "tl_effort" / "tl_che_do" / "skill")
    let mut mo = use_signal(String::new);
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
    // cây đơn bấm 💬 → chèn đường dẫn vào ô nhập
    if let Some(x) = (state.tro_ly_chen)().filter(|_| don.is_none()) {
        state.tro_ly_chen.set(None);
        let mut v = o_nhap.peek().clone();
        if !v.is_empty() && !v.ends_with(' ') {
            v.push(' ');
        }
        v.push_str(&x);
        o_nhap.set(v);
    }
    let tl = lay(state, &don);
    let so_dong = tl.dong.len();
    use_effect(use_reactive!(|so_dong| {
        let _ = so_dong;
        let _ = document::eval("document.getElementById('tl-cuoi')?.scrollIntoView({block:'end'})");
    }));
    let don_nhap = don.clone();
    let gui_nhap = use_callback(move |_: ()| {
        let c = o_nhap().trim().to_string();
        let ds_anh: Vec<std::path::PathBuf> = anh().into_iter().map(|x| x.0).collect();
        if (!c.is_empty() || !ds_anh.is_empty()) && !lay(state, &don_nhap).dang {
            o_nhap.set(String::new());
            anh.set(Vec::new());
            let c = if c.is_empty() { "Xem ảnh đính kèm.".to_string() } else { c };
            gui(state, don_nhap.clone(), c, false, ds_anh);
        }
    });
    let _ = mo(); // vẽ lại khi chọn xong (giá trị chọn nằm trong registry)
    let model = doc_chon(state, &don, "tl_model");
    let effort = doc_chon(state, &don, "tl_effort");
    let che_do = doc_chon(state, &don, "tl_che_do");
    let (don_moi, don_th, don_bo, don_dung) = (don.clone(), don.clone(), don.clone(), don.clone());
    let dang_co = !tl.dong.is_empty();
    let ten = |ds: &[(&str, &str)], ma: &str| ds.iter().find(|x| x.0 == ma).map(|x| x.1.to_string()).unwrap_or_else(|| ma.to_string());
    let (cd_nhan, cd_mo_ta) = CHE_DO.iter().find(|x| x.0 == che_do).map(|x| (x.1, x.2)).unwrap_or((CHE_DO[0].1, CHE_DO[0].2));
    let skills = if mo() == "skill" { goc_ohta(state).map(|g| tro_ly::ds_skill(&g)).unwrap_or_default() } else { Vec::new() };
    let la_bao_gia = (state.o_xem)() != 0;
    rsx! {
            div { style: "flex:1;min-width:0;min-height:0;display:flex;flex-direction:column;",
                div { style: "display:flex;align-items:center;justify-content:space-between;padding:8px 12px;border-bottom:1px solid #E4E7EB;background:#fff;",
                    strong { style: "font-size:13px;", if let Some(d) = &don { "✳ Hội thoại {d.ma}" } else { "✳ Claude Code" } }
                    div { style: "display:flex;gap:6px;",
                        button { class: "btn btn-sec btn-sm", disabled: tl.dang, title: "Bắt đầu cuộc chat mới", onclick: move |_| { let cu = lay(state, &don_moi); dat(state, &don_moi, TroLy { chon: cu.chon, ..Default::default() }) }, "＋ Cuộc mới" }
                        button { class: "btn btn-sec btn-sm", onclick: move |_| on_an.call(()), "×" }
                    }
                }
                div { style: "flex:1;overflow:auto;padding:10px 12px;display:flex;flex-direction:column;gap:6px;",
                    if !dang_co && don.is_some() {
                        div { style: "color:#7B8794;font-size:12.5px;line-height:1.7;margin-top:8px;",
                            "Chưa có hội thoại với đơn này. Ví dụ:"
                            br {}
                            "• /ohta-doc đọc bản vẽ đơn này"
                            br {}
                            "• Vẽ lại tấm 2, lỗ Ø9"
                            br {}
                            "• /ohta-sua theo tin mới nhất trong chuỗi trao đổi"
                        }
                    }
                    if !dang_co && don.is_none() {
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
                            button { class: "btn btn-sm", style: "background:#027A48;border-color:#027A48;", onclick: move |_| gui(state, don_th.clone(), String::new(), true, Vec::new()), "✅ Thực hiện" }
                            button {
                                class: "btn btn-sec btn-sm",
                                onclick: move |_| { let mut t = lay(state, &don_bo); t.ke_hoach = false; dat(state, &don_bo, t); },
                                "Bỏ kế hoạch"
                            }
                        }
                    }
                    if !tl.dang {
                        for (ma, mt) in tl.cho_gui.clone() {
                            {
                                let (d1, d2, m1, m2) = (don.clone(), don.clone(), ma.clone(), ma.clone());
                                rsx! {
                                    div { key: "{ma}", style: "background:#FFFAEB;border:1px solid #FEDF89;border-radius:8px;padding:8px 10px;display:flex;flex-direction:column;gap:6px;font-size:12px;color:#93370D;",
                                        strong { "Gửi lên Teams, cần bạn duyệt:" }
                                        div { style: "font-family:Consolas,monospace;font-size:11.5px;white-space:pre-wrap;word-break:break-all;background:#fff;border-radius:5px;padding:4px 6px;", "{mt}" }
                                        div { style: "display:flex;gap:6px;",
                                            button {
                                                class: "btn btn-sm",
                                                style: "background:#027A48;border-color:#027A48;",
                                                onclick: move |_| {
                                                    let so = chrono::Local::now().timestamp_nanos_opt().unwrap_or_default();
                                                    gui_voi(state, d1.clone(), "Tôi duyệt gửi. Chạy lại đúng lệnh gửi vừa rồi, giữ nguyên từng ký tự, đúng một lần, rồi báo kết quả.".into(), false, Vec::new(), Vec::new(), Some(format!("{m1}:{so}")));
                                                },
                                                "✅ Duyệt và gửi"
                                            }
                                            button {
                                                class: "btn btn-sec btn-sm",
                                                onclick: move |_| { let mut t = lay(state, &d2); t.cho_gui.retain(|x| x.0 != m2); dat(state, &d2, t); },
                                                "Không gửi"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if !tl.bi_chan.is_empty() && !tl.dang {
                        {
                            let (d1, d2) = (don.clone(), don.clone());
                            let quy_tac: Vec<String> = tl.bi_chan.iter().filter_map(|c| c.quy_tac.clone()).collect();
                            let co = !quy_tac.is_empty();
                            let haiku = che_do == "auto" && model == "haiku";
                            rsx! {
                                div { style: "background:#FFFAEB;border:1px solid #FEDF89;border-radius:8px;padding:8px 10px;display:flex;flex-direction:column;gap:6px;font-size:12px;color:#93370D;",
                                    strong { "Claude Code chưa cho chạy:" }
                                    for c in tl.bi_chan.clone() {
                                        div { style: "font-family:Consolas,monospace;font-size:11.5px;white-space:pre-wrap;word-break:break-all;background:#fff;border-radius:5px;padding:4px 6px;",
                                            "{c.mo_ta}"
                                            if c.quy_tac.is_none() {
                                                span { style: "color:#B42318;", " (không duyệt được từ đây)" }
                                            }
                                        }
                                    }
                                    if haiku {
                                        span { "Haiku không có chế độ Tự động nên lệnh sửa đều phải duyệt; chọn Sonnet / Opus để bớt phải duyệt." }
                                    }
                                    div { style: "display:flex;gap:6px;",
                                        if co {
                                            button {
                                                class: "btn btn-sm",
                                                style: "background:#027A48;border-color:#027A48;",
                                                onclick: move |_| gui_voi(state, d1.clone(), "Tôi cho phép. Chạy lại đúng lệnh vừa bị chặn, giữ nguyên từng ký tự, rồi báo kết quả.".into(), false, Vec::new(), quy_tac.clone(), None),
                                                "✅ Cho phép và chạy"
                                            }
                                        }
                                        button {
                                            class: "btn btn-sec btn-sm",
                                            onclick: move |_| { let mut t = lay(state, &d2); t.bi_chan.clear(); dat(state, &d2, t); },
                                            if co { "Không chạy" } else { "Đóng" }
                                        }
                                    }
                                }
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
                                    gui_nhap.call(());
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
                            {chon_vien(state, don.clone(), "Model", mo, ten(MODEL, &model), "tl_model", MODEL)}
                            {chon_vien(state, don.clone(), "Mức suy nghĩ", mo, ten(EFFORT, &effort), "tl_effort", EFFORT)}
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
                                        for (ma, nhan, mt, don) in CHE_DO.iter().map(|x| (x.0, x.1, x.2, don.clone())) {
                                            div {
                                                style: if ma == che_do { "padding:5px 10px;cursor:pointer;background:#EEF2FF;" } else { "padding:5px 10px;cursor:pointer;" },
                                                onclick: move |_| { ghi_chon(state, &don, "tl_che_do", ma); mo.set(String::new()); },
                                                div { style: "font-size:12.5px;font-weight:600;", "{nhan}" }
                                                div { style: "font-size:11px;color:#7B8794;", "{mt}" }
                                            }
                                        }
                                    }
                                }
                            }
                            if tl.dang {
                                button { class: "btn btn-sec btn-sm", onclick: move |_| tro_ly::dung(&khoa(&don_dung)), "■ Dừng" }
                            } else {
                                button { class: "btn btn-sm", disabled: o_nhap().trim().is_empty() && anh().is_empty(), onclick: move |_| gui_nhap.call(()), "↑" }
                            }
                        }
                    }
                    if tl.token > 0 {
                        div { style: "font-size:11px;color:#7B8794;margin-top:4px;", "Đang mang {tl.token / 1000}k token" }
                    }
                    if che_do == "auto" {
                        div { style: "font-size:11px;color:#B54708;margin-top:4px;", "Tự động: Claude Code tự sửa đơn / chạy skill; gửi lên Teams vẫn phải duyệt." }
                    }
                }
            }
    }
}
