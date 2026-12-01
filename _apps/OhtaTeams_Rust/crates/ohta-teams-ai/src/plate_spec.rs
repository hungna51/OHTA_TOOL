use crate::ai_schema::{
    anh_khoi, body_claude, ds_chu, json_str_or_scalar, khoi, kieu, mang, obj,
    parse_claude_envelope, pdf_khoi, TokenUsage,
};
use crate::corner_cutout::{doi_goc_cu_raw, goc_tu_mang};
use crate::lessons::DeXuatBaiHoc;
use crate::tin_chuoi_don::HoiDap;
use crate::qc_rules::{doc_ds_van_de, schema_van_de, ten_tam, VanDe};
use crate::unfold::{chu_td, doc_chu_td, doc_td_json};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

pub const MAX_TOKENS_DOC: u32 = 32000;
pub const MAX_TOKENS_PHONG_TO: u32 = 16000;

pub const O_CHU: &[&str] = &[
    "so_ban_ve",
    "ten",
    "M",
    "Z",
    "T",
    "Q",
    "mat",
    "kich_thuoc",
    "dung_sai",
    "ghi_chu_jp",
    "ghi_chu_vi",
    "mo_ta",
];

pub const O_TD: &[&str] = &[
    "kieu_td",
    "td_x",
    "td_y",
    "ghi_chu_td",
    "bien_dang",
    "mo_ta_bien_dang",
    "tham_so",
    "goc",
    "khoet",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TamAi {
    #[serde(default)]
    pub tep: String,
    #[serde(default)]
    pub trang: String,
    #[serde(default)]
    pub so_ban_ve: String,
    #[serde(default)]
    pub ten: String,
    #[serde(rename = "M", default)]
    pub m: String,
    #[serde(rename = "Z", default)]
    pub z: String,
    #[serde(rename = "T", default)]
    pub t: String,
    #[serde(rename = "Q", default)]
    pub q: String,
    #[serde(default)]
    pub mat: String,
    #[serde(default)]
    pub kich_thuoc: String,
    #[serde(default)]
    pub dung_sai: String,
    #[serde(default)]
    pub ghi_chu_jp: String,
    #[serde(default)]
    pub ghi_chu_vi: String,
    #[serde(default)]
    pub mo_ta: String,
    #[serde(default = "default_true")]
    pub moi: bool,
    #[serde(default)]
    pub kieu_td: String,
    #[serde(default)]
    pub td_x: String,
    #[serde(default)]
    pub td_y: String,
    #[serde(default)]
    pub ghi_chu_td: String,
    #[serde(default)]
    pub ly_do_sua: String,
    #[serde(default)]
    pub bien_dang: String,
    #[serde(default)]
    pub mo_ta_bien_dang: String,
    #[serde(default)]
    pub tham_so: String,
    #[serde(default)]
    pub goc: String,
    #[serde(default)]
    pub khoet: String,
    pub canh_json: String,
    pub lo_json: String,
    pub ke_gaki_json: String,
    pub slit_json: String,
    pub duong_tam_json: String,
    pub vung_json: String,
    /// ô trống trên dòng tấm của tờ đặt hàng (注文書) để đặt ô mã -番号: {"tep","trang","x0","y0","x1","y1"} (tỉ lệ trang đang nhìn)
    pub vung_phieu_json: String,
    pub dim_khach_json: String,
    pub dinh_json: String,
    pub chua_chac_json: String,
    pub ghi_chu_nguoi: String,
    pub mau_thuan_json: String,
    pub nhat_ky_tinh_chinh: String,
    pub khong_chac: HashSet<String>,
    pub da_sua: HashSet<String>,
    pub da_phong_to: bool,
    pub theo_tra_loi: HashSet<String>,
    pub gia_tri_ai: HashMap<String, String>,
}

fn default_true() -> bool {
    true
}

impl Default for TamAi {
    fn default() -> Self {
        Self {
            tep: String::new(),
            trang: String::new(),
            so_ban_ve: String::new(),
            ten: String::new(),
            m: String::new(),
            z: String::new(),
            t: String::new(),
            q: String::new(),
            mat: String::new(),
            kich_thuoc: String::new(),
            dung_sai: String::new(),
            ghi_chu_jp: String::new(),
            ghi_chu_vi: String::new(),
            mo_ta: String::new(),
            moi: true,
            kieu_td: String::new(),
            td_x: String::new(),
            td_y: String::new(),
            ghi_chu_td: String::new(),
            ly_do_sua: String::new(),
            bien_dang: String::new(),
            mo_ta_bien_dang: String::new(),
            tham_so: String::new(),
            goc: String::new(),
            khoet: String::new(),
            canh_json: "[]".into(),
            lo_json: "[]".into(),
            ke_gaki_json: "[]".into(),
            slit_json: "[]".into(),
            duong_tam_json: "[]".into(),
            vung_json: String::new(),
            vung_phieu_json: String::new(),
            dim_khach_json: "[]".into(),
            dinh_json: "[]".into(),
            chua_chac_json: "[]".into(),
            ghi_chu_nguoi: String::new(),
            mau_thuan_json: "[]".into(),
            nhat_ky_tinh_chinh: String::new(),
            khong_chac: HashSet::new(),
            da_sua: HashSet::new(),
            da_phong_to: false,
            theo_tra_loi: HashSet::new(),
            gia_tri_ai: HashMap::new(),
        }
    }
}

impl TamAi {
    pub fn khoa(&self) -> String {
        format!("{}|{}|{}", self.tep, self.so_ban_ve, self.ten).to_lowercase()
    }

    pub fn tom_tat_canh(&self) -> String {
        if !self.kieu_td.is_empty() {
            let n = doc_chu_td(&self.td_x).map(|td| td.uon.len()).unwrap_or(0)
                + doc_chu_td(&self.td_y).map(|td| td.uon.len()).unwrap_or(0);
            if n == 0 {
                String::new()
            } else {
                format!("{n} chỗ bẻ")
            }
        } else {
            tom_tat_json(&self.canh_json, "chỗ bẻ")
        }
    }

    pub fn tom_tat_lo(&self) -> String {
        tom_tat_json(&self.lo_json, "lỗ")
    }

    pub fn tom_tat_ke_gaki(&self) -> String {
        tom_tat_json(&self.ke_gaki_json, "ケガキ")
    }

    pub fn tom_tat_dim_khach(&self) -> String {
        tom_tat_json(&self.dim_khach_json, "dim")
    }

    pub fn canh_bao(&self) -> String {
        if self.khong_chac.is_empty() {
            String::new()
        } else {
            let mut ks: Vec<&str> = self.khong_chac.iter().map(String::as_str).collect();
            ks.sort_unstable();
            format!("⚠ {}", ks.join(", "))
        }
    }

    pub fn lay(&self, o: &str) -> &str {
        match o {
            "kieu_td" => &self.kieu_td,
            "td_x" => &self.td_x,
            "td_y" => &self.td_y,
            "ghi_chu_td" => &self.ghi_chu_td,
            "bien_dang" => &self.bien_dang,
            "mo_ta_bien_dang" => &self.mo_ta_bien_dang,
            "tham_so" => &self.tham_so,
            "goc" => &self.goc,
            "khoet" => &self.khoet,
            "lo" => &self.lo_json,
            "ke_gaki" => &self.ke_gaki_json,
            "so_ban_ve" => &self.so_ban_ve,
            "ten" => &self.ten,
            "M" => &self.m,
            "Z" => &self.z,
            "T" => &self.t,
            "Q" => &self.q,
            "mat" => &self.mat,
            "kich_thuoc" => &self.kich_thuoc,
            "dung_sai" => &self.dung_sai,
            "ghi_chu_jp" => &self.ghi_chu_jp,
            "ghi_chu_vi" => &self.ghi_chu_vi,
            "mo_ta" => &self.mo_ta,
            _ => "",
        }
    }

    pub fn dat(&mut self, o: &str, v: &str) {
        match o {
            "kieu_td" => self.kieu_td = v.into(),
            "td_x" => self.td_x = v.into(),
            "td_y" => self.td_y = v.into(),
            "ghi_chu_td" => self.ghi_chu_td = v.into(),
            "bien_dang" => self.bien_dang = v.into(),
            "mo_ta_bien_dang" => self.mo_ta_bien_dang = v.into(),
            "tham_so" => self.tham_so = v.into(),
            "goc" => self.goc = v.into(),
            "khoet" => self.khoet = v.into(),
            "lo" => self.lo_json = if v.is_empty() { "[]".into() } else { v.into() },
            "ke_gaki" => self.ke_gaki_json = if v.is_empty() { "[]".into() } else { v.into() },
            "so_ban_ve" => self.so_ban_ve = v.into(),
            "ten" => self.ten = v.into(),
            "M" => self.m = v.into(),
            "Z" => self.z = v.into(),
            "T" => self.t = v.into(),
            "Q" => self.q = v.into(),
            "mat" => self.mat = v.into(),
            "kich_thuoc" => self.kich_thuoc = v.into(),
            "dung_sai" => self.dung_sai = v.into(),
            "ghi_chu_jp" => self.ghi_chu_jp = v.into(),
            "ghi_chu_vi" => self.ghi_chu_vi = v.into(),
            "mo_ta" => self.mo_ta = v.into(),
            _ => {}
        }
    }
}

fn tom_tat_json(json_str: &str, ten: &str) -> String {
    let n = serde_json::from_str::<Value>(json_str)
        .ok()
        .and_then(|v| v.as_array().map(Vec::len))
        .unwrap_or(0);
    if n == 0 {
        String::new()
    } else {
        format!("{n} {ten}")
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChiTiet {
    pub tam: Vec<TamAi>,
    pub ma_bam_da_doc: HashMap<String, String>,
    pub token_vao: i64,
    pub token_ra: i64,
    pub tien: f64,
    pub xac_nhan: String,
    pub nghi_van: Vec<VanDe>,
    pub ghi_chu_don: HashMap<String, String>,
    pub bai_hoc: Vec<DeXuatBaiHoc>,
    pub da_rut_bai_hoc: HashSet<String>,
    pub hoi_dap: Vec<HoiDap>,
    pub can_check: String,
}

fn safe_parse_array(json_str: &str) -> Value {
    serde_json::from_str::<Value>(json_str)
        .ok()
        .unwrap_or_else(|| Value::Array(Vec::new()))
}

pub fn ghi_chi_tiet(ct: &ChiTiet) -> Result<String, String> {
    let mut o = Map::new();
    o.insert("token_vao".into(), json!(ct.token_vao));
    o.insert("token_ra".into(), json!(ct.token_ra));
    o.insert("tien".into(), json!(ct.tien));
    o.insert("xac_nhan".into(), Value::String(ct.xac_nhan.clone()));
    let mut mb = Map::new();
    for (k, v) in &ct.ma_bam_da_doc {
        mb.insert(k.clone(), Value::String(v.clone()));
    }
    o.insert("ma_bam_da_doc".into(), Value::Object(mb));

    let tam_arr: Vec<Value> = ct
        .tam
        .iter()
        .map(|t| {
            let mut x = Map::new();
            x.insert("tep".into(), Value::String(t.tep.clone()));
            x.insert("trang".into(), Value::String(t.trang.clone()));
            for k in O_CHU.iter().chain(O_TD.iter()) {
                x.insert((*k).into(), Value::String(t.lay(k).into()));
            }
            x.insert("ly_do_sua".into(), Value::String(t.ly_do_sua.clone()));
            x.insert("canh".into(), safe_parse_array(&t.canh_json));
            x.insert("lo".into(), safe_parse_array(&t.lo_json));
            x.insert("ke_gaki".into(), safe_parse_array(&t.ke_gaki_json));
            if !t.vung_json.is_empty() {
                x.insert("vung".into(), safe_parse_array(&t.vung_json));
            }
            if !t.vung_phieu_json.is_empty() {
                x.insert("vung_phieu".into(), safe_parse_array(&t.vung_phieu_json));
            }
            x.insert("dim_khach".into(), safe_parse_array(&t.dim_khach_json));
            x.insert("dinh".into(), safe_parse_array(&t.dinh_json));
            x.insert("slit".into(), safe_parse_array(&t.slit_json));
            x.insert("duong_tam".into(), safe_parse_array(&t.duong_tam_json));
            x.insert("chua_chac".into(), safe_parse_array(&t.chua_chac_json));
            x.insert(
                "ghi_chu_nguoi".into(),
                Value::String(t.ghi_chu_nguoi.clone()),
            );
            x.insert("mau_thuan".into(), safe_parse_array(&t.mau_thuan_json));
            x.insert(
                "nhat_ky_tinh_chinh".into(),
                Value::String(t.nhat_ky_tinh_chinh.clone()),
            );
            x.insert("moi".into(), Value::Bool(t.moi));
            x.insert("da_phong_to".into(), Value::Bool(t.da_phong_to));
            let sort_set = |hs: &HashSet<String>| -> Value {
                let mut v: Vec<&str> = hs.iter().map(String::as_str).collect();
                v.sort_unstable();
                Value::Array(v.into_iter().map(|s| Value::String(s.into())).collect())
            };
            x.insert("theo_tra_loi".into(), sort_set(&t.theo_tra_loi));
            x.insert("khong_chac".into(), sort_set(&t.khong_chac));
            x.insert("da_sua".into(), sort_set(&t.da_sua));
            let mut ai = Map::new();
            for (k, v) in &t.gia_tri_ai {
                ai.insert(k.clone(), Value::String(v.clone()));
            }
            x.insert("gia_tri_ai".into(), Value::Object(ai));
            Value::Object(x)
        })
        .collect();
    o.insert("tam".into(), Value::Array(tam_arr));
    o.insert(
        "nghi_van".into(),
        Value::Array(ct.nghi_van.iter().map(|v| v.to_json()).collect()),
    );
    let mut gcd = Map::new();
    for (k, v) in &ct.ghi_chu_don {
        gcd.insert(k.clone(), Value::String(v.clone()));
    }
    o.insert("ghi_chu_don".into(), Value::Object(gcd));
    o.insert(
        "bai_hoc".into(),
        Value::Array(ct.bai_hoc.iter().map(|b| b.to_json()).collect()),
    );
    let mut dr: Vec<&str> = ct.da_rut_bai_hoc.iter().map(String::as_str).collect();
    dr.sort_unstable();
    o.insert(
        "da_rut_bai_hoc".into(),
        Value::Array(dr.into_iter().map(|s| Value::String(s.into())).collect()),
    );
    o.insert(
        "hoi_dap".into(),
        Value::Array(ct.hoi_dap.iter().map(|h| h.to_json()).collect()),
    );
    o.insert("can_check".into(), Value::String(ct.can_check.clone()));
    serde_json::to_string(&Value::Object(o)).map_err(|e| e.to_string())
}

pub fn doc_chi_tiet(json_str: &str) -> Option<ChiTiet> {
    let o = serde_json::from_str::<Value>(json_str).ok()?.as_object()?.clone();
    let mut ct = ChiTiet {
        token_vao: o.get("token_vao").and_then(|v| v.as_i64()).unwrap_or(0),
        token_ra: o.get("token_ra").and_then(|v| v.as_i64()).unwrap_or(0),
        tien: o.get("tien").and_then(|v| v.as_f64()).unwrap_or(0.0),
        xac_nhan: json_str_or_scalar(o.get("xac_nhan")),
        can_check: json_str_or_scalar(o.get("can_check")),
        ..Default::default()
    };
    if let Some(mb) = o.get("ma_bam_da_doc").and_then(|v| v.as_object()) {
        for (k, v) in mb {
            ct.ma_bam_da_doc
                .insert(k.clone(), json_str_or_scalar(Some(v)));
        }
    }
    if let Some(arr) = o.get("tam").and_then(|v| v.as_array()) {
        for item in arr {
            let Some(x) = item.as_object() else { continue; };
            let mut t = doc_tam_from_map(x);
            t.tep = json_str_or_scalar(x.get("tep"));
            t.moi = x.get("moi").and_then(|v| v.as_bool()).unwrap_or(true);
            t.ly_do_sua = json_str_or_scalar(x.get("ly_do_sua"));
            t.da_phong_to = x
                .get("da_phong_to")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            t.theo_tra_loi.extend(ds_chu(x.get("theo_tra_loi")));
            t.da_sua.extend(ds_chu(x.get("da_sua")));
            if let Some(ai) = x.get("gia_tri_ai").and_then(|v| v.as_object()) {
                for (k, v) in ai {
                    t.gia_tri_ai
                        .insert(k.clone(), json_str_or_scalar(Some(v)));
                }
            }
            ct.tam.push(t);
        }
    }
    if let Some(gcd) = o.get("ghi_chu_don").and_then(|v| v.as_object()) {
        for (k, v) in gcd {
            ct.ghi_chu_don
                .insert(k.clone(), json_str_or_scalar(Some(v)));
        }
    }
    if let Some(nv) = o.get("nghi_van").and_then(|v| v.as_array()) {
        for item in nv {
            if let Some(obj) = item.as_object() {
                ct.nghi_van.push(VanDe::from_map(obj));
            }
        }
    }
    if let Some(bh) = o.get("bai_hoc").and_then(|v| v.as_array()) {
        for item in bh {
            if let Some(obj) = item.as_object() {
                ct.bai_hoc.push(DeXuatBaiHoc::from_map(obj));
            }
        }
    }
    ct.da_rut_bai_hoc.extend(ds_chu(o.get("da_rut_bai_hoc")));
    if let Some(hd) = o.get("hoi_dap").and_then(|v| v.as_array()) {
        for item in hd {
            if let Some(obj) = item.as_object() {
                ct.hoi_dap.push(HoiDap::from_map(obj));
            }
        }
    }
    Some(ct)
}

pub fn gop_tam(cu: &[TamAi], moi: Vec<TamAi>, tep_doc_lai: &HashSet<String>) -> Vec<TamAi> {
    let mut kq: Vec<TamAi> = cu
        .iter()
        .filter(|t| !tep_doc_lai.contains(&t.tep))
        .cloned()
        .collect();
    let mut theo_khoa: HashMap<String, &TamAi> = HashMap::new();
    for t in cu.iter().filter(|t| tep_doc_lai.contains(&t.tep)) {
        theo_khoa.entry(t.khoa()).or_insert(t);
    }
    for mut t in moi {
        if let Some(c) = theo_khoa.get(&t.khoa()) {
            for o in &c.da_sua {
                let val = c.lay(o).to_string();
                t.dat(o, &val);
                t.khong_chac.remove(o);
            }
            t.da_sua.extend(c.da_sua.iter().cloned());
            for (k, v) in &c.gia_tri_ai {
                t.gia_tri_ai.insert(k.clone(), v.clone());
            }
            t.theo_tra_loi.extend(c.theo_tra_loi.iter().cloned());
            t.ly_do_sua = c.ly_do_sua.clone();
            t.moi = c.moi;
        }
        kq.push(t);
    }
    kq
}

pub fn tach_kieu_lo(l: &mut Map<String, Value>) {
    static RX_NUM: OnceLock<Regex> = OnceLock::new();
    let k = l
        .get("kieu")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_lowercase();
    if k.is_empty() {
        return;
    }
    let rx = RX_NUM.get_or_init(|| Regex::new(r"\d+(?:\.\d+)?").unwrap());
    let k_dot = k.replace(',', ".");
    let so: Vec<Value> = rx
        .find_iter(&k_dot)
        .filter_map(|m| serde_json::from_str::<Value>(m.as_str()).ok().or_else(|| m.as_str().parse::<f64>().ok().map(|f| json!(f))))
        .collect();

    if k.starts_with("sara") || k.starts_with('皿') {
        l.insert("sara".into(), Value::Bool(true));
        if let Some(d_sara) = so.first() {
            l.insert("d_sara".into(), d_sara.clone());
        }
    } else if k.starts_with("khoa") && so.len() >= 3 {
        l.insert("loai".into(), Value::String("khoa".into()));
        l.insert("d".into(), so[0].clone());
        l.insert("d_nho".into(), so[1].clone());
        l.insert("lech".into(), so[2].clone());
        if so.len() > 3 {
            l.insert("goc".into(), so[3].clone());
        }
        l.insert(
            "tam".into(),
            Value::String(if k.contains("lon") { "lon" } else { "nho" }.into()),
        );
    } else if k.starts_with("dai") && so.len() >= 2 {
        l.insert("loai".into(), Value::String("dai".into()));
        l.insert("rong".into(), so[0].clone());
        l.insert("dai".into(), so[1].clone());
        l.insert("goc".into(), so.get(2).cloned().unwrap_or(json!(0)));
    }
}

pub fn diem_json(ds: &[Value]) -> Vec<Value> {
    let mut kq = Vec::new();
    for p in ds {
        if p.is_object() {
            kq.push(p.clone());
            continue;
        }
        let Some(c) = p.as_array() else { continue; };
        if c.len() < 2 {
            continue;
        }
        let mut d = Map::new();
        d.insert("x".into(), c[0].clone());
        d.insert("y".into(), c[1].clone());
        if c.len() >= 3 {
            d.insert("canh".into(), c[2].clone());
        }
        if c.len() >= 4 {
            d.insert("goc".into(), c[3].clone());
        }
        if c.len() >= 5 {
            d.insert("cao".into(), c[4].clone());
        }
        kq.push(Value::Object(d));
    }
    kq
}

fn doc_tam_from_map(x: &Map<String, Value>) -> TamAi {
    let mut t = TamAi {
        trang: json_str_or_scalar(x.get("trang")),
        ..Default::default()
    };
    for o in O_CHU.iter().chain(O_TD.iter()) {
        let s = json_str_or_scalar(x.get(*o));
        t.dat(o, &s);
    }
    if let Some(a) = x.get("goc").and_then(|v| v.as_array()) {
        t.goc = goc_tu_mang(a);
    }
    if let Some(tx) = x.get("x").and_then(|v| v.as_object()) {
        t.td_x = chu_td(&doc_td_json(tx));
    }
    if let Some(ty) = x.get("y").and_then(|v| v.as_object()) {
        t.td_y = chu_td(&doc_td_json(ty));
    }
    t.canh_json = serde_json::to_string(&x.get("canh").and_then(|v| v.as_array()).cloned().unwrap_or_default()).unwrap_or_else(|_| "[]".into());

    let mut lo = x.get("lo").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for item in &mut lo {
        if let Some(l) = item.as_object_mut() {
            if let Some(vt) = l.get("vi_tri").and_then(|v| v.as_array()) {
                l.insert("vi_tri".into(), Value::Array(diem_json(vt)));
            }
            tach_kieu_lo(l);
        }
    }
    t.lo_json = serde_json::to_string(&lo).unwrap_or_else(|_| "[]".into());

    let kg = x.get("ke_gaki").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    t.ke_gaki_json = serde_json::to_string(&diem_json(&kg)).unwrap_or_else(|_| "[]".into());

    if let Some(vl) = x.get("vung").and_then(|v| v.as_array()) {
        if vl.len() == 4 {
            t.vung_json = json!({
                "x0": vl[0], "y0": vl[1], "x1": vl[2], "y1": vl[3]
            })
            .to_string();
        }
    } else if let Some(vg) = x.get("vung").and_then(|v| v.as_object()) {
        t.vung_json = Value::Object(vg.clone()).to_string();
    }
    if let Some(vp) = x.get("vung_phieu").and_then(|v| v.as_object()).filter(|o| !o.is_empty()) {
        t.vung_phieu_json = Value::Object(vp.clone()).to_string();
    }

    if let Some(ts_ai) = x.get("tham_so").and_then(|v| v.as_array()) {
        let joined: Vec<String> = ts_ai
            .iter()
            .filter_map(|o| o.as_object())
            .filter_map(|o| {
                let ten = json_str_or_scalar(o.get("ten")).trim().to_string();
                if ten.is_empty() {
                    None
                } else {
                    Some(format!("{ten}={}", json_str_or_scalar(o.get("gia_tri"))))
                }
            })
            .collect();
        t.tham_so = joined.join("; ");
    }

    t.dim_khach_json = serde_json::to_string(&x.get("dim_khach").and_then(|v| v.as_array()).cloned().unwrap_or_default()).unwrap_or_else(|_| "[]".into());
    t.dinh_json = serde_json::to_string(&x.get("dinh").and_then(|v| v.as_array()).cloned().unwrap_or_default()).unwrap_or_else(|_| "[]".into());
    t.slit_json = serde_json::to_string(&x.get("slit").and_then(|v| v.as_array()).cloned().unwrap_or_default()).unwrap_or_else(|_| "[]".into());
    t.duong_tam_json = serde_json::to_string(&x.get("duong_tam").and_then(|v| v.as_array()).cloned().unwrap_or_default()).unwrap_or_else(|_| "[]".into());
    t.chua_chac_json = serde_json::to_string(&x.get("chua_chac").and_then(|v| v.as_array()).cloned().unwrap_or_default()).unwrap_or_else(|_| "[]".into());
    t.ghi_chu_nguoi = json_str_or_scalar(x.get("ghi_chu_nguoi"));
    t.mau_thuan_json = serde_json::to_string(&x.get("mau_thuan").and_then(|v| v.as_array()).cloned().unwrap_or_default()).unwrap_or_else(|_| "[]".into());
    t.nhat_ky_tinh_chinh = json_str_or_scalar(x.get("nhat_ky_tinh_chinh"));

    if !t.kieu_td.is_empty() && !matches!(t.kieu_td.as_str(), "phang" | "be" | "lam_tay") {
        let has_letter = t.td_x.chars().any(char::is_alphabetic) || t.td_y.chars().any(char::is_alphabetic);
        t.kieu_td = if has_letter { "be" } else { "phang" }.into();
        t.khong_chac.insert("tiet_dien".into());
    }
    t.khong_chac.extend(ds_chu(x.get("khong_chac")));
    if let Some((goc_moi, ts_moi)) = doi_goc_cu_raw(&t.bien_dang, &t.tham_so, &t.goc) {
        t.goc = goc_moi;
        t.tham_so = ts_moi;
    }
    if t.bien_dang == "phang" {
        t.bien_dang = "4canh".into();
    }
    t
}

pub const LOI_DAN_DOC: &str = r#"Bạn là kỹ sư triển khai kim loại tấm của OHTA. Đọc bản vẽ khách hàng gửi (PDF, hoặc tóm tắt DXF) và liệt kê MỖI TẤM một phần tử trong "tam".
- Theo QUY CHUẨN ở khối sau. Vật liệu M và chế độ cắt Z dùng đúng tên trong bảng của quy chuẩn (C-1, C-2). Bản vẽ không ghi vật liệu → chọn theo C-1 và thêm "M" vào khong_chac.
- T: độ dày danh nghĩa (số, mm). Q: số lượng (số). kich_thuoc: kích thước bao "dài x rộng" (mm).
- lo: mỗi nhóm lỗ (cùng cỡ, cùng kiểu): d (Ø mm; lỗ 皿 = Ø lỗ thông), so_luong, taro (vd "M6" nếu là lỗ ren, rỗng nếu không), ghi_chu, cach_duong_be = khoảng cách nhỏ nhất (mm) từ MÉP lỗ tới đường bẻ gần nhất (-1 nếu tấm không bẻ hoặc không tính được).
  kieu: rỗng = lỗ tròn thường; "sara D"; "dai RxL G"; "khoa D d k G nho". vi_tri: [[x, y], …] gốc góc trái dưới. noi_tam: true/false.
- Chỗ bẻ / nhấn / cuộn đọc vào td_x / td_y ở phần TIẾT DIỆN.
- mat, dung_sai, ghi_chu_jp, ghi_chu_vi, trang, khong_chac, kieu_td (phang / be / lam_tay), td_x, td_y, ghi_chu_td, ke_gaki, goc, khoet, vung [x0,y0,x1,y1], mo_ta, dim_khach.
- Trang không phải bản vẽ chi tiết → không tạo tấm, TRỪ dòng hàng là TẤM CẮT HÌNH ĐƠN GIẢN không kèm bản vẽ (レーザー品(角), 切板, シャーリング品, 角板, 丸板, T×rộng×dài).
- KHÔNG chọn mẫu vẽ ở lượt này (bước 2 đọc kỹ ảnh cắt từng tấm rồi mới chọn) — chỉ cần vung đúng để cắt ảnh.
- ghi_chu_don: lời nhắn chung cả tệp. van_de: vấn đề có thật cần hỏi (tam, muc, nhom, muc_qc, lien_lac, noi_dung ~20 từ)."#;

pub fn dau_vao_doc(cong_ty: &str) -> String {
    format!(
        "Công ty đặc biệt: {}",
        if cong_ty.trim().is_empty() {
            "(không)"
        } else {
            cong_ty
        }
    )
}

pub fn schema_doc() -> Value {
    let s = kieu("string");
    let n = kieu("number");
    let cap = mang(mang(n.clone()));
    let mut tt: Vec<(&str, Value)> = O_CHU.iter().map(|&o| (o, s.clone())).collect();
    tt.push(("trang", s.clone()));
    tt.push((
        "lo",
        mang(obj(&[
            ("d", n.clone()),
            ("so_luong", n.clone()),
            ("taro", s.clone()),
            ("kieu", s.clone()),
            ("ghi_chu", s.clone()),
            ("cach_duong_be", n.clone()),
            ("vi_tri", cap.clone()),
            ("noi_tam", kieu("boolean")),
        ])),
    ));
    tt.push(("khong_chac", mang(s.clone())));
    for &o in O_TD
        .iter()
        .filter(|&&k| !matches!(k, "bien_dang" | "mo_ta_bien_dang" | "tham_so"))
    {
        tt.push((o, s.clone()));
    }
    tt.push(("ke_gaki", cap.clone()));
    tt.push(("vung", mang(n.clone())));
    tt.push((
        "dim_khach",
        mang(obj(&[
            ("loai", s.clone()),
            ("gia_tri", n.clone()),
            ("tu", n.clone()),
            ("den", n.clone()),
            ("tai", n),
            ("diem", cap),
        ])),
    ));
    obj(&[
        ("tam", mang(obj(&tt))),
        ("van_de", mang(schema_van_de())),
        ("ghi_chu_don", s),
    ])
}

pub fn body_doc(
    model: &str,
    loi_dan: &str,
    quy_chuan: &str,
    ten_tep: &str,
    pdf_b64: Option<&str>,
    tom_tat_dxf: Option<&str>,
    them: Option<&str>,
) -> String {
    let mut nd = Vec::new();
    if let Some(b64) = pdf_b64.filter(|s| !s.is_empty()) {
        nd.push(pdf_khoi(b64));
    }
    let mut text = format!("Tệp: {ten_tep}");
    if let Some(t) = them.filter(|s| !s.is_empty()) {
        text.push('\n');
        text.push_str(t);
    }
    if let Some(dxf) = tom_tat_dxf.filter(|s| !s.is_empty()) {
        text.push_str("\n\n");
        text.push_str(dxf);
    }
    nd.push(khoi(&text, false));
    body_claude(
        model,
        MAX_TOKENS_DOC,
        vec![(loi_dan, false), (quy_chuan, true)],
        nd,
        schema_doc(),
    )
}

#[derive(Debug, Clone, Default)]
pub struct PhanHoiDoc {
    pub tam: Vec<TamAi>,
    pub van_de: Vec<VanDe>,
    pub ghi_chu_don: String,
    pub usage: TokenUsage,
    pub loi: Option<String>,
}

pub fn doc_phan_hoi_doc(json_str: &str, ten_tep: &str) -> PhanHoiDoc {
    let (res, usage) = parse_claude_envelope(json_str);
    let mut kq = PhanHoiDoc {
        usage,
        ..Default::default()
    };
    let nd = match res {
        Ok(v) => v,
        Err(e) => {
            kq.loi = Some(e);
            return kq;
        }
    };
    let Some(ds) = nd.get("tam").and_then(|v| v.as_array()) else {
        kq.loi = Some("Phản hồi AI không đúng mẫu".into());
        return kq;
    };
    for item in ds {
        if let Some(m) = item.as_object() {
            kq.tam.push(doc_tam_from_map(m));
        }
    }
    if let Some(vd) = nd.get("van_de").and_then(|v| v.as_array()) {
        kq.van_de = doc_ds_van_de(vd, ten_tep, "doc");
    }
    kq.ghi_chu_don = nd
        .get("ghi_chu_don")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    kq
}

// ---------- Bước 2: Đọc kỹ ảnh cắt & Chọn mẫu (PhongPhongTo) ----------

pub const LOI_DAN_PHONG_TO: &str = r#"Bạn là kỹ sư triển khai kim loại tấm của OHTA. Đầu vào: ẢNH PHÓNG TO vùng MỘT tấm cắt từ bản vẽ khách và dữ liệu lượt đọc cả trang.
Đọc KỸ ảnh và trả lại bản ĐÚNG của các ô dưới đây (giữ giá trị đầu vào nếu ảnh không cho thấy khác):
- M, T, Q, kich_thuoc ("rộng x dài"), kieu_td (phang / be / lam_tay), td_x, td_y, mo_ta.
- ke_gaki, dinh, slit, duong_tam: trả dạng CHUỖI chứa mảng JSON (không có → "[]").
- MẪU CHO TẤM PHẲNG: chữ nhật → 4canh; hình phẳng khác (tròn, cung, vát lớn, tai…) → da_giac với dinh.
- CHỌN MẪU VẼ: bien_dang = tên đúng MỘT mẫu trong "Thư viện biên dạng" hoặc "chua_co" kèm mo_ta_bien_dang; lam_tay → rỗng; tham_so = "r1=45; r2=38".
- lo, goc, khoet, dim_khach, chua_chac, mau_thuan, khong_chac, van_de, bo_nghi_van.
- GHI CHÚ CỦA NGƯỜI DÙNG (nếu có): ĐÚNG HƠN HÌNH — làm theo ghi chú; khác hình ghi mau_thuan + van_de info noi_bo. Không bịa số."#;

pub fn schema_phong_to() -> Value {
    let s = kieu("string");
    let n = kieu("number");
    let cap = mang(mang(n.clone()));
    obj(&[
        ("M", s.clone()),
        ("T", s.clone()),
        ("Q", s.clone()),
        ("kich_thuoc", s.clone()),
        ("kieu_td", s.clone()),
        ("td_x", s.clone()),
        ("td_y", s.clone()),
        ("bien_dang", s.clone()),
        ("mo_ta_bien_dang", s.clone()),
        ("tham_so", s.clone()),
        ("goc", s.clone()),
        ("khoet", s.clone()),
        ("mo_ta", s.clone()),
        (
            "lo",
            mang(obj(&[
                ("d", n.clone()),
                ("so_luong", n.clone()),
                ("taro", s.clone()),
                ("kieu", s.clone()),
                ("ghi_chu", s.clone()),
                ("cach_duong_be", n.clone()),
                ("vi_tri", cap.clone()),
                ("noi_tam", kieu("boolean")),
            ])),
        ),
        ("ke_gaki", s.clone()),
        (
            "dim_khach",
            mang(obj(&[
                ("loai", s.clone()),
                ("gia_tri", n.clone()),
                ("tu", n.clone()),
                ("den", n.clone()),
                ("tai", n.clone()),
                ("diem", cap),
            ])),
        ),
        ("dinh", s.clone()),
        ("slit", s.clone()),
        ("duong_tam", s.clone()),
        (
            "chua_chac",
            mang(obj(&[
                ("o", s.clone()),
                ("so", n.clone()),
                ("noi_dung", s.clone()),
            ])),
        ),
        ("mau_thuan", mang(s.clone())),
        ("khong_chac", mang(s)),
        ("van_de", mang(schema_van_de())),
        ("bo_nghi_van", mang(n)),
    ])
}

pub fn chua_chac_con_lai(t: &TamAi) -> Vec<Value> {
    let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(&t.chua_chac_json) else {
        return Vec::new();
    };
    arr.into_iter()
        .filter(|m| {
            let o = m
                .get("o")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .split('.')
                .next()
                .unwrap_or("")
                .trim();
            !t.da_sua.contains(o)
        })
        .collect()
}

pub fn can_xac_nhan(t: &TamAi) -> Vec<String> {
    chua_chac_con_lai(t)
        .into_iter()
        .filter_map(|m| m.get("noi_dung").and_then(|v| v.as_str()).map(|s| s.trim().to_string()))
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn mau_thuan(t: &TamAi) -> Vec<String> {
    let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(&t.mau_thuan_json) else {
        return Vec::new();
    };
    arr.into_iter()
        .filter_map(|v| v.as_str().map(String::from))
        .filter(|s| !s.trim().is_empty())
        .collect()
}

pub fn can_buoc_2(t: &TamAi) -> bool {
    t.moi && !t.da_phong_to && (t.bien_dang.is_empty() || t.da_sua.contains("bien_dang"))
}

pub fn dau_vao_phong_to(
    t: &TamAi,
    thu_vien: &[(String, String)],
    nghi_van: &[VanDe],
) -> String {
    let mut sb = format!(
        "Tấm: {} (tệp {}, trang {})\nDữ liệu lượt đọc cả trang:\n",
        ten_tam(t),
        t.tep,
        t.trang
    );
    let pairs = [
        ("M", t.m.as_str()),
        ("T", t.t.as_str()),
        ("Q", t.q.as_str()),
        ("kich_thuoc", t.kich_thuoc.as_str()),
        ("mat", t.mat.as_str()),
        ("kieu_td", t.kieu_td.as_str()),
        ("td_x", t.td_x.as_str()),
        ("td_y", t.td_y.as_str()),
        ("bien_dang", t.bien_dang.as_str()),
        ("tham_so", t.tham_so.as_str()),
        ("goc", t.goc.as_str()),
        ("khoet", t.khoet.as_str()),
        ("mo_ta", t.mo_ta.as_str()),
        ("ghi_chu_jp", t.ghi_chu_jp.as_str()),
        ("lo", t.lo_json.as_str()),
        ("ke_gaki", t.ke_gaki_json.as_str()),
        ("dim_khach", t.dim_khach_json.as_str()),
        ("dinh", t.dinh_json.as_str()),
        ("slit", t.slit_json.as_str()),
        ("duong_tam", t.duong_tam_json.as_str()),
    ];
    for (o, v) in pairs {
        let shown = if v.trim().is_empty() {
            "(trống)".into()
        } else {
            v.replace('\r', "").replace('\n', " ")
        };
        sb.push_str(&format!("- {o}: {shown}\n"));
    }
    if !t.da_sua.is_empty() {
        let mut s: Vec<&str> = t.da_sua.iter().map(String::as_str).collect();
        s.sort_unstable();
        sb.push_str(&format!("(Người dùng đã sửa — coi là đúng: {})\n", s.join(", ")));
    }
    sb.push_str("\nNghi vấn đã có:\n");
    if nghi_van.is_empty() {
        sb.push_str("(không có)\n");
    } else {
        for (i, nv) in nghi_van.iter().enumerate() {
            sb.push_str(&format!("{}. {}\n", i + 1, nv.noi_dung));
        }
    }
    if !t.ghi_chu_nguoi.trim().is_empty() {
        sb.push_str(&format!(
            "\nGHI CHÚ CỦA NGƯỜI DÙNG (thông tin bổ sung — đúng hơn hình, làm theo; khác hình thì ghi mau_thuan):\n{}\n",
            t.ghi_chu_nguoi.trim()
        ));
    }
    sb.push_str("\nThư viện biên dạng (bien_dang = tên):\n");
    if thu_vien.is_empty() {
        sb.push_str("(trống — máy chưa có Python / ezdxf: để bien_dang rỗng)\n");
    } else {
        for (ten, mo_ta) in thu_vien {
            sb.push_str(&format!("- {ten}: {mo_ta}\n"));
        }
    }
    sb
}

pub fn body_phong_to(model: &str, quy_chuan: &str, png_b64: &str, dau_vao: &str) -> String {
    body_claude(
        model,
        MAX_TOKENS_PHONG_TO,
        vec![(LOI_DAN_PHONG_TO, false), (quy_chuan, true)],
        vec![anh_khoi(png_b64), khoi(dau_vao, false)],
        schema_phong_to(),
    )
}

#[derive(Debug, Clone, Default)]
pub struct PhanHoiPhongTo {
    pub nd: Option<Map<String, Value>>,
    pub usage: TokenUsage,
    pub loi: Option<String>,
}

pub fn doc_phan_hoi_phong_to(json_str: &str) -> PhanHoiPhongTo {
    let (res, usage) = parse_claude_envelope(json_str);
    match res {
        Ok(Value::Object(m)) => PhanHoiPhongTo {
            nd: Some(m),
            usage,
            loi: None,
        },
        Ok(_) => PhanHoiPhongTo {
            nd: None,
            usage,
            loi: Some("Phản hồi AI không đúng mẫu".into()),
        },
        Err(e) => PhanHoiPhongTo {
            nd: None,
            usage,
            loi: Some(e),
        },
    }
}

fn mang_hoac_chuoi(v: Option<&Value>) -> Option<Vec<Value>> {
    match v? {
        Value::Array(a) => Some(a.clone()),
        Value::String(s) if !s.trim().is_empty() => {
            serde_json::from_str::<Value>(s).ok().and_then(|x| x.as_array().cloned())
        }
        _ => None,
    }
}

pub fn ap_dung_phong_to(t: &mut TamAi, nd: &Map<String, Value>) -> Vec<String> {
    let mut doi = Vec::new();
    for o in [
        "M", "T", "Q", "kich_thuoc", "kieu_td", "td_x", "td_y", "bien_dang",
        "mo_ta_bien_dang", "tham_so", "goc", "khoet", "mo_ta",
    ] {
        let v = json_str_or_scalar(nd.get(o)).trim().to_string();
        if v.is_empty() || t.da_sua.contains(o) || v == t.lay(o) {
            continue;
        }
        t.dat(o, &v);
        doi.push(o.into());
    }
    if !t.da_sua.contains("lo") {
        if let Some(mut lo) = nd.get("lo").and_then(|v| v.as_array()).cloned() {
            if !lo.is_empty() {
                for item in &mut lo {
                    if let Some(l) = item.as_object_mut() {
                        if let Some(vt) = l.get("vi_tri").and_then(|v| v.as_array()) {
                            l.insert("vi_tri".into(), Value::Array(diem_json(vt)));
                        }
                        tach_kieu_lo(l);
                    }
                }
                if let Ok(j) = serde_json::to_string(&lo) {
                    if j != t.lo_json {
                        t.lo_json = j;
                        doi.push("lo".into());
                    }
                }
            }
        }
    }
    if !t.da_sua.contains("ke_gaki") {
        if let Some(kg) = mang_hoac_chuoi(nd.get("ke_gaki")) {
            if !kg.is_empty() {
                if let Ok(j) = serde_json::to_string(&diem_json(&kg)) {
                    if j != t.ke_gaki_json {
                        t.ke_gaki_json = j;
                        doi.push("ke_gaki".into());
                    }
                }
            }
        }
    }
    for (field, target, save_check) in [
        ("dinh", &mut t.dinh_json, true),
        ("slit", &mut t.slit_json, true),
        ("duong_tam", &mut t.duong_tam_json, true),
        ("dim_khach", &mut t.dim_khach_json, false),
    ] {
        if save_check && t.da_sua.contains(field) {
            continue;
        }
        if let Some(arr) = mang_hoac_chuoi(nd.get(field)) {
            if !arr.is_empty() {
                if let Ok(j) = serde_json::to_string(&arr) {
                    if j != *target {
                        *target = j;
                        doi.push(field.into());
                    }
                }
            }
        }
    }
    for (field, target) in [
        ("mau_thuan", &mut t.mau_thuan_json),
        ("chua_chac", &mut t.chua_chac_json),
    ] {
        if let Some(arr) = nd.get(field).and_then(|v| v.as_array()) {
            if let Ok(j) = serde_json::to_string(arr) {
                if j != *target {
                    *target = j;
                    doi.push(field.into());
                }
            }
        }
    }
    if let Some(kc) = nd.get("khong_chac").and_then(|v| v.as_array()) {
        let mut hop_le: HashSet<&str> = O_CHU.iter().chain(O_TD.iter()).copied().collect();
        hop_le.extend([
            "lo", "ke_gaki", "dim_khach", "dinh", "slit", "duong_tam", "tiet_dien", "canh",
        ]);
        t.khong_chac.clear();
        for item in kc {
            let s = json_str_or_scalar(Some(item));
            let o: String = s
                .trim()
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if hop_le.contains(o.as_str()) && !t.da_sua.contains(&o) {
                t.khong_chac.insert(o);
            }
        }
    }
    doi
}

pub fn nghi_van_da_ro(nd: &Map<String, Value>) -> HashSet<usize> {
    nd.get("bo_nghi_van")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_i64().or_else(|| x.as_f64().map(|f| f as i64)))
        .filter(|&i| i > 0)
        .map(|i| i as usize)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chi_tiet_roundtrip_va_tach_kieu_lo() {
        let mut l = Map::new();
        l.insert("kieu".into(), json!("khoa 12 7 6 90 lon"));
        tach_kieu_lo(&mut l);
        assert_eq!(l.get("loai").and_then(|v| v.as_str()), Some("khoa"));
        assert_eq!(l.get("tam").and_then(|v| v.as_str()), Some("lon"));
        assert_eq!(l.get("d_nho").and_then(|v| v.as_f64()), Some(7.0));

        let text = json!({
            "tam": [{
                "so_ban_ve": "A-1", "ten": "L", "M": "SPCC", "Z": "SPC", "T": "1.6", "Q": "2",
                "mat": "", "kich_thuoc": "100x50", "dung_sai": "", "ghi_chu_jp": "", "ghi_chu_vi": "",
                "mo_ta": "", "trang": "1", "canh": [],
                "lo": [{"d": 10, "so_luong": 1, "taro": "", "kieu": "dai 10x30 45", "ghi_chu": "", "cach_duong_be": -1, "vi_tri": [[50, 20]], "noi_tam": false}],
                "khong_chac": [], "kieu_td": "be",
                "x": {"doan": [50, 30], "uon": [{"kieu": "be", "goc": 90, "r_trong": 0, "cung": 0}]},
                "y": {"doan": [200], "uon": []},
                "ghi_chu_td": "", "ke_gaki": [[10, 5]], "vung": [0.1, 0.2, 0.6, 0.7], "dim_khach": []
            }],
            "van_de": [{"tam": "A-1", "muc": "do", "nhom": "khach", "muc_qc": "", "noi_dung": "Thiếu?", "lien_lac": false}],
            "ghi_chu_don": ""
        }).to_string();
        let env = json!({
            "stop_reason": "end_turn",
            "content": [{"type": "text", "text": text}]
        })
        .to_string();
        let ph = doc_phan_hoi_doc(&env, "A.pdf");
        assert!(ph.loi.is_none());
        assert_eq!(ph.tam.len(), 1);
        assert_eq!(ph.tam[0].td_x, "50 b90 30");

        let mut ct = ChiTiet::default();
        let mut t = ph.tam[0].clone();
        t.tep = "A.pdf".into();
        t.gia_tri_ai.insert("T".into(), "1.6".into());
        t.t = "2.0".into();
        t.da_sua.insert("T".into());
        ct.tam.push(t);
        let rt = doc_chi_tiet(&ghi_chi_tiet(&ct).unwrap()).unwrap();
        assert_eq!(rt.tam[0].t, "2.0");
        assert_eq!(rt.tam[0].gia_tri_ai.get("T").map(String::as_str), Some("1.6"));
    }
}
