---
name: ohta-cap
description: >
  CAP một đơn OHTA: xuất <mã>.csv có tính giá + file A <mã>-A.dxf + <mã>.pdf từ <mã>-s.dxf, bằng ZWCAD riêng chạy thu nhỏ.
  Cũng xuất riêng CSV để gửi check (chưa phải CAP). Dùng khi người dùng bảo "CAP đơn <mã>", "xuất CSV / file A / PDF đơn …",
  "xuất lại CSV có tính tiền", "tính tiền đơn … theo phiếu / giá vật liệu", hoặc sau ohta-ve trong ohta-lamdon (chỉ CSV).
---

> Đường dẫn `OHTA_TOOL\…` tính từ thư mục chứa `.claude\skills` gốc. Skill cài bằng liên kết thì lấy nó từ `(Get-Item ~\.claude\skills\ohta-lamdon).Target` (PowerShell), bỏ phần `\.claude\skills\ohta-lamdon`.

# CAP đơn OHTA

Công cụ và luật chung: [cong-cu.md](../ohta-lamdon/cong-cu.md) — đọc trước; lệnh CLI ở [cong-cu-lenh.md](../ohta-lamdon/cong-cu-lenh.md), xem / sửa DXF ở [cong-cu-cad.md](../ohta-lamdon/cong-cu-cad.md) (mở khi cần). Cần `<mã>-s.dxf` (chưa có → làm ohta-ve trước).

Trước khi gửi check **chỉ xuất CSV**. CAP (đủ ba tệp) làm **sau khi người check đồng ý**, trước gửi hoàn thành.

## Công ty tính giá

Lấy từ cột **Công ty (cấp 1)** của đơn: dòng `Công ty (cấp 1): …` của `lamdon start <mã> --dry-run`. Truyền đúng tên đó cho lệnh xuất. Công ty có mục trong [cong-ty.md](../ohta-lamdon/cong-ty.md) → theo mục đó.
**Đơn có báo giá** (注意 `見積No…`, tệp khách có giá `@…` theo từng mục): **giá trong CSV lấy đúng giá đã báo khách cho từng tấm — không tính lại**: thêm `--gia-bao-gia "<tên tấm>=<giá>"` (mỗi tấm một cờ) vào `lamdon cap-csv`, rồi báo lại (người dùng chốt 30/11/2026, đơn 131498).

## Giá theo tổng tiền vật liệu mua riêng

Phụ trách gửi phiếu mua vật liệu riêng cho đơn (母材発注, "dùng hết cả tấm", vật liệu chỉ dùng cho đơn này), hoặc vật liệu không có giá trong database (vd `磨き材SS相当`, SS400 t28 đơn giá 0) → **không** để công cụ tự tính theo bảng giá: tính VL/tấm rồi cho công cụ áp luật đặt ngoài (bước 3–4) (người dùng chốt 16/12/2026, đơn 131353-1-1, 131355-3):

1. **Tiền VL mỗi độ dày** = cộng các dòng phiếu cùng độ dày; tính **hết** vào đơn, kể cả phần thừa.
2. **Chia cho từng tấm theo cân nặng** của các tấm cùng độ dày: `kg = (X+10) × (Y+10) × T × 7.85 / 1 000 000`; VL/tấm = tiền VL độ dày × kg tấm / tổng (kg tấm × Q). Tấm to chịu nhiều hơn, tấm cùng cỡ bằng nhau. Không chia một đơn giá/kg chung cho mọi độ dày, không chia đều theo số tấm.
3. **Giá tấm (luật đặt ngoài, người dùng chốt 21/12/2026, đơn 132026)**: tổng = VL/tấm × hệ số + cắt + gia công (lỗ, tappu, bẻ…); nếu VL/tấm (chưa nhân hệ số) ÷ tổng > 55 % (thép, không phải SUS) → giá = VL/tấm × 20/11; inox SUS > 68 % → VL/tấm × 25/17; còn lại = tổng; **làm tròn LÊN** 10 yên. Hệ số: **1.3 thép đen** (SS, SPHC, SPCC, BON, 縞板…), **1.2 inox SUS, nhôm A…, đồng CU/C1/C2**. Khác vật liệu có giá trong database: hệ số cố định 1.2/1.3 (không lấy hệ số ưu đãi) và làm tròn lên.
4. Ghi VL/tấm vào cột `Tien vat lieu(nhap san)` của `data\<mã>-data.csv` (Gia bao gia trống, Gia tay 0) rồi chạy `lamdon cap-csv <thư mục đơn> "<công ty>" --no-file-a --no-pdf` — công cụ tự áp bước 3. Chỉ dùng `--gia-bao-gia "<tấm>=<giá>"` khi cần ép giá (công ty chưa có trong database giá → truyền một công ty không ưu đãi, không đặc biệt; giá tay nên tên công ty không ảnh hưởng).
5. Tin gửi phụ trách ghi rõ từng bước: tiền VL từng độ dày, công thức kg, tổng kg, VL/tấm × hệ số + cắt + gia công, tỷ lệ VL, giá (× 20/11 nếu > 55 % thép, × 25/17 nếu > 68 % SUS) × Q, tổng đơn.

Ví dụ 132026-1 (SUS304 t19, 1335×480, Q1, phiếu 100,320 yên): tổng ≥ 100,320 × 1.2 = 120,384 → 100,320 ÷ tổng > 68 % (SUS) → 100,320 × 25/17 = 147,529 → **147,530**/tấm.
Phiếu có giá lệch cột / vô lý theo kg (đơn 131353-1-1: giá đúng ghi ở cột 備考 bên phải) → hỏi phụ trách, không tự đoán.

## Vật liệu đặt ngoài theo đơn giá/kg (bảng giá thiếu giá hoặc phiếu đã đặt cả bộ)

Phụ trách ghi **đơn giá/kg** của vật liệu đặt ngoài (vd 760 ¥/kg SUS304 2B) cho các tấm **chưa có báo giá** — tấm khách đã báo giá giữ nguyên, không đụng (người dùng chốt 18/12/2026, đơn 131532, 131976):

1. VL thô tấm = `(X+10) × (Y+10) × T × tỷ trọng / 1 000 000` × đơn giá/kg (chưa nhân hệ số; công cụ nhân 1.2 / 1.3). Tỷ trọng theo bảng giá (SUS 8, A5052 2.52).
2. Giá tấm theo **luật đặt ngoài** (mục trên, bước 3): VL thô ÷ (VL × hệ số + cắt + gia công) > 55 % thép → × 20/11, > 68 % SUS → × 25/17, còn lại = tổng; làm tròn LÊN 10 yên.
3. Cách làm nhanh: ghi VL thô vào cột `Tien vat lieu(nhap san)` của `data\<mã>-data.csv` (Gia bao gia trống, Gia tay 0), chạy `lamdon cap-csv`; công cụ tính hệ số, cắt / bẻ / lỗ và luật 55 % / 68 %. Công cụ đã làm tròn lên, không cần đặt lại giá.
4. Phiếu mua cả bộ mà một phần tấm đã báo giá → chỉ tính tấm mới theo đơn giá/kg, **không** chia tổng tiền phiếu cho các tấm mới.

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
