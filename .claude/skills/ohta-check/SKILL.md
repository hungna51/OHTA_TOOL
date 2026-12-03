---
name: ohta-check
description: >
  Kiểm tra và đối chiếu một đơn OHTA đã có người triển khai: tải bản vẽ gốc, làm lại để đối chiếu với gói check của người làm
  (file S, F-name, -番号.pdf, CSV, 注意), rồi nhắn kết quả (OK / cần sửa) vào chuỗi đơn trên Teams có tag người làm.
  Dùng khi người dùng bảo "kiểm tra đơn <mã>", "check đơn … đã có … làm rồi", hoặc "so sánh bài của …".
---

# Check đơn OHTA

Công cụ và luật chung: [cong-cu.md](../ohta-lamdon/cong-cu.md) — đọc trước; lệnh CLI ở [cong-cu-lenh.md](../ohta-lamdon/cong-cu-lenh.md), xem / sửa DXF ở [cong-cu-cad.md](../ohta-lamdon/cong-cu-cad.md) (mở khi cần).

### 1. Lấy thông tin đơn & bài của người làm
- Chạy `cli-anything-ohta-teams.exe orders get <mã> --json` để xem `注意`, `NGƯỜI TRIỂN KHAI`, `TRẠNG THÁI`.
- Tải bản vẽ gốc (`files download <mã> --out-dir "<thư mục>\ai\goc" --json`) và đọc hội thoại (`chat read <mã> --json`).
- Lấy gói check của người làm (từ thư mục đơn hoặc tệp `.zip` người dùng tải từ tin nhắn Teams), giải nén vào thư mục riêng (ví dụ `DTK\<mã>_tuan`) để không ghi đè bài cũ.

### 1b. Phạm vi hàng (bắt buộc, làm TRƯỚC khi so hình học)
- Đọc **toàn bộ** mail khách (mọi tin trong chuỗi, danh sách tệp đính kèm, câu hỏi chưa trả lời) và chạy `python -I "%USERPROFILE%\.claude\skills\ohta-check\kiem_pham_vi.py" <tệp text mail + bản vẽ>` (hoặc `--test` để tự kiểm). Mail ghi `切板注文` mà bản vẽ có thép hình / ống (`L75×…ヶ`, `FB…`, `STK…本`) → báo "nghi ngoài phạm vi" cho người dùng, **không** gộp vào kết luận "khớp".
- Với từng tấm trong CSV hỏi: mail có đặt dòng này không? Tấm nào chưa chắc → liệt kê riêng, chờ xác nhận phụ trách.
- Tệp gốc khách liệt kê mà không tải được (`.jww`, `.dwg`) → ghi "chưa đối chiếu bản gốc: <lý do>" trong bảng và tin Teams, không viết "OK" trọn vẹn.

### 2. Làm lại & đối chiếu
- Gói check gửi **trước khi CAP**: `<mã>-s.dxf`, `<mã>-番号.pdf`, `<mã>.csv` (chỉ khi đơn ghi Công ty (cấp 1)); đơn tham khảo thêm `-rp.csv` và `<mã>.pdf` tấm repeat. Không có file A / PDF CAP là đúng, không báo thiếu. Gói đơn GURO hoặc gói cũ có đủ CAP thì đối chiếu thêm tệp có.
- Đọc bản vẽ gốc (`131499.pdf` / `.dwg`), làm lại theo `ohta-doc` → `ohta-ve` → `lamdon cap-csv … --no-file-a --no-pdf` vào thư mục riêng.
- So sánh từng hạng mục giữa bài người làm và bản làm lại:
  - **File S (`0-KAKOU`):** số lượng `LINE` / `ARC` / `CIRCLE`, bán kính góc `R`, vị trí & kích thước lỗ, đường bẻ, dim so bản khách, không lẫn rác mẫu cũ.
  - **F-name:** `N=`, `M=`, `T=`, `Q=`, `Z=`.
  - **CSV:** mã tấm, số lượng `Q`, vật liệu `M`, độ dày `T`, kích thước `X × Y`, đơn giá `単価` (kiểm cả công ty tính giá).
  - **`-番号.pdf`:** đủ trang, đã đánh bango tấm (đơn triển khai mới: chữ đỏ, viền đỏ, nền trắng) và áp đủ ý trong `注意`.

### 3. Báo kết quả & nhắn lên Teams
- Trình bày bảng so sánh chi tiết cho người dùng (khớp / lệch / lưu ý nhỏ).
- Khi người dùng chốt, gửi tin vào chuỗi đơn trên Teams kèm tên model AI đang check (`[AI-<tên model>(<mức nỗ lực>)]`) và tag người triển khai:
  `cli-anything-ohta-teams.exe chat reply <mã> --text "[AI-<tên model>(<mức nỗ lực>)] <nội dung> @<tên người triển khai>" --tag "<tên người triển khai>" --json`

> **Bẻ đặc biệt:** tấm SUS dày **đúng 14**, bẻ L 90°, lỗ nằm trong vùng Lmin sát đường bẻ → đọc `ohta-lamdon/be-dac-biet/00-gioi-thieu.md` (khoảng 300 token) rồi gợi ý người dùng; chỉ mở file ca khi được đồng ý (đơn 131352).
