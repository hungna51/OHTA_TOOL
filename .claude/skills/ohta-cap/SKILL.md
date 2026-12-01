---
name: ohta-cap
description: >
  CAP một đơn OHTA: xuất <mã>.csv có tính giá + file A <mã>-A.dxf + <mã>.pdf từ <mã>-s.dxf, bằng ZWCAD riêng chạy thu nhỏ.
  Dùng khi người dùng bảo "CAP đơn <mã>", "xuất CSV / file A / PDF đơn …", "xuất lại CSV có tính tiền", hoặc sau ohta-ve trong ohta-lamdon.
---

# CAP đơn OHTA

Công cụ và luật chung: [cong-cu.md](../ohta-lamdon/cong-cu.md) — đọc trước; lệnh CLI ở [cong-cu-lenh.md](../ohta-lamdon/cong-cu-lenh.md), xem / sửa DXF ở [cong-cu-cad.md](../ohta-lamdon/cong-cu-cad.md) (mở khi cần). Cần `<mã>-s.dxf` (chưa có → làm ohta-ve trước).

### 1. Công ty tính giá
`ai\tiep_nhan.json` đã có `cong_ty_gia` → dùng luôn; công ty có trong [cong-ty.md](../ohta-lamdon/cong-ty.md) → ghi và dùng tên ở đó, không hỏi. Chưa có → hỏi người dùng tên công ty (gợi ý chữ ở `cong_ty_cot` nếu có); người xác nhận → ghi `cong_ty_gia` (giữ các trường khác). Chưa xác nhận vẫn xuất: CSV không có giá, báo lại.
**Đơn có báo giá** (注意 `見積No…`, tệp khách có giá `@…` theo từng mục): công ty tính giá = tên khách trên báo giá, và **giá trong CSV lấy đúng giá đã báo khách cho từng tấm — không tính lại** (giá đó đã báo khách). Chạy `lamdon cap-csv … --gia-bao-gia "<tên tấm>=<giá>"` (mỗi tấm một cờ) để CSV có đúng giá báo, rồi báo lại (người dùng chốt 30/11/2026, đơn 131498).
Xong khi: có tên công ty người đã xác nhận, hoặc người dùng chọn xuất không giá.

### 2. Xuất
Chạy `--xuat-don <thư mục đơn>`. Đọc `#KQ` / `ai\xuat_don.json`: `loi` (lỗi đỏ chặn file A / PDF — sửa bản vẽ, chạy lại ohta-ve rồi CAP lại), `canh_bao` (giá), `file_a` / `pdf` có `(2)` là vì bản cũ đã sửa tay.
Xong khi: `thanh_cong: true`, hoặc lỗi còn lại cần người quyết.

### 3. Báo lại
Liệt kê: tấm (mã, M, T, Q, X × Y, giá), các tệp đã tạo, lỗi / cảnh báo còn lại.
