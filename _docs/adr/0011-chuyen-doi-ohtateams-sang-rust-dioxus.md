# Chuyển đổi OhtaTeams sang Rust + Dioxus Desktop (WebView2), lộ trình 3 pha song song

Từ [ADR 0009](0009-ung-dung-ohtateams-rieng.md) và [ADR 0010](0010-phong-lam-viec-ai-ohtateams.md), `OhtaTeams.exe` (WPF `.NET 4.8`, ~13.750 dòng C#) đang gánh toàn bộ màn hình duyệt đơn Teams, sửa đơn, tệp đính kèm, hội thoại Teams, 3 phòng AI xử lý bản vẽ và CLI chạy ẩn cho tab Photo-to-DXF trên CAD. Bản Rust triển khai mới tại `_apps/OhtaTeams_Rust` theo thiết kế [_docs/specs/2026-11-28-chuyen-doi-ohtateams-sang-rust.md](../specs/2026-11-28-chuyen-doi-ohtateams-sang-rust.md).

- **Chọn Rust (`stable-x86_64-pc-windows-msvc`) + Dioxus Desktop (WebView2).** Thuần một ngôn ngữ Rust (RSX + CSS chạy trên WebView2 có sẵn của Windows, không cần pipeline TypeScript/Node), render tự nhiên danh sách đơn lớn ảo hoá, kéo thả cột, chat HTML kèm ảnh/tệp và bộ gõ IME Việt/Nhật. Giữ nguyên bảng màu sáng sạch `#3F46B5` và bộ icon vector nét phác tay Koboyo.
- **Phát triển song song theo 3 pha, dùng chung 100% dữ liệu với bản C# và CAD:**
  - Pha 1: Đăng nhập OAuth2 Device Code + DPAPI, Microsoft Graph + SharePoint REST, bảng đơn, chi tiết/sửa đơn (`If-Match: eTag`), đính kèm tệp, hội thoại Teams, tự cập nhật nền và ghi `dang_lam.json`.
  - Pha 2: Port lõi tính tấm (`TraV`, `FnameCore`, `PhongKiemTra`, `TrienKhai`, `BangGia`), gộp `<Title>-番号.PDF` thuần Rust bằng `lopdf` (bỏ `PdfSharp.dll`), tích hợp 3 Phòng AI và Thử nhanh.
  - Pha 3: Đủ toàn bộ cờ CLI (`--thu-nhanh-*`, `--ve-lai`, `--xuat-don`, `--gui-chuoi-don`) + `CadAn`, thay thế hẳn `_apps/OhtaTeams/bin/OhtaTeams.exe` trong `build_ohta.ps1` và `release_ohta.ps1`.
    - **Đã chuyển (29/11/2026):** `OhtaTeams_Rust.exe` là ứng dụng OHTA chính.
    - `build_ohta.ps1` gọi `build_rust.ps1` thay cho build C#. Máy không có Rust thì bỏ qua; `-RequireBoth` (phát hành) thì dừng.
    - `release_ohta.ps1` đóng gói `OhtaTeams_Rust.exe` + `cli-anything-ohta-teams.exe`. Không đóng gói `ohta-cad-mcp.exe` và app CadCraft, chỉ cho máy dev / agent.
    - Tab Photo-to-DXF (`05_AI`, `DuongDan.Exe`) và nút mở ứng dụng trên tab Teams (`06_Teams`) ưu tiên exe Rust; máy chưa có thì lùi về `OhtaTeams.exe` C#.
    - `_apps/OhtaTeams` chỉ còn mã nguồn cũ và `ve_dxf` / `data` dùng chung (Rust vẫn đọc ở đó).
- **Giữ nguyên hợp đồng nhị phân & tệp dùng chung:** `06_Teams\data\teams.json`, `%LOCALAPPDATA%\OHTA_TOOL\teams\token.bin` (mã hoá DPAPI `CryptProtectData` CurrentUser không entropy), Registry `HKCU\Software\OFT_Lisp\OhtaTool\Teams`, cache `tam\<listId>`, `%LOCALAPPDATA%\OHTA_TOOL\teams\dang_lam.json`, và giao thức CLI stdout `@` / `#TM` / `#KQ` / `#LOI`. Hai bản C# và Rust chạy luân phiên không phải đăng nhập lại.
- **Ranh giới Rust – Python ở khu AI:** gộp PDF, đọc DXF dạng chữ, tính trải phẳng/TraV và luật QC viết bằng Rust thuần có unit test; **giữ nguyên hệ thống script Python `ve_dxf/*.py` và `<bango>.py`** để AI tiếp tục sinh và tinh chỉnh mã vẽ riêng từng tấm.
- **Thân thiện với OneDrive:** toàn bộ mã nguồn Cargo workspace và file thành phẩm `_apps/OhtaTeams_Rust/bin/OhtaTeams_Rust.exe` nằm trực tiếp trong thư mục OneDrive `OHTA_TOOL` để đồng bộ sang các máy khác. Riêng thư mục tạm biên dịch `target/` (3–6 GB) đẩy sang `%LOCALAPPDATA%\OHTA_TOOL\rust-target` qua `CARGO_TARGET_DIR`; script `build_rust.ps1` tự chép `.exe` về OneDrive sau khi build xong.

## Considered Options

- **Tauri v2 (Rust backend + TypeScript/React frontend):** hệ sinh thái web phong phú, nhưng phải duy trì song song hai hệ công cụ Rust và Node/npm/TypeScript. Người dùng ưu tiên dùng thuần Rust với Dioxus Desktop.
- **Rust GUI thuần (`iced` / `egui`):** ra 1 file `.exe` nhỏ gọn không cần WebView2, nhưng triển khai bảng nhiều cột kéo thả, render tin nhắn chat HTML kèm ảnh và hỗ trợ IME tiếng Việt/Nhật tốn nhiều công sức hơn.
- **Tách ngay thành 2 ứng dụng riêng (`OhtaTeams` và `OhtaAi`):** giảm kích thước từng app, nhưng cắt rời luồng người dùng đang quen mở Phòng AI ngay từ dòng đơn và chuột phải trên bảng đơn.
- **Viết lại cả thư viện mẫu vẽ `ve_dxf/*.py` sang Rust:** bỏ hẳn phụ thuộc Python, nhưng làm mất ưu thế lớn nhất hiện tại là AI dễ đọc/sửa/sinh script Python `<bango>.py` ngắn gọn cho từng tấm.

## Cập nhật 02/12/2026

Đã xoá mã nguồn ứng dụng C# (`_apps/OhtaTeams`, trừ `ve_dxf` và `data` bản Rust đang dùng) và các chỗ gọi dự phòng `OhtaTeams.exe`. Tab Teams trên CAD (`06_Teams`) giữ nguyên.
