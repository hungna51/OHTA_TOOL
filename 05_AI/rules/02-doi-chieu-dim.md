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
9. **Dim đo tới giao điểm ảo (đơn 132166-1, 22/12/2026)**: góc đã bo R mà dim vẫn chạm giao điểm ảo của hai cạnh (đo trước khi bo) là cách vẽ bình thường của khách, đỉnh thật lệch giao điểm ảo là hệ quả của R. Không đặt thành câu hỏi Q: giữ theo DXF khách, chỉ ghi một dòng vào `ban_giao.md`. Chỉ hỏi khi DXF và PDF cho hai giá trị khác nhau.
9. **Dung sai (người dùng chốt 04/12/2026, đơn 131686):** gặp kích thước có dung sai (`1132 0/-2`, `12 +0.15/+0.05`) thì **lấy kích thước ở giữa** (1131, 12.1) và **áp thật vào hình** (`dinh`, `goc`, `lo`, `dim_khach`): phần chênh dồn vào **kích thước trong ngoặc** `( )` của chuỗi — đó là **kích thước tham khảo** (参考寸法, JIS Z 8317 / ISO 129): không có dung sai, chỉ là kết quả của các kích thước khác (tổng − các đoạn), người thiết kế cố ý để trong ngoặc để nó chịu sai lệch; các kích thước không ngoặc là kích thước chức năng, giữ đúng (131686: `(1051)`, `(990)` → 1050, 989; 40.5 và 71 giữ). Chuỗi không có kích thước trong ngoặc thì dồn vào đoạn giữa không mang chi tiết (khoét, vát, lỗ) và hỏi. Kích thước trong ngoặc cũng không dùng để kiểm hình (vd `(69)` 131686). Dim, F-name, CSV theo giá trị giữa. Ghi `dung_sai` thành "`<gốc>` → lấy giữa `<giá trị>`". Sau đó **báo lại người dùng để xác nhận** (một dòng mỗi kích thước: gốc, giá trị giữa, đoạn nào đã dời) — đưa vào câu hỏi xác nhận nếu đang hỏi. Chỉ ghi `dung_sai` mà không áp vào hình là chưa xử lý.

10. **Cấm làm tròn chữ dim (người dùng chốt 05/12/2026, đơn 131674):** chữ hiện trên dim phải đúng số đo tới 2 số lẻ (`dimdec=2`, `dimzin=8`): đo 148.36 thì hiện `148.36`, không được hiện `148` (lắp sẽ cấn tấm bên cạnh). Lỗi này xảy ra khi script tự thêm / dời dim mà ghi chữ vào block dim bằng tay hoặc không dựng lại block. **Không bao giờ truyền `dimrnd` vào override ezdxf, kể cả `dimrnd=0`**: ezdxf 1.4.4 hiểu `dimrnd=0` là làm tròn về số nguyên (148.36 → `148`) dù `dimdec=2` — đây là nguyên nhân lỗi 131674. Thêm / sửa dim bằng ezdxf thì luôn gọi `.render()` và không truyền `text=` số; dời chân dim xong phải dựng lại block (ZWCAD: `DIMREGEN` / chọn dim + `REGEN`). Trước khi báo xong chạy `kiem_chu_dim.py` (dưới), còn dòng `CHU DIM LAM TRON` thì chưa được gửi check.

## Công cụ kiểm tự động

`~\.claude\skills\ohta-ve\kiem_chu_dim.py <tệp.dxf>` so chữ đang hiện của mọi dim trên `1-SUNPOU` / `1-XY` với số đo thật; in `CHU DIM LAM TRON <handle>` cho dim bị làm tròn hoặc hỏng (vd đo 0 mà hiện 50), mã thoát 1 khi còn lỗi. Dim có chữ ghi đè (`text` khác `<>`) không xét.


`~\.claude\skills\ohta-ve\kiem_dim.py <ban_ve.dxf> <goc.dxf> <xmin> <xmax> <ymin> <ymax>` so từng dim của tấm mình với dim DXF khách, theo gốc trái dưới của tấm: giá trị, hướng đo, phía đặt đường dim, hai chân dim (dim Ø / R so tâm). In `khop` / `LAM TRON KHAC` / `SAI VI TRI` / `THIEU` / `DU`.

- Khung là **khung bao sát viền tấm** trên DXF khách, cùng cỡ với viền `0-KAKOU` (lệch ≤ 0.05). Dim khách được tính khi có điểm đo nằm trong khung.
- Mã thoát: 0 đạt; 1 còn `SAI VI TRI` / `THIEU` / `DU`; 2 không kiểm được vị trí (khung lệch cỡ, hình khách xoay / trải phẳng khác) — lúc đó chỉ so giá trị.
- Chưa kiểm: thứ tự hàng cùng một phía, vị trí dim góc, chữ gõ đè lên dim → vẫn xem bằng mắt.
- `python -I kiem_dim.py --test` tự kiểm công cụ.
- Chạy cho từng tấm; `SAI VI TRI` → dời dim (hoặc hình khách đang lật so với bản mình), `THIEU` → thêm dim, `DU` → xem lại (có thể dim chuỗi thừa).
- DXF khách đôi khi ghi chữ dim đè số đo (ví dụ đo `220.39` nhưng chữ `220.44`): khi `THIEU` / `DU` chỉ lệch kiểu này thì đối chiếu bằng PDF khách, ghi lại và báo người dùng thay vì sửa mù.
