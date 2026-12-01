
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chrono::{Datelike, Duration, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};

use crate::bo_loc::ngay_cua;
use crate::models::{CotList, DonTeams};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lich {
    pub nghi_tuan: Vec<u32>,
    #[serde(default = "t7_lam_mac_dinh")]
    pub t7_lam: Vec<u32>,
    #[serde(default)]
    pub rieng: BTreeMap<String, bool>,
}

impl Default for Lich {
    fn default() -> Self {
        Lich { nghi_tuan: vec![5, 6], t7_lam: t7_lam_mac_dinh(), rieng: BTreeMap::new() }
    }
}

fn t7_lam_mac_dinh() -> Vec<u32> {
    vec![1, 3]
}

impl Lich {
    pub fn lam_mac_dinh(&self, d: NaiveDate) -> bool {
        let thu = d.weekday().num_days_from_monday();
        if !self.nghi_tuan.contains(&thu) {
            return true;
        }
        d.weekday() == Weekday::Sat && self.t7_lam.contains(&((d.day() - 1) / 7 + 1))
    }

    pub fn lam(&self, d: NaiveDate) -> bool {
        self.rieng.get(&d.format("%Y-%m-%d").to_string()).copied().unwrap_or_else(|| self.lam_mac_dinh(d))
    }

    pub fn dao(&mut self, d: NaiveDate) {
        let moi = !self.lam(d);
        let k = d.format("%Y-%m-%d").to_string();
        if moi == self.lam_mac_dinh(d) {
            self.rieng.remove(&k);
        } else {
            self.rieng.insert(k, moi);
        }
    }

    pub fn cong(&self, d: NaiveDate, n: i64, ngay_lam: bool) -> NaiveDate {
        if !ngay_lam || n == 0 {
            return d + Duration::days(n);
        }
        let buoc = Duration::days(n.signum());
        let (mut kq, mut con) = (d, n.abs());
        // shortcut: dừng sau 3 năm để lịch toàn ngày nghỉ không lặp mãi
        for _ in 0..1100 {
            if con == 0 {
                break;
            }
            kq += buoc;
            if self.lam(kq) {
                con -= 1;
            }
        }
        kq
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuyTacNgay {
    pub o: usize,
    pub dich: String,
    pub nguon: String,
    pub so_ngay: i64,
    pub ngay_lam: bool,
    pub tinh_lai: bool,
}

pub fn can_dien(ds: &[DonTeams], cots: &[CotList], qt: &QuyTacNgay, lich: &Lich) -> Vec<(String, String, NaiveDate)> {
    let (Some(cd), Some(cn)) = (cots.iter().find(|c| c.ten == qt.dich), cots.iter().find(|c| c.ten == qt.nguon)) else {
        return Vec::new();
    };
    ds.iter()
        .filter(|d| !d.da_xong)
        .filter_map(|d| {
            let moi = lich.cong(ngay_cua(d, cn)?, qt.so_ngay, qt.ngay_lam);
            let cu = ngay_cua(d, cd);
            let ghi = match cu {
                None => d.gia_tri_cot(&cd.tieu_de).trim().is_empty(),
                Some(c) => qt.tinh_lai && c != moi,
            };
            ghi.then(|| (d.id.clone(), d.title.clone(), moi))
        })
        .collect()
}

fn tep(thu_muc_teams: &Path, ten: &str) -> PathBuf {
    thu_muc_teams.join("data").join(ten)
}

fn doc_json<T: for<'de> Deserialize<'de> + Default>(f: PathBuf) -> T {
    std::fs::read_to_string(f).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

pub(crate) fn ghi_json<T: Serialize>(f: PathBuf, v: &T) -> Result<(), String> {
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let tam = f.with_extension("json.tmp");
    std::fs::write(&tam, serde_json::to_string_pretty(v).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tam, &f).map_err(|e| e.to_string())
}

pub fn doc_lich(thu_muc_teams: &Path) -> Lich {
    doc_json(tep(thu_muc_teams, "lich_lam_viec.json"))
}

pub fn ghi_lich(thu_muc_teams: &Path, l: &Lich) -> Result<(), String> {
    ghi_json(tep(thu_muc_teams, "lich_lam_viec.json"), l)
}

pub fn doc_quy_tac(thu_muc_teams: &Path) -> Vec<QuyTacNgay> {
    doc_json(tep(thu_muc_teams, "tu_dien_ngay.json"))
}

pub fn ghi_quy_tac(thu_muc_teams: &Path, v: &[QuyTacNgay]) -> Result<(), String> {
    ghi_json(tep(thu_muc_teams, "tu_dien_ngay.json"), &v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, d).unwrap()
    }

    #[test]
    fn ngay_lam_mac_dinh() {
        let l = Lich::default();
        assert!(l.lam(n(7)) && !l.lam(n(14)) && l.lam(n(21)) && !l.lam(n(28)));
        assert!(!l.lam(n(1)) && !l.lam(n(29)));
        assert!(l.lam(n(30)));
    }

    #[test]
    fn tru_ngay_lam_va_dat_rieng() {
        let mut l = Lich::default();
        assert_eq!(l.cong(n(30), -1, true), n(27));
        assert_eq!(l.cong(n(29), -1, true), n(27));
        assert_eq!(l.cong(n(16), -1, true), n(13));
        assert_eq!(l.cong(n(23), -1, true), n(21));
        assert_eq!(l.cong(n(30), -1, false), n(29));
        l.dao(n(27));
        assert_eq!(l.cong(n(30), -1, true), n(26));
        l.dao(n(27));
        assert!(l.rieng.is_empty());
    }

    #[test]
    fn chi_dien_o_trong_hoac_tinh_lai() {
        let cot = |t: &str| CotList { ten: t.into(), tieu_de: t.into(), loai: "dateTime".into(), ..Default::default() };
        let cots = vec![cot("Han"), cot("Cat")];
        let don = |id: &str, han: &str, cat: &str, xong: bool| DonTeams {
            id: id.into(),
            title: id.into(),
            da_xong: xong,
            tat_ca: vec![("Han".into(), han.into()), ("Cat".into(), cat.into())],
            ..Default::default()
        };
        let ds = vec![don("a", "", "30/11/2026", false), don("b", "20/11/2026", "30/11/2026", false), don("c", "", "30/11/2026", true), don("d", "", "", false)];
        let mut qt = QuyTacNgay { o: 0, dich: "Han".into(), nguon: "Cat".into(), so_ngay: -1, ngay_lam: true, tinh_lai: false };
        let l = Lich::default();
        assert_eq!(can_dien(&ds, &cots, &qt, &l), vec![("a".into(), "a".into(), n(27))]);
        qt.tinh_lai = true;
        let ids: Vec<String> = can_dien(&ds, &cots, &qt, &l).into_iter().map(|x| x.0).collect();
        assert_eq!(ids, vec!["a", "b"]);
    }
}
