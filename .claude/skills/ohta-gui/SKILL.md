---
name: ohta-gui
description: >
  Gửi một đơn OHTA: gửi check (đóng gói <mã>.zip vào chuỗi trao đổi, tag người check, Trạng thái "Đang check") hoặc
  gửi hoàn thành (đính <mã>.zip vào đơn, tag người phụ trách, Trạng thái "Đã hoàn thành").
  Dùng khi người dùng bảo "gửi đơn <mã>", "gửi check đơn …", "gửi hoàn thành đơn …", "giao đơn …".
---

> Đường dẫn `OHTA_TOOL\…` tính từ thư mục chứa `.claude\skills` gốc. Skill cài bằng liên kết thì lấy nó từ `(Get-Item ~\.claude\skills\ohta-lamdon).Target` (PowerShell), bỏ phần `\.claude\skills\ohta-lamdon`.

# Gửi đơn OHTA

**Gửi / ghi lên Teams đứng tên AI OFT: theo [ghi-teams.md](../ohta-lamdon/ghi-teams.md)** — thay mọi lệnh gửi bằng CLI ghi bên dưới.

Công cụ và luật chung: [cong-cu.md](../ohta-lamdon/cong-cu.md) — đọc trước; lệnh CLI ở [cong-cu-lenh.md](../ohta-lamdon/cong-cu-lenh.md), xem / sửa DXF ở [cong-cu-cad.md](../ohta-lamdon/cong-cu-cad.md) (mở khi cần). Gửi tin thay người dùng: chỉ gửi thật sau khi người dùng duyệt tin chạy thử.

Chỉ nói "gửi đơn" mà không rõ loại → hỏi **gửi check** hay **gửi hoàn thành**. Hai loại đều tự đóng gói lại zip và bị chặn khi tệp chưa đủ hoặc đơn STOP: báo lý do, không lách bằng `--file`.

## Gửi check

Gửi check **trước khi CAP**. Gói gồm đúng các tệp sau; thiếu tệp nào thì lệnh chặn:

| Loại đơn | Gói gửi check |
|---|---|
| Đơn mới | `<mã>-s.dxf`, `<mã>-番号.pdf`, `<mã>.csv` |
| Repeat một phần | như đơn mới, thêm `<mã>-rp.csv` và `<mã>.pdf` (hình tấm repeat) |
| Repeat hoàn toàn | `<mã>-番号.pdf`, `<mã>.pdf`, `<mã>-rp.csv` |
| GURO | mọi tệp đơn như cũ (cần CSV và PDF) |

- CSV chỉ bắt buộc khi đơn đã ghi cột **Công ty (cấp 1)**; ô trống thì không xuất, không đòi (bản chạy thử báo "không kèm CSV").
- CSV cũ hơn `-s.dxf` → xuất lại (ohta-cap mục "CSV để gửi check").
- Công ty chưa có trong database giá → không xuất được CSV: báo người dùng thêm công ty, thêm xong mới xuất và gửi.

0. `python -I kiem_goi_check.py <thư mục đơn>` (cạnh tệp này) phải in `DUOC GUI CHECK`: chi_tiet.json đạt luật, không còn luật 🔴 trong `ai\kiem_tra.json`, đủ `ai\ban_ve`, `-s.dxf` mới hơn ban_ve, CSV khớp Q / M / T, có `ai\check_doc_lap.json` OK mới hơn gói (bước 5, subagent check độc lập — xem ohta-lamdon). Hook `hook_chan_gui.py` chặn `send-check` thật khi chưa đạt; báo lỗi cho người dùng, không lách.
1. Hỏi người cần tag nếu người dùng chưa nói (không tag mặc định ai).
2. Chạy thử `lamdon send-check <mã> --ai "<tên model>(<mức nỗ lực đang dùng>)" --tag <tên> --dry-run`. Cho người dùng xem nguyên tin, tệp trong gói (dòng `[THỬ] Trong gói`), các cột đơn sẽ đổi.
3. Người dùng đồng ý (trong Trợ lý AHW: thẻ hỏi của app là lần duyệt, xem mục "Duyệt trước khi gửi" của [ghi-teams.md](../ohta-lamdon/ghi-teams.md)) → chạy lại không `--dry-run`. Báo dòng "Đã gửi…" và các dòng cột đơn đã đổi.

Xong khi: có dòng "Đã gửi lên chuỗi đơn", hoặc người dùng dừng ở bước 2. Kiểm dòng `nhóm …` của bản chạy thử là kênh đơn (OHTA-日本); đơn chưa có chuỗi ở đó thì lệnh mở trao đổi mới.

## Gửi hoàn thành

Cần CAP xong (người check đã đồng ý): bị chặn khi thiếu CSV / file A / PDF hoặc `-s.dxf` mới hơn file A (đơn GURO: cần CSV và PDF). Chưa CAP → làm ohta-cap trước.

**Người check phải đồng ý với lần gửi check CUỐI.** Đọc chat (`chat read <mã>`): sau tin gửi check mới nhất phải có tin OK của người check. Đã sửa và gửi check lại mà người check chưa trả lời thì không gửi hoàn thành, báo người dùng chờ (đơn 131611: gửi hoàn thành 9 phút sau lần gửi check thứ hai, chưa ai check lại, tấm thiếu 2 rãnh đến tay khách).

1. Chạy thử `lamdon send-done <mã> --dry-run`. Người tag lấy từ bảng ⚙ → Nhân viên → Người phụ trách; muốn khác thì `--tag`, sửa tin thì `--text-file`.
2. Cho người dùng xem nguyên tin, người tag, tệp trong gói, các cột sẽ đổi (trạng thái, ngày, số tấm theo CSV). Đơn còn "Câu hỏi - xác nhận": hỏi đã được trả lời chưa; chỉ thêm `--answered` khi người dùng xác nhận.
3. Người dùng đồng ý (như bước 3 của Gửi check) → chạy lại không `--dry-run`. Lỗi "Đã đính … nhưng CHƯA gửi được tin": gói đã nằm trên đơn, đừng chạy lại lệnh (sẽ đính thêm `(2)`); gửi tin bằng `chat reply` sau khi hỏi người dùng.

Xong khi: có dòng "Đã đính…" và "Đã gửi lên chuỗi đơn", hoặc người dùng dừng ở bước 2.
