use regex::Regex;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

/// Những gì phòng 2 cần từ một DXF ASCII: lỗ tròn, chữ, kích thước bao (đơn vị bản vẽ).
#[derive(Debug, Clone)]
pub struct KetQuaDxf {
    pub lo: Vec<(f64, f64, f64)>,
    pub chu: Vec<String>,
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub so_net: usize,
}

impl Default for KetQuaDxf {
    fn default() -> Self {
        Self {
            lo: Vec::new(),
            chu: Vec::new(),
            min_x: f64::MAX,
            min_y: f64::MAX,
            max_x: f64::MIN,
            max_y: f64::MIN,
            so_net: 0,
        }
    }
}

impl KetQuaDxf {
    pub fn co_hinh(&self) -> bool {
        self.max_x >= self.min_x
    }

    fn bao(&mut self, x: f64, y: f64) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        if x < self.min_x {
            self.min_x = x;
        }
        if x > self.max_x {
            self.max_x = x;
        }
        if y < self.min_y {
            self.min_y = y;
        }
        if y > self.max_y {
            self.max_y = y;
        }
    }
}

pub fn doc_dxf_file(file: &Path) -> Result<KetQuaDxf, String> {
    let bytes = std::fs::read(file).map_err(|e| format!("Không đọc được DXF {}: {e}", file.display()))?;
    let text = doc_chu(&bytes)?;
    Ok(doc_dxf(&text))
}

/// DXF 2007+ là UTF-8; cũ hơn là ANSI theo `$DWGCODEPAGE` (bản vẽ Nhật = CP932 / Shift_JIS).
pub fn doc_chu(b: &[u8]) -> Result<String, String> {
    if b.len() > 22 && &b[..22] == b"AutoCAD Binary DXF\r\n\x1a\0" || b.starts_with(b"AutoCAD Binary DXF") {
        return Err("DXF nhị phân chưa đọc được — lưu lại dạng DXF ASCII".into());
    }
    if let Ok(s) = std::str::from_utf8(b) {
        return Ok(s.to_string());
    }
    let (cow, _, _) = encoding_rs::SHIFT_JIS.decode(b);
    Ok(cow.into_owned())
}

pub fn doc_dxf(text: &str) -> KetQuaDxf {
    let mut kq = KetQuaDxf::default();
    let d: Vec<&str> = text.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    let mut i = 0usize;
    let mut trong_entities = false;
    while i + 1 < d.len() {
        let ma = d[i].trim();
        let gt = d[i + 1].trim();
        if ma == "2" && gt == "ENTITIES" {
            trong_entities = true;
        }
        if ma == "0" && gt == "ENDSEC" {
            trong_entities = false;
        }
        if !(trong_entities && ma == "0" && gt != "SECTION") {
            i += 2;
            continue;
        }
        let loai = gt;
        let mut nhom: Vec<(i32, &str)> = Vec::new();
        i += 2;
        while i + 1 < d.len() && d[i].trim() != "0" {
            if let Ok(m) = d[i].trim().parse::<i32>() {
                nhom.push((m, d[i + 1]));
            }
            i += 2;
        }
        them_thuc_the(&mut kq, loai, &nhom);
    }
    kq
}

fn so_nth(n: &[(i32, &str)], ma: i32, thu: usize) -> Option<f64> {
    n.iter()
        .filter(|(k, _)| *k == ma)
        .nth(thu)
        .and_then(|(_, v)| v.trim().parse::<f64>().ok())
}

fn them_thuc_the(kq: &mut KetQuaDxf, loai: &str, n: &[(i32, &str)]) {
    match loai {
        "CIRCLE" => {
            if let (Some(x), Some(y), Some(r)) = (so_nth(n, 10, 0), so_nth(n, 20, 0), so_nth(n, 40, 0)) {
                let dia = ((2.0 * r) * 1000.0).round() / 1000.0;
                kq.lo.push((x, y, dia));
                kq.bao(x - r, y - r);
                kq.bao(x + r, y + r);
                kq.so_net += 1;
            }
        }
        "LINE" => {
            if let (Some(x1), Some(y1)) = (so_nth(n, 10, 0), so_nth(n, 20, 0)) {
                kq.bao(x1, y1);
            }
            if let (Some(x2), Some(y2)) = (so_nth(n, 11, 0), so_nth(n, 21, 0)) {
                kq.bao(x2, y2);
            }
            kq.so_net += 1;
        }
        "ARC" => {
            if let (Some(x), Some(y), Some(r)) = (so_nth(n, 10, 0), so_nth(n, 20, 0), so_nth(n, 40, 0)) {
                kq.bao(x - r, y - r);
                kq.bao(x + r, y + r);
            }
            kq.so_net += 1;
        }
        "LWPOLYLINE" => {
            let mut k = 0usize;
            while let (Some(x), Some(y)) = (so_nth(n, 10, k), so_nth(n, 20, k)) {
                kq.bao(x, y);
                k += 1;
            }
            kq.so_net += 1;
        }
        "TEXT" | "MTEXT" => {
            let mut s = String::new();
            for (k, v) in n {
                if *k == 3 {
                    s.push_str(v);
                }
            }
            for (k, v) in n {
                if *k == 1 {
                    s.push_str(v);
                }
            }
            let clean = if loai == "MTEXT" {
                bo_ma_mtext(&s)
            } else {
                giai_ma_unicode(&s)
            };
            let t = clean.trim();
            if !t.is_empty() {
                kq.chu.push(t.to_string());
            }
        }
        _ => {}
    }
}

/// `\U+30BF` → `タ` (chữ Nhật trong DXF ANSI).
pub fn giai_ma_unicode(s: &str) -> String {
    static RE_U: OnceLock<Regex> = OnceLock::new();
    let re = RE_U.get_or_init(|| Regex::new(r"\\U\+([0-9A-Fa-f]{4})").unwrap());
    re.replace_all(s, |caps: &regex::Captures| {
        u32::from_str_radix(&caps[1], 16)
            .ok()
            .and_then(char::from_u32)
            .map(|c| c.to_string())
            .unwrap_or_else(|| caps[0].to_string())
    })
    .into_owned()
}

/// Bỏ mã định dạng MTEXT: `\P` xuống dòng, `{\fArial|b0;…}` giữ chữ.
pub fn bo_ma_mtext(s: &str) -> String {
    static RE_FMT: OnceLock<Regex> = OnceLock::new();
    static RE_FLAGS: OnceLock<Regex> = OnceLock::new();
    static RE_STACK: OnceLock<Regex> = OnceLock::new();
    let re_fmt = RE_FMT.get_or_init(|| Regex::new(r"\\[ACcFfHhQqTtWw][^;]*;").unwrap());
    let re_flags = RE_FLAGS.get_or_init(|| Regex::new(r"\\[LlOoKk]").unwrap());
    let re_stack = RE_STACK.get_or_init(|| Regex::new(r"\\S([^;]*)\^([^;]*);").unwrap());

    let u = giai_ma_unicode(s).replace("\\P", "\n").replace("\\~", " ");
    let a = re_fmt.replace_all(&u, "");
    let b = re_flags.replace_all(&a, "");
    let c = re_stack.replace_all(&b, "$1/$2");
    c.replace(['{', '}'], "").replace("\\\\", "\\")
}

fn fmt2(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    let s = format!("{r:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn fmt3(v: f64) -> String {
    let r = (v * 1000.0).round() / 1000.0;
    let s = format!("{r:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn tom_tat(ten: &str, kq: &KetQuaDxf) -> String {
    let mut out = format!("DXF: {ten}\n");
    if kq.co_hinh() {
        out.push_str(&format!(
            "Kich thuoc bao (gom ca khung ve neu co): {} x {}\n",
            fmt2(kq.max_x - kq.min_x),
            fmt2(kq.max_y - kq.min_y)
        ));
    }
    out.push_str(&format!("So net: {}\n", kq.so_net));
    let mut nhom: BTreeMap<String, (f64, usize)> = BTreeMap::new();
    for &(_, _, d) in &kq.lo {
        let key = format!("{d:012.3}");
        let e = nhom.entry(key).or_insert((d, 0));
        e.1 += 1;
    }
    for (_, (d, cnt)) in nhom {
        out.push_str(&format!("Lo O{}: {} cai\n", fmt3(d), cnt));
    }
    out.push_str("Chu tren ban ve:\n");
    for c in &kq.chu {
        out.push_str(&format!("- {}\n", c.replace('\n', " / ")));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_dxf_va_tom_tat() {
        let dxf = "  0\nSECTION\n  2\nHEADER\n  0\nENDSEC\n  0\nSECTION\n  2\nENTITIES\n\
            0\nLINE\n  8\n0-KAKOU\n 10\n0\n 20\n0\n 11\n200\n 21\n0\n\
            0\nLWPOLYLINE\n 90\n2\n 10\n0\n 20\n0\n 10\n200\n 20\n100\n\
            0\nCIRCLE\n 10\n50\n 20\n50\n 40\n5.5\n\
            0\nCIRCLE\n 10\n150\n 20\n50\n 40\n5.5\n\
            0\nTEXT\n  1\nSS400 t=4.5 \\U+6570\\U+91CF 2\n\
            0\nMTEXT\n  3\n{\\fArial|b0;\\U+66F2}\n  1\n\\PR5\n\
            0\nENDSEC\n  0\nEOF\n";
        let kq = doc_dxf(dxf);
        assert_eq!(kq.so_net, 4);
        assert_eq!(kq.lo.len(), 2);
        assert_eq!(kq.lo[0].2, 11.0);
        let tt = tom_tat("a.dxf", &kq);
        assert!(tt.contains("200 x 100"));
        assert!(tt.contains("Lo O11: 2 cai"));
        assert!(tt.contains("数量"));
        assert!(tt.contains("曲 / R5"));
    }
}
