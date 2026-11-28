use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::sync::Notify;

pub const MAX_DONG_NHAT_KY: usize = 2000;
pub const MAX_SUY_NGHI_CHARS: usize = 24000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PhongAi {
    Phong1TiepNhan,
    Phong2KiemTra,
    Phong3TrienKhai,
}

impl PhongAi {
    pub fn nhan(&self) -> &'static str {
        match self {
            PhongAi::Phong1TiepNhan => "Phòng 1 (Tiếp nhận)",
            PhongAi::Phong2KiemTra => "Phòng 2 (Đọc & QC)",
            PhongAi::Phong3TrienKhai => "Phòng 3 (Triển khai & DXF)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViecAi {
    pub id: u64,
    pub don_key: String,
    pub so_don: String,
    pub thu_muc_don: PathBuf,
    pub phong: PhongAi,
    pub mo_ta: String,
    pub trang_thai: String,
    pub bat_dau_luc: String,
    pub ket_thuc_luc: String,
    pub loi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DongNhatKy {
    pub thoi_gian: String,
    pub phong: String,
    pub so_don: String,
    pub noi_dung: String,
    pub la_loi: bool,
}

#[derive(Debug, Clone, Default)]
pub struct HangAiSnapshot {
    pub dang_chay_p1: Option<ViecAi>,
    pub dang_chay_p2: Option<ViecAi>,
    pub dang_chay_p3: Option<ViecAi>,
    pub cho_doi: Vec<ViecAi>,
    pub da_xong: Vec<ViecAi>,
    pub nhat_ky: Vec<DongNhatKy>,
    pub suy_nghi: String,
}

#[derive(Default)]
struct NoiBo {
    next_id: u64,
    dang_chay_p1: Option<ViecAi>,
    dang_chay_p2: Option<ViecAi>,
    dang_chay_p3: Option<ViecAi>,
    cho_doi: VecDeque<ViecAi>,
    da_xong: VecDeque<ViecAi>,
    nhat_ky: VecDeque<DongNhatKy>,
    suy_nghi: String,
}

/// Hàng đợi 3 phòng AI độc lập (`Phòng 1`, `Phòng 2`, `Phòng 3`), không chặn luồng UI Dioxus.
#[derive(Clone)]
pub struct HangAiQueue {
    state: Arc<Mutex<NoiBo>>,
    notify: Arc<Notify>,
}

impl Default for HangAiQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl HangAiQueue {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(NoiBo::default())),
            notify: Arc::new(Notify::new()),
        }
    }

    pub fn tao_viec(&self, don_key: &str, so_don: &str, thu_muc_don: PathBuf, phong: PhongAi, mo_ta: &str) -> ViecAi {
        let mut g = self.state.lock().unwrap();
        g.next_id += 1;
        let v = ViecAi {
            id: g.next_id,
            don_key: don_key.to_string(),
            so_don: so_don.to_string(),
            thu_muc_don,
            phong,
            mo_ta: mo_ta.to_string(),
            trang_thai: "Đang chờ".to_string(),
            bat_dau_luc: chrono::Local::now().format("%H:%M:%S").to_string(),
            ket_thuc_luc: String::new(),
            loi: String::new(),
        };
        g.cho_doi.push_back(v.clone());
        drop(g);
        self.notify.notify_waiters();
        v
    }

    pub fn danh_dau_dang_chay(&self, mut v: ViecAi) {
        let mut g = self.state.lock().unwrap();
        g.cho_doi.retain(|x| x.id != v.id);
        v.trang_thai = "Đang chạy".to_string();
        match v.phong {
            PhongAi::Phong1TiepNhan => g.dang_chay_p1 = Some(v),
            PhongAi::Phong2KiemTra => g.dang_chay_p2 = Some(v),
            PhongAi::Phong3TrienKhai => g.dang_chay_p3 = Some(v),
        }
        drop(g);
        self.notify.notify_waiters();
    }

    pub fn ket_thuc_viec(&self, mut v: ViecAi, err: Option<String>) {
        let mut g = self.state.lock().unwrap();
        g.cho_doi.retain(|x| x.id != v.id);
        match v.phong {
            PhongAi::Phong1TiepNhan => {
                if g.dang_chay_p1.as_ref().map(|x| x.id) == Some(v.id) {
                    g.dang_chay_p1 = None;
                }
            }
            PhongAi::Phong2KiemTra => {
                if g.dang_chay_p2.as_ref().map(|x| x.id) == Some(v.id) {
                    g.dang_chay_p2 = None;
                }
            }
            PhongAi::Phong3TrienKhai => {
                if g.dang_chay_p3.as_ref().map(|x| x.id) == Some(v.id) {
                    g.dang_chay_p3 = None;
                }
            }
        }
        v.ket_thuc_luc = chrono::Local::now().format("%H:%M:%S").to_string();
        if let Some(e) = err {
            v.trang_thai = "Lỗi".to_string();
            v.loi = e;
        } else {
            v.trang_thai = "Hoàn thành".to_string();
        }
        g.da_xong.push_front(v);
        while g.da_xong.len() > 200 {
            g.da_xong.pop_back();
        }
        drop(g);
        self.notify.notify_waiters();
    }

    pub fn ghi_nhat_ky(&self, phong: &str, so_don: &str, noi_dung: &str, la_loi: bool) {
        let mut g = self.state.lock().unwrap();
        g.nhat_ky.push_back(DongNhatKy {
            thoi_gian: chrono::Local::now().format("%H:%M:%S").to_string(),
            phong: phong.to_string(),
            so_don: so_don.to_string(),
            noi_dung: noi_dung.to_string(),
            la_loi,
        });
        while g.nhat_ky.len() > MAX_DONG_NHAT_KY {
            g.nhat_ky.pop_front();
        }
        drop(g);
        self.notify.notify_waiters();
    }

    pub fn them_suy_nghi(&self, doan: &str) {
        let mut g = self.state.lock().unwrap();
        g.suy_nghi.push_str(doan);
        if g.suy_nghi.len() > MAX_SUY_NGHI_CHARS {
            let cut = g.suy_nghi.len() - MAX_SUY_NGHI_CHARS;
            let mut safe = cut;
            while safe < g.suy_nghi.len() && !g.suy_nghi.is_char_boundary(safe) {
                safe += 1;
            }
            g.suy_nghi.drain(..safe);
        }
        drop(g);
        self.notify.notify_waiters();
    }

    pub fn xoa_suy_nghi(&self) {
        let mut g = self.state.lock().unwrap();
        g.suy_nghi.clear();
        drop(g);
        self.notify.notify_waiters();
    }

    pub fn snapshot(&self) -> HangAiSnapshot {
        let g = self.state.lock().unwrap();
        HangAiSnapshot {
            dang_chay_p1: g.dang_chay_p1.clone(),
            dang_chay_p2: g.dang_chay_p2.clone(),
            dang_chay_p3: g.dang_chay_p3.clone(),
            cho_doi: g.cho_doi.iter().cloned().collect(),
            da_xong: g.da_xong.iter().cloned().collect(),
            nhat_ky: g.nhat_ky.iter().cloned().collect(),
            suy_nghi: g.suy_nghi.clone(),
        }
    }

    pub async fn doi_cap_nhat(&self) {
        self.notify.notified().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hang_doi_va_nhat_ky_giu_gioi_han() {
        let q = HangAiQueue::new();
        let v = q.tao_viec("k1", "1001", PathBuf::from("."), PhongAi::Phong2KiemTra, "Đọc bản vẽ");
        assert_eq!(q.snapshot().cho_doi.len(), 1);
        q.danh_dau_dang_chay(v.clone());
        assert!(q.snapshot().dang_chay_p2.is_some());
        q.ket_thuc_viec(v, None);
        assert!(q.snapshot().dang_chay_p2.is_none());
        assert_eq!(q.snapshot().da_xong.len(), 1);

        for i in 0..(MAX_DONG_NHAT_KY + 50) {
            q.ghi_nhat_ky("P2", "1001", &format!("dong {i}"), false);
        }
        assert_eq!(q.snapshot().nhat_ky.len(), MAX_DONG_NHAT_KY);
    }
}
