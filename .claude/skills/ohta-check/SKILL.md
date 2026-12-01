---
name: ohta-check
description: >
  Kiểm tra và đối chiếu một đơn OHTA đã có người triển khai: tải bản vẽ gốc, làm lại để đối chiếu với gói check của người làm
  (CSV, F-name, file A, PDF, -番号.pdf, 注意), rồi nhắn kết quả (OK / cần sửa) vào chuỗi đơn trên Teams có tag người làm.
  Dùng khi người dùng bảo "kiểm tra đơn <mã>", "check đơn … đã có … làm rồi", hoặc "so sánh bài của …".
---

# Check đơn OHTA

Công cụ và luật chung: [cong-cu.md](../ohta-lamdon/cong-cu.md) — đọc trước; lệnh CLI ở [cong-cu-lenh.md](../ohta-lamdon/cong-cu-lenh.md), xem / sửa DXF ở [cong-cu-cad.md](../ohta-lamdon/cong-cu-cad.md) (mở khi cần).

### 1. Lấy thông tin đơn & bài của người làm
- Chạy `cli-anything-ohta-teams.exe orders get <mã> --json` để xem `注意`, `NGƯỜI TRIỂN KHAI`, `TRẠNG THÁI`.
- Tải bản vẽ gốc (`files download <mã> --out-dir "<thư mục>\ai\goc" --json`) và đọc hội thoại (`chat read <mã> --json`).
- Lấy gói check của người làm (từ thư mục đơn hoặc tệp `.zip` người dùng tải từ tin nhắn Teams), giải nén vào thư mục riêng (ví dụ `DTK\<mã>_tuan`) để không ghi đè bài cũ.

### 2. Làm lại & đối chiếu
- Đọc bản vẽ gốc (`131499.pdf` / `.dwg`), làm lại theo `ohta-doc` → `ohta-ve` → `ohta-cap` (hoặc `lamdon cap-csv`) vào thư mục riêng.
- So sánh từng hạng mục giữa bài người làm và bản làm lại:
  - **CSV:** mã tấm, số lượng `Q`, vật liệu `M`, độ dày `T`, kích thước `X × Y`, đơn giá `単価`.
  - **F-name:** `N=`, `M=`, `T=`, `Q=`, `Z=`.
  - **File A (`0-KAKOU`):** số lượng `LINE` / `ARC` / `CIRCLE`, bán kính góc `R`, vị trí & kích thước lỗ, kiểm xem `-S.dxf` có lẫn rác mẫu cũ không.
  - **PDF & `-番号.pdf`:** đủ trang, dim rõ ràng, đã đánh bango tấm (đơn triển khai mới: chữ đỏ, viền đỏ, nền trắng) và áp đủ ý trong `注意`.

### 3. Báo kết quả & nhắn lên Teams
- Trình bày bảng so sánh chi tiết cho người dùng (khớp / lệch / lưu ý nhỏ).
- Khi người dùng chốt, gửi tin vào chuỗi đơn trên Teams kèm tên model AI đang check (`[AI-<tên model>(<mức nỗ lực>)]`) và tag người triển khai:
  `cli-anything-ohta-teams.exe chat reply <mã> --text "[AI-<tên model>(<mức nỗ lực>)] <nội dung> @<tên người triển khai>" --tag "<tên người triển khai>" --json`
