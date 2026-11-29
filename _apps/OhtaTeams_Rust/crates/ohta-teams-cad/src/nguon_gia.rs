//! Nguồn bảng giá cho CAP trên CadCraft (port NguonGiaCoDem + NguonPostgres + CaiDatRegistry của 07_CSV):
//! chuỗi kết nối (DPAPI) trong HKCU\Software\OFT_Lisp\CSV\KetNoiBangGia → Postgres của web price-calc (bắt buộc TLS,
//! tài khoản chỉ đọc, giao dịch READ ONLY). Đọc được thì lưu bản sao DPAPI; mất mạng thì dùng bản sao.

use std::path::PathBuf;

use crate::tinh_gia::{BangGia, CongTyDacBiet, DongBangGia, LOI_THIEU_CAI_DAT};

const KHOA: &str = r"Software\OFT_Lisp\CSV";
const MUOI_KET_NOI: &[u8] = b"OHTA-CSV-KETNOI";
const MUOI_BANG_GIA: &[u8] = b"OHTA-CSV-BANGGIA";

/// Cài đặt trên máy của tab CSV cần cho CAP: (cách sắp xếp, chế độ tính, không áp tối thiểu cho tấm tính theo kg).
pub fn cai_dat_may() -> (i64, i64, bool) {
    let k = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey(KHOA).ok();
    let so = |ten: &str, md: u32| k.as_ref().and_then(|k| k.get_value::<u32, _>(ten).ok()).unwrap_or(md) as i64;
    (so("SapXep", 1), so("CheDoTinh", 0), so("KhongToiThieuKg", 0) == 1)
}

/// Chuỗi kết nối đã giải mã; chưa cài → None.
pub fn chuoi_ket_noi() -> Option<String> {
    use base64::Engine;
    let k = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey(KHOA).ok()?;
    let s: String = k.get_value("KetNoiBangGia").ok()?;
    let ma = base64::engine::general_purpose::STANDARD.decode(s.trim()).ok()?;
    String::from_utf8(ohta_teams_core::dpapi::unprotect_current_user_with_entropy(&ma, Some(MUOI_KET_NOI)).ok()?).ok()
}

#[derive(Debug)]
pub struct KetNoiDb {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    pub password: String,
    pub kiem_chung_chi: bool,
}

/// KetNoiDb.Phan: postgresql://tài-khoản:mật-khẩu@máy-chủ:cổng/tên-database. Lỗi không chứa chuỗi (có mật khẩu).
pub fn phan_ket_noi(chuoi: &str) -> Result<KetNoiDb, String> {
    const SAI: &str = "Chuỗi kết nối không đúng dạng postgresql://tài-khoản:mật-khẩu@máy-chủ:cổng/tên-database";
    let c = chuoi.trim();
    let than = ["postgresql://", "postgres://"]
        .iter()
        .find_map(|p| (c.len() >= p.len() && c[..p.len()].eq_ignore_ascii_case(p)).then(|| &c[p.len()..]))
        .ok_or(SAI)?;
    let (truoc, truy_van) = than.split_once('?').unwrap_or((than, ""));
    let (nguoi, may) = truoc.rsplit_once('@').ok_or(SAI)?;
    let (user, pass) = nguoi.split_once(':').ok_or(SAI)?;
    let (host_port, db) = may.split_once('/').ok_or(SAI)?;
    let (host, port) = match host_port.rsplit_once(':') {
        Some((h, p)) => (h, p.parse::<u16>().map_err(|_| SAI)?),
        None => (host_port, 5432),
    };
    let giai = |s: &str| urlencoding::decode(s).map(|x| x.into_owned()).map_err(|_| SAI);
    let mut k = KetNoiDb { host: host.to_string(), port, database: giai(db.trim_matches('/'))?, user: giai(user)?, password: giai(pass)?, kiem_chung_chi: true };
    if user.is_empty() || k.host.is_empty() || k.database.is_empty() || k.password.is_empty() {
        return Err(SAI.into());
    }
    for q in truy_van.split('&') {
        match q.to_lowercase().as_str() {
            "sslmode=disable" => return Err("Kết nối phải bật mã hoá SSL, không dùng sslmode=disable.".into()),
            "sslmode=require" | "sslaccept=accept_invalid_certs" => k.kiem_chung_chi = false,
            _ => {}
        }
    }
    Ok(k)
}

/// NguonPostgres.DocBang: dựng bảng giá từ các câu truy vấn (tách khỏi kết nối để test).
pub fn doc_bang(hoi: &mut dyn FnMut(&str) -> Result<Vec<Vec<Option<String>>>, String>) -> Result<BangGia, String> {
    let s = |x: &Option<String>| x.as_deref().map_or(0.0, |v| v.parse::<f64>().unwrap_or(0.0));
    let t = |x: &Option<String>| x.clone().unwrap_or_default();
    let mut b = BangGia { cap_nhat: serde_json::Value::String(chrono::Local::now().to_rfc3339()), ..Default::default() };
    for r in hoi(r#"SELECT "vatLieu","doDay","donGia","giaUon","giaCat","giaMoLo","giaTappu","giaVat","tyTrong" FROM "BangGiaVL" ORDER BY id"#)? {
        b.dong.push(DongBangGia {
            vat_lieu: t(&r[0]),
            do_day: s(&r[1]),
            don_gia: s(&r[2]),
            gia_uon: s(&r[3]),
            gia_cat: s(&r[4]),
            gia_mo_lo: s(&r[5]),
            gia_tappu: s(&r[6]),
            gia_vat: s(&r[7]),
            ty_trong: s(&r[8]),
        });
    }
    // web dùng find(): tên trùng thì lấy dòng đầu
    for r in hoi(r#"SELECT "tenCongTy","isUuDai","tiengNhat" FROM "CongTy" ORDER BY id"#)? {
        let ten = t(&r[0]);
        if !b.cong_ty_uu_dai.contains_key(&ten) {
            b.cong_ty_uu_dai.insert(ten.clone(), r[1].as_deref() == Some("t"));
            b.ten_nhat.insert(ten, t(&r[2]));
        }
    }
    for r in hoi(r#"SELECT "tenCongTy","donGiaTamDon","donGiaTamGiaCong","soSanhGiaThuong" FROM "CongTyDacBiet" ORDER BY id"#)? {
        b.dac_biet.entry(t(&r[0])).or_insert(CongTyDacBiet { don_gia_tam_don: s(&r[1]), don_gia_tam_gia_cong: s(&r[2]), so_sanh_gia_thuong: r[3].as_deref() == Some("t") });
    }
    for r in hoi(r#"SELECT "tenLoai","heSo" FROM "HeSoGiaVL" ORDER BY id"#)? {
        b.he_so_vl.entry(t(&r[0])).or_insert(s(&r[1]));
    }
    for r in hoi(r#"SELECT "tenLoai","heSo" FROM "HeSoGiaCong" ORDER BY id"#)? {
        // "Nón lệch" gõ trên web có thể ở dạng dấu tổ hợp
        use unicode_normalization::UnicodeNormalization;
        let ten: String = t(&r[0]).trim().nfc().collect();
        b.he_so_gia_cong.entry(ten).or_insert(s(&r[1]));
    }
    for r in hoi(r#"SELECT "loai","heSo" FROM "HeSoPitchiKakumaru" ORDER BY "thuTu",id"#)? {
        match r[0].as_deref() {
            Some("trong_luong") => b.pitchi_trong_luong.push(s(&r[1])),
            Some("chieu_dai") => b.pitchi_chieu_dai.push(s(&r[1])),
            _ => {}
        }
    }
    for r in hoi(r#"SELECT "heSo" FROM "HeSoCuon" ORDER BY id"#)? {
        b.he_so_cuon.push(s(&r[0]));
    }
    if b.dong.is_empty() {
        return Err("Bảng giá trên database đang trống.".into());
    }
    // không có số mặc định: thiếu bảng / thiếu số thì báo, không tính giá
    let cd = hoi(r#"SELECT "giaToiThieu","buToiDa" FROM "CaiDatGia" ORDER BY id LIMIT 1"#).map_err(|_| LOI_THIEU_CAI_DAT.to_string())?;
    match cd.first() {
        Some(r) if r[0].is_some() && r[1].is_some() && s(&r[0]) > 0.0 && s(&r[1]) > 0.0 => {
            b.gia_toi_thieu = s(&r[0]);
            b.bu_toi_da = s(&r[1]);
        }
        _ => return Err(LOI_THIEU_CAI_DAT.into()),
    }
    Ok(b)
}

/// Lỗi đọc database: mạng (được lùi về bản sao) hay lỗi khác (báo luôn).
enum LoiDb {
    Mang(String),
    Khac(String),
}

fn doc_postgres(k: &KetNoiDb) -> Result<BangGia, LoiDb> {
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| LoiDb::Khac(e.to_string()))?;
    rt.block_on(async {
        let tls = native_tls::TlsConnector::builder()
            .danger_accept_invalid_certs(!k.kiem_chung_chi)
            .danger_accept_invalid_hostnames(!k.kiem_chung_chi)
            .build()
            .map_err(|e| LoiDb::Khac(e.to_string()))?;
        let mut cfg = tokio_postgres::Config::new();
        cfg.host(&k.host)
            .port(k.port)
            .dbname(&k.database)
            .user(&k.user)
            .password(&k.password)
            .ssl_mode(tokio_postgres::config::SslMode::Require)
            .connect_timeout(std::time::Duration::from_secs(15));
        let (client, conn) = cfg.connect(postgres_native_tls::MakeTlsConnector::new(tls)).await.map_err(|e| {
            // không lộ chuỗi kết nối trong lỗi
            if e.as_db_error().is_some() {
                LoiDb::Khac(format!("Database từ chối kết nối: {}", e.as_db_error().map(|d| d.message()).unwrap_or("")))
            } else {
                LoiDb::Mang(format!("Không nối được database: {e}"))
            }
        })?;
        let chay = tokio::spawn(conn);
        let mut ra: Vec<(String, Result<Vec<Vec<Option<String>>>, String>)> = Vec::new();
        client.simple_query("BEGIN TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY").await.map_err(|e| LoiDb::Mang(e.to_string()))?;
        for sql in CAU_HOI {
            let r = client.simple_query(sql).await;
            ra.push((
                sql.to_string(),
                r.map(|ms| {
                    ms.into_iter()
                        .filter_map(|m| match m {
                            tokio_postgres::SimpleQueryMessage::Row(row) => Some((0..row.len()).map(|i| row.get(i).map(str::to_string)).collect()),
                            _ => None,
                        })
                        .collect()
                })
                .map_err(|e| format!("Database báo lỗi: {}", e.as_db_error().map(|d| d.message().to_string()).unwrap_or_else(|| e.to_string()))),
            ));
            if ra.last().is_some_and(|x| x.1.is_err()) {
                // lỗi SQL giữa giao dịch: các câu sau đều hỏng, dừng ở đây
                break;
            }
        }
        let _ = client.simple_query("COMMIT").await;
        drop(client);
        let _ = chay.await;
        let mut hoi = |sql: &str| ra.iter().find(|x| x.0 == sql).map(|x| x.1.clone()).unwrap_or_else(|| Err("Database báo lỗi".into()));
        doc_bang(&mut hoi).map_err(LoiDb::Khac)
    })
}

const CAU_HOI: [&str; 8] = [
    r#"SELECT "vatLieu","doDay","donGia","giaUon","giaCat","giaMoLo","giaTappu","giaVat","tyTrong" FROM "BangGiaVL" ORDER BY id"#,
    r#"SELECT "tenCongTy","isUuDai","tiengNhat" FROM "CongTy" ORDER BY id"#,
    r#"SELECT "tenCongTy","donGiaTamDon","donGiaTamGiaCong","soSanhGiaThuong" FROM "CongTyDacBiet" ORDER BY id"#,
    r#"SELECT "tenLoai","heSo" FROM "HeSoGiaVL" ORDER BY id"#,
    r#"SELECT "tenLoai","heSo" FROM "HeSoGiaCong" ORDER BY id"#,
    r#"SELECT "loai","heSo" FROM "HeSoPitchiKakumaru" ORDER BY "thuTu",id"#,
    r#"SELECT "heSo" FROM "HeSoCuon" ORDER BY id"#,
    r#"SELECT "giaToiThieu","buToiDa" FROM "CaiDatGia" ORDER BY id LIMIT 1"#,
];

fn thu_muc() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join("OHTA_TOOL"))
}

/// Bản sao do Rust ghi (JSON thường); bản của C# (csv_bang_gia.bin, DateTime dạng "\/Date()\/") chỉ đọc, không ghi đè.
fn doc_ban_sao() -> Option<BangGia> {
    let d = thu_muc()?;
    ["csv_bang_gia.rs.bin", "csv_bang_gia.bin"].iter().find_map(|f| {
        let ma = std::fs::read(d.join(f)).ok()?;
        let b = ohta_teams_core::dpapi::unprotect_current_user_with_entropy(&ma, Some(MUOI_BANG_GIA)).ok()?;
        serde_json::from_slice(&b).ok()
    })
}

fn luu_ban_sao(b: &BangGia) {
    let Some(d) = thu_muc() else { return };
    let _ = std::fs::create_dir_all(&d);
    if let Ok(j) = serde_json::to_vec(b) {
        if let Ok(ma) = ohta_teams_core::dpapi::protect_current_user_with_entropy(&j, Some(MUOI_BANG_GIA)) {
            let _ = std::fs::write(d.join("csv_bang_gia.rs.bin"), ma);
        }
    }
}

/// NguonGiaCoDem.Doc: (bảng giá, ghi chú khi phải dùng bản sao). Chưa cài chuỗi kết nối → Ok(None).
pub fn doc_bang_gia() -> Result<Option<(BangGia, Option<String>)>, String> {
    let Some(chuoi) = chuoi_ket_noi() else { return Ok(None) };
    let k = phan_ket_noi(&chuoi)?;
    match doc_postgres(&k) {
        Ok(b) => {
            luu_ban_sao(&b);
            Ok(Some((b, None)))
        }
        Err(LoiDb::Khac(e)) => Err(e),
        Err(LoiDb::Mang(e)) => {
            let b = doc_ban_sao().ok_or(e)?;
            if b.gia_toi_thieu <= 0.0 || b.bu_toi_da <= 0.0 {
                return Err(LOI_THIEU_CAI_DAT.into());
            }
            Ok(Some((b, Some("Không nối được database, đang dùng bảng giá đã lưu.".into()))))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phan_chuoi_ket_noi() {
        let k = phan_ket_noi("postgresql://doc%40x:p%3Ass@db.example.com:6543/gia?sslmode=require").unwrap();
        assert_eq!((k.user.as_str(), k.password.as_str(), k.host.as_str(), k.port, k.database.as_str(), k.kiem_chung_chi), ("doc@x", "p:ss", "db.example.com", 6543, "gia", false));
        assert!(phan_ket_noi("postgres://a:b@h/d?sslmode=disable").is_err());
        assert!(phan_ket_noi("mysql://a:b@h/d").is_err());
        assert!(phan_ket_noi("postgres://a:b@h/d").unwrap().kiem_chung_chi);
    }

    #[test]
    fn doc_bang_tu_ket_qua_gia() {
        let mut hoi = |sql: &str| -> Result<Vec<Vec<Option<String>>>, String> {
            let r = |v: &[&str]| v.iter().map(|x| if *x == "NULL" { None } else { Some(x.to_string()) }).collect::<Vec<_>>();
            Ok(if sql.contains("\"BangGiaVL\"") {
                vec![r(&["SS400", "6", "140", "900", "7", "45", "150", "1700", "7.85"])]
            } else if sql.contains("\"CongTy\" ") {
                vec![r(&["TH", "f", "株式会社テ"]), r(&["TH", "t", "x"])]
            } else if sql.contains("\"HeSoGiaCong\"") {
                vec![r(&["No\u{301}n le\u{323}\u{302}ch", "2"])]
            } else if sql.contains("\"CaiDatGia\"") {
                vec![r(&["250", "5000"])]
            } else {
                vec![]
            })
        };
        let b = doc_bang(&mut hoi).unwrap();
        assert_eq!(b.dong[0].ty_trong, 7.85);
        assert_eq!(b.cong_ty_uu_dai["TH"], false);
        assert_eq!(b.he_so_gia_cong["Nón lệch"], 2.0);
        assert_eq!((b.gia_toi_thieu, b.bu_toi_da), (250.0, 5000.0));
        let mut thieu = |sql: &str| -> Result<Vec<Vec<Option<String>>>, String> {
            if sql.contains("\"CaiDatGia\"") {
                Err("Database báo lỗi".into())
            } else if sql.contains("\"BangGiaVL\"") {
                Ok(vec![vec![Some("A".into()); 9]])
            } else {
                Ok(vec![])
            }
        };
        assert_eq!(doc_bang(&mut thieu).unwrap_err(), LOI_THIEU_CAI_DAT);
    }
}
