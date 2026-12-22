# Lệnh làm đơn OHTA (CLI-Anything và OhtaTeams_Rust.exe)

Chỉ mở khi khối cần chạy lệnh. Luật chung: [cong-cu.md](cong-cu.md).

## Cách gọi (ưu tiên CLI-Anything)

`OHTA_TOOL\_apps\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe lamdon …` gọi đúng các lệnh dưới của OhtaTeams_Rust.exe và trả **một** JSON (`--json`): `{"ok": true, "data": {"tien_do": [...], "ket_qua": …}}` hoặc `{"ok": false, "error": "… | ket_qua: … | tien_do: …"}` — không cần Start-Process / đọc tệp.

| CLI-Anything | = OhtaTeams_Rust.exe |
|---|---|
| `lamdon start <mã> [--nguoi <tên>] [--dry-run] --json` | `--nhan-don` |
| `lamdon redraw <thư mục đơn> --json` | `--ve-lai` |
| `to-mau-tapu.exe <tệp.dxf hoặc thư mục> [--offset 1.0] [--dry-run] [--no-registry]` | (CadCraft, `_apps\OhtaTeams_Rust\bin\`) tô màu lỗ ren M-タップ trong `-s.dxf` như lisp TMT: hatch `TAPU_TMT` + nhãn dim; ghi đè tại chỗ, sao lưu `.bak`; chạy lại không nhân đôi. Bản vẽ đang mở trong CAD → `Access is denied`. |
| `lamdon render <thư mục đơn> --json` | (CadCraft, không gọi exe) `<mã>-s.png` + `<mã>-A.png` để xem cả trang gom |
| `lamdon open <thư mục đơn> --json` | (CadCraft) mở bản sao `<mã>-s (2).dxf` cho người sửa tay; không bao giờ mở chính `-s.dxf` |
| `lamdon cap-csv <thư mục đơn> [công ty] [--no-price] [--no-file-a] [--no-pdf] [--pdf-gro] [--gia-bao-gia "<tên tấm>=<giá>"]… --json` | (CadCraft, không cần ZWCAD) `--no-file-a --no-pdf` = chỉ CSV để gửi check: `data\<mã>-data.csv` + `<mã>.csv` có giá. Không kèm hai cờ đó = đủ bộ CAP (thêm `<mã>-A.dxf` + `<mã>.pdf` A3, ô 材料寸法チェック; dùng khi ZWCAD Trial / lỗi chặn `cap`). Công ty chưa có trong database giá → lỗi, không ghi gì. Tệp đã sửa tay thì ghi `(2)`. **注意 / mail có `見積No` hoặc phiếu có giá `@`: BẮT BUỘC kèm `--gia-bao-gia "<tấm>=<giá>"` cho từng tấm (không kèm thì công cụ tự tính và lệch báo giá — đơn 131542, 02/12/2026).** |
| `lamdon cap-a <thư mục đơn> --json` | (CadCraft) chỉ `<mã>-A.dxf`; không tính giá, không ghi data / CSV (giữ CSV đã duyệt). Tệp đã sửa tay thì ghi `(2)`. |
| `lamdon cap-pdf <thư mục đơn> [--pdf-gro] --json` | (CadCraft) chỉ `<mã>.pdf` (tấm gia công trước, tấm đơn sau); không ghi data / CSV. Đơn có tấm repeat thì tự gộp lại trang repeat (`ref-build`). |
| `lamdon cap <thư mục đơn> [công ty] --json` | `--xuat-don` |
| `lamdon ref <thư mục đơn> [--note "<注意>"]` · `ref-decide … --plate <stt> --repeat <tấm gốc> \| --new` · `ref-skip … --reason "…"` · `ref-build …` | (Rust, không gọi exe) đơn tham khảo: đối chiếu, ghi quyết định của người dùng, tạo `-rp.csv` + PDF + `-番号` — xem ohta-thamkhao |
| `lamdon send-check <mã> --ai "<model>(<mức>)" [--tag <tên>]… [--dir <tm>] [--file <tệp>]… [--text-file <tệp>] [--dry-run] --json` | `--gui-chuoi-don` (`--tm`/`--tep`/`--chu-tep`/`--thu`) |
| `lamdon send-done <mã> [--tag <tên>]… [--dir <tm>] [--text-file <tệp>] [--answered] [--dry-run] --json` | `--gui-hoan-thanh` (`--tm`/`--chu-tep`/`--da-tra-loi`/`--thu`): đính zip vào đơn, tag người phụ trách, Đã hoàn thành |
| `chat sync <mã> --json` | (Rust) tải lại chat của đơn (trừ kênh OHTA-受注) vào `ai\chat\` + `ai\chat.md`; JSON có `moi` = tin mới so với lần tải trước. Thư mục đơn tạo bằng phần mềm đã tự tải chat lúc tạo |
| `chat download <mã> [--message <id>]… [--latest] [--all-channels] [--out-dir <tm>] --json` | (Rust) lưu tin được chỉ định (chữ, ảnh, tệp) về `ai\goc`, không ghi đè; không chỉ định thì liệt kê. DWG tải về tự có `.dxf` cạnh nó (`dxf` / `canh_bao` trong JSON) |
| `files download <mã> --out-dir <tm> --json` | Tải tệp đính kèm của đơn; có `--out-dir` thì DWG tự có `.dxf` cạnh nó (`dxf` / `canh_bao`) |
| `cad to-dxf <tệp.dwg \| thư mục> [--out-dir <tm>] --json` | (CadCraft) chuyển DWG → DXF bằng tay, không ghi đè (trùng tên thành `(2)`) — cho DWG chưa có DXF (đơn tải trước ADR 0013) |

`cli-anything-ohta-teams.exe --help` không có `lamdon` (bản exe cũ) → gọi thẳng exe ứng dụng như dưới.

## OhtaTeams_Rust.exe

Ở **thư mục chính** `OHTA_TOOL\_apps\OhtaTeams_Rust\bin\OhtaTeams_Rust.exe` (CAD nạp DLL của thư mục chính; `teams.json` chỉ có ở thư mục chính — exe worktree không gọi được Teams). Là WinExe: chạy bằng `Start-Process -RedirectStandardOutput <tệp> -NoNewWindow -PassThru`, đợi `WaitForExit`, đọc tệp (UTF-8). Dòng `@ …` = tiến độ, `#KQ <json>` = kết quả, `#LOI …` = lỗi; mã thoát 0 = thành công.

| Lệnh | Làm |
|---|---|
| `--nhan-don <mã> [--nguoi <tên>] [--thu]` | Mốc bắt đầu làm: Người triển khai = người đăng nhập Teams trên máy (hoặc `--nguoi`). **Khi AI làm đơn luôn truyền `--nguoi "AI OFT"`** (đơn 132166-1 bị ghi nhầm Nguyễn A Hùng), Trạng thái bỏ "Chưa triển khai", thêm "Đang triển khai". In `Công ty (cấp 1): …` và cảnh báo khi công ty chưa có trong database giá. |
| `--ve-lai <thư mục đơn>` | Luật kiểm (chuẩn hoá M / Z theo `01_Fname\data\catalog.csv`), trải phẳng, vẽ `ai\ban_ve\<mã>-n.dxf` + `.png`, gom `<mã>-s.dxf`. Không gọi AI. |
| `--xuat-don <thư mục đơn> [công ty]` | CAP: ZWCAD riêng thu nhỏ (~20 giây) → `<mã>.csv` có giá + `<mã>-A.dxf` + `<mã>.pdf`; kết quả ở `ai\xuat_don.json`. Không truyền công ty thì dùng `cong_ty_gia` trong `ai\tiep_nhan.json`. |
| `--gui-chuoi-don <mã> --ai "<model>(<mức nỗ lực>)" [--tag <tên>]… [--thu]` | Gửi check: tin theo `_apps\OhtaTeams\data\mau_tin_don.txt` + zip `<mã>.zip` (tệp theo bảng ở ohta-gui) vào chuỗi trao đổi của đơn ở **kênh đơn** (OHTA-日本; chưa có chuỗi thì mở trao đổi mới và gắn vào đơn — không bao giờ gửi vào kênh nhận đơn OHTA-受注); gửi thật xong thì Người check = người tag đầu, Trạng thái bỏ "Chưa / Đang triển khai", thêm "Đang check". `--chu-tep` thay nội dung tin (vẫn kiểm và đóng gói); `--tep` thay tệp gửi; `--tm` thay thư mục tự tìm. |

Cột người đã có người khác thì bị ghi đè và báo cũ → mới; đơn Đã hoàn thành / STOP thì không đổi Trạng thái. `--thu` chỉ in, không ghi / không gửi.
