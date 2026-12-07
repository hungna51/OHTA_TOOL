use crate::cli::{chay_lenh, ket_qua_json, CliRoot};
use clap::Parser;
use std::io::{self, BufRead, Write};

pub struct ReplState {
    pub active_order: Option<String>,
    pub json_mode: bool,
}

impl Default for ReplState {
    fn default() -> Self {
        Self {
            active_order: None,
            json_mode: false,
        }
    }
}

fn split_args(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut quote_char = '"';
    for ch in line.chars() {
        if in_quotes {
            if ch == quote_char {
                in_quotes = false;
            } else {
                cur.push(ch);
            }
        } else if ch == '"' || ch == '\'' {
            in_quotes = true;
            quote_char = ch;
        } else if ch.is_whitespace() {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(ch);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub async fn run_repl() -> i32 {
    let mut state = ReplState::default();
    let is_tty = atty_check();
    if is_tty {
        println!("=== OHTA Teams REPL (HKUDS/CLI-Anything) ===");
        println!("Gõ 'help' để xem lệnh, 'json on|off' để bật JSON, 'exit' để thoát.");
    }
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    loop {
        if is_tty {
            let prompt = match &state.active_order {
                Some(o) => format!("ohta-teams[{o}]> "),
                None => "ohta-teams> ".into(),
            };
            print!("{prompt}");
            let _ = io::stdout().flush();
        }
        let Some(Ok(line)) = lines.next() else {
            break;
        };
        let raw = line.trim().trim_start_matches('\u{feff}').trim();
        if raw.is_empty() {
            continue;
        }
        if matches!(raw, "exit" | "quit" | "q") {
            break;
        }
        if raw == "help" || raw == "?" {
            println!(
                "Lệnh nhanh REPL:\n  \
                 status                 Kiểm tra môi trường & phiên đăng nhập\n  \
                 orders [tu_khoa]       Liệt kê đơn (hỗ trợ --all, --refresh, --quick ...)\n  \
                 use <id_or_title>      Chọn đơn hiện tại trong phiên REPL\n  \
                 show                   Xem chi tiết đơn đang chọn (use)\n  \
                 files                  Danh sách tệp đính kèm của đơn đang chọn\n  \
                 chat                   Đọc hội thoại Teams của đơn đang chọn\n  \
                 set <Cot>=<GiaTri>     Sửa 1 trường trên đơn đang chọn\n  \
                 pin                    Ghim 📌 đơn đang chọn làm đơn hiện tại\n  \
                 ai <sub...>            Phòng AI (vd: ai status | ai read | ai unfold | ai draw)\n  \
                 ai-init                Tạo môi trường ai/ cho đơn đang chọn\n  \
                 lab <sub...>           Thử nhanh bản vẽ rời (vd: lab list)\n  \
                 templates <sub...>     Thư viện mẫu ve_dxf (vd: templates list)\n  \
                 json on|off            Bật/tắt xuất JSON cho mọi lệnh\n  \
                 exit                   Thoát REPL"
            );
            continue;
        }
        if raw == "json on" {
            state.json_mode = true;
            println!("json_mode = true");
            continue;
        }
        if raw == "json off" {
            state.json_mode = false;
            println!("json_mode = false");
            continue;
        }

        let tokens = split_args(raw);
        let mapped: Vec<String> = match tokens[0].as_str() {
            "use" if tokens.len() >= 2 => {
                state.active_order = Some(tokens[1].clone());
                if state.json_mode {
                    println!("{}", ket_qua_json(true, serde_json::json!({ "active_order": tokens[1] }), None));
                } else {
                    println!("Đang chọn đơn: {}", tokens[1]);
                }
                continue;
            }
            "show" => {
                let Some(o) = &state.active_order else {
                    eprintln!("Chưa chọn đơn — gõ 'use <id_or_title>' trước.");
                    continue;
                };
                vec!["cli".into(), "orders".into(), "get".into(), o.clone()]
            }
            "files" if tokens.len() == 1 => {
                let Some(o) = &state.active_order else {
                    eprintln!("Chưa chọn đơn — gõ 'use <id_or_title>' trước.");
                    continue;
                };
                vec!["cli".into(), "files".into(), "list".into(), o.clone()]
            }
            "chat" if tokens.len() == 1 => {
                let Some(o) = &state.active_order else {
                    eprintln!("Chưa chọn đơn — gõ 'use <id_or_title>' trước.");
                    continue;
                };
                vec!["cli".into(), "chat".into(), "read".into(), o.clone()]
            }
            "pin" if tokens.len() == 1 => {
                let Some(o) = &state.active_order else {
                    eprintln!("Chưa chọn đơn — gõ 'use <id_or_title>' trước.");
                    continue;
                };
                vec!["cli".into(), "orders".into(), "pin".into(), o.clone()]
            }
            "ai-init" if tokens.len() == 1 => {
                let Some(o) = &state.active_order else {
                    eprintln!("Chưa chọn đơn — gõ 'use <id_or_title>' trước.");
                    continue;
                };
                vec!["cli".into(), "ai".into(), "init".into(), o.clone()]
            }
            "ai" if tokens.len() >= 2
                && matches!(
                    tokens[1].as_str(),
                    "init" | "intake" | "read" | "rules" | "unfold" | "draw" | "dossier" | "pack"
                )
                && tokens.len() == 2 =>
            {
                let Some(o) = &state.active_order else {
                    eprintln!("Chưa chọn đơn — gõ 'use <id_or_title>' trước hoặc truyền trực tiếp.");
                    continue;
                };
                vec!["cli".into(), "ai".into(), tokens[1].clone(), o.clone()]
            }
            "set" if tokens.len() >= 2 => {
                let Some(o) = &state.active_order else {
                    eprintln!("Chưa chọn đơn — gõ 'use <id_or_title>' trước.");
                    continue;
                };
                let expr = tokens[1..].join(" ");
                vec!["cli".into(), "orders".into(), "edit".into(), o.clone(), "--set".into(), expr]
            }
            "refresh" => vec!["cli".into(), "orders".into(), "list".into(), "--refresh".into(), "--limit".into(), "20".into()],
            "orders" if tokens.len() == 1 || (!tokens[1].starts_with('-') && !matches!(tokens[1].as_str(), "list" | "get" | "edit" | "pin")) => {
                let mut v = vec!["cli".into(), "orders".into(), "list".into()];
                if tokens.len() >= 2 && !tokens[1].starts_with('-') {
                    v.push("--search".into());
                    v.push(tokens[1..].join(" "));
                } else {
                    v.extend(tokens[1..].iter().cloned());
                }
                v
            }
            _ => {
                let mut v = vec!["cli".into()];
                v.extend(tokens);
                v
            }
        };

        let mut args = mapped;
        if state.json_mode && !args.iter().any(|a| a == "--json") {
            args.push("--json".into());
        }
        match CliRoot::try_parse_from(&args) {
            Ok(parsed) => {
                let use_json = parsed.json || state.json_mode;
                crate::cli::dat_kenh(parsed.kenh.clone());
                if let Some(cmd) = parsed.command {
                    match chay_lenh(cmd).await {
                        Ok((data, human)) => {
                            if use_json {
                                println!("{}", ket_qua_json(true, data, None));
                            } else {
                                println!("{human}");
                            }
                        }
                        Err(err) => {
                            if use_json {
                                println!("{}", ket_qua_json(false, serde_json::Value::Null, Some(&err)));
                            } else {
                                eprintln!("Lỗi: {err}");
                            }
                        }
                    }
                }
            }
            Err(e) => {
                if state.json_mode {
                    println!("{}", ket_qua_json(false, serde_json::Value::Null, Some(&e.to_string())));
                } else {
                    eprintln!("{e}");
                }
            }
        }
    }
    0
}

fn atty_check() -> bool {
    #[cfg(windows)]
    unsafe {
        extern "system" {
            fn GetStdHandle(n_std_handle: u32) -> isize;
            fn GetConsoleMode(h_console_handle: isize, lp_mode: *mut u32) -> i32;
        }
        let h = GetStdHandle((-10i32) as u32);
        let mut mode: u32 = 0;
        GetConsoleMode(h, &mut mode) != 0
    }
    #[cfg(not(windows))]
    {
        true
    }
}
