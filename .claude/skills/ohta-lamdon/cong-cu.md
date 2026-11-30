# Công cụ làm đơn OHTA (chung cho ohta-doc, ohta-ve, ohta-cap, ohta-gui)

Một đơn = một **thư mục đơn** (tên chứa mã đơn, nằm dưới thư mục ⚙ Thư mục đơn của OhtaTeams, ≤ 3 cấp; thường `%USERPROFILE%\OneDrive - OFT\DTK\<mã>`). Thuật ngữ (tấm, hình, F-name, bango, CAP, file A, Người triển khai…) theo `GLOSSARY.md`. Trả lời tiếng Việt.

## Cách gọi (ưu tiên CLI-Anything)

`OHTA_TOOL\_apps\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe lamdon …` gọi đúng 4 lệnh dưới của OhtaTeams.exe và trả **một** JSON (`--json`): `{"ok": true, "data": {"tien_do": [...], "ket_qua": …}}` hoặc `{"ok": false, "error": "… | ket_qua: … | tien_do: …"}` — không cần Start-Process / đọc tệp.

| CLI-Anything | = OhtaTeams.exe |
|---|---|
| `lamdon start <mã> [--nguoi <tên>] [--dry-run] --json` | `--nhan-don` |
| `lamdon redraw <thư mục đơn> --json` | `--ve-lai` |
| `lamdon render <thư mục đơn> --json` | (CadCraft, không gọi exe) `<mã>-s.png` + `<mã>-A.png` để xem cả trang gom |
| `lamdon open <thư mục đơn> --json` | (CadCraft) mở bản sao `<mã>-s (2).dxf` cho người sửa tay; không bao giờ mở chính `-s.dxf` |
| `lamdon cap-csv <thư mục đơn> [công ty] [--no-price] [--no-file-a] [--no-pdf] [--pdf-gro] --json` | (CadCraft, không cần ZWCAD) đủ bộ ba CAP: `data\<mã>-data.csv` + `<mã>.csv` có giá + `<mã>-A.dxf` + `<mã>.pdf` (A3, ô 材料寸法チェック); tệp đã sửa tay thì ghi `(2)`. Dùng khi ZWCAD Trial / lỗi chặn `cap` |
| `lamdon cap <thư mục đơn> [công ty] --json` | `--xuat-don` |
| `lamdon ref <thư mục đơn> [--note "<注意>"]` · `ref-decide … --plate <stt> --repeat <tấm gốc> \| --new` · `ref-skip … --reason "…"` · `ref-build …` | (Rust, không gọi exe) đơn tham khảo: đối chiếu, ghi quyết định của người dùng, tạo `-rp.csv` + PDF + `-番号` — xem ohta-thamkhao |
| `lamdon send-check <mã> --ai "<model>(<mức>)" [--tag <tên>]… [--dir <tm>] [--file <tệp>]… [--text-file <tệp>] [--dry-run] --json` | `--gui-chuoi-don` (`--tm`/`--tep`/`--chu-tep`/`--thu`) |
| `lamdon send-done <mã> [--tag <tên>]… [--dir <tm>] [--text-file <tệp>] [--answered] [--dry-run] --json` | `--gui-hoan-thanh` (`--tm`/`--chu-tep`/`--da-tra-loi`/`--thu`): đính zip vào đơn, tag người phụ trách, Đã hoàn thành |
| `chat download <mã> [--message <id>]… [--latest] [--all-channels] [--out-dir <tm>] --json` | (Rust) lưu tin được chỉ định (chữ, ảnh, tệp) về `ai\goc`, không ghi đè; không chỉ định thì liệt kê. DWG tải về tự có `.dxf` cạnh nó (`dxf` / `canh_bao` trong JSON) |
| `files download <mã> --out-dir <tm> --json` | Tải tệp đính kèm của đơn; có `--out-dir` thì DWG tự có `.dxf` cạnh nó (`dxf` / `canh_bao`) |
| `cad to-dxf <tệp.dwg \| thư mục> [--out-dir <tm>] --json` | (CadCraft) chuyển DWG → DXF bằng tay, không ghi đè (trùng tên thành `(2)`) — cho DWG chưa có DXF (đơn tải trước ADR 0013) |

`cli-anything-ohta-teams.exe --help` không có `lamdon` (bản exe cũ) → gọi thẳng exe ứng dụng như dưới.

## OhtaTeams_Rust.exe (ứng dụng chính, cùng cờ với OhtaTeams.exe C# cũ)

Ở **thư mục chính** `OHTA_TOOL\_apps\OhtaTeams_Rust\bin\OhtaTeams_Rust.exe`; máy chưa có bản Rust thì `OHTA_TOOL\_apps\OhtaTeams\bin\OhtaTeams.exe` (C#) (CAD nạp DLL của thư mục chính; `teams.json` chỉ có ở thư mục chính — exe worktree không gọi được Teams). Là WinExe: chạy bằng `Start-Process -RedirectStandardOutput <tệp> -NoNewWindow -PassThru`, đợi `WaitForExit`, đọc tệp (UTF-8). Dòng `@ …` = tiến độ, `#KQ <json>` = kết quả, `#LOI …` = lỗi; mã thoát 0 = thành công. Exe đang bị app giữ khoá mà cần bản mới → build ra `_apps\OhtaTeams\bin_tam`, chạy xong xoá.

| Lệnh | Làm |
|---|---|
| `--nhan-don <mã> [--nguoi <tên>] [--thu]` | Mốc bắt đầu làm: Người triển khai = người đăng nhập Teams trên máy (hoặc `--nguoi`), Trạng thái bỏ "Chưa triển khai", thêm "Đang triển khai". |
| `--ve-lai <thư mục đơn>` | Luật kiểm (chuẩn hoá M / Z theo `01_Fname\data\catalog.csv`), trải phẳng, vẽ `ai\ban_ve\<mã>-n.dxf` + `.png`, gom `<mã>-s.dxf`. Không gọi AI. |
| `--xuat-don <thư mục đơn> [công ty]` | CAP: ZWCAD riêng thu nhỏ (~20 giây) → `<mã>.csv` có giá + `<mã>-A.dxf` + `<mã>.pdf`; kết quả ở `ai\xuat_don.json`. Không truyền công ty thì dùng `cong_ty_gia` trong `ai\tiep_nhan.json`. |
| `--gui-chuoi-don <mã> --ai "<model>(<mức nỗ lực>)" [--tag <tên>]… [--thu]` | Gửi check: tin theo `_apps\OhtaTeams\data\mau_tin_don.txt` + zip `<mã>.zip` (trừ `ai\`, `(2)`) vào chuỗi trao đổi của đơn ở **kênh đơn** (OHTA-日本; chưa có chuỗi thì mở trao đổi mới và gắn vào đơn — không bao giờ gửi vào kênh nhận đơn OHTA-受注); gửi thật xong thì Người check = người tag đầu, Trạng thái bỏ "Chưa / Đang triển khai", thêm "Đang check". `--chu-tep` / `--tep` / `--tm` thay tin / tệp / thư mục tự tìm. |

Cột người đã có người khác thì bị ghi đè và báo cũ → mới; đơn Đã hoàn thành / STOP thì không đổi Trạng thái. `--thu` chỉ in, không ghi / không gửi.

## Xem / đo / sửa nhỏ DXF: MCP `cadcraft-ohta`

MCP đăng ký ở `.mcp.json` gốc OHTA_TOOL (exe `_apps\OhtaTeams_Rust\bin\ohta-cad-mcp.exe`, build bằng `build_rust.ps1`). Đây là MCP của CadCraft chạy headless, bọc thêm rào chắn "không ghi đè DXF đơn":

- `open` một DXF đơn (`<mã>-s.dxf`, file A, `ai\ban_ve\*.dxf`) thực ra mở bản sao `<tên> (n).dxf` (đang sửa dở thì mở lại đúng bản đó). `open` một DWG gốc của khách thì mở thẳng để đọc (không tạo bản sao; `save` không bao giờ ghi `.dwg`).
- `save` không đường dẫn ghi vào bản sao đó. Có đường dẫn thì chỉ cho bản `(n)`, PNG / SVG, hoặc PDF chưa có.
- Lệnh lưu / xuất / in / mở gõ qua `command_line`, `script`, `execute` bị chặn.
- Dùng để:
  - đọc chữ (`find_text`), lọc nét theo layer / vùng (`query_entities`);
  - xem ảnh một khung (`render` với `window`, `plot_style: "monochrome.ctb"`);
  - sửa nhỏ (`command_line`: MOVE, TRIM, LINE…) trên bản sao.
- Không dùng để vẽ tấm mới: vẽ vẫn qua `ve.py` (`lamdon redraw`). Sửa xong thì báo người dùng mở bản `(n)` trên ZWCAD kiểm rồi thay tay. Không tự thay bản gốc, vì CadCraft lưu lại dim góc sai số đo (ADR 0012).

## Luật chung

- Bản vẽ / tệp người đã sửa tay không bao giờ bị ghi đè: công cụ ghi bản `(2)` và báo. Xuất luôn theo `<mã>-s.dxf` (bản sửa tay thắng).
- `ai\chi_tiet.json` đã có → đọc trước, giữ các ô `da_sua` (người đã sửa), chỉ bổ sung / sửa chỗ sai. Định dạng: `06_Teams\plugin\TeamsTool.Plugin\Core\ChiTietTam.cs` (`LoiDan`, `Schema`).
- Script ghi tệp viết bằng Write rồi chạy `python -I` (heredoc bash làm hỏng `\\`, chữ Nhật, tiếng Việt).
- **Rule riêng theo công ty khách**: [cong-ty.md](../ohta-lamdon/cong-ty.md) — biết tên công ty là mở đọc; công ty có mục thì theo mục đó, không hỏi lại.
- **DWG gốc của khách bắt buộc đọc** (đọc / làm / check đơn): lấy toạ độ viền, lỗ, dim từ `<tên>.dxf` cạnh DWG trong `ai\goc` (phần mềm tự chuyển khi tải, ADR 0013). Chưa có DXF → chạy `cad to-dxf`. Vẫn không đọc được → ghi **"chưa đối chiếu DWG: <lý do>"** ngay trong bảng kết quả và trong tin Teams; không kết luận "khớp" / "check OK" khi còn thiếu bước này. Không bỏ cuộc sau một lần lỗi (đơn 131503, 30/11/2026).

## Đã chốt với người dùng — không hỏi lại, không ghi vào "nhờ check kỹ"

- **Dấu ケガキ / マーキング / 罫書き của khách luôn giữ**, vẽ đúng hình và vị trí trên `3-KEGAKI`. Chỉ bỏ khi 注意 hoặc khách ghi rõ. Câu trả lời "bỏ qua マーキング" ở đơn 131465-1 là nhầm, không lấy làm tiền lệ (30/11/2026).
- **`nキリ`** (vd `17キリ`) = lỗ cắt Ø n như lỗ tròn thường (30/11/2026).
- **Toạ độ / kích thước DWG lệch dưới 0.01 mm** so với số khách ghi → lấy số khách ghi (30/11/2026).
- **Đơn có báo giá** (`見積No`, giá `@` từng mục): công ty tính giá = tên khách trên báo giá; giá CSV lấy đúng giá đã báo, không tính lại (30/11/2026, đơn 131498).
