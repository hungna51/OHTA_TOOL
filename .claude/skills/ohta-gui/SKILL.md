---
name: ohta-gui
description: >
  Gửi một đơn OHTA: gửi check (đóng gói <mã>.zip vào chuỗi trao đổi, tag người check, Trạng thái "Đang check") hoặc
  gửi hoàn thành (đính <mã>.zip vào đơn, tag người phụ trách, Trạng thái "Đã hoàn thành").
  Dùng khi người dùng bảo "gửi đơn <mã>", "gửi check đơn …", "gửi hoàn thành đơn …", "giao đơn …".
---

# Gửi đơn OHTA

Công cụ và luật chung: [cong-cu.md](../ohta-lamdon/cong-cu.md) — đọc trước; lệnh CLI ở [cong-cu-lenh.md](../ohta-lamdon/cong-cu-lenh.md), xem / sửa DXF ở [cong-cu-cad.md](../ohta-lamdon/cong-cu-cad.md) (mở khi cần). Gửi tin thay người dùng: chỉ gửi thật sau khi người dùng duyệt tin chạy thử.

Chỉ nói "gửi đơn" mà không rõ loại → hỏi **gửi check** hay **gửi hoàn thành**. Hai loại đều tự đóng gói lại zip và bị chặn khi thiếu CSV / file A / PDF, `-s.dxf` mới hơn file A (đơn GURO: cần CSV và PDF), hoặc đơn STOP: báo lý do, không lách bằng `--file`.

## Gửi check

1. Hỏi người cần tag nếu người dùng chưa nói (không tag mặc định ai).
2. Chạy thử `lamdon send-check <mã> --ai "<tên model>(<mức nỗ lực đang dùng>)" --tag <tên> --dry-run`. Cho người dùng xem nguyên tin, tệp đính kèm, các cột đơn sẽ đổi.
3. Người dùng đồng ý → chạy lại không `--dry-run`. Báo dòng "Đã gửi…" và các dòng cột đơn đã đổi.

Xong khi: có dòng "Đã gửi lên chuỗi đơn", hoặc người dùng dừng ở bước 2. Kiểm dòng `nhóm …` của bản chạy thử là kênh đơn (OHTA-日本); đơn chưa có chuỗi ở đó thì lệnh mở trao đổi mới.

## Gửi hoàn thành

1. Chạy thử `lamdon send-done <mã> --dry-run`. Người tag lấy từ bảng ⚙ → Nhân viên → Người phụ trách; muốn khác thì `--tag`, sửa tin thì `--text-file`.
2. Cho người dùng xem nguyên tin, người tag, tệp trong gói, các cột sẽ đổi (trạng thái, ngày, số tấm theo CSV). Đơn còn "Câu hỏi - xác nhận": hỏi đã được trả lời chưa; chỉ thêm `--answered` khi người dùng xác nhận.
3. Người dùng đồng ý → chạy lại không `--dry-run`. Lỗi "Đã đính … nhưng CHƯA gửi được tin": gói đã nằm trên đơn, đừng chạy lại lệnh (sẽ đính thêm `(2)`); gửi tin bằng `chat reply` sau khi hỏi người dùng.

Xong khi: có dòng "Đã đính…" và "Đã gửi lên chuỗi đơn", hoặc người dùng dừng ở bước 2.
