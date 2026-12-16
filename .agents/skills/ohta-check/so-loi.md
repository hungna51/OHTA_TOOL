# Sổ lỗi đã xảy ra

Ghi mỗi lỗi **đã thoát tới khách** (xưởng gia công, khách đặt hàng). Lỗi bắt được trước khi giao chỉ cần thêm vào [checklist-loi.md](checklist-loi.md). Mỗi dòng một lỗi; chưa biết thì ghi `chưa rõ`, không đoán.

## Cột

| Cột | Nội dung |
|---|---|
| Mã đơn / tấm | Ví dụ `131355-3-011-2` |
| Lỗi | Một câu: cái gì sai, đúng ra là bao nhiêu |
| Yêu cầu bị vi phạm | Trích tài liệu khách, chỗ nào |
| Khâu bắt | `check` / `xưởng` / `sau giao` |
| Hậu quả | Số tấm hỏng, vật liệu bỏ, phí; `chưa rõ` nếu chưa biết |
| Nguyên nhân trực tiếp | Người làm sai gì |
| Vì sao check không bắt | `thiếu mục checklist` / `có mục nhưng bỏ sót` / `công cụ không kiểm` |
| Đã sửa | File sửa đã gửi chưa, khách xác nhận bỏ file cũ chưa |
| Đã quét đơn khác | Đơn cùng người làm hoặc cùng kiểu tấm đã rà chưa |
| Đóng | Ngày đóng, hoặc điều kiện còn thiếu |

## Khi nào viết 8D đầy đủ

Chỉ khi một trong hai: lỗi gây hỏng vật liệu / gia công lại, hoặc cùng nguyên nhân xuất hiện lần thứ hai. Còn lại một dòng trong bảng là đủ.

## Lỗi

| Mã đơn / tấm | Lỗi | Yêu cầu bị vi phạm | Khâu bắt | Hậu quả | Nguyên nhân trực tiếp | Vì sao check không bắt | Đã sửa | Đã quét đơn khác | Đóng |
|---|---|---|---|---|---|---|---|---|---|
| 131355-3-011-2 | Dài trải ghi 1665.94, đúng 1837.44 (lệch khoảng 10%) | 材料表 khách: 150×1850 | xưởng, sau khi cắt | 1 tấm cắt sai, phôi ngắn khoảng 170 mm, cắt lại; vật liệu và phí chưa rõ | Lấy dây cung thay vì dài cung | thiếu mục checklist (mục dài trải so 材料表 chưa có lúc check); công cụ `kiem_dim.py` không kiểm dài trải | File sửa đã gửi xưởng; xưởng bỏ file cũ và cắt lại chưa xác nhận | chưa; cần rà đơn lốc khác của cùng người làm | chưa đóng: cần xác nhận xưởng, rà đơn cũ, kiểm tự động |
