# HARNESS — `cli-anything-ohta-teams` (Chuẩn `HKUDS/CLI-Anything`)

Tài liệu SOP theo kiến trúc 7 giai đoạn của `HKUDS/CLI-Anything` biến ứng dụng desktop `OhtaTeams` thành hệ thống **Agent-Native Dual-Mode (GUI + CLI + Stateful REPL)**.

## 1. Kiến trúc chung một lõi

```text
                ┌──────────────────────────────────────┐
                │   ohta-teams-core + ohta-teams-ai    │
                │ Graph · DPAPI · TraV · QC · Unfold   │
                │ Claude/AGY/Ling · DXF · Quick Lab    │
                └──────────┬───────────────┬───────────┘
                           │               │
          ┌────────────────▼───┐       ┌───▼────────────────────────┐
          │ OhtaTeams_Rust.exe │       │ cli-anything-ohta-teams.exe │
          │ Dioxus 0.6 Desktop │       │  --json one-shot + REPL     │
          └────────────────────┘       └─────────────────────────────┘
```

- **Không sao chép logic**: mọi xử lý Microsoft Lists, DPAPI (`token.bin`, `csv_bang_gia.bin`), `TraV`, `QC Rules`, `Unfold`, gọi `Claude`/`CLI`/`Ling`, `ve_dxf` và `Quick Lab` đều dùng chung giữa `OhtaTeams_Rust.exe` và `cli-anything-ohta-teams.exe`.
- **Tương thích song song với bản C# & CAD**: dùng chung `06_Teams\data\teams.json`, `%LOCALAPPDATA%\OHTA_TOOL\teams\token.bin`, Registry `HKCU\Software\OFT_Lisp\OhtaTool\Teams`, cache `tam\<listId>\`, `dang_lam.json`, `01_Fname\data\` và `05_AI\data\`.

## 2. Chế độ thực thi kép (`Dual-Mode`)

1. **One-Shot (`--json`)**: truyền subcommand trực tiếp để AI Agent gọi từ shell và parse đúng JSON `{"ok": true, "data": ...}` hoặc `{"ok": false, "error": "..."}`.
2. **Stateful REPL**: chạy `cli-anything-ohta-teams.exe` không tham số để giữ ngữ cảnh đơn đang chọn (`use <id_or_title>`), bật `json on`, tra `show` / `files` / `chat`, thao tác `ai-init` / `ai read` / `ai unfold` / `ai draw`, gán trường nhanh bằng `set <Cot>=<GiaTri>` hoặc ghim `pin`.

## 3. Nhóm lệnh chuẩn

| Nhóm | Lệnh chính | Mục đích |
|---|---|---|
| Hệ thống | `status` | Xem cấu hình, trạng thái đăng nhập, tab đang chọn, `dang_lam.json` |
| Xác thực | `auth whoami \| login-start \| login-poll \| logout` | Đăng nhập OAuth2 Device Code & đọc tài khoản hiện tại |
| Điều hướng | `nav groups \| channels \| tabs \| select-tab [--add]` | Duyệt Nhóm → Kênh → Tab Microsoft Lists và lưu Registry; `--add` thêm danh sách (đơn ở kênh khác, báo giá) thay vì thay ô 1 |
| Đơn hàng | `orders list \| get \| edit \| pin` | Lọc/tìm đơn, xem chi tiết, sửa có `If-Match` / `--dry-run`, ghim 📌 |
| Tệp | `files list \| download \| upload` | Xem, tải xuống và đính kèm tệp trực tiếp lên dòng Lists |
| Hội thoại | `chat read \| download \| reply \| create \| forward` | Đọc, tải tin được chỉ định về `ai\goc`, trả lời / tạo chuỗi mới kèm `@tag`, ảnh, tệp & chuyển tiếp |
| Phòng AI | `ai status \| config-set \| init \| intake \| read \| rules \| unfold \| draw \| refine \| undo \| dossier \| pack` | Tiếp nhận, đọc bản vẽ, kiểm QC, triển khai TraV, vẽ DXF, tinh chỉnh & đóng gói |
| Thử nhanh | `lab list \| new \| read \| draw \| refine \| undo` | Thử nhanh 1 bản vẽ rời trong `05_AI/thu_nhanh/` |
| Thư viện mẫu | `templates list \| check-python \| install-ezdxf \| test` | Kiểm tra Python/ezdxf, duyệt và vẽ thử mẫu biên dạng `ve_dxf` |

Các lệnh `orders` / `files` / `chat` tìm mã đơn trên **mọi danh sách đã chọn** (ADR 0016). Mã có ở nhiều danh sách đơn: lấy dòng sửa gần nhất và in cảnh báo ra stderr; dùng `--kenh <chuỗi trong tên kênh/tab>` để chỉ rõ. Mã có ở cả đơn và báo giá: báo lỗi. `orders list` gộp mọi danh sách, mỗi dòng có `kenh` và `bao_gia`.
