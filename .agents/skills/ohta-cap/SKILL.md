---
name: ohta-cap
description: >
  CAP một đơn OHTA: xuất <mã>.csv có tính giá + file A <mã>-A.dxf + <mã>.pdf từ <mã>-s.dxf, bằng ZWCAD riêng chạy thu nhỏ.
  Cũng xuất riêng CSV để gửi check (chưa phải CAP). Dùng khi người dùng bảo "CAP đơn <mã>", "xuất CSV / file A / PDF đơn …",
  "xuất lại CSV có tính tiền", hoặc sau ohta-ve trong ohta-lamdon (chỉ CSV).
---

# CAP đơn OHTA

Công cụ và luật chung: [cong-cu.md](../ohta-lamdon/cong-cu.md) — đọc trước; lệnh CLI ở [cong-cu-lenh.md](../ohta-lamdon/cong-cu-lenh.md), xem / sửa DXF ở [cong-cu-cad.md](../ohta-lamdon/cong-cu-cad.md) (mở khi cần). Cần `<mã>-s.dxf` (chưa có → làm ohta-ve trước).

Trước khi gửi check **chỉ xuất CSV**. CAP (đủ ba tệp) làm **sau khi người check đồng ý**, trước gửi hoàn thành.

## Công ty tính giá

Lấy từ cột **Công ty (cấp 1)** của đơn: dòng `Công ty (cấp 1): …` của `lamdon start <mã> --dry-run`. Truyền đúng tên đó cho lệnh xuất. Công ty có mục trong [cong-ty.md](../ohta-lamdon/cong-ty.md) → theo mục đó.
**Đơn có báo giá** (注意 `見積No…`, tệp khách có giá `@…` theo từng mục): **giá trong CSV lấy đúng giá đã báo khách cho từng tấm — không tính lại**: thêm `--gia-bao-gia "<tên tấm>=<giá>"` (mỗi tấm một cờ) vào `lamdon cap-csv`, rồi báo lại (người dùng chốt 30/11/2026, đơn 131498).

## CSV để gửi check

- Cột trống → **không xuất CSV**, không hỏi; báo người dùng một dòng.
- Có tên → `lamdon cap-csv <thư mục đơn> "<công ty>" --no-file-a --no-pdf`.
- Lệnh báo công ty chưa có trong database giá → dừng, nhờ người dùng thêm công ty vào database; thêm xong chạy lại.

Xong khi: `<mã>.csv` được ghi (mới hơn `-s.dxf`), hoặc đã báo vì sao không xuất. Lỗi đỏ → sửa bản vẽ, chạy lại ohta-ve.

## CAP

### 1. Công ty
Cột **Công ty (cấp 1)** có tên → dùng, không hỏi. Trống → `ai\tiep_nhan.json` đã có `cong_ty_gia` thì dùng; chưa có → tra trên web zumen `https://zume-n.com/freeword_search?query=<mã>&searchType=drawing&sort%5Btype%5D=created_at_desc` (trình duyệt đã đăng nhập, chờ bảng tải, cột Tên khách hàng; người dùng chốt 05/12/2026); không vào được thì hỏi người dùng (gợi ý chữ ở `cong_ty_cot`); người xác nhận → ghi `cong_ty_gia` (giữ các trường khác). Chưa xác nhận vẫn CAP: CSV không có giá, báo lại.
Xong khi: có tên công ty, hoặc người dùng chọn xuất không giá.

### 2. Xuất
Chạy `--xuat-don <thư mục đơn> "<công ty>"`. Đơn repeat một phần: CAP xong chạy lại `lamdon ref-build` để `<mã>.pdf` gộp cả tấm repeat. Đọc `#KQ` / `ai\xuat_don.json`: `loi` (lỗi đỏ chặn file A / PDF — sửa bản vẽ, chạy lại ohta-ve rồi CAP lại), `canh_bao` (giá), `file_a` / `pdf` có `(2)` là vì bản cũ đã sửa tay.
Xong khi: `thanh_cong: true`, hoặc lỗi còn lại cần người quyết.

### 3. Báo lại
Liệt kê: tấm (mã, M, T, Q, X × Y, giá), các tệp đã tạo, lỗi / cảnh báo còn lại.

## Chỉ bù A.dxf / PDF (không đụng CSV đã duyệt)

Chỉ thiếu `<mã>-A.dxf` hoặc `<mã>.pdf` (CSV đã được người check duyệt) → **không chạy lại cả bộ**:
- `lamdon cap-a <thư mục đơn>`: chỉ `<mã>-A.dxf`.
- `lamdon cap-pdf <thư mục đơn>`: chỉ `<mã>.pdf`. Đơn có tấm repeat thì tự gộp lại trang repeat (không cần chạy `ref-build` sau).

Hai lệnh không tính giá, không ghi data / CSV (chốt 02/12/2026). `send-done` và nút Gửi hoàn thành trong app cũng tự làm đúng việc này cho phần còn thiếu; `-s.dxf` mới hơn CSV / A / PDF thì hỏi người dùng chạy lại hay giữ nguyên (CLI: `--cap-lai` / `--giu-cu`). Menu chuột phải thư mục đơn có "Làm CAP" và "Xuất CSV…" (đơn Guro không có).

## Thứ tự trang trong `<mã>.pdf`

Tấm **gia công** đứng trước, tấm **đơn** sau. Tấm gia công = có cuộn, bẻ, M-タップ, sara (và pitchi, vát); tấm chỉ cắt và mở lỗ = tấm đơn. Đơn repeat một phần: tấm gia công (mới rồi repeat) → tấm đơn (mới rồi repeat). Không hỏi lại định nghĩa này.
