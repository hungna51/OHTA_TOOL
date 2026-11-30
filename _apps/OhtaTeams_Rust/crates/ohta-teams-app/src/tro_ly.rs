//! Trợ lý trong app: chạy Claude Code (`claude -p … --output-format stream-json`) ở thư mục OHTA_TOOL để nó dùng
//! skill + `cli-anything-ohta-teams` giao / phân đơn, chỉnh ngày. Hai bước: lượt thường chạy với OHTA_CHI_XEM=1
//! (CLI từ chối mọi lệnh sửa) và AI trả khối ```ke_hoach; người dùng bấm "Thực hiện" thì lượt sau mới được sửa.

use std::path::Path;
use std::process::Stdio;
use std::sync::Mutex;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, BufReader};

/// Các cuộc đang được yêu cầu dừng (khoá: "" = Trợ lý, còn lại = mã đơn).
static DUNG: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Dừng lượt đang chạy của một cuộc.
pub fn dung(khoa: &str) {
    DUNG.lock().unwrap_or_else(|e| e.into_inner()).push(khoa.to_string());
}

/// Lấy (và xoá) yêu cầu dừng của một cuộc.
fn lay_dung(khoa: &str) -> bool {
    let mut d = DUNG.lock().unwrap_or_else(|e| e.into_inner());
    let co = d.iter().any(|x| x == khoa);
    d.retain(|x| x != khoa);
    co
}

#[derive(Clone, PartialEq, Debug)]
pub struct LenhChan {
    pub mo_ta: String,
    /// Quy tắc cho phép đúng lệnh này; None = không duyệt từ app được.
    pub quy_tac: Option<String>,
}

/// Quy tắc --allowedTools cho ĐÚNG một lệnh. Lệnh có `*`, ngoặc tròn hay `:` cuối có nghĩa riêng trong quy tắc (có thể
/// thành cho phép cả họ lệnh) nên không cho duyệt.
fn lenh_chan(ten: &str, dau_vao: &Value) -> LenhChan {
    let Some(l) = dau_vao["command"].as_str().filter(|_| matches!(ten, "Bash" | "PowerShell")) else {
        let tep = dau_vao["file_path"].as_str().or_else(|| dau_vao["skill"].as_str()).unwrap_or("");
        return LenhChan { mo_ta: format!("{ten} {tep}").trim().to_string(), quy_tac: None };
    };
    let quy_tac = (!l.trim().is_empty() && !l.contains(['*', '(', ')', '\n', '\r']) && !l.trim_end().ends_with(':')).then(|| format!("{ten}({l})"));
    LenhChan { mo_ta: l.to_string(), quy_tac }
}

pub enum SuKien {
    /// mã phiên Claude Code để nối tiếp cuộc chat
    Phien(String),
    /// một đoạn trả lời của AI
    Chu(String),
    /// AI đang chạy lệnh / công cụ
    Buoc(String),
    /// lệnh / công cụ Claude Code không cho chạy trong lượt (app chạy không có hộp duyệt)
    BiChan(Vec<LenhChan>),
    /// lệnh gửi lên Teams chờ người dùng duyệt: (mã, mô tả)
    ChoGui(String, String),
    /// số token cuộc chat đang mang
    Token(u64),
    /// kết thúc lượt; true = lỗi
    Xong(String, bool),
}

/// Một dòng stream-json của Claude Code → các sự kiện cho giao diện.
pub fn doc_dong(dong: &str) -> Vec<SuKien> {
    let Ok(v) = serde_json::from_str::<Value>(dong.trim()) else { return Vec::new() };
    let mut kq = Vec::new();
    match v["type"].as_str().unwrap_or("") {
        "system" => {
            if let Some(s) = v["session_id"].as_str() {
                kq.push(SuKien::Phien(s.to_string()));
            }
        }
        // kết quả công cụ: chỉ tìm dấu xin duyệt gửi của CLI
        "user" => {
            for c in v["message"]["content"].as_array().into_iter().flatten().filter(|c| c["type"] == "tool_result") {
                let chu = match &c["content"] {
                    Value::String(s) => s.clone(),
                    x => x.as_array().into_iter().flatten().filter_map(|y| y["text"].as_str()).collect::<Vec<_>>().join("\n"),
                };
                if let Some((ma, mt)) = crate::duyet_gui::doc_dau(&chu) {
                    kq.push(SuKien::ChoGui(ma, mt));
                }
            }
        }
        "assistant" => {
            let u = &v["message"]["usage"];
            let token: u64 = ["input_tokens", "cache_read_input_tokens", "cache_creation_input_tokens", "output_tokens"].iter().filter_map(|k| u[*k].as_u64()).sum();
            if token > 0 {
                kq.push(SuKien::Token(token));
            }
            for c in v["message"]["content"].as_array().into_iter().flatten() {
                match c["type"].as_str().unwrap_or("") {
                    "text" => {
                        let t = c["text"].as_str().unwrap_or("").trim();
                        if !t.is_empty() {
                            kq.push(SuKien::Chu(t.to_string()));
                        }
                    }
                    "tool_use" => {
                        let ten = c["name"].as_str().unwrap_or("?");
                        let mo_ta = c["input"]["command"].as_str().or_else(|| c["input"]["description"].as_str()).unwrap_or(ten);
                        let mo_ta: String = mo_ta.chars().take(200).collect();
                        kq.push(SuKien::Buoc(mo_ta));
                    }
                    _ => {}
                }
            }
        }
        "result" => {
            if let Some(s) = v["session_id"].as_str() {
                kq.push(SuKien::Phien(s.to_string()));
            }
            let mut chan: Vec<LenhChan> = Vec::new();
            for x in v["permission_denials"].as_array().into_iter().flatten() {
                let l = lenh_chan(x["tool_name"].as_str().unwrap_or("?"), &x["tool_input"]);
                if !chan.contains(&l) {
                    chan.push(l);
                }
            }
            if !chan.is_empty() {
                kq.push(SuKien::BiChan(chan));
            }
            let loi = v["is_error"].as_bool().unwrap_or(false) || v["subtype"].as_str().is_some_and(|s| s != "success");
            kq.push(SuKien::Xong(v["result"].as_str().unwrap_or("").to_string(), loi));
        }
        _ => {}
    }
    kq
}

/// Thư mục tạm chứa ảnh người dùng dán / chọn để gửi cho trợ lý (Claude Code được đọc thư mục này).
pub fn thu_muc_anh() -> std::path::PathBuf {
    std::env::temp_dir().join("OHTA_TOOL").join("tro_ly")
}

/// Lưu ảnh dán (data URL "data:image/png;base64,…") ra tệp; trả đường dẫn.
pub fn luu_anh_dan(data_url: &str) -> Option<std::path::PathBuf> {
    use base64::Engine as _;
    let (dau, b64) = data_url.split_once("base64,")?;
    let duoi = match dau {
        d if d.contains("image/jpeg") => "jpg",
        d if d.contains("image/gif") => "gif",
        d if d.contains("image/webp") => "webp",
        _ => "png",
    };
    let byte = base64::engine::general_purpose::STANDARD.decode(b64.trim()).ok()?;
    let d = thu_muc_anh();
    std::fs::create_dir_all(&d).ok()?;
    let f = d.join(format!("anh_{}.{duoi}", chrono::Local::now().format("%Y%m%d_%H%M%S_%3f")));
    std::fs::write(&f, byte).ok()?;
    Some(f)
}

/// Skill trong OHTA_TOOL\.claude\skills: (tên, mô tả ngắn) — để chọn bằng nút "/".
pub fn ds_skill(goc_ohta: &Path) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = std::fs::read_dir(goc_ohta.join(".claude").join("skills"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let md = std::fs::read_to_string(e.path().join("SKILL.md")).ok()?;
            let ten = e.file_name().to_string_lossy().to_string();
            let mo_ta = md
                .lines()
                .find_map(|l| l.strip_prefix("description:"))
                .map(|x| x.trim().trim_matches('"').chars().take(140).collect())
                .unwrap_or_default();
            Some((ten, mo_ta))
        })
        .collect();
    v.sort();
    v
}

/// Có kế hoạch chờ xác nhận trong câu trả lời không.
/// AI đôi khi viết kế hoạch thành câu ("bấm ✅ Thực hiện…") mà quên khối ke_hoach → nhận cả hai.
pub fn co_ke_hoach(chu: &str) -> bool {
    chu.contains("```ke_hoach") || chu.contains("Thực hiện")
}

/// Chế độ quyền của trợ lý.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CheDo {
    /// chỉ xem + đưa kế hoạch, sửa khi người dùng bấm Thực hiện (CLI ép bằng OHTA_CHI_XEM)
    HoiTruoc,
    /// chỉ trả lời / lên kế hoạch, không sửa gì (permission-mode plan)
    KeHoach,
    /// Claude Code tự quyết từng lệnh (permission-mode auto) — dùng được các skill ohta-* (vẽ, CAP, gửi)
    TuDong,
}

impl CheDo {
    pub fn ma(self) -> &'static str {
        match self {
            CheDo::HoiTruoc => "hoi",
            CheDo::KeHoach => "plan",
            CheDo::TuDong => "auto",
        }
    }
    pub fn tu_ma(s: &str) -> CheDo {
        match s {
            "plan" => CheDo::KeHoach,
            "auto" => CheDo::TuDong,
            _ => CheDo::HoiTruoc,
        }
    }
}

/// Tuỳ chọn của một lượt.
pub struct TuyChon<'a> {
    /// cuộc nào ("" = Trợ lý, còn lại = mã đơn)
    pub khoa: &'a str,
    /// thư mục đơn của hội thoại đơn
    pub thu_muc: Option<&'a Path>,
    /// "<mã>:<số>" của lệnh gửi người dùng vừa duyệt
    pub cho_gui: Option<&'a str>,
    pub phien: Option<&'a str>,
    /// người dùng đã bấm Thực hiện (chế độ Hỏi trước)
    pub cho_sua: bool,
    pub che_do: CheDo,
    /// "opus" / "sonnet" / "haiku"
    pub model: &'a str,
    /// low … max
    pub effort: &'a str,
    /// quy tắc người dùng vừa bấm cho phép (đúng các lệnh bị chặn ở lượt trước)
    pub cho_phep: &'a [String],
}

/// Lệnh Trợ lý được chạy ở chế độ Hỏi trước: chỉ CLI của app, gọi tên trần hoặc đường dẫn đầy đủ của exe cạnh app
/// (skill ghi đường dẫn đầy đủ), qua Bash hoặc PowerShell.
fn lenh_cho_phep(bin: &Path) -> Vec<String> {
    let mut v = Vec::new();
    for t in ["cli-anything-ohta-teams", "cli-anything-ohta-teams.exe"] {
        v.extend([format!("Bash({t}:*)"), format!("PowerShell({t}:*)")]);
        let p = bin.join(t).to_string_lossy().replace('\\', "/");
        let posix = match p.split_once(":/") {
            Some((o, r)) => format!("/{}/{r}", o.to_lowercase()),
            None => p.clone(),
        };
        v.extend([format!("Bash(\"{p}\":*)"), format!("Bash(\"{posix}\":*)")]);
    }
    v.extend(["Read", "Grep", "Glob"].map(String::from));
    v
}

/// Chế độ Tự động: chỉ giao đơn và lệnh xem được chạy sẵn. Sửa cột, gửi tin, gửi đơn vẫn qua bộ xét của Claude Code.
fn lenh_tu_dong() -> Vec<String> {
    let mut v = Vec::new();
    for t in ["cli-anything-ohta-teams", "cli-anything-ohta-teams.exe"] {
        for j in ["", " --json"] {
            for l in ["orders assign", "orders get", "orders list", "chat read", "files list", "status"] {
                v.push(format!("Bash({t}{j} {l}:*)"));
            }
        }
    }
    v
}

/// Chạy một lượt Claude Code ở thư mục OHTA_TOOL.
pub async fn chay(goc_ohta: &Path, prompt: &str, tc: TuyChon<'_>, he_thong: &str, mut bao: impl FnMut(SuKien)) -> Result<(), String> {
    let claude = ohta_teams_ai::llm_client::tim_cli("claude").ok_or("Không tìm thấy Claude Code (lệnh claude) trên máy này.")?;
    let bin = std::env::current_exe().ok().and_then(|p| p.parent().map(|x| x.to_path_buf())).unwrap_or_default();
    let path = format!("{};{}", bin.display(), std::env::var("PATH").unwrap_or_default());
    let mut cmd = tokio::process::Command::new(&claude);
    cmd.current_dir(goc_ohta)
        .env("PATH", path)
        .args(["-p", prompt, "--output-format", "stream-json", "--verbose", "--append-system-prompt", he_thong])
        .args(["--model", tc.model, "--effort", tc.effort])
        // ảnh người dùng dán nằm ngoài OHTA_TOOL → cho Claude Code đọc thư mục đó
        .arg("--add-dir")
        .arg(thu_muc_anh())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    if let Some(t) = tc.thu_muc {
        cmd.arg("--add-dir").arg(t);
    }
    // gửi lên Teams luôn phải bấm duyệt, ở mọi chế độ
    cmd.env(crate::duyet_gui::CHAN, "1").env_remove(crate::duyet_gui::CHO);
    if let Some(c) = tc.cho_gui {
        cmd.env(crate::duyet_gui::CHO, c);
    }
    if let Some(p) = tc.phien {
        cmd.args(["--resume", p]);
    }
    match tc.che_do {
        CheDo::HoiTruoc => {
            cmd.arg("--allowedTools").args(lenh_cho_phep(&bin)).args(tc.cho_phep).args(["--disallowedTools", "Write,Edit,NotebookEdit,WebFetch,WebSearch"]);
        }
        CheDo::KeHoach => {
            cmd.args(["--permission-mode", "plan"]);
        }
        CheDo::TuDong => {
            // Haiku không có chế độ auto: Claude Code lặng lẽ về "default", lệnh nào cũng đòi duyệt → cấp sẵn giao đơn và lệnh xem
            cmd.args(["--permission-mode", "auto"]).arg("--allowedTools").args(lenh_tu_dong()).args(tc.cho_phep);
        }
    }
    // chỉ chế độ Tự động, hoặc Hỏi trước sau khi bấm Thực hiện, mới được sửa dữ liệu qua CLI
    if tc.che_do == CheDo::TuDong || (tc.che_do == CheDo::HoiTruoc && tc.cho_sua) {
        cmd.env_remove("OHTA_CHI_XEM");
    } else {
        // "giao": chỉ xem nhưng giao đơn (orders assign) được chạy ngay
        cmd.env("OHTA_CHI_XEM", if tc.che_do == CheDo::HoiTruoc { "giao" } else { "1" });
    }
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);
    lay_dung(tc.khoa);
    let mut child = cmd.spawn().map_err(|e| format!("Không chạy được Claude Code: {e}"))?;
    let mut dong = BufReader::new(child.stdout.take().ok_or("Không đọc được Claude Code")?).lines();
    let mut da_xong = false;
    loop {
        tokio::select! {
            l = dong.next_line() => match l {
                Ok(Some(l)) => {
                    for s in doc_dong(&l) {
                        if matches!(s, SuKien::Xong(..)) {
                            da_xong = true;
                        }
                        bao(s);
                    }
                }
                _ => break,
            },
            _ = tokio::time::sleep(std::time::Duration::from_millis(300)) => {
                if lay_dung(tc.khoa) {
                    let _ = child.kill().await;
                    bao(SuKien::Xong("Đã dừng.".into(), true));
                    return Ok(());
                }
            }
        }
    }
    let out = child.wait_with_output().await.map_err(|e| e.to_string())?;
    if !da_xong {
        let loi = String::from_utf8_lossy(&out.stderr).trim().chars().take(600).collect::<String>();
        bao(SuKien::Xong(if loi.is_empty() { "Claude Code dừng mà không trả lời.".into() } else { loi }, true));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lenh_cho_phep_goi_ten_tran_va_duong_dan() {
        let s = lenh_cho_phep(Path::new("C:\\A B\\bin"));
        assert!(!lenh_tu_dong().iter().any(|x| x.contains("edit") || x.contains("send") || x.contains("reply")));
        for can in ["Bash(cli-anything-ohta-teams:*)", "Bash(\"C:/A B/bin/cli-anything-ohta-teams.exe\":*)", "Bash(\"/c/A B/bin/cli-anything-ohta-teams.exe\":*)"] {
            assert!(s.iter().any(|x| x == can), "{can}");
        }
    }

    #[test]
    fn lenh_bi_chan_hien_ra_va_chi_cho_phep_dung_lenh_do() {
        let r = r#"{"type":"result","subtype":"success","result":"x","permission_denials":[
            {"tool_name":"Bash","tool_input":{"command":"a edit 1 --set \"N=x\""}},{"tool_name":"Bash","tool_input":{"command":"a edit 1 --set \"N=x\""}},
            {"tool_name":"Bash","tool_input":{"command":"rm *"}},{"tool_name":"Write","tool_input":{"file_path":"C:/x.txt"}}]}"#;
        let ds = doc_dong(&r.replace('\n', ""));
        let [SuKien::BiChan(c), SuKien::Xong(..)] = &ds[..] else { panic!() };
        assert_eq!(c.len(), 3); // lệnh thử lại hai lần chỉ hiện một
        assert_eq!(c[0].quy_tac.as_deref(), Some(r#"Bash(a edit 1 --set "N=x")"#));
        assert_eq!((c[1].quy_tac.clone(), c[2].quy_tac.clone(), c[2].mo_ta.as_str()), (None, None, "Write C:/x.txt"));
    }

    #[test]
    fn doc_luong_stream_json() {
        assert!(!lay_dung("a"));
        dung("a");
        assert!(!lay_dung("b") && lay_dung("a") && !lay_dung("a")); // dừng đúng cuộc, một lần
        let ds = doc_dong(r#"{"type":"system","subtype":"init","session_id":"abc"}"#);
        assert!(matches!(&ds[..], [SuKien::Phien(s)] if s == "abc"));
        let ds = doc_dong(r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Xem đơn"},{"type":"tool_use","name":"Bash","input":{"command":"cli-anything-ohta-teams --json orders list"}}]}}"#);
        assert!(matches!(&ds[..], [SuKien::Chu(a), SuKien::Buoc(b)] if a == "Xem đơn" && b.contains("orders list")));
        let ds = doc_dong(r#"{"type":"result","subtype":"success","is_error":false,"result":"xong\n```ke_hoach\n081124-1: Hạn → 02/12/2026\n```","session_id":"abc"}"#);
        assert!(matches!(&ds[..], [SuKien::Phien(_), SuKien::Xong(t, false)] if co_ke_hoach(t)));
        assert!(doc_dong("không phải json").is_empty());
    }

    #[test]
    fn luu_anh_dan_ra_tep() {
        let p = luu_anh_dan("data:image/png;base64,iVBORw0KGgo=").expect("lưu được");
        assert_eq!(std::fs::read(&p).unwrap(), [0x89u8, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
        assert!(p.extension().is_some_and(|e| e == "png"));
        let _ = std::fs::remove_file(p);
        assert!(luu_anh_dan("không phải ảnh").is_none());
    }
}
