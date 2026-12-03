# Ca: SUS304 t14, lỗ dài sát đường bẻ biến dạng — đơn 131352

Chỉ mở khi người dùng đã đồng ý áp ca này. Điều kiện: SUS dày đúng 14, bẻ L 90°, lỗ trong vùng Lmin.

## Đơn
- 131352, khách 阪和工材 四国 (見積No 081009-11 mục 5, PL14 @7.910 ×1), 注意: 国産材指定, 曲げキズノークレーム.
- Bản vẽ khách: L-470×50×60×14, SUS304 No.1, 1 cái; lỗ 18×35 cách mép 22,5; lỗ 12×30 cách mép chân 50 là 20.
- Người hướng dẫn: a Trác (ドー・フー・チャック), người làm: Bùi Văn Lộc. Ngày chốt: 01/12/2026.

## Vấn đề
Lỗ dài 12×30 nằm gần đường bẻ nên biến dạng sau khi bẻ; không tính delta theo cách thông thường được.

## Cách làm (a Trác chốt)
1. Bẻ thử tấm 60×100 (`131352-tam-thu-081130-4.dxf`): bẻ ở giữa (50 + 50); chân có lỗ có đường cắt thừa cách đầu 7, tâm lỗ cách đường cắt 20; mép phải có chấm cắt 12,8.
2. Chân có lỗ: **dùng nguyên số liệu tấm thử** (50 phẳng gồm 7 thừa, lỗ 12×30, tâm lỗ cách đường cắt 20). Bẻ xong cắt bỏ 7.
3. Chân còn lại: kéo dài tuỳ ý. Delta lấy từ tấm thử: ngoài 66 − phẳng 50 = **16**. Chân dài phẳng = kích thước ngoài − 16.
4. Nhãn V: `V=63` (V của dao, a Trác khoanh tròn V63).

## Số liệu đơn 131352
| Hạng mục | Giá trị |
|---|---|
| Kích thước ngoài | 470 (chân dài) × 50 (chân có lỗ) × 60 rộng |
| Chân dài phẳng | 470 − 16 = 454 |
| Chân có lỗ phẳng | 50 (gồm 7 thừa) |
| Tổng dài phẳng | 504 × 60 |
| Lỗ 12×30 | tâm cách đường cắt 20, đường cắt cách đầu 7 |
| Lỗ 18×35 | cách mép 22,5, giữa bề rộng (30/30) |
| CSV | 504×60, 曲げ có, SL 1 |

## Ảnh
- `anh/131352-pdf-huong-dan-a-trac.png` — hình phác của a Trác: 50 kéo dài được, 50 theo tấm thử, 66 ngoài, phần thừa, V63.
- `anh/131352-ban-ve-khach.png` — bản vẽ khách L-470×50×60×14.
- `anh/131352-ban-ve-lai.png` — bản vẽ đã làm (dim 454 / 50 / 20 / 7 / 470).

## Chưa kiểm chứng
Delta 16 suy từ hình phác tay (66 − 50), chưa có số đo bẻ thực. Ca khác phải có tấm thử riêng của người bẻ, không suy từ ca này cho vật liệu hay độ dày khác.
