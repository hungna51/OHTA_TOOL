//! MCP CadCraft cho agent (ADR 0012 hướng d) có rào chắn Q2 / Q7: không bao giờ ghi đè DXF đơn (`<mã>-s.dxf`, file A,
//! `ai\ban_ve\*.dxf`). `open` một DXF gốc → mở bản sao "<tên> (n).dxf" (như lamdon open); `save` chỉ ghi bản sao "(n)"
//! hoặc ảnh PNG / SVG; lưu / xuất / in / mở qua `command_line`, `script`, `execute` bị chặn (dùng tool `open` / `save`).
//! Mọi tool khác (đo, tìm chữ, render, vẽ / sửa trong bộ nhớ) chuyển thẳng cho CadCraft.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// "x\131474-s (2).dxf" → true: bản sao sửa tay (n ≥ 2).
pub fn la_ban_sao(p: &Path) -> bool {
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    stem.rsplit_once(" (").and_then(|(_, n)| n.strip_suffix(')')).and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| n >= 2)
}

/// Bản sao để sửa (như lam_don::ban_sao_sua): "(n)" đầu tiên chưa có, hoặc bản đã có mới hơn tệp gốc (đang sửa dở).
pub fn ban_sao_sua(s: &Path) -> Result<PathBuf, String> {
    let stem = s.file_stem().and_then(|x| x.to_str()).unwrap_or("").to_string();
    let ext = s.extension().and_then(|x| x.to_str()).unwrap_or("dxf").to_string();
    let sua = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    for n in 2..100 {
        let p = s.with_file_name(format!("{stem} ({n}).{ext}"));
        if !p.exists() {
            std::fs::copy(s, &p).map_err(|e| format!("{}: {e}", p.display()))?;
            return Ok(p);
        }
        if sua(&p) >= sua(s) {
            return Ok(p);
        }
    }
    Err("Quá nhiều bản (n) — dọn bớt rồi thử lại.".into())
}

fn la_ban_ve(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("dxf") || e.eq_ignore_ascii_case("dwg"))
}

fn la_dwg(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("dwg"))
}

/// Lệnh gõ tay có lưu / xuất / in / mở tệp → bị chặn.
fn lenh_ghi_tep(text: &str) -> Option<String> {
    let rx = regex::Regex::new(r"(?i)(^|[\s_.\-])(q?save|saveas|export\w*|\w*out|wblock|plot|publish|open|recover|new)(\s|$)").unwrap();
    rx.captures(text).map(|c| c[2].to_string())
}

/// Phiên MCP: CadCraft headless + tệp đang mở.
pub struct Phien {
    server: cadcraft_mcp::Server,
    dang_mo: Option<PathBuf>,
}

/// Cắm đọc / ghi / plot tệp của cadcraft-io vào engine (như install_io của cadcraft-cli), một lần mỗi tiến trình.
fn cai_io() {
    static MOT_LAN: std::sync::Once = std::sync::Once::new();
    MOT_LAN.call_once(|| {
        use cadcraft_engine::cmd::file;
        file::set_io(file::IoHooks {
            read: |b, name| cadcraft_io::read(b, name).map_err(|e| e.to_string()),
            write: |d, name| cadcraft_io::write(d, name).map_err(|e| e.to_string()),
            plot: Some(|d, space, opts| cadcraft_io::plotter::plot(d, space, opts).map_err(|e| e.to_string())),
        });
        file::set_noted_io(file::NotedIo {
            write: |d, name| cadcraft_io::write_framed_noted(d, name, None).map_err(|e| e.to_string()),
            plot: |d, space, opts| cadcraft_io::plotter::plot_noted(d, space, opts).map_err(|e| e.to_string()),
        });
        file::set_image_decoder(|b| cadcraft_io::raster::decode(b).map_err(|e| e.to_string()));
        file::set_write_as(|d, name, o| cadcraft_io::write_with(d, name, &cadcraft_io::SaveOptions { version: o.version, binary: o.binary }).map_err(|e| e.to_string()));
    });
}

impl Default for Phien {
    fn default() -> Self {
        crate::thiet_lap_font_pub();
        cai_io();
        // DWG đọc trong tiến trình con (exe gọi chuyen_dxf::lam_worker đầu main), DWG lạ có sập cũng không sập MCP
        cadcraft_io::dwg_worker::use_own_worker();
        Self { server: cadcraft_mcp::Server::new(Box::new(cadcraft_mcp::Headless::default())), dang_mo: None }
    }
}

fn tu_choi(id: &Value, msg: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": {"content": [{"type": "text", "text": msg}], "isError": true}})
}

fn them_ghi_chu(mut tra_loi: Value, msg: &str) -> Value {
    if let Some(c) = tra_loi.pointer_mut("/result/content").and_then(Value::as_array_mut) {
        c.push(json!({"type": "text", "text": msg}));
    }
    tra_loi
}

impl Phien {
    /// Một thông điệp JSON-RPC → trả lời (None với thông báo một chiều).
    pub fn xu_ly(&mut self, mut msg: Value) -> Option<Value> {
        let id = msg.get("id").cloned().unwrap_or(Value::Null);
        if msg.get("method").and_then(Value::as_str) != Some("tools/call") {
            return self.server.handle(msg);
        }
        let ten = msg.pointer("/params/name").and_then(Value::as_str).unwrap_or("").to_string();
        let mut ghi_chu = None;
        match ten.as_str() {
            "command_line" | "script" => {
                let t = msg.pointer("/params/arguments/text").and_then(Value::as_str).unwrap_or("");
                if let Some(l) = lenh_ghi_tep(t) {
                    return Some(tu_choi(&id, &format!("OHTA: lệnh {l} bị chặn (không ghi đè DXF đơn). Mở bằng tool `open`, lưu bản sao bằng tool `save`.")));
                }
            }
            "execute" => {
                let c = msg.pointer("/params/arguments/command").and_then(Value::as_str).unwrap_or("").to_lowercase();
                if ["save", "export", "plot", "wblock", "publish", "open", "recover"].iter().any(|k| c.contains(k)) {
                    return Some(tu_choi(&id, &format!("OHTA: lệnh {c} bị chặn. Dùng tool `open` / `save`.")));
                }
            }
            "open" => {
                let p = PathBuf::from(msg.pointer("/params/arguments/path").and_then(Value::as_str).unwrap_or(""));
                // DWG = bản gốc khách, chỉ đọc (save không bao giờ ghi .dwg) → mở thẳng, không tạo bản sao
                if la_ban_ve(&p) && !la_dwg(&p) && !la_ban_sao(&p) {
                    match ban_sao_sua(&p) {
                        Ok(sao) => {
                            ghi_chu = Some(format!("OHTA: không sửa trên {}; đang mở bản sao {} (lưu bằng tool `save` không đường dẫn).", p.display(), sao.display()));
                            msg["params"]["arguments"]["path"] = json!(sao.to_string_lossy());
                        }
                        Err(e) => return Some(tu_choi(&id, &format!("OHTA: không tạo được bản sao: {e}"))),
                    }
                }
            }
            "save" => {
                let p = msg.pointer("/params/arguments/path").and_then(Value::as_str).map(PathBuf::from);
                let dich = p.clone().or_else(|| self.dang_mo.clone());
                let ext = dich.as_ref().and_then(|d| d.extension()).and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
                let duoc = match &dich {
                    None => false,
                    Some(d) if ext == "png" || ext == "svg" => !la_ban_ve(d),
                    Some(d) if ext == "pdf" => !d.exists() || la_ban_sao(d),
                    Some(d) => la_ban_ve(d) && !la_dwg(d) && la_ban_sao(d),
                };
                if !duoc {
                    return Some(tu_choi(
                        &id,
                        "OHTA: chỉ được lưu bản sao \"<tên> (n).dxf\" (n ≥ 2), ảnh PNG / SVG hoặc PDF mới; không ghi đè DXF đơn hay <mã>.pdf. Mở tệp bằng tool `open` (tự tạo bản sao) rồi `save` không đường dẫn.",
                    ));
                }
            }
            _ => {}
        }
        let tra_loi = self.server.handle(msg.clone())?;
        let loi = tra_loi.pointer("/result/isError").and_then(Value::as_bool).unwrap_or(false) || tra_loi.get("error").is_some();
        if !loi {
            match ten.as_str() {
                "open" => self.dang_mo = msg.pointer("/params/arguments/path").and_then(Value::as_str).map(PathBuf::from),
                "new_drawing" => self.dang_mo = None,
                "save" => {
                    if let Some(p) = msg.pointer("/params/arguments/path").and_then(Value::as_str).map(PathBuf::from).filter(|p| la_ban_ve(p)) {
                        self.dang_mo = Some(p);
                    }
                }
                _ => {}
            }
        }
        Some(match ghi_chu {
            Some(g) => them_ghi_chu(tra_loi, &g),
            None => tra_loi,
        })
    }
}

/// Chạy MCP trên stdio (JSON-RPC mỗi dòng).
pub fn chay_stdio() -> std::io::Result<()> {
    use std::io::{BufRead, Write};
    let mut p = Phien::default();
    let (vao, ra) = (std::io::stdin(), std::io::stdout());
    let mut ra = ra.lock();
    for dong in vao.lock().lines() {
        let dong = dong?;
        if dong.trim().is_empty() {
            continue;
        }
        let tra_loi = match serde_json::from_str::<Value>(&dong) {
            Ok(m) => p.xu_ly(m),
            Err(_) => p.server.handle_line(&dong).and_then(|s| serde_json::from_str(&s).ok()),
        };
        if let Some(t) = tra_loi {
            writeln!(ra, "{t}")?;
            ra.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nhan_ban_sao_va_lenh_ghi() {
        assert!(la_ban_sao(Path::new(r"x\131474-s (2).dxf")));
        assert!(!la_ban_sao(Path::new(r"x\131474-s.dxf")));
        assert!(!la_ban_sao(Path::new(r"x\a (1).dxf")));
        for t in ["save", "QSAVE", "saveas x.dxf", "_.SAVEAS", "line 0,0 1,1\nsave", "export", "dxfout", "wblock", "plot", "open a.dxf"] {
            assert!(lenh_ghi_tep(t).is_some(), "{t}");
        }
        for t in ["line 0,0 10,0", "circle 0,0 5", "dist 0,0 10,10", "move", "zoom e"] {
            assert!(lenh_ghi_tep(t).is_none(), "{t}");
        }
    }

    #[test]
    fn mo_ban_sao_va_chan_ghi_de() {
        let d = std::env::temp_dir().join(format!("ohta_mcp_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let goc = d.join("1-s.dxf");
        std::fs::write(&goc, "0\nSECTION\n2\nENTITIES\n0\nLINE\n8\n0\n10\n0\n20\n0\n11\n5\n21\n0\n0\nENDSEC\n0\nEOF\n").unwrap();
        let truoc = std::fs::read(&goc).unwrap();
        let mut p = Phien::default();
        p.xu_ly(json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": cadcraft_mcp::PROTOCOL_VERSION, "capabilities": {}, "clientInfo": {"name": "test", "version": "1"}}}));
        p.xu_ly(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        let goi = |p: &mut Phien, id: i64, ten: &str, a: Value| p.xu_ly(json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": ten, "arguments": a}})).unwrap();
        let r = goi(&mut p, 1, "open", json!({"path": goc.to_string_lossy()}));
        assert!(r.to_string().contains("(2).dxf"), "{r}");
        assert_eq!(p.dang_mo.as_deref(), Some(d.join("1-s (2).dxf").as_path()));
        let r = goi(&mut p, 2, "save", json!({"path": goc.to_string_lossy()}));
        assert_eq!(r.pointer("/result/isError"), Some(&json!(true)));
        let r = goi(&mut p, 3, "command_line", json!({"text": "qsave"}));
        assert_eq!(r.pointer("/result/isError"), Some(&json!(true)));
        let r = goi(&mut p, 4, "command_line", json!({"text": "line 0,0 5,5"}));
        assert_ne!(r.pointer("/result/isError"), Some(&json!(true)), "{r}");
        let r = goi(&mut p, 5, "save", json!({}));
        assert_ne!(r.pointer("/result/isError"), Some(&json!(true)), "{r}");
        assert_eq!(std::fs::read(&goc).unwrap(), truoc, "tệp gốc không được đổi");
        assert_ne!(std::fs::read(d.join("1-s (2).dxf")).unwrap(), truoc, "bản sao đã lưu nét mới");
        // DWG gốc khách: mở thẳng (không sinh "(2).dwg" kể cả khi đọc lỗi), không bao giờ lưu ra .dwg
        let dwg = d.join("khach.dwg");
        std::fs::write(&dwg, b"khong phai dwg").unwrap();
        goi(&mut p, 6, "open", json!({"path": dwg.to_string_lossy()}));
        assert!(!d.join("khach (2).dwg").exists());
        let r = goi(&mut p, 7, "save", json!({"path": d.join("khach (2).dwg").to_string_lossy()}));
        assert_eq!(r.pointer("/result/isError"), Some(&json!(true)));
        let _ = std::fs::remove_dir_all(&d);
    }
}
