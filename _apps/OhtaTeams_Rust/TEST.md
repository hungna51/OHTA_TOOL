# TEST — Danh mục Kiểm thử `OhtaTeams_Rust` & `cli-anything-ohta-teams`

## 1. Unit Tests Rust (`cargo test --workspace`)

| Crate | Bộ kiểm thử | Nội dung kiểm chứng |
|---|---|---|
| `ohta-teams-core` | `dpapi::tests` | Mã hoá & giải mã khứ hồi `CryptProtectData` / `CryptUnprotectData` (kèm entropy) |
| `ohta-teams-core` | `config::tests` | Đọc/ghi `teams.json` cắt khoảng trắng thừa, tìm ngược thư mục `06_Teams` |
| `ohta-teams-core` | `parse_graph::tests` | Chuẩn hoá bỏ dấu `bo_dau`, bóc URL tab, kiểm tra `thieu_quyen` & `doc_loi_graph` |
| `ohta-teams-core` | `table_rules::tests` | Phân nhóm KPI nhanh `nhom_nhanh`, lọc nhanh, kéo thả đổi thứ tự cột |
| `ohta-teams-core` | `edit_order::tests` | Payload JSON `PATCH /fields` kèm `<Cot>LookupId` và lựa chọn `choice` |
| `ohta-teams-core` | `chat::tests` | Khử trùng tên tệp, tạo URL SharePoint REST, dựng `body_tin_kem_tep` đủ `@tag` + ảnh + tệp |
| `ohta-teams-core` | `dang_lam::tests` & `moc_don::tests` | Đọc `dang_lam.json` đúng chuẩn C#, tính & cập nhật mốc đơn |
| `ohta-teams-core` / `-app` | `gui_don::tests`, `tai_chat::tests` | Người tag theo 担当者 + GURO, đếm tấm hai loại CSV, cột gửi hoàn thành, chốt chặn tệp trước khi gửi, tải tin không ghi đè |
| `ohta-teams-ai` | 17 bài test thuần Rust | `fname_store`, `trav` (trên dữ liệu thật `01_Fname/data`), `intake`, `pdf_merge` (lopdf), `dxf_text`, `corner_cutout`, `plate_spec`, `qc_rules`, `unfold`, `lessons`, `qa_update`, `ai_refine`, `dossier`, `order_reply` (zip), `llm_client` (SSE & Ling), `pipeline`, `queue` |

## 2. Kiểm thử E2E bằng `cli-anything-ohta-teams.exe`

```powershell
# 1. Trợ giúp CLI-Anything
_apps\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe --help

# 2. Kiểm tra trạng thái môi trường Teams & AI dạng JSON
_apps\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe status --json
_apps\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe ai status --json

# 3. Liệt kê & vẽ thử mẫu thư viện ve_dxf
_apps\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe templates list --json
_apps\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe templates test 4canh --x 300 --y 200 --json

# 4. Liệt kê danh sách Thử nhanh & kiểm thử chế độ REPL
_apps\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe lab list --json
"status`nexit" | _apps\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe
```
