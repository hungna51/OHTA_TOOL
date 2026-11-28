---
name: ohta-lamdon
description: >
  Làm một đơn gia công tấm OHTA từ đầu tới cuối ngay trong Claude Code, thay các phòng AI của OhtaTeams:
  đọc bản vẽ khách → ai\chi_tiet.json → vẽ DXF + gom <đơn>-s.dxf → xuất <đơn>.csv có giá, file A, PDF.
  Dùng khi người dùng giao "làm đơn <mã>", "đọc và làm đơn …", "vẽ lại / xuất lại đơn …".
---

# Làm đơn OHTA

Một đơn = một **thư mục đơn** (tên chứa mã đơn, nằm dưới thư mục ⚙ Thư mục đơn của OhtaTeams, ≤ 3 cấp; thường `%USERPROFILE%\OneDrive - OFT\DTK\<mã>`).
Kết thúc khi thư mục đơn có `<mã>.csv`, `<mã>-A.dxf`, `<mã>.pdf` do lệnh xuất tạo, `ai\xuat_don.json` ghi `"thanh_cong": true` — hoặc người dùng đã nhận danh sách lỗi còn lại kèm lý do.

Thuật ngữ (tấm, hình, F-name, bango, khung tấm…) theo `GLOSSARY.md`. Trả lời tiếng Việt.

## Công cụ

`OhtaTeams.exe` ở **thư mục chính** `OHTA_TOOL\_apps\OhtaTeams\bin\` (CAD nạp DLL của thư mục chính, không phải worktree). Là WinExe: chạy bằng `Start-Process -RedirectStandardOutput <tệp> -NoNewWindow -PassThru`, đợi `WaitForExit`, đọc tệp. Dòng `@ …` = tiến độ, `#KQ <json>` = kết quả, `#LOI …` = lỗi; mã thoát 0 = thành công.

- `--ve-lai <thư mục đơn>`: chạy luật kiểm (chuẩn hoá M / Z theo `01_Fname\data\catalog.csv`), tính trải phẳng, vẽ `ai\ban_ve\<mã>-n.dxf` + `.png`, gom `<mã>-s.dxf`. Không gọi AI.
- `--xuat-don <thư mục đơn> [công ty]`: ZWCAD riêng thu nhỏ trên thanh tác vụ (~20 giây) → CSV có giá + file A + PDF; kết quả ở `ai\xuat_don.json`. Không truyền công ty thì dùng `cong_ty_gia` trong `ai\tiep_nhan.json`.
- `--gui-chuoi-don <mã> --ai "<tên model>(<mức nỗ lực đang dùng>)" [--tag <tên>]… [--thu]`: tự soạn tin theo `_apps\OhtaTeams\data\mau_tin_don.txt` (nhãn AI, sửa tay -s.dxf, `can_check`, `hoi_dap`, `nghi_van` còn mở), tự đóng gói `<mã>.zip` (trừ `ai\`, `(2)`) rồi trả lời vào chuỗi trao đổi đã có của đơn. Tag chỉ người dùng chỉ định (khớp đúng 1 người). Luôn chạy `--thu` trước, cho người dùng xem tin rồi mới gửi thật. Cần đăng nhập Teams + `teams.json` của thư mục chính (exe worktree không chạy được); exe bị app giữ khoá thì build ra `_apps\OhtaTeams\bin_tam`, chạy xong xoá. `--chu-tep <tệp>` / `--tep <tệp>` thay tin / tệp tự soạn, `--tm` khi không tìm ra thư mục đơn. Gửi thật xong thì tự ghi cột đơn: Người check = người tag đầu, Trạng thái bỏ "Chưa / Đang triển khai", thêm "Đang check" (`--thu` in các cột sẽ đổi).
- `--nhan-don <mã> [--nguoi <tên>] [--thu]`: mốc bắt đầu làm đơn — Người triển khai = người đăng nhập Teams trên máy (hoặc `--nguoi`), Trạng thái bỏ "Chưa triển khai", thêm "Đang triển khai". Cột người đã có người khác thì ghi đè và báo cũ → mới; đơn Đã hoàn thành / STOP thì không đổi Trạng thái.

Bản vẽ / file người đã sửa tay không bao giờ bị ghi đè: công cụ ghi bản `(2)` và báo. Xuất luôn theo `<mã>-s.dxf` (bản sửa tay thắng).

## Các bước

### 1. Lấy tệp khách
Tệp khách ở `ai\goc\` (phòng 1 tải về) hoặc ngay thư mục đơn. Chưa có tệp → dừng, nhờ người dùng bấm ▶ Bắt đầu ở phòng 1 (OhtaTeams) hoặc chép tệp vào. `ai\chi_tiet.json` đã có → đọc nó trước, giữ các ô `da_sua` (người đã sửa), chỉ bổ sung / sửa chỗ sai.
Chạy `--nhan-don <mã>` (ghi Người triển khai + Đang triển khai); báo lại các dòng cột đổi.
Xong khi: biết đủ danh sách tệp bản vẽ và trang của từng tấm.

### 2. Đọc bản vẽ
Đọc từng trang (PDF: Read theo `pages`; ảnh: Read). Với **mỗi tấm**: tên, M (đúng một dòng `catalog.csv` — Z lấy theo M), T, Q, `kich_thuoc`, `td_x` / `td_y` (trải phẳng; tấm phẳng = kích thước bao), mẫu vẽ `bien_dang` (`ve_dxf\thu_vien\*\*.py`: `4canh`, `da_giac` — đỉnh viền ở ô `dinh` `[[x, y] | [x, y, R], …]`, `be`, `hop`, `cuon`, `dai_lom_loi`; đầu mỗi tệp mẫu có ví dụ tham số), lỗ (`d`, `so_luong`, `vi_tri` tâm từ góc trái dưới, `kieu`), `dim_khach` (chuỗi dim khách ghi, để chép lại).
Bản vẽ tay: kích thước gần như luôn là đường ngang / dọc — vẽ theo số ghi, không theo nét vẽ.
Chỗ không chắc → **hỏi người dùng** theo vòng: đánh số Q1, Q2…, mỗi câu kèm đáp án đề xuất, hỏi hết các câu hỏi được trong một vòng, chờ trả lời rồi mới ghi. Mỗi câu đã hỏi + câu trả lời ghi vào `hoi_dap` (gửi kèm tin chuỗi đơn). Chuyện phải hỏi khách thì ghi vào `nghi_van`.
Xong khi: mọi tấm có đủ M, T, Q, kích thước trải phẳng, hình viền, vị trí lỗ — không còn ô đoán mà chưa hỏi.

### 3. Ghi `ai\chi_tiet.json`
Chép [mau_chi_tiet.py](mau_chi_tiet.py) ra scratchpad, sửa danh sách tấm, chạy bằng `python -I`. Định dạng đầy đủ: `06_Teams\plugin\TeamsTool.Plugin\Core\ChiTietTam.cs` (`LoiDan`, `Schema`). Ghi script bằng Write (heredoc bash làm hỏng `\\`, chữ Nhật, tiếng Việt).
Ghi luôn `can_check`: chỗ người check cần xem kỹ (hình vẽ tay, chỗ đã đoán).
Xong khi: `python -I -c "import json;json.load(open(r'<tệp>',encoding='utf-8'))"` chạy được và số tấm đúng.

### 4. Công ty tính giá
Hỏi người dùng tên công ty (gợi ý chữ ở cột Công ty của đơn nếu `ai\tiep_nhan.json` có `cong_ty_cot`). Người xác nhận → ghi `cong_ty_gia` vào `ai\tiep_nhan.json` (giữ các trường khác). Chưa xác nhận vẫn làm tiếp: CSV ra không có giá, báo ở bước 7.

### 5. Vẽ và tự kiểm
Chạy `--ve-lai`. Đọc mọi dòng `@`; xem từng `ai\ban_ve\<mã>-n.png` so với bản vẽ khách: viền, lỗ, dim, F-name (M / Z đúng bảng, cỡ chữ theo cỡ tấm). Sai → sửa `chi_tiet.json` (hoặc mẫu vẽ) rồi chạy lại.
Xong khi: mọi tấm vẽ được (không dòng lỗi), mọi hình khớp bản vẽ khách, luật không còn vấn đề 🔴.

### 6. Xuất
Chạy `--xuat-don`. Đọc `#KQ` / `ai\xuat_don.json`: `loi` (lỗi đỏ chặn file A / PDF — sửa bản vẽ rồi chạy lại 5 → 6), `canh_bao` (giá), `file_a` / `pdf` có `(2)` là vì bản cũ đã sửa tay.
Xong khi: `thanh_cong: true`, hoặc lỗi còn lại cần người quyết.

### 7. Báo lại
Liệt kê: tấm (mã, M, T, Q, X × Y), các file đã tạo, lỗi / cảnh báo còn lại, chỗ đã đoán. Gửi lên chuỗi chat Teams (`--gui-chuoi-don`, lệnh tự soạn tin + đóng gói zip), sửa `-番号.PDF`, ghi đè bản người sửa — chỉ làm khi người dùng bảo.
