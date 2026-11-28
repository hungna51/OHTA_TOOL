use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

pub const URL_CLAUDE: &str = "https://api.anthropic.com/v1/messages";
pub const PHIEN_BAN_API: &str = "2026-10-21";
pub const BETA_FALLBACK: &str = "server-side-fallback-2026-07-01";
pub const MODEL_MAC_DINH: &str = "claude-opus-5-5";
pub const PDF_TOI_DA_BYTES: u64 = 22 * 1024 * 1024;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenUsage {
    pub vao: i64,
    pub ghi_cache: i64,
    pub doc_cache: i64,
    pub ra: i64,
}

impl TokenUsage {
    pub fn tong_vao(self) -> i64 {
        self.vao + self.ghi_cache + self.doc_cache
    }

    pub fn tien_usd(&self, model: &str) -> f64 {
        let (p_vao, p_ra, p_doc) = match model {
            "claude-opus-5-5" => (4.0, 20.0, 0.2),
            "claude-sonnet-5-5" => (2.0, 10.0, 0.2),
            "claude-haiku-5-5" => (0.1, 0.5, 0.01),
            _ => return 0.0,
        };
        (self.vao as f64 * p_vao
            + self.ghi_cache as f64 * p_vao * 1.25
            + self.doc_cache as f64 * p_doc
            + self.ra as f64 * p_ra)
            / 1_000_000.0
    }
}

/// Số JSON như `new JsonNumber(F(d))` bên C# (định dạng "0.##"): 2260 → `2260`, 27.5 → `27.5`, không ra `2260.0`.
pub fn so_json(d: f64) -> Value {
    serde_json::from_str(&crate::unfold::f2(d)).unwrap_or(Value::Null)
}

pub fn co_fallback(model: &str) -> bool {
    matches!(model, "claude-sonnet-5-5" | "claude-opus-5-5")
}

pub fn kieu(t: &str) -> Value {
    json!({ "type": t })
}

pub fn mang(item: Value) -> Value {
    json!({ "type": "array", "items": item })
}

pub fn lua_chon(gt: &[&str]) -> Value {
    json!({ "type": "string", "enum": gt })
}

pub fn obj(tt: &[(&str, Value)]) -> Value {
    let mut p = Map::new();
    let mut req = Vec::with_capacity(tt.len());
    for (ten, k) in tt {
        p.insert((*ten).to_string(), k.clone());
        req.push(Value::String((*ten).to_string()));
    }
    json!({
        "type": "object",
        "properties": p,
        "required": req,
        "additionalProperties": false
    })
}

pub fn khoi(text: &str, cache: bool) -> Value {
    let txt = if text.is_empty() { "(trống)" } else { text };
    if cache {
        json!({
            "type": "text",
            "text": txt,
            "cache_control": { "type": "ephemeral" }
        })
    } else {
        json!({ "type": "text", "text": txt })
    }
}

pub fn anh_khoi(b64: &str) -> Value {
    json!({
        "type": "image",
        "source": {
            "type": "base64",
            "media_type": "image/png",
            "data": b64
        }
    })
}

pub fn pdf_khoi(b64: &str) -> Value {
    json!({
        "type": "document",
        "source": {
            "type": "base64",
            "media_type": "application/pdf",
            "data": b64
        }
    })
}

pub fn body_claude(
    model: &str,
    max_tokens: u32,
    system_parts: Vec<(&str, bool)>,
    user_content: Vec<Value>,
    schema: Value,
) -> String {
    let mut body = Map::new();
    body.insert("model".into(), Value::String(model.to_string()));
    body.insert("max_tokens".into(), json!(max_tokens));
    if co_fallback(model) {
        body.insert("fallbacks".into(), Value::String("default".into()));
    }
    body.insert(
        "output_config".into(),
        json!({
            "effort": "high",
            "format": {
                "type": "json_schema",
                "schema": schema
            }
        }),
    );
    let sys: Vec<Value> = system_parts
        .into_iter()
        .map(|(txt, c)| khoi(txt, c))
        .collect();
    body.insert("system".into(), Value::Array(sys));
    body.insert(
        "messages".into(),
        json!([{
            "role": "user",
            "content": user_content
        }]),
    );
    Value::Object(body).to_string()
}

pub fn parse_claude_envelope(json_str: &str) -> (Result<Value, String>, TokenUsage) {
    let mut usage = TokenUsage::default();
    let Ok(goc) = serde_json::from_str::<Value>(json_str) else {
        return (Err("Phản hồi AI không đọc được".into()), usage);
    };
    if let Some(err) = goc.get("error").and_then(|e| e.as_object()) {
        let err_type = err.get("type").and_then(|x| x.as_str()).unwrap_or("");
        let msg = err.get("message").and_then(|x| x.as_str()).unwrap_or("");
        let friendly = match err_type {
            "authentication_error" => "API key sai hoặc đã bị xoá (05_AI\\data\\ai.key)".to_string(),
            "rate_limit_error" | "overloaded_error" => "AI đang quá tải, thử lại sau ít phút".to_string(),
            "billing_error" => "Tài khoản API hết tiền / chưa nạp tiền".to_string(),
            _ => {
                if msg.trim().is_empty() {
                    "AI báo lỗi".to_string()
                } else {
                    msg.to_string()
                }
            }
        };
        return (Err(friendly), usage);
    }
    if let Some(u) = goc.get("usage").and_then(|x| x.as_object()) {
        usage.vao = u.get("input_tokens").and_then(|x| x.as_i64()).unwrap_or(0);
        usage.ghi_cache = u
            .get("cache_creation_input_tokens")
            .and_then(|x| x.as_i64())
            .unwrap_or(0);
        usage.doc_cache = u
            .get("cache_read_input_tokens")
            .and_then(|x| x.as_i64())
            .unwrap_or(0);
        usage.ra = u.get("output_tokens").and_then(|x| x.as_i64()).unwrap_or(0);
    }
    let stop = goc.get("stop_reason").and_then(|x| x.as_str()).unwrap_or("");
    if stop == "refusal" {
        return (Err("AI từ chối đọc tệp này".into()), usage);
    }
    if stop == "max_tokens" {
        return (
            Err("Phản hồi bị cắt (tệp quá nhiều tấm) — tách PDF rồi chạy lại".into()),
            usage,
        );
    }
    let text = goc
        .get("content")
        .and_then(|x| x.as_array())
        .and_then(|arr| {
            arr.iter()
                .find(|b| b.get("type").and_then(|t| t.as_str()) == Some("text"))
        })
        .and_then(|b| b.get("text"))
        .and_then(|t| t.as_str());
    let Some(t) = text else {
        return (Err("Phản hồi AI không đúng mẫu".into()), usage);
    };
    match serde_json::from_str::<Value>(t) {
        Ok(nd) => (Ok(nd), usage),
        Err(_) => (Err("Phản hồi AI không đúng mẫu".into()), usage),
    }
}

pub fn json_str_or_scalar(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => if *b { "true" } else { "false" }.into(),
        _ => String::new(),
    }
}

pub fn ds_chu(v: Option<&Value>) -> Vec<String> {
    v.and_then(|x| x.as_array())
        .into_iter()
        .flatten()
        .map(|item| json_str_or_scalar(Some(item)))
        .filter(|s| !s.is_empty())
        .collect()
}
