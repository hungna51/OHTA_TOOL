use crate::chat::{doc_tin, gan_mentions, html_tra_loi, tag_html};
use crate::models::{AnhChuyen, CotList, DonTeams, NguoiTag, TepChuyen, TinNhan};
use crate::parse_graph::{bo_dau, html_decode};
use crate::table_rules::tach_nhan;
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use chrono::NaiveDateTime;
use regex::Regex;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

pub fn doc_tin_kenh(json: &str) -> Vec<TinNhan> {
    let Ok(v) = serde_json::from_str::<Value>(json) else {
        return Vec::new();
    };
    let mut kq = Vec::new();
    for goc in v.get("value").and_then(|x| x.as_array()).into_iter().flatten() {
        let mut cac_tin = vec![goc.clone()];
        if let Some(rep) = goc.get("replies").and_then(|x| x.as_array()) {
            cac_tin.extend(rep.iter().cloned());
        }
        let wrapped = json!({ "value": cac_tin }).to_string();
        let goc_id = goc.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
        for mut t in doc_tin(&wrapped) {
            t.goc_id = goc_id.clone();
            kq.push(t);
        }
    }
    kq
}

pub fn hoat_dong_cuoi(chuoi: &[&TinNhan]) -> Option<NaiveDateTime> {
    chuoi.iter().filter_map(|t| t.luc).max()
}

pub fn tin_can_chuyen(tat_ca: &[TinNhan], moc: NaiveDateTime, goc_cua_don: &HashSet<String>) -> Vec<TinNhan> {
    let mut kq: Vec<TinNhan> = tat_ca
        .iter()
        .filter(|t| t.la_tin_nguoi && t.luc.map(|l| l > moc).unwrap_or(false) && goc_cua_don.contains(&t.goc_id))
        .cloned()
        .collect();
    kq.sort_by_key(|t| t.luc);
    kq
}

pub fn dau_chuyen(nhom_nguon: &str, t: &TinNhan) -> String {
    let gio = t.luc.map(|l| l.format("%d/%m %H:%M").to_string()).unwrap_or_default();
    format!("[{nhom_nguon}] {} · {gio}", t.nguoi)
}

fn gon(s: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"\s+").unwrap());
    re.replace_all(s, " ").trim().to_string()
}

pub fn da_chuyen(dich: &[TinNhan], nhom_nguon: &str, t: &TinNhan) -> bool {
    let dau = dau_chuyen(nhom_nguon, t);
    let mut doan = gon(&t.chu);
    if doan.chars().count() > 40 {
        doan = doan.chars().take(40).collect();
    }
    dich.iter().any(|x| {
        let cx = gon(&x.chu);
        cx.contains(&dau) && cx.contains(&doan)
    })
}

pub fn html_chuyen(html: &str, anh: &[String]) -> String {
    static RE_AT: OnceLock<Regex> = OnceLock::new();
    static RE_ATT: OnceLock<Regex> = OnceLock::new();
    static RE_SRC: OnceLock<Regex> = OnceLock::new();
    let re_at = RE_AT.get_or_init(|| Regex::new(r"(?is)<at\b[^>]*>(.*?)</at>").unwrap());
    let re_att = RE_ATT.get_or_init(|| Regex::new(r"(?is)<attachment\b[^>]*>\s*</attachment>").unwrap());
    let re_src = RE_SRC.get_or_init(|| Regex::new(r#"src="([^"]+)""#).unwrap());

    let mut s = re_at.replace_all(html, "@$1").into_owned();
    s = re_att.replace_all(&s, "").into_owned();
    for (i, goc) in anh.iter().enumerate() {
        s = re_src
            .replace_all(&s, |c: &regex::Captures| {
                if html_decode(&c[1]) == *goc {
                    format!("src=\"../hostedContents/{}/$value\"", i + 1)
                } else {
                    c[0].to_string()
                }
            })
            .into_owned();
    }
    s
}

pub fn loai_anh(b: &[u8]) -> String {
    if b.len() > 3 && b[0] == 0xFF && b[1] == 0xD8 {
        "image/jpeg".into()
    } else if b.len() > 3 && &b[..3] == b"GIF" {
        "image/gif".into()
    } else {
        "image/png".into()
    }
}

pub fn nguoi_can_tag(d: &DonTeams, cots: &[CotList], danh_ba: &[NguoiTag]) -> Vec<NguoiTag> {
    let mut ten = HashSet::new();
    for c in cots {
        let low = bo_dau(&c.tieu_de);
        if c.loai == "personOrGroup" && (low.contains("trien khai") || low.contains("check")) {
            for x in tach_nhan(d.gia_tri_cot(&c.tieu_de)) {
                ten.insert(x);
            }
        }
    }
    let mut seen: HashMap<String, NguoiTag> = HashMap::new();
    for n in danh_ba {
        if ten.contains(&n.ten) {
            seen.entry(n.id.clone()).or_insert_with(|| n.clone());
        }
    }
    seen.into_values().collect()
}

pub fn body_chuyen(
    dau: &str,
    html_noi_dung: &str,
    anh: &[AnhChuyen],
    tep: &[TepChuyen],
    tag: &[NguoiTag],
) -> String {
    let tag_text = tag.iter().map(|t| format!("@{}", t.ten)).collect::<Vec<_>>().join(" ");
    let (html_tag, mentions) = tag_html(&tag_text, tag);
    let mut ds_tep = Vec::new();
    for t in tep {
        let id = if t.id.is_empty() {
            uuid::Uuid::new_v4().to_string()
        } else {
            t.id.clone()
        };
        ds_tep.push((id, t));
    }
    let mut html = format!("<p><b>{}</b></p>", html_tra_loi(dau));
    if !mentions.is_empty() {
        html.push_str(&format!("<p>{html_tag}</p>"));
    }
    html.push_str(html_noi_dung);
    for (id, _) in &ds_tep {
        html.push_str(&format!("<attachment id=\"{id}\"></attachment>"));
    }
    let mut o = Map::new();
    o.insert("body".into(), json!({ "contentType": "html", "content": html }));
    if !anh.is_empty() {
        o.insert(
            "hostedContents".into(),
            Value::Array(
                anh.iter()
                    .map(|a| {
                        json!({
                            "@microsoft.graph.temporaryId": a.tam_id,
                            "contentBytes": B64.encode(&a.byte),
                            "contentType": a.loai_noi_dung,
                        })
                    })
                    .collect(),
            ),
        );
    }
    if !ds_tep.is_empty() {
        o.insert(
            "attachments".into(),
            Value::Array(
                ds_tep
                    .into_iter()
                    .map(|(id, t)| {
                        json!({
                            "id": id,
                            "contentType": "reference",
                            "contentUrl": t.url,
                            "name": t.ten,
                        })
                    })
                    .collect(),
            ),
        );
    }
    gan_mentions(&Value::Object(o).to_string(), &mentions)
}

pub fn guid_tu_etag(etag: &str) -> Option<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"\{?([0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12})\}?").unwrap()
    });
    re.captures(etag).map(|c| c[1].to_lowercase())
}

pub fn thu_muc_tep_chuyen(nhom_nguon: &str, title: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r#"["*:<>?/\\|#%]"#).unwrap());
    let g = re.replace_all(&format!("Chuyển từ {nhom_nguon}"), "_").into_owned();
    let t = re.replace_all(if title.is_empty() { "don" } else { title }, "_").into_owned();
    format!("{g}/{t}")
}
