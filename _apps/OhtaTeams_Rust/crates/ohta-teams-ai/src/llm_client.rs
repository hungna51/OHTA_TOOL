use crate::ai_schema::{
    co_fallback, parse_claude_envelope, TokenUsage, BETA_FALLBACK, PHIEN_BAN_API, URL_CLAUDE,
};
use futures_util::StreamExt;
use ohta_teams_core::config::{doc_reg, ghi_reg, thu_muc_goc};
use regex::Regex;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;
use tokio::process::Command;
use winreg::enums::HKEY_CURRENT_USER;
use winreg::RegKey;

pub const NGUON_CLAUDE: &str = "claude";
pub const NGUON_CLI_CLAUDE: &str = "claude_cli";
pub const NGUON_CLI_AGY: &str = "antigravity";

/// Nhà cung cấp AI khi chạy bằng API. Claude gọi API riêng của Anthropic; các hãng khác dùng chuẩn OpenAI Chat Completions.
pub struct NhaCungCap {
    pub ma: &'static str,
    pub ten: &'static str,
    pub url: &'static str,
    pub goi_y: &'static [&'static str],
}

pub const CAC_NCC: &[NhaCungCap] = &[
    NhaCungCap { ma: "claude", ten: "Claude (Anthropic)", url: URL_CLAUDE, goi_y: &["claude-opus-5-5", "claude-sonnet-5-5", "claude-haiku-5-5"] },
    NhaCungCap { ma: "openai", ten: "ChatGPT (OpenAI)", url: "https://api.openai.com/v1/chat/completions", goi_y: &["gpt-5", "gpt-5-mini", "gpt-4.1"] },
    NhaCungCap { ma: "gemini", ten: "Gemini (Google)", url: "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions", goi_y: &["gemini-2.5-pro", "gemini-2.5-flash"] },
    NhaCungCap { ma: "deepseek", ten: "DeepSeek", url: "https://api.deepseek.com/chat/completions", goi_y: &["deepseek-chat", "deepseek-reasoner"] },
    NhaCungCap { ma: "grok", ten: "Grok (xAI)", url: "https://api.x.ai/v1/chat/completions", goi_y: &["grok-4", "grok-3-mini"] },
    NhaCungCap { ma: "mistral", ten: "Mistral", url: "https://api.mistral.ai/v1/chat/completions", goi_y: &["mistral-large-latest", "pixtral-large-latest"] },
    NhaCungCap { ma: "qwen", ten: "Qwen (Alibaba)", url: "https://dashscope-intl.aliyuncs.com/compatible-mode/v1/chat/completions", goi_y: &["qwen-max", "qwen-vl-max"] },
];

/// Nhà cung cấp theo mã (không có → Claude).
pub fn ncc(ma: &str) -> &'static NhaCungCap {
    CAC_NCC.iter().find(|n| n.ma == ma).unwrap_or(&CAC_NCC[0])
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CauHinhAi {
    pub nguon: String,
    pub model: String,
    /// mã nhà cung cấp khi nguon = API (xem CAC_NCC)
    pub ncc: String,
    pub key_rieng: String,
    pub suy_nghi: bool,
    pub bai_hoc_dir: String,
    pub dong_y: bool,
}

fn reg_ai_fallback(ten: &str) -> String {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(k) = hkcu.open_subkey("Software\\OFT_Lisp\\OhtaTool\\AI") else {
        return String::new();
    };
    k.get_value::<String, _>(ten).unwrap_or_default()
}

pub fn doc_cau_hinh_ai() -> CauHinhAi {
    let nguon_raw = doc_reg("ai_nguon", "");
    let nguon = match nguon_raw.trim() {
        // "ling" (đã bỏ) → về API
        "" | "ling" => NGUON_CLAUDE.to_string(),
        "cli_agy" => NGUON_CLI_AGY.to_string(),
        "cli_claude" => NGUON_CLI_CLAUDE.to_string(),
        other => other.to_string(),
    };
    let mut model = doc_reg("ai_model", "");
    if model.trim().is_empty() {
        model = reg_ai_fallback("model");
    }
    if model.trim().is_empty() {
        model = crate::ai_schema::MODEL_MAC_DINH.to_string();
    }
    CauHinhAi {
        nguon,
        model,
        ncc: ncc(&doc_reg("ai_ncc", "claude")).ma.to_string(),
        key_rieng: doc_reg("ai_key_rieng", ""),
        suy_nghi: doc_reg("ai_suy_nghi", "0") == "1",
        bai_hoc_dir: doc_reg("ai_bai_hoc_dir", ""),
        dong_y: doc_reg("ai_dong_y", "0") == "1",
    }
}

pub fn ghi_cau_hinh_ai(cfg: &CauHinhAi) -> Result<(), String> {
    ghi_reg("ai_nguon", &cfg.nguon);
    ghi_reg("ai_model", &cfg.model);
    ghi_reg("ai_ncc", &cfg.ncc);
    ghi_reg("ai_key_rieng", &cfg.key_rieng);
    ghi_reg("ai_suy_nghi", if cfg.suy_nghi { "1" } else { "0" });
    ghi_reg("ai_bai_hoc_dir", &cfg.bai_hoc_dir);
    ghi_reg("ai_dong_y", if cfg.dong_y { "1" } else { "0" });
    Ok(())
}

pub fn tep_key_ai(goc_ohta: &Path) -> PathBuf {
    goc_ohta.join("05_AI").join("data").join("ai.key")
}

pub fn tep_key_phong(goc_ohta: &Path, phong: u8) -> PathBuf {
    let name = match phong {
        2..=4 => format!("ai.key.phong{phong}"),
        _ => "ai.key".to_string(),
    };
    goc_ohta.join("05_AI").join("data").join(name)
}


fn doc_dong_key(path: &Path) -> String {
    let Ok(txt) = fs::read_to_string(path) else {
        return String::new();
    };
    for line in txt.lines() {
        let t = line.trim().trim_start_matches('\u{feff}');
        if !t.is_empty() && !t.starts_with('#') {
            return t.to_string();
        }
    }
    String::new()
}

pub fn doc_key_ai(goc_ohta: Option<&Path>, phong: Option<u8>) -> String {
    if let Ok(env_key) = std::env::var("ANTHROPIC_API_KEY") {
        if !env_key.trim().is_empty() {
            return env_key.trim().to_string();
        }
    }
    let reg_key = doc_reg("ai_key_rieng", "");
    if !reg_key.trim().is_empty() {
        return reg_key.trim().to_string();
    }
    let root = goc_ohta
        .map(|p| p.to_path_buf())
        .or_else(|| {
            let s = thu_muc_goc();
            if s.trim().is_empty() {
                None
            } else {
                Some(PathBuf::from(s))
            }
        })
        .unwrap_or_else(|| PathBuf::from("."));
    if let Some(p) = phong {
        let k = doc_dong_key(&tep_key_phong(&root, p));
        if !k.is_empty() {
            return k;
        }
    }
    doc_dong_key(&tep_key_ai(&root))
}

/// API key của nhà cung cấp (không phải Claude): registry HKCU `ai_key_<mã>` (cùng chỗ với key Claude dán trong Cài đặt).
pub fn doc_key_ncc(ma: &str) -> String {
    doc_reg(&format!("ai_key_{ma}"), "").trim().to_string()
}

pub fn luu_key_ncc(ma: &str, key: &str) {
    ghi_reg(&format!("ai_key_{ma}"), key.trim());
}

pub fn luu_key_ai(goc_ohta: &Path, key: &str) -> Result<(), String> {
    let p = tep_key_ai(goc_ohta);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(p, format!("{}\n", key.trim())).map_err(|e| e.to_string())
}


/// Mô tả ngắn nguồn đang dùng, vd "API · ChatGPT (OpenAI) · gpt-5" / "Claude Code CLI".
pub fn mo_ta_nguon(cfg: &CauHinhAi) -> String {
    match cfg.nguon.as_str() {
        NGUON_CLI_CLAUDE | "cli_claude" => "Claude Code CLI".into(),
        NGUON_CLI_AGY | "cli_agy" => "Antigravity CLI".into(),
        _ => format!("API · {} · {}", ncc(&cfg.ncc).ten, cfg.model),
    }
}

/// Đã có API key cho nhà cung cấp `ma` chưa (Claude: ai.key / registry / ANTHROPIC_API_KEY).
pub fn co_key_ncc(goc_ohta: Option<&Path>, ma: &str) -> bool {
    if ma == "claude" {
        !doc_key_ai(goc_ohta, None).trim().is_empty()
    } else {
        !doc_key_ncc(ma).is_empty()
    }
}

/// Tìm lệnh `claude` hoặc `agy` có sẵn trên máy.
pub fn tim_cli(ten: &str) -> Option<String> {
    let candidates = match ten {
        "claude" | "claude_cli" | "cli_claude" => vec!["claude.cmd", "claude.exe", "claude"],
        "agy" | "antigravity" | "cli_agy" => vec!["agy.cmd", "agy.exe", "agy"],
        other => vec![other],
    };
    for cmd in candidates {
        if crate::lenh_an(cmd)
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok()
        {
            return Some(cmd.to_string());
        }
    }
    None
}

/// Bộ ghép SSE từ luồng Anthropic `/v1/messages` (thinking + text/tool_use + usage).
#[derive(Debug, Default)]
pub struct GhepLuong {
    pub model: String,
    pub id: String,
    pub stop_reason: String,
    pub thinking: String,
    pub text: String,
    pub tool_json: String,
    pub block_type: String,
    pub usage: TokenUsage,
}

impl GhepLuong {
    pub fn nap_dong(&mut self, line: &str, on_thinking: Option<&(dyn Fn(&str) + Send + Sync)>) {
        let trimmed = line.trim();
        let Some(data) = trimmed.strip_prefix("data:") else {
            return;
        };
        let data = data.trim();
        if data.is_empty() || data == "[DONE]" {
            return;
        }
        let Ok(v) = serde_json::from_str::<Value>(data) else {
            return;
        };
        let ev_type = v.get("type").and_then(|x| x.as_str()).unwrap_or("");
        match ev_type {
            "message_start" => {
                if let Some(msg) = v.get("message") {
                    if let Some(m) = msg.get("model").and_then(|x| x.as_str()) {
                        self.model = m.to_string();
                    }
                    if let Some(id) = msg.get("id").and_then(|x| x.as_str()) {
                        self.id = id.to_string();
                    }
                    if let Some(u) = msg.get("usage") {
                        self.usage.vao = u.get("input_tokens").and_then(|x| x.as_i64()).unwrap_or(0);
                    }
                }
            }
            "content_block_start" => {
                self.block_type = v
                    .get("content_block")
                    .and_then(|c| c.get("type"))
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string();
            }
            "content_block_delta" => {
                let Some(delta) = v.get("delta") else { return; };
                let dt = delta.get("type").and_then(|x| x.as_str()).unwrap_or("");
                match dt {
                    "thinking_delta" => {
                        if let Some(t) = delta.get("thinking").and_then(|x| x.as_str()) {
                            self.thinking.push_str(t);
                            if let Some(cb) = on_thinking {
                                cb(t);
                            }
                        }
                    }
                    "text_delta" => {
                        if let Some(t) = delta.get("text").and_then(|x| x.as_str()) {
                            self.text.push_str(t);
                        }
                    }
                    "input_json_delta" => {
                        if let Some(t) = delta.get("partial_json").and_then(|x| x.as_str()) {
                            self.tool_json.push_str(t);
                        }
                    }
                    _ => {}
                }
            }
            "message_delta" => {
                if let Some(sr) = v
                    .get("delta")
                    .and_then(|d| d.get("stop_reason"))
                    .and_then(|x| x.as_str())
                {
                    self.stop_reason = sr.to_string();
                }
                if let Some(u) = v.get("usage") {
                    self.usage.ra = u
                        .get("output_tokens")
                        .and_then(|x| x.as_i64())
                        .unwrap_or(self.usage.ra);
                }
            }
            _ => {}
        }
    }

    /// Trả về envelope JSON tương thích `parse_claude_envelope`.
    pub fn thanh_envelope_json(&self) -> String {
        let mut content = Vec::new();
        if !self.tool_json.trim().is_empty() {
            let input_val: Value = serde_json::from_str(&self.tool_json)
                .unwrap_or_else(|_| Value::String(self.tool_json.clone()));
            content.push(json!({
                "type": "tool_use",
                "name": "tra_ket_qua",
                "input": input_val,
            }));
        } else {
            content.push(json!({
                "type": "text",
                "text": self.text,
            }));
        }
        serde_json::to_string(&json!({
            "id": self.id,
            "model": self.model,
            "stop_reason": self.stop_reason,
            "content": content,
            "usage": {
                "input_tokens": self.usage.vao,
                "output_tokens": self.usage.ra,
            }
        }))
        .unwrap_or_default()
    }
}

pub async fn gui_claude(
    key: &str,
    body_json: &str,
    suy_nghi: Option<Arc<dyn Fn(&str) + Send + Sync>>,
) -> Result<String, String> {
    if key.trim().is_empty() {
        return Err("Chưa có API Key Claude (05_AI\\data\\ai.key hoặc Cài đặt AI)".into());
    }
    let client = Client::builder()
        .timeout(Duration::from_secs(240))
        .build()
        .map_err(|e| e.to_string())?;

    let mut payload: Value =
        serde_json::from_str(body_json).map_err(|e| format!("Body JSON lỗi: {e}"))?;
    let model = payload
        .get("model")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let want_stream = suy_nghi.is_some();
    if let Some(obj) = payload.as_object_mut() {
        if want_stream {
            obj.insert("stream".into(), Value::Bool(true));
        }
    }

    let mut delay = 2u64;
    for attempt in 0..=2 {
        let mut req = client
            .post(URL_CLAUDE)
            .header("x-api-key", key.trim())
            .header("anthropic-version", PHIEN_BAN_API)
            .header("content-type", "application/json");
        if co_fallback(&model) {
            req = req.header("anthropic-beta", BETA_FALLBACK);
        }
        let resp = req.json(&payload).send().await;

        match resp {
            Ok(r) => {
                let status = r.status();
                if status.as_u16() == 429 || status.is_server_error() {
                    let err_txt = r.text().await.unwrap_or_default();
                    if attempt < 2 {
                        tokio::time::sleep(Duration::from_secs(delay)).await;
                        delay *= 2;
                        continue;
                    }
                    return Err(format!("Claude HTTP {status}: {err_txt}"));
                }
                if !status.is_success() {
                    let err_txt = r.text().await.unwrap_or_default();
                    return Err(format!("Claude HTTP {status}: {err_txt}"));
                }
                if !want_stream {
                    return r.text().await.map_err(|e| e.to_string());
                }
                let mut ghep = GhepLuong::default();
                let mut stream = r.bytes_stream();
                let mut buf = String::new();
                while let Some(chunk) = stream.next().await {
                    let bytes = chunk.map_err(|e| e.to_string())?;
                    buf.push_str(&String::from_utf8_lossy(&bytes));
                    while let Some(pos) = buf.find('\n') {
                        let line = buf[..pos].to_string();
                        buf.drain(..=pos);
                        ghep.nap_dong(&line, suy_nghi.as_deref());
                    }
                }
                if !buf.trim().is_empty() {
                    ghep.nap_dong(&buf, suy_nghi.as_deref());
                }
                return Ok(ghep.thanh_envelope_json());
            }
            Err(e) => {
                if attempt < 2 {
                    tokio::time::sleep(Duration::from_secs(delay)).await;
                    delay *= 2;
                    continue;
                }
                return Err(format!("Lỗi gọi Claude API: {e}"));
            }
        }
    }
    Err("Không gọi được Claude API".into())
}

/// Chuyển payload Claude chuẩn sang OpenAI Chat Completions (ChatGPT, Gemini, DeepSeek, Grok, Mistral, Qwen).
/// Lược đồ JSON bắt buộc (output_config / tool) được chép vào lời hệ thống vì các hãng này không nhận dạng của Claude.
pub fn body_openai(body_claude_val: &Value, model_override: Option<&str>) -> Value {
    let model = model_override
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
        .or_else(|| {
            body_claude_val
                .get("model")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        })
        .unwrap_or_default();

    let mut messages: Vec<Value> = Vec::new();
    let mut sys_text = String::new();
    if let Some(sys) = body_claude_val.get("system") {
        match sys {
            Value::String(s) => sys_text.push_str(s),
            Value::Array(arr) => {
                for item in arr {
                    if let Some(t) = item.get("text").and_then(|v| v.as_str()) {
                        if !sys_text.is_empty() {
                            sys_text.push_str("\n\n");
                        }
                        sys_text.push_str(t);
                    }
                }
            }
            _ => {}
        }
    }
    let schema = body_claude_val
        .get("output_config")
        .and_then(|o| o.get("format"))
        .and_then(|f| f.get("schema"))
        .or_else(|| body_claude_val.get("tools").and_then(|t| t.get(0)).and_then(|t| t.get("input_schema")));
    if let Some(sc) = schema {
        sys_text.push_str("\n\n## JSON Schema bat buoc\n");
        sys_text.push_str(&serde_json::to_string(sc).unwrap_or_default());
        sys_text.push_str("\nChi tra ve DUY NHAT mot JSON object hop le theo schema tren.");
    }
    if !sys_text.is_empty() {
        messages.push(json!({"role": "system", "content": sys_text}));
    }

    if let Some(arr) = body_claude_val.get("messages").and_then(|v| v.as_array()) {
        for m in arr {
            let role = m.get("role").and_then(|v| v.as_str()).unwrap_or("user");
            let mut parts: Vec<Value> = Vec::new();
            if let Some(content) = m.get("content").and_then(|v| v.as_array()) {
                for c in content {
                    let ct = c.get("type").and_then(|v| v.as_str()).unwrap_or("");
                    if ct == "text" {
                        if let Some(t) = c.get("text").and_then(|v| v.as_str()) {
                            parts.push(json!({"type": "text", "text": t}));
                        }
                    } else if ct == "image" {
                        if let Some(src) = c.get("source") {
                            let mt = src.get("media_type").and_then(|v| v.as_str()).unwrap_or("image/png");
                            let d = src.get("data").and_then(|v| v.as_str()).unwrap_or("");
                            parts.push(json!({
                                "type": "image_url",
                                "image_url": {"url": format!("data:{mt};base64,{d}")}
                            }));
                        }
                    }
                }
            } else if let Some(s) = m.get("content").and_then(|v| v.as_str()) {
                parts.push(json!({"type": "text", "text": s}));
            }
            messages.push(json!({"role": role, "content": parts}));
        }
    }

    json!({
        "model": model,
        "messages": messages,
        "temperature": 0.1,
        "response_format": {"type": "json_object"}
    })
}

pub fn doi_phan_hoi_openai(js: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(js)
        .map_err(|e| format!("AI trả về không phải JSON: {e}"))?;
    let text = v
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(|c| c.as_str())
        .unwrap_or("");
    let u = v.get("usage").cloned().unwrap_or_else(|| json!({}));
    let wrapped = json!({
        "model": v.get("model").cloned().unwrap_or(Value::String(String::new())),
        "content": [{"type": "text", "text": text}],
        "usage": {
            "input_tokens": u.get("prompt_tokens").and_then(|x| x.as_u64()).unwrap_or(0),
            "output_tokens": u.get("completion_tokens").and_then(|x| x.as_u64()).unwrap_or(0),
        }
    });
    serde_json::to_string(&wrapped).map_err(|e| e.to_string())
}

pub async fn gui_openai(
    n: &NhaCungCap,
    key: &str,
    body_json: &str,
    model_override: Option<&str>,
) -> Result<String, String> {
    if key.trim().is_empty() {
        return Err(format!("Chưa có API Key {} (Cài đặt → 🤖 AI)", n.ten));
    }
    let body: Value =
        serde_json::from_str(body_json).map_err(|e| format!("Body JSON lỗi: {e}"))?;
    let client = Client::builder()
        .timeout(Duration::from_secs(180))
        .build()
        .map_err(|e| e.to_string())?;
    let payload = body_openai(&body, model_override);
    let resp = client
        .post(n.url)
        .bearer_auth(key.trim())
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("Lỗi gọi {}: {e}", n.ten))?;
    let status = resp.status();
    let txt = resp.text().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(format!("{} HTTP {status}: {txt}", n.ten));
    }
    doi_phan_hoi_openai(&txt)
}

/// Trích JSON từ văn bản trả về của CLI (`claude -p` / `agy -p`).
pub fn loc_json_tu_cli(text: &str) -> Result<Value, String> {
    let trimmed = text.trim();
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
        return Ok(v);
    }
    let re_fence = Regex::new(r"(?s)```(?:json)?\s*(\{.*?\}|\[.*?\])\s*```").unwrap();
    if let Some(cap) = re_fence.captures(trimmed) {
        if let Ok(v) = serde_json::from_str::<Value>(&cap[1]) {
            return Ok(v);
        }
    }
    if let (Some(a), Some(b)) = (trimmed.find('{'), trimmed.rfind('}')) {
        if b > a {
            if let Ok(v) = serde_json::from_str::<Value>(&trimmed[a..=b]) {
                return Ok(v);
            }
        }
    }
    Err("CLI không trả về JSON hợp lệ".into())
}

/// Chạy AI qua CLI local (`claude -p` hoặc `agy -p`) kèm thư mục tạm chứa `yeu_cau.md` & ảnh/PDF.
pub async fn gui_cli(
    nguon: &str,
    body_json: &str,
    thu_muc_goc_tep: &[PathBuf],
    suy_nghi: Option<Arc<dyn Fn(&str) + Send + Sync>>,
) -> Result<String, String> {
    let body: Value =
        serde_json::from_str(body_json).map_err(|e| format!("Body JSON lỗi: {e}"))?;
    let bin = tim_cli(nguon)
        .ok_or_else(|| format!("Không tìm thấy CLI `{nguon}` trong PATH"))?;

    let tmp_dir = std::env::temp_dir().join(format!(
        "ohta_cli_{}_{}",
        std::process::id(),
        chrono::Local::now().timestamp_millis()
    ));
    fs::create_dir_all(&tmp_dir).map_err(|e| e.to_string())?;

    let mut md = String::new();
    if let Some(sys) = body.get("system") {
        match sys {
            Value::String(s) => md.push_str(s),
            Value::Array(arr) => {
                for item in arr {
                    if let Some(t) = item.get("text").and_then(|v| v.as_str()) {
                        md.push_str(t);
                        md.push_str("\n\n");
                    }
                }
            }
            _ => {}
        }
    }
    md.push_str("\n---\n");
    if let Some(msgs) = body.get("messages").and_then(|v| v.as_array()) {
        for m in msgs {
            if let Some(content) = m.get("content").and_then(|v| v.as_array()) {
                for c in content {
                    if c.get("type").and_then(|v| v.as_str()) == Some("text") {
                        if let Some(t) = c.get("text").and_then(|v| v.as_str()) {
                            md.push_str(t);
                            md.push('\n');
                        }
                    }
                }
            }
        }
    }
    if let Some(schema) = body
        .get("output_config")
        .and_then(|o| o.get("format"))
        .and_then(|f| f.get("schema"))
    {
        md.push_str("\n## JSON Schema bat buoc\n```json\n");
        md.push_str(&serde_json::to_string_pretty(schema).unwrap_or_default());
        md.push_str("\n```\nChi tra ve DUY NHAT mot JSON hop le.\n");
    }

    let req_file = tmp_dir.join("yeu_cau.md");
    fs::write(&req_file, &md).map_err(|e| e.to_string())?;

    for (idx, src) in thu_muc_goc_tep.iter().enumerate() {
        if src.is_file() {
            let name = src
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("file");
            let _ = fs::copy(src, tmp_dir.join(format!("{idx:02}_{name}")));
        }
    }

    let prompt = format!(
        "Hay doc tep '{}' va cac tep ban ve trong thu muc hien tai roi tra ve dung JSON theo yeu cau.",
        req_file.display()
    );
    if let Some(cb) = &suy_nghi {
        cb(&format!("Đang gọi `{bin}`...\n"));
    }

    let mut cmd = Command::new(&bin);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: không bật cửa sổ đen khi gọi CLI từ giao diện
    cmd.current_dir(&tmp_dir)
        .arg("-p")
        .arg(prompt)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let output = cmd.output().await.map_err(|e| format!("Lỗi chạy {bin}: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let _ = fs::remove_dir_all(&tmp_dir);

    if !output.status.success() {
        return Err(format!("CLI {bin} lỗi: {stderr}"));
    }
    let val = loc_json_tu_cli(&stdout)?;
    let enveloped = json!({
        "model": nguon,
        "content": [{"type": "text", "text": serde_json::to_string(&val).unwrap_or(stdout)}],
        "usage": {"input_tokens": 0, "output_tokens": 0}
    });
    serde_json::to_string(&enveloped).map_err(|e| e.to_string())
}

/// Cổng gọi AI thống nhất (API theo nhà cung cấp / Claude Code CLI / Antigravity CLI), theo cấu hình Registry.
pub async fn gui_ai(
    goc_ohta: Option<&Path>,
    phong: Option<u8>,
    body_json: &str,
    tep_kem_cli: &[PathBuf],
    suy_nghi: Option<Arc<dyn Fn(&str) + Send + Sync>>,
) -> Result<String, String> {
    let cfg = doc_cau_hinh_ai();
    match cfg.nguon.as_str() {
        NGUON_CLI_CLAUDE | "cli_claude" => {
            gui_cli(NGUON_CLI_CLAUDE, body_json, tep_kem_cli, suy_nghi).await
        }
        NGUON_CLI_AGY | "cli_agy" => {
            gui_cli(NGUON_CLI_AGY, body_json, tep_kem_cli, suy_nghi).await
        }
        _ if cfg.ncc != "claude" => {
            let n = ncc(&cfg.ncc);
            // model trong body là model Claude do phòng AI dựng sẵn → luôn thay bằng model của hãng đã chọn
            let model = if cfg.model.trim().is_empty() || cfg.model.starts_with("claude-") { n.goi_y[0] } else { cfg.model.as_str() };
            gui_openai(n, &doc_key_ncc(n.ma), body_json, Some(model)).await
        }
        _ => {
            let key = doc_key_ai(goc_ohta, phong);
            gui_claude(&key, body_json, suy_nghi).await
        }
    }
}

/// Kiểm tra nhanh parser JSON envelope trả về từ AI.
pub fn kiem_envelope_json(raw: &str) -> (Result<Map<String, Value>, String>, TokenUsage) {
    let (res, usage) = parse_claude_envelope(raw);
    match res {
        Ok(Value::Object(m)) => (Ok(m), usage),
        Ok(_) => (Err("AI trả về không phải JSON object".into()), usage),
        Err(e) => (Err(e), usage),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ghep_luong_sse_va_ling() {
        let mut g = GhepLuong::default();
        g.nap_dong(
            r#"data: {"type":"message_start","message":{"id":"m1","model":"claude-sonnet-4-6","usage":{"input_tokens":12}}}"#,
            None,
        );
        g.nap_dong(
            r#"data: {"type":"content_block_delta","delta":{"type":"thinking_delta","thinking":"suy nghi..."}}"#,
            None,
        );
        g.nap_dong(
            r#"data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"{\"ok\":true}"}}"#,
            None,
        );
        g.nap_dong(
            r#"data: {"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"output_tokens":7}}"#,
            None,
        );
        assert_eq!(g.thinking, "suy nghi...");
        let env = g.thanh_envelope_json();
        let (parsed, usage) = parse_claude_envelope(&env);
        assert_eq!(parsed.unwrap()["ok"], json!(true));
        assert_eq!(usage.vao, 12);
        assert_eq!(usage.ra, 7);

        let l = doi_phan_hoi_openai(
            r#"{"model":"gpt-5","choices":[{"message":{"content":"{\"a\":1}"}}],"usage":{"prompt_tokens":3,"completion_tokens":4}}"#,
        )
        .unwrap();
        let (p2, _) = parse_claude_envelope(&l);
        assert_eq!(p2.unwrap()["a"], json!(1));
    }

    #[test]
    fn body_openai_chep_schema_va_anh() {
        let b = json!({
            "model": "claude-opus-5-5",
            "system": [{"type": "text", "text": "Doc ban ve"}],
            "output_config": {"format": {"schema": {"type": "object", "required": ["tam"]}}},
            "messages": [{"role": "user", "content": [
                {"type": "text", "text": "xin chao"},
                {"type": "image", "source": {"media_type": "image/png", "data": "QUJD"}}
            ]}]
        });
        let o = body_openai(&b, Some("gpt-5"));
        assert_eq!(o["model"], "gpt-5");
        let sys = o["messages"][0]["content"].as_str().unwrap();
        assert!(sys.starts_with("Doc ban ve") && sys.contains("\"required\":[\"tam\"]"));
        assert_eq!(o["messages"][1]["content"][1]["image_url"]["url"], "data:image/png;base64,QUJD");
        assert_eq!(ncc("khong-co").ma, "claude");
    }
}
