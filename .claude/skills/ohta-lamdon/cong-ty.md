# Rule riêng theo công ty khách

Mỗi công ty một mục `##`, tên đúng như khách ghi trên đơn đặt hàng. Rule ở đây thắng luật chung; 注意 của đơn thắng rule ở đây. Chỉ thêm điều người dùng đã chốt, kèm ngày và đơn.

## 三共機械工業 (株式会社三共機械工業)

- **Tên tấm** (`N=` của F-name, CSV, tem trên `<mã>-番号.pdf`) = `<mã đơn>-<mã khách>`, mã khách là số trong vòng tròn trên bản vẽ / cột 品名: mục 231 của đơn 131486-1 → `131486-1-231`, mục 331-A → `131486-1-331-A`. Không đánh `<mã>-1, -2…` (30/11/2026, đơn 131486-1).
  Lệnh vẽ hiện tự đặt `<mã>-n`: phải đổi sang tên trên trước khi CAP.
- **Công ty tính giá** (`cong_ty_gia`): `三共機械工業` (30/11/2026, đơn 131486-1).

## 正坂工業 (正坂工業有限会社)

- **Công ty tính giá** (`cong_ty_gia`): `正坂工業` — tên khách trên báo giá (30/11/2026, đơn 131498).
- Đơn theo báo giá (`見積No`): giá CSV = đúng giá @ đã báo cho từng mục, không tính lại (luật chung ở ohta-cap bước 1).
