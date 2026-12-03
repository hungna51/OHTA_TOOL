# OhtaTeams_Rust — Phiên bản Rust + Dioxus Desktop & Harness `HKUDS/CLI-Anything`

Kiến trúc & lộ trình:
- [ADR 0011](../../_docs/adr/0011-chuyen-doi-ohtateams-sang-rust-dioxus.md)
- [Thiết kế & Lộ trình 3 Pha](../../_docs/specs/2026-11-28-chuyen-doi-ohtateams-sang-rust.md)
- [HARNESS.md](HARNESS.md) · [TEST.md](TEST.md)

## Hai công cụ thành phẩm nằm ngay trong OneDrive (`bin/`)

1. **`bin/OhtaTeams_Rust.exe`** — Ứng dụng giao diện **Dioxus 0.6 Desktop (WebView2)** (Pha 1 + Pha 2: Microsoft Teams Lists + Chat + Tệp, Tự cập nhật nền + `dang_lam.json`, Phòng AI 3 phòng Tiếp nhận / Đọc & QC / Triển khai & DXF, Thử nhanh bản vẽ, Thư viện mẫu `ve_dxf` & Cài đặt AI).
2. **`bin/cli-anything-ohta-teams.exe`** — Công cụ dòng lệnh & REPL chuẩn **[HKUDS/CLI-Anything](https://github.com/HKUDS/CLI-Anything)** (`--json`, dùng chung lõi `ohta-teams-core` + `ohta-teams-ai` với GUI, kèm skill [cli-anything-ohta-teams](../../.claude/skills/cli-anything-ohta-teams/SKILL.md)).

## Cấu trúc thư mục & Đồng bộ OneDrive

- Toàn bộ mã nguồn Rust (`Cargo.toml`, `crates/**`), tài liệu, script `build_rust.ps1` và **2 file `.exe` thành phẩm trong `bin/`** nằm trực tiếp trong **OneDrive (`OHTA_TOOL\_apps\OhtaTeams_Rust\`)**.
- Thư mục tạm lúc biên dịch (`target/`, 3–6 GB) được `build_rust.ps1` tự đẩy ra `%LOCALAPPDATA%\OHTA_TOOL\rust-target` để không làm nghẽn OneDrive; build xong script tự chép cả 2 file `.exe` về lại `bin\` trong OneDrive.

## Cài bộ công cụ & Biên dịch

```powershell
# Lần đầu trên máy mới (cần ~10-15 GB trống trên C: cho VS C++ Build Tools + Rust)
powershell -ExecutionPolicy Bypass -File _apps\OhtaTeams_Rust\build_rust.ps1 -InstallToolchain

# Các lần build tiếp theo
powershell -ExecutionPolicy Bypass -File _apps\OhtaTeams_Rust\build_rust.ps1
```

## Chạy nhanh CLI-Anything

```powershell
_apps\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe status --json
_apps\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe ai status --json
_apps\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe templates list --json
```
