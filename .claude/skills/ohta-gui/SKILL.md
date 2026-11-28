---
name: ohta-gui
description: >
  Gửi check một đơn OHTA: đóng gói <mã>.zip, soạn tin theo mẫu, trả lời vào chuỗi trao đổi của đơn ở kênh đơn trên Teams có tag người check,
  rồi ghi cột Người check + Trạng thái "Đang check". Dùng khi người dùng bảo "gửi đơn <mã>", "gửi check đơn …".
---

# Gửi check đơn OHTA

Công cụ và luật chung: [cong-cu.md](../ohta-lamdon/cong-cu.md) — đọc trước. Gửi tin thay người dùng: chỉ gửi thật sau khi người dùng duyệt tin chạy thử.

1. Hỏi người cần tag nếu người dùng chưa nói (không tag mặc định ai).
2. Chạy thử `--gui-chuoi-don <mã> --ai "<tên model>(<mức nỗ lực đang dùng>)" --tag <tên> --thu`. Cho người dùng xem nguyên tin, tệp đính kèm, các cột đơn sẽ đổi.
3. Người dùng đồng ý → chạy lại không `--thu`. Báo dòng "Đã gửi…" và các dòng cột đơn đã đổi.

Xong khi: có dòng "Đã gửi lên chuỗi đơn", hoặc người dùng dừng ở bước 2. Kiểm dòng `nhóm …` của bản chạy thử là kênh đơn (OHTA-日本); đơn chưa có chuỗi ở đó thì lệnh mở trao đổi mới.
