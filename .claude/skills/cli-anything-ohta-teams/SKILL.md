---
name: cli-anything-ohta-teams
description: >
  Giao tiếp với Microsoft Lists, tệp đính kèm, hội thoại Microsoft Teams và Phòng AI triển khai kim loại tấm của OHTA
  bằng công cụ dòng lệnh chuẩn HKUDS/CLI-Anything (`cli-anything-ohta-teams.exe --json`). Dùng khi AI cần tra cứu đơn,
  sửa trạng thái/hạn/người, tải hoặc đính kèm tệp lên đơn, đọc/gửi tin nhắn Teams, hoặc chạy Phòng AI / Thử nhanh / Mẫu vẽ DXF.
---

> Đường dẫn `OHTA_TOOL\…` tính từ thư mục chứa `.claude\skills` gốc. Skill cài bằng liên kết thì lấy nó từ `(Get-Item ~\.claude\skills\ohta-lamdon).Target` (PowerShell), bỏ phần `\.claude\skills\ohta-lamdon`.

# `cli-anything-ohta-teams` — Sổ tay cho AI Agent

File thực thi nằm trong OneDrive tại:
`OHTA_TOOL\_apps\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe`

Dùng chung phiên đăng nhập (`%LOCALAPPDATA%\OHTA_TOOL\teams\token.bin`), `teams.json`, `dang_lam.json`, bảng tra `01_Fname\data\` và thư viện vẽ `ve_dxf` với `OhtaTeams_Rust.exe`.

## Quy tắc gọi lệnh

1. **Luôn truyền `--json`** khi gọi tự động từ agent để nhận đúng 1 JSON `{"ok": true, "data": ...}` hoặc `{"ok": false, "error": "..."}`.
2. **Thử trước bằng `--dry-run`** trước khi chạy `orders edit` lên đơn thật nếu cần xác nhận payload.
3. **Không tự ghi `dang_lam.json` bằng tay** — `orders list --refresh`, `orders edit` và `orders pin` tự cập nhật nguyên tử sang CAD.

## Lệnh Teams & Đơn hàng

```powershell
cli-anything-ohta-teams.exe status --json
cli-anything-ohta-teams.exe orders list --quick cau_hoi --limit 20 --json
cli-anything-ohta-teams.exe orders get 130819 --json
cli-anything-ohta-teams.exe orders edit 130819 --set "Trạng thái=Đang check" --dry-run --json
cli-anything-ohta-teams.exe orders assign 130819 130820 --do "Bình" --check "Cúc" --dry-run --json   # giao đơn: chỉ đổi người triển khai / check
cli-anything-ohta-teams.exe orders pin 130819 --json
cli-anything-ohta-teams.exe files list 130819 --json
cli-anything-ohta-teams.exe files download 130819 --out-dir C:\Temp\Don --json
cli-anything-ohta-teams.exe files upload 130819 C:\Temp\ban_ve.pdf --json
cli-anything-ohta-teams.exe chat read 130819 --json
cli-anything-ohta-teams.exe chat download 130819 --json            # liệt kê tin có ảnh / tệp
cli-anything-ohta-teams.exe chat download 130819 --latest --json   # hoặc --message <id>: lưu chữ, ảnh, tệp về ai\goc
cli-anything-ohta-teams.exe chat reply 130819 --text "Đã kiểm xong @Nguyễn Văn An" --tag "Nguyễn Văn An" --file C:\Temp\kq.pdf --json
```

## Chuyển DWG → DXF (CadCraft, không cần CAD / đăng nhập)

```powershell
cli-anything-ohta-teams.exe cad to-dxf C:\Temp\a.dwg C:\Temp\thu_muc --out-dir C:\Temp\dxf --json   # không ghi đè, trùng tên thành "(2)"
```

## Lệnh Phòng AI, Thử nhanh (`lab`) & Thư viện mẫu (`templates`)

```powershell
# Kiểm tra môi trường AI, key, Python/ezdxf và mẫu ve_dxf
cli-anything-ohta-teams.exe ai status --json

# Khởi tạo ai/{goc,ho_so,ban_ve}, tiếp nhận tệp, đọc bản vẽ, kiểm luật, triển khai, vẽ DXF, đóng gói ZIP
cli-anything-ohta-teams.exe ai init 130819 --json
cli-anything-ohta-teams.exe ai intake 130819 --merge-bango --json
cli-anything-ohta-teams.exe ai read 130819 --json
cli-anything-ohta-teams.exe ai rules 130819 --json
cli-anything-ohta-teams.exe ai unfold 130819 --json
cli-anything-ohta-teams.exe ai draw 130819 --json
cli-anything-ohta-teams.exe ai refine 130819 --bango 130819-01 --prompt "Bo góc C5 ở 4 góc" --json
cli-anything-ohta-teams.exe ai undo 130819 --bango 130819-01 --json
cli-anything-ohta-teams.exe ai dossier 130819 --json
cli-anything-ohta-teams.exe ai pack 130819 --json

# Thử nhanh 1 bản vẽ rời
cli-anything-ohta-teams.exe lab list --json
cli-anything-ohta-teams.exe lab new --name thu_tam --file C:\Temp\ban_ve.png --json
cli-anything-ohta-teams.exe lab read thu_tam --json
cli-anything-ohta-teams.exe lab draw thu_tam --json

# Thư viện mẫu Python (ve_dxf)
cli-anything-ohta-teams.exe templates list --json
cli-anything-ohta-teams.exe templates check-python --json
cli-anything-ohta-teams.exe templates test 4canh --x 300 --y 200 --json
```

## Làm đơn (skill ohta-lamdon)

Cầu nối sang ứng dụng chính `OhtaTeams_Rust.exe` cạnh exe này, xem [cong-cu.md](../ohta-lamdon/cong-cu.md):

```powershell
cli-anything-ohta-teams.exe lamdon start 130819 --dry-run --json
cli-anything-ohta-teams.exe lamdon redraw "C:\...\DTK\130819" --json
cli-anything-ohta-teams.exe lamdon render "C:\...\DTK\130819" --json   # CadCraft: <mã>-s.png / <mã>-A.png cạnh DXF, không sửa DXF
cli-anything-ohta-teams.exe lamdon open "C:\...\DTK\130819" --json     # mở bản sao "<mã>-s (2).dxf" trong app CadCraft (người sửa tay), không đụng -s.dxf
cli-anything-ohta-teams.exe lamdon cap-csv "C:\...\DTK\130819" "<công ty>" --no-file-a --no-pdf --json  # chỉ CSV + giá để gửi check (bỏ 2 cờ = đủ bộ CAP) bằng CadCraft, không cần ZWCAD; còn lỗi tấm thì ok=false kèm danh sách loi
cli-anything-ohta-teams.exe lamdon cap-a "C:\...\DTK\130819" --json    # chỉ <mã>-A.dxf (CadCraft), không tính giá, không ghi CSV
cli-anything-ohta-teams.exe lamdon cap-pdf "C:\...\DTK\130819" --json  # chỉ <mã>.pdf (không ghi CSV); đơn có tấm repeat thì tự gộp lại trang repeat, tấm gia công trước, tấm đơn sau
cli-anything-ohta-teams.exe lamdon cap "C:\...\DTK\130819" --json
cli-anything-ohta-teams.exe lamdon send-check 130819 --ai "Opus 5.5(high)" --tag "An" --dry-run --json
cli-anything-ohta-teams.exe lamdon send-done 130819 --dry-run --json   # gửi hoàn thành: tự CAP phần thiếu (A.dxf, PDF; CSV nếu chưa có), đính zip vào đơn + tag người phụ trách; -s.dxf mới hơn CSV/A/PDF thì cần --cap-lai hoặc --giu-cu
```

`send-done`, `send-check` không `--dry-run` là gửi thật lên Teams — chỉ chạy sau khi người dùng duyệt bản chạy thử.

## Chế độ REPL tương tác

Chạy `cli-anything-ohta-teams.exe` không đối số để vào shell giữ ngữ cảnh phiên:
`orders` → `use 130819` → `show` / `files` / `chat` / `ai-init` / `ai read` / `ai unfold` / `ai draw` / `set Trạng thái=Đang check` / `pin` / `json on`.
