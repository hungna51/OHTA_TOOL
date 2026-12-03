# Thiết kế & Lộ trình Chuyển đổi OhtaTeams sang Rust + Dioxus Desktop

Tài liệu đặc tả cho [ADR 0011](../adr/0011-chuyen-doi-ohtateams-sang-rust-dioxus.md): chuyển toàn bộ ứng dụng `OhtaTeams.exe` (`_apps/OhtaTeams`, ~13.750 dòng C# / WPF `.NET 4.8`) sang **Rust (`stable-x86_64-pc-windows-msvc`) + Dioxus 0.6 Desktop (WebView2)** tại `_apps/OhtaTeams_Rust`.

---

## 1. Yêu cầu môi trường biên dịch

- **Hệ điều hành**: Windows 10/11 x64 có sẵn Microsoft Edge WebView2 Runtime (đã kiểm tra máy phát triển có WebView2 `158.0.4370.33`).
- **Bộ công cụ bắt buộc trên máy biên dịch**:
  1. **Visual Studio 2022 Build Tools** (`Microsoft.VisualStudio.Workload.VCTools`, gồm `cl.exe`, `link.exe`, Windows SDK).
  2. **Rustup toolchain**: `stable-x86_64-pc-windows-msvc` + `rustfmt`, `clippy`, `rust-analyzer`.
  3. **Dioxus CLI**: `dioxus-cli` (`dx.exe`).
- **Dung lượng trống tối thiểu trên ổ `C:`**: **~12–15 GB** (VS Build Tools ~3–6 GB, Rust toolchain ~1,2 GB, bộ nhớ đệm build `%LOCALAPPDATA%\OHTA_TOOL\rust-target` ~3–6 GB). Máy người dùng cuối chỉ chạy `.exe` trong OneDrive không cần cài bất kỳ thứ gì trong bộ công cụ này.

---

## 2. Kiến trúc Cargo Workspace (`_apps/OhtaTeams_Rust`)

```text
_apps/OhtaTeams_Rust/
├── Cargo.toml                  # Workspace 3 crates
├── build_rust.ps1              # Script cài đặt/kiểm tra toolchain, cargo test, build & copy .exe về bin/
├── README.md
├── bin/
│   └── OhtaTeams_Rust.exe      # Thành phẩm cuối nằm trong OneDrive để đồng bộ giữa các máy
└── crates/
    ├── ohta-teams-core/        # Lõi Teams, Auth/DPAPI, Registry, Graph/SharePoint, dang_lam.json
    ├── ohta-teams-ai/          # Lõi tấm kim loại, TraV, QC, PDF lopdf, gọi LLM & Python ve_dxf, CadAn
    └── ohta-teams-app/         # Giao diện Dioxus Desktop + bộ định tuyến CLI (ThuNhanhCli)
```

### Các crate phụ thuộc chính (không phụ thuộc Node/TS hay DLL .NET)

| Mục đích | Crate Rust đề xuất | Thay thế cho bên C# |
|---|---|---|
| Giao diện Desktop (HTML/CSS trên WebView2) | `dioxus = { version = "0.6", features = ["desktop"] }` | WPF (`System.Windows.*`) |
| Bất đồng bộ & hàng chờ | `tokio` (`rt-multi-thread`, `macros`, `sync`, `process`, `fs`) | `System.Threading.Tasks` |
| HTTP / Graph / SharePoint / Claude SSE | `reqwest` (`json`, `gzip`, `stream`, `rustls-tls`) | `System.Net.Http.HttpClient` |
| JSON & cấu hình | `serde`, `serde_json` | `JsonLite` |
| Mã hoá DPAPI `token.bin` tương thích .NET | FFI trực tiếp `Crypt32.dll` (`CryptProtectData` / `CryptUnprotectData`) | `ProtectedData` |
| Registry cấu hình máy | `winreg` | `Microsoft.Win32.Registry` |
| Gộp `<Title>-番号.PDF` thuần Rust | `lopdf` | `PDFsharp 6.2.4` |
| Băm tệp tránh đọc AI trùng | `sha2` | `System.Security.Cryptography.SHA256` |
| Ngày giờ / múi giờ / Regex / mở file | `chrono`, `regex`, `urlencoding` | `DateTime`, `Regex`, `Process.Start` |

---

## 3. Bảng ánh xạ 1:1 C# → Rust (~13.750 dòng)

### 3.1. Crate `ohta-teams-core` (Thay `Services/GraphTeams.cs` + `06_Teams/Core/*.cs`)

| File C# nguồn | Module Rust đích | Chức năng cốt lõi |
|---|---|---|
| `Program.TimThuMucTeams` + `CaiDatTeams` (`teams.json`) | `src/config.rs` | Đi ngược cây thư mục tìm `06_Teams`, đọc/ghi `06_Teams\data\teams.json`, Registry `HKCU\Software\OFT_Lisp\OhtaTool\Teams` |
| `GraphTeams` DPAPI (`token.bin`) | `src/dpapi.rs` | `CryptProtectData` / `CryptUnprotectData` (`CurrentUser`, không entropy), tương thích 100% với `.NET ProtectedData` |
| `DonTeams.cs` | `src/models.rs`, `src/parse_graph.rs` | Mô hình `DonTeams`, `CotList`, `TabTeams`, bóc tách URL tab `fileBrowser=`, ánh xạ cột Lists & giá trị thô |
| `BangDon.cs` | `src/table_rules.rs` | Tô màu dòng/nhãn trạng thái, nhóm hạn, tìm không dấu, KPI chips, kéo đổi chỗ cột, `dau_van_tay_danh_sach` |
| `SuaDon.cs` | `src/edit_order.rs` | Kiểm tra hợp lệ theo loại cột, dựng JSON `PATCH /fields` kèm `If-Match: eTag`, gộp danh bạ nhân viên |
| `TraoDoi.cs` | `src/chat.rs` | Đọc `teamsConversationMetadata_*`, Adaptive Card, `@mention`, `hostedContents`, đính kèm SharePoint REST, `dau_van_tay_tep`, `dau_van_tay_chuoi` |
| `ChuyenTiep.cs` | `src/forward.rs` | Lọc & chống trùng chuyển tiếp tin `OHTA-受注` → `OHTA-日本`, tag người triển khai + check |
| `DangLam.cs` | `src/dang_lam.rs` | Đọc/ghi nguyên tử `dang_lam.json` (`tam` → thay file), logic khớp bản vẽ ↔ đơn (`KhopBanVe`) |
| `GraphTeams.cs` | `src/graph_client.rs` | OAuth2 Device Code + xin token theo từng nhóm scope, tải list `$top=5000` gzip, đọc cache `tam\<listId>` |

### 3.2. Crate `ohta-teams-ai` (Thay `AiDon.cs`, `HangAi.cs`, `CadAn.cs`, `Phong*.cs`, `TraVCore`, `BangGia`)

| File C# nguồn | Module Rust đích | Chức năng cốt lõi |
|---|---|---|
| `PhongTiepNhan.cs` | `src/intake.rs` | Xếp loại tệp, đoán loại đơn (`mới / cần liên lạc / repeat`), đoán công ty đặc biệt, thứ tự gộp `番号.PDF` |
| `AiDon.GopPdf` (`PDFsharp`) | `src/pdf_merge.rs` | Gộp PDF đơn hàng + bản vẽ bằng `lopdf` thuần Rust (không cần DLL phụ thuộc ngoài) |
| `ChiTietTam.cs`, `PhongTo.cs`, `DocDxf.cs` | `src/plate_spec.rs`, `src/zoom_crop.rs`, `src/dxf_text.rs` | Mô hình tấm, lỗ, bẻ, cắt ảnh phóng to gọi Python `--cat-anh`, đọc DXF ASCII tóm tắt |
| `PhongKiemTra.cs`, `CapNhat.cs`, `BaiHoc.cs`, `GocKhoet.cs`, `TinhChinh.cs`, `HoSo.cs` | `src/qc_rules.rs`, `src/qa_update.rs`, `src/lessons.rs`, `src/corner_cutout.rs`, `src/ai_refine.rs`, `src/dossier.rs` | Luật QC tấm kim loại, bản nháp JP/VI, cập nhật theo trả lời, bài học chung, góc vát/khoét, tinh chỉnh code Python `<bango>.py`, sinh hồ sơ `.md` |
| `TrienKhai.cs` + `TraVCore.cs` + `TraVThuCore.cs` + `TamCore.cs` + `FnameCore.cs` | `src/unfold.rs`, `src/trav.rs` | Trải phẳng 90° / góc bất kỳ (`δ = T - 2x`), V-die theo `Lmin`, chuẩn hoá vật liệu M/Z/T khớp 100% tab Fname CAD |
| `BangGia.cs` + `CongTyTim.cs` + `CongTyGia.cs` | `src/pricing.rs` | Đọc bản sao bảng giá từ `07_CSV`, tính đơn giá dự phòng |
| `AiCli.cs` + `AiDon.cs` (HTTP/CLI) | `src/llm_client.rs`, `src/pipeline.rs` | Claude API streaming SSE (prompt caching QC), Claude CLI (`claude -p`), Antigravity CLI (`agy -p`), Ling (`tbox`) |
| `HangAi.cs` | `src/queue.rs` | Hàng đợi bất đồng bộ cho 3 phòng song song (mỗi phòng 1 việc một lúc) |
| `CadAn.cs` | `src/headless_cad.rs` | Khởi chạy ZWCAD 2026 / AutoCAD 2027 ẩn chạy `/b` xuất CSV có giá + `-A.dxf` + PDF qua `OHTA_XUAT_DON_TEP` |

### 3.3. Crate `ohta-teams-app` (Thay `Program.cs`, `ThuNhanhCli.cs`, `Views/*.cs`)

| File C# nguồn | Module Rust đích | Chức năng cốt lõi |
|---|---|---|
| `Program.cs`, `ThuNhanhCli.cs` | `src/main.rs`, `src/cli.rs` | Định tuyến CLI `--thu-nhanh-*`, `--ve-lai`, `--xuat-don`, `--gui-chuoi-don`, `--check`; khởi tạo Dioxus Desktop |
| `KieuTeams.cs` | `src/theme.rs`, `src/icons.rs` | Palette màu `#3F46B5` / `#F4F6F9`, toàn bộ path SVG Koboyo nét phác tay `24×24` |
| `TeamsTabControl.cs` | `src/views/shell.rs`, `order_list.rs`, `order_detail.rs`, `chat_pane.rs` | Header, thanh trạng thái đáy, bảng đơn ảo hoá + sticky header + KPI chips + kéo cột, chi tiết 2 cột + chat + tự cập nhật nền |
| `TeamsCaiDatWindow.cs`, `AiPhongControl.cs`, `PhongAiWindow.cs`, `ThuNhanhWindow.cs`, `ThuVienMauWindow.cs` | `src/views/settings_modal.rs`, `ai_room.rs`, `ai_overview.rs`, `quick_lab.rs`, `template_gallery.rs` | Toàn bộ màn hình phụ dạng modal/drawer hoặc cửa sổ Dioxus |

---

## 4. Hợp đồng tương thích bắt buộc với CAD & Bản C#

Mọi cấu trúc dữ liệu chia sẻ giữa `OhtaTeams_Rust`, `OhtaTeams.exe` (C#) và các DLL CAD (`TEAMSTOOL.dll`, `AITOOL.dll`, `CSVTOOL.dll`) giữ nguyên tuyệt đối:

1. **Tệp cấu hình & phiên đăng nhập**:
   - `06_Teams\data\teams.json`: JSON `{"tenantId": "...", "clientId": "..."}`.
   - `%LOCALAPPDATA%\OHTA_TOOL\teams\token.bin`: mảng byte đầu ra của Win32 DPAPI `CryptProtectData` (`dwFlags = 0`, `pOptionalEntropy = NULL`, scope `CurrentUser`) bọc chuỗi UTF-8 Refresh Token. Hai bản C# và Rust đọc/ghi trực tiếp cùng file này.
   - Registry `HKCU\Software\OFT_Lisp\OhtaTool\Teams`: giữ nguyên tên khoá (`tab_chon`, `thu_muc_goc`, `don_chon`, `nv_an`, `cot_hien_<listId>`, `tu_lam_moi`, `chu_ky_lam_moi`, `ct_bat`, `ct_moc`, `ct_kq`, `an_o_trong`).
2. **Giao tiếp sang tab CAD (`DangLamControl` trong `TEAMSTOOL.dll`)**:
   - `%LOCALAPPDATA%\OHTA_TOOL\teams\dang_lam.json`: trường `luc` (`yyyy-MM-ddTHH:mm:ss`), `thu_muc_goc`, `don_chon`, `don[]` (`id`, `title`, `han` `yyyy-MM-dd`, `trang_thai`, `status_jp`, `trien_khai`, `check`, `da_xong`, `url`, `cot: [[tên, giá_trị]]`). Ghi qua `.tmp` rồi thay file để `FileSystemWatcher` bên CAD không đọc phải file ghi dở.
3. **Giao tiếp từ tab Photo-to-DXF (`05_AI`) & Xuất đơn (`07_CSV`)**:
   - Giữ nguyên mọi cờ CLI (`--thu-nhanh`, `--thu-nhanh-moi`, `--thu-nhanh-doc-lai`, `--thu-nhanh-ve`, `--thu-nhanh-dung-lai`, `--thu-nhanh-viet-mau`, `--thu-nhanh-tinh-chinh`, `--thu-nhanh-hoan-tac`, `--thu-nhanh-ds`, `--ve-lai`, `--xuat-don`, `--gui-chuoi-don`) và định dạng dòng stdout UTF-8 (`@ `, `#TM `, `#KQ `, `#LOI `).
4. **Ranh giới Rust – Python**:
   - Rust gọi thẳng `python` tới `_apps/OhtaTeams/ve_dxf/*.py` (vẽ, `--cat-anh`, `--so-do`, `gom_s.py`, `<bango>.py` trong `ai/ho_so/<đơn>-n/`). Không thay đổi cấu trúc thư mục đơn hoặc API của `ve.py`.

---

## 5. Lộ trình 3 Pha & Tiêu chí nghiệm thu

| Pha | Phạm vi triển khai | Tiêu chí hoàn thành |
|---|---|---|
| **Pha 0 (Đã khởi tạo)** | Cài Rust MSVC + Dioxus CLI; ADR 0011 + Spec; khung workspace `_apps/OhtaTeams_Rust` đọc được `teams.json`, `token.bin` (DPAPI), `dang_lam.json`; script `build_rust.ps1` xuất `.exe` về OneDrive | `cargo test --workspace` PASS, mở được cửa sổ Dioxus Preview kiểm tra môi trường thật |
| **Pha 1 — Duyệt & Chat Teams** | Port toàn bộ `ohta-teams-core` + giao diện Duyệt đơn, Sửa ô/nhiều ô, Tệp đính kèm, Hội thoại Teams (`@tag`, ảnh, tệp), Chuyển tiếp chat, Cài đặt, Tự cập nhật nền (`30s` + Focus cửa sổ), ghi `dang_lam.json` | Chạy thay thế được màn duyệt đơn hàng ngày của C#, CAD đọc `dang_lam.json` đồng bộ tức thì |
| **Pha 2 — Lõi Tấm & Phòng AI** | Port `TraV`, `FnameCore`, `PhongKiemTra`, `TrienKhai`, `BangGia`, `lopdf` gộp `番号.PDF`, `AiCli`, `HangAi` + giao diện 3 Phòng AI, `Thử nhanh`, `Thư viện mẫu` | 100% test logic `ohta-teams-ai` khớp kết quả đối chiếu với 343+ test của `TeamsTool.Tests` C#; sinh `<bango>.py` & DXF chuẩn |
| **Pha 3 — Hợp nhất & Thay thế** (28/11: đã port `ThuNhanhCli` → `ohta-teams-app/src/cs_cli.rs`, `CadAn` → `ohta-teams-ai/src/headless_cad.rs`, lớp `AiDon` → `ai_don.rs` + `ai_don_ai.rs`, `TinChuoiDon`, `TinhChinh`; `--ve-lai` khớp 100% bản C# trên 4 đơn thật / 386 tệp; chưa đổi đầu ra release) | Port `ThuNhanhCli` + `CadAn`; đổi đầu ra release thành `_apps/OhtaTeams/bin/OhtaTeams.exe`; cập nhật `build_ohta.ps1` & `release_ohta.ps1`; lưu trữ bỏ dự án WPF cũ | Tab `05_AI` trên CAD + xuất đơn ẩn hoạt động trơn tru qua exe Rust; gói zip phát hành nhẹ hơn và không cần `.NET 4.8` cho app Teams |

---

## 6. Cơ chế Build thân thiện với OneDrive (`build_rust.ps1`)

Thư mục `target/` của Cargo chứa hàng nghìn tệp `.rlib`/`.rmeta`/`.obj` (nặng 3–6 GB) rất dễ bị OneDrive khoá file khi đồng bộ nền. Do đó:
- Toàn bộ mã nguồn (`Cargo.toml`, `crates/**`) và **thành phẩm `_apps/OhtaTeams_Rust/bin/OhtaTeams_Rust.exe`** nằm ngay trong thư mục OneDrive để chia sẻ giữa các máy.
- Biến môi trường `$env:CARGO_TARGET_DIR` trong `build_rust.ps1` trỏ ra `%LOCALAPPDATA%\OHTA_TOOL\rust-target` (ngoài OneDrive).
- Cuối mỗi lượt `cargo build --release`, script tự động chép `OhtaTeams_Rust.exe` từ `%LOCALAPPDATA%\OHTA_TOOL\rust-target\release\` vào `_apps\OhtaTeams_Rust\bin\OhtaTeams_Rust.exe` trong OneDrive.
