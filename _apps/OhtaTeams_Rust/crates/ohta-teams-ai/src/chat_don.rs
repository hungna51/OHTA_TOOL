//! Lấy chat Teams của đơn về `ai\chat\` (tệp, ảnh, chữ từng tin) và ghi `ai\chat.md` để bước đọc đơn dùng.

use crate::intake::ten_an_toan;
use ohta_teams_core::chat::doc_hoi_thoai;
use ohta_teams_core::graph_client::GraphClient;
use ohta_teams_core::models::{DonTeams, TinNhan};
use std::fs;
use std::path::Path;

/// Kênh báo giá, quy trình khác: bỏ qua (người dùng chốt 03/12/2026).
const KENH_BO_QUA: &str = "受注";

pub struct MucChat {
    pub nhom: String,
    pub tin: TinNhan,
    pub tep: Vec<String>,
}

fn luc(t: &TinNhan) -> String {
    t.luc.map(|l| l.format("%d/%m/%Y %H:%M").to_string()).unwrap_or_default()
}

pub fn dung_chat_md(muc: &[MucChat]) -> String {
    let mut ds: Vec<&MucChat> = muc.iter().collect();
    ds.sort_by_key(|m| m.tin.luc);
    let mut s = String::from("# Chat Teams của đơn\n\nThứ tự theo giờ. Ảnh / tệp ở `ai\\chat\\`; ảnh của người phụ trách phải mở xem.\n");
    for m in ds {
        s.push_str(&format!("\n### {} · {} · {} · tin {}\n\n{}\n", m.nhom, m.tin.nguoi, luc(&m.tin), m.tin.id, m.tin.chu.trim()));
        for f in &m.tep {
            s.push_str(&format!("- `ai\\chat\\{f}`\n"));
        }
    }
    s
}

fn duoi_anh(b: &[u8]) -> &'static str {
    match b {
        [0xFF, 0xD8, ..] => "jpg",
        [b'G', b'I', b'F', ..] => "gif",
        _ => "png",
    }
}

/// Tải lại toàn bộ chat (trừ kênh báo giá). Trả (số tin, dòng mô tả tin mới so với lần trước, cảnh báo).
pub async fn lay_chat(don: &DonTeams, tm: &Path, gc: &GraphClient) -> Result<(usize, Vec<String>, Vec<String>), String> {
    let dir = tm.join("ai").join("chat");
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let (mut muc, mut moi, mut canh_bao) = (Vec::new(), Vec::new(), Vec::new());
    for h in doc_hoi_thoai(&don.hoi_thoai_meta) {
        let Some((nhom, _, tin)) = gc.tai_chuoi(&h).await.map_err(|e| e.to_string())? else { continue };
        if nhom.contains(KENH_BO_QUA) {
            continue;
        }
        for t in tin.into_iter().filter(|t| t.la_tin_nguoi) {
            let id = ten_an_toan(&t.id);
            let txt = dir.join(format!("tin_{id}.txt"));
            if !txt.exists() {
                moi.push(format!("{} · {} · {}: {}", luc(&t), t.nguoi, nhom, t.chu.trim()));
            }
            let mut tep = Vec::new();
            for f in &t.tep {
                let ten = format!("tin_{id}_{}", ten_an_toan(&f.ten));
                match gc.byte_tep_chat(f).await {
                    Ok(b) => match fs::write(dir.join(&ten), b) {
                        Ok(()) => tep.push(ten),
                        Err(e) => canh_bao.push(format!("không ghi được {ten}: {e}")),
                    },
                    Err(e) => canh_bao.push(format!("không tải được {} của tin {}: {e}", f.ten, t.id)),
                }
            }
            for (i, u) in t.anh.iter().enumerate() {
                if !u.starts_with("https://graph.microsoft.com/") {
                    canh_bao.push(format!("bỏ qua ảnh ngoài Teams ở tin {}", t.id));
                    continue;
                }
                match gc.tai_anh_chat(u).await {
                    Ok(b) => {
                        let ten = format!("tin_{id}_{}.{}", i + 1, duoi_anh(&b));
                        match fs::write(dir.join(&ten), b) {
                            Ok(()) => tep.push(ten),
                            Err(e) => canh_bao.push(format!("không ghi được {ten}: {e}")),
                        }
                    }
                    Err(e) => canh_bao.push(format!("không tải được ảnh {} của tin {}: {e}", i + 1, t.id)),
                }
            }
            // Ghi chữ sau cùng: có tệp này nghĩa là tin đã tải xong.
            fs::write(&txt, format!("{} · {}\n\n{}\n", t.nguoi, luc(&t), t.chu)).map_err(|e| format!("{}: {e}", txt.display()))?;
            muc.push(MucChat { nhom: nhom.clone(), tin: t, tep });
        }
    }
    let md = tm.join("ai").join("chat.md");
    fs::write(&md, dung_chat_md(&muc)).map_err(|e| format!("{}: {e}", md.display()))?;
    Ok((muc.len(), moi, canh_bao))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_md_theo_gio_co_tep() {
        let t = |id: &str, s: i64, chu: &str| TinNhan {
            id: id.into(),
            nguoi: "A".into(),
            chu: chu.into(),
            luc: chrono::DateTime::from_timestamp(s, 0).map(|d| d.naive_utc()),
            ..Default::default()
        };
        let md = dung_chat_md(&[
            MucChat { nhom: "OHTA-日本".into(), tin: t("2", 20, "sau"), tep: vec!["tin_2_1.png".into()] },
            MucChat { nhom: "OHTA-日本".into(), tin: t("1", 10, "trước"), tep: vec![] },
        ]);
        assert!(md.find("trước").unwrap() < md.find("sau").unwrap());
        assert!(md.contains("`ai\\chat\\tin_2_1.png`"));
    }
}
