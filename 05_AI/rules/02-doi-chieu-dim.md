# Đối chiếu dim với bản vẽ khách (bắt buộc, bài học đơn 131465-1)

Người check (Khải) đã bắt lỗi dim hai lần ở đơn 131465-1 (thiếu dim, sai vị trí, dim chuỗi thừa). Mọi đơn vẽ DXF từ bản khách phải qua các bước sau trước khi CAP / gửi check.

## Quy tắc

1. **Đủ dim**: mỗi dim hiện trên bản vẽ khách (PDF / DXF) phải có đúng một dim tương ứng trên tấm của mình; không bỏ hàng dim nào (nhất là hàng dưới / hàng phụ).
2. **Đúng giá trị**: lấy số từ DXF khách (không làm tròn); nếu PDF khách làm tròn khác số đo thực thì ghi nhận và báo người dùng.
3. **Đúng hàng / vị trí**: dim nằm cùng phía (trên, dưới, trái, phải) tấm như bản khách. Không tự gộp / tách chuỗi dim, không thêm dim bản khách không có (ví dụ chênh tâm hai lỗ `13.03`).
4. **Tấm 2 lỗ lệch tâm**: mỗi lỗ một hàng X riêng, mỗi hàng đủ 2 đoạn `0 → tâm lỗ` và `tâm lỗ → mép đối diện`; lỗ trên ở hàng trên tấm, lỗ dưới ở hàng dưới tấm.
5. **Tấm gương** (đối xứng) phải dim lại theo bản khách của chính tấm đó, không copy từ tấm kia.
6. **Một kiểu dim**: dimstyle `ISO-26`, `dimdec=2`, `dimzin=8`, cùng `dimscale` với toàn đơn.
7. **Đồng bộ nơi lưu**: sửa `ai\ban_ve\<mã>-n.dxf` xong phải gom lại vào `<mã>-s.dxf` (rồi CAP lại CSV / file A / PDF), không để hai nơi lệch nhau.
8. **Xem lại ảnh PDF** từng tấm so với bản khách trước khi báo; báo người dùng bảng đối chiếu (khớp / làm tròn khác / khác).

## Công cụ kiểm tự động

`.claude\skills\ohta-ve\kiem_dim.py <ban_ve.dxf> <goc.dxf> <xmin> <xmax> <ymin> <ymax>` so từng dim của tấm mình với dim DXF khách, theo gốc trái dưới của tấm: giá trị, hướng đo, phía đặt đường dim, hai chân dim (dim Ø / R so tâm). In `khop` / `LAM TRON KHAC` / `SAI VI TRI` / `THIEU` / `DU`.

- Khung là **khung bao sát viền tấm** trên DXF khách, cùng cỡ với viền `0-KAKOU` (lệch ≤ 0.05). Dim khách được tính khi có điểm đo nằm trong khung.
- Mã thoát: 0 đạt; 1 còn `SAI VI TRI` / `THIEU` / `DU`; 2 không kiểm được vị trí (khung lệch cỡ, hình khách xoay / trải phẳng khác) — lúc đó chỉ so giá trị.
- Chưa kiểm: thứ tự hàng cùng một phía, vị trí dim góc, chữ gõ đè lên dim → vẫn xem bằng mắt.
- `python -I kiem_dim.py --test` tự kiểm công cụ.
- Chạy cho từng tấm; `SAI VI TRI` → dời dim (hoặc hình khách đang lật so với bản mình), `THIEU` → thêm dim, `DU` → xem lại (có thể dim chuỗi thừa).
- DXF khách đôi khi ghi chữ dim đè số đo (ví dụ đo `220.39` nhưng chữ `220.44`): khi `THIEU` / `DU` chỉ lệch kiểu này thì đối chiếu bằng PDF khách, ghi lại và báo người dùng thay vì sửa mù.
