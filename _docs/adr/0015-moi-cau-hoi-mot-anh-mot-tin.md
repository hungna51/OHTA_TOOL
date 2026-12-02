# 0015 - Mỗi câu hỏi xác nhận một ảnh, một tin nhắn

Trạng thái: chấp nhận (02/12/2026, người dùng chốt khi làm đơn 131542).

## Bối cảnh

Ảnh cắt từ bản vẽ khách (`ai\ho_so\<tấm>\<tấm>-so.png`, `ai\hoi_<Qn>.png`) bị xoá sau khi dùng, còn các câu hỏi gửi gộp một tin nên khó xem; người check còn bỏ sót thông tin cần khắc vì câu hỏi không có ảnh đi kèm.

## Quyết định

- Ảnh tách ra **giữ lại** trong `ai\`, tên tệp ghi ở mục `anh` của câu hỏi trong `ai\hoi_dap.json` (`{q, de_xuat, anh, tra_loi, ngay}`) và nhắc tên đó trong câu hỏi.
- **Mỗi câu hỏi một tin riêng**, kèm đúng ảnh của câu đó.
- Ảnh **đóng khung đỏ**, mỗi khung chỉ chứa thông tin một tấm (người dùng chốt 02/12/2026, đơn 131542).
- **OhtaTeams đính ảnh bằng code** (đọc `anh`), không để AI đính tay. Việc này làm ở một phiên riêng (sửa `ohta-teams-app` / `lamdon send-check`, `chat reply`); đến khi xong dùng `--image` như `ohta-hoi` bước 4.

## Hệ quả

Skill `ohta-lamdon` và `ohta-hoi` đã ghi quy chuẩn này. Phần code Rust chưa làm.
