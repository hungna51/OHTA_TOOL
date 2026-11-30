//! `chat download`: lưu nội dung, ảnh dán và tệp của tin được chỉ định trong chuỗi đơn về `ai\goc`.

use ohta_teams_ai::intake::ten_an_toan;
use ohta_teams_core::chat::doc_hoi_thoai;
use ohta_teams_core::{config, DonTeams, GraphClient, TinNhan};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Ghi không đè: cùng tên cùng nội dung → giữ; khác nội dung → "tên (2).ext".
fn ghi_khong_de(tm: &Path, ten: &str, nd: &[u8]) -> Result<PathBuf, String> {
    let ten = ten_an_toan(ten);
    let ten = if ten.trim_matches('.').is_empty() { "tep".to_string() } else { ten };
    let p = Path::new(&ten);
    let goc = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let duoi = p.extension().map(|s| format!(".{}", s.to_string_lossy())).unwrap_or_default();
    for i in 1..1000 {
        let f = tm.join(if i == 1 { ten.clone() } else { format!("{goc} ({i}){duoi}") });
        if !f.exists() {
            std::fs::write(&f, nd).map_err(|e| format!("{}: {e}", f.display()))?;
            return Ok(f);
        }
        if std::fs::read(&f).is_ok_and(|cu| cu == nd) {
            return Ok(f);
        }
    }
    Err(format!("Không ghi được {ten}."))
}

fn duoi_anh(b: &[u8]) -> &'static str {
    match b {
        [0xFF, 0xD8, ..] => "jpg",
        [b'G', b'I', b'F', ..] => "gif",
        _ => "png",
    }
}

fn co_kem(t: &TinNhan) -> bool {
    !t.anh.is_empty() || !t.tep.is_empty()
}

fn luc(t: &TinNhan) -> String {
    t.luc.map(|l| l.format("%d/%m/%Y %H:%M").to_string()).unwrap_or_default()
}

/// Tin người dùng chỉ định; `latest` = tin mới nhất có ảnh / tệp. Mã không có → lỗi, không tải nửa chừng.
fn chon<'a>(tin: &'a [TinNhan], ma: &[String], latest: bool) -> Result<Vec<&'a TinNhan>, String> {
    if latest {
        let t = tin.iter().filter(|t| co_kem(t)).max_by_key(|t| t.luc);
        return t.map(|t| vec![t]).ok_or_else(|| "Chuỗi đơn chưa có tin nào kèm ảnh / tệp.".into());
    }
    ma.iter()
        .map(|m| tin.iter().find(|t| &t.id == m).ok_or_else(|| format!("Không thấy tin {m} trong chuỗi đơn (xem mã bằng chat read).")))
        .collect()
}

pub async fn chay(
    gc: &GraphClient,
    d: &DonTeams,
    kenh: &str,
    ma: &[String],
    latest: bool,
    moi_kenh: bool,
    out: Option<PathBuf>,
) -> Result<(Value, String), String> {
    let mut tin: Vec<TinNhan> = Vec::new();
    for h in doc_hoi_thoai(&d.hoi_thoai_meta).iter().filter(|h| moi_kenh || h.channel_id == kenh) {
        if let Some((_, _, t)) = gc.tai_chuoi(h).await.map_err(|e| e.to_string())? {
            tin.extend(t);
        }
    }
    if ma.is_empty() && !latest {
        let co: Vec<&TinNhan> = tin.iter().filter(|t| co_kem(t)).collect();
        let dong: Vec<String> = co
            .iter()
            .map(|t| {
                let tep = t.tep.iter().map(|f| f.ten.as_str()).collect::<Vec<_>>().join(", ");
                format!("{} · {} · {}: {} ảnh, tệp {tep}", t.id, luc(t), t.nguoi, t.anh.len())
            })
            .collect();
        return Ok((json!({ "id": d.id, "title": d.title, "messages": co }), dong.join("\n")));
    }
    let can = chon(&tin, ma, latest)?;
    let tm = match out {
        Some(o) => o,
        None => ohta_teams_ai::intake::thu_muc_don(&config::thu_muc_goc(), &d.title)
            .ok_or_else(|| format!("Chưa có thư mục đơn {} — truyền --out-dir.", d.title))?
            .join("ai")
            .join("goc"),
    };
    std::fs::create_dir_all(&tm).map_err(|e| e.to_string())?;
    let (mut kq, mut dong, mut bo_qua) = (Vec::new(), Vec::new(), Vec::new());
    for t in can {
        let mut tep = Vec::new();
        for f in &t.tep {
            let b = gc.byte_tep_chat(f).await.map_err(|e| format!("{}: {e}", f.ten))?;
            tep.push(ghi_khong_de(&tm, &f.ten, &b)?);
        }
        for (i, u) in t.anh.iter().enumerate() {
            // gọi kèm token đăng nhập nên chỉ tải ảnh nằm trên Graph
            if !u.starts_with("https://graph.microsoft.com/") {
                bo_qua.push(format!("Bỏ qua ảnh ngoài Teams ở tin {}.", t.id));
                continue;
            }
            let b = gc.tai_anh_chat(u).await.map_err(|e| format!("ảnh {}: {e}", i + 1))?;
            tep.push(ghi_khong_de(&tm, &format!("tin_{}_{}.{}", t.id, i + 1, duoi_anh(&b)), &b)?);
        }
        let chu = format!("{} · {}\n\n{}\n", t.nguoi, luc(t), t.chu);
        tep.push(ghi_khong_de(&tm, &format!("tin_{}.txt", t.id), chu.as_bytes())?);
        dong.extend(tep.iter().map(|p| p.display().to_string()));
        kq.push(json!({ "id": t.id, "nguoi": t.nguoi, "luc": t.luc, "chu": t.chu, "da_luu": tep }));
    }
    // DWG khách gửi trong chat → DXF cạnh nó (ADR 0013)
    let (dxf, canh_bao) = crate::cli::tu_chuyen_dwg(dong.iter().map(PathBuf::from).collect::<Vec<_>>());
    dong.extend(dxf.iter().map(|p| format!("→ DXF: {}", p.display())).chain(canh_bao.iter().cloned()));
    dong.extend(bo_qua.iter().cloned());
    Ok((json!({ "id": d.id, "title": d.title, "thu_muc": tm, "da_tai": kq, "dxf": dxf, "canh_bao": canh_bao, "bo_qua": bo_qua }), dong.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn khong_ghi_de() {
        let tm = std::env::temp_dir().join(format!("ohta_tai_chat_{}", std::process::id()));
        std::fs::create_dir_all(&tm).unwrap();
        let a = ghi_khong_de(&tm, "ban ve.pdf", b"1").unwrap();
        assert_eq!(ghi_khong_de(&tm, "ban ve.pdf", b"1").unwrap(), a);
        assert_eq!(ghi_khong_de(&tm, "ban ve.pdf", b"2").unwrap(), tm.join("ban ve (2).pdf"));
        assert_eq!(std::fs::read(&a).unwrap(), b"1");
        assert_eq!(ghi_khong_de(&tm, "..\\..\\x.txt", b"1").unwrap().parent().unwrap(), tm);
        std::fs::remove_dir_all(&tm).unwrap();
    }

    #[test]
    fn chon_tin() {
        let t = |id: &str, s: i64, co: bool| TinNhan {
            id: id.into(),
            anh: if co { vec!["u".into()] } else { vec![] },
            luc: chrono::DateTime::from_timestamp(s, 0).map(|d| d.naive_utc()),
            ..Default::default()
        };
        let tin = [t("1", 1, true), t("2", 2, true), t("3", 3, false)];
        assert_eq!(chon(&tin, &[], true).unwrap()[0].id, "2");
        assert_eq!(chon(&tin, &["3".into()], false).unwrap()[0].id, "3");
        assert!(chon(&tin, &["3".into(), "9".into()], false).is_err());
    }
}
