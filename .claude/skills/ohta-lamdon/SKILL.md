---
name: ohta-lamdon
description: >
  Làm một đơn gia công tấm OHTA từ đầu tới cuối trong Claude Code, thay các phòng AI của OhtaTeams:
  đọc (ohta-doc) → đối chiếu đơn tham khảo nếu có (ohta-thamkhao) → vẽ (ohta-ve) → CAP (ohta-cap) → gửi check (ohta-gui).
  Dùng khi người dùng giao "làm đơn <mã>", "đọc và làm đơn …".
---

# Làm đơn OHTA

Lệnh tổng: chạy lần lượt các skill dưới; mỗi skill có bước và điều kiện xong riêng. Công cụ chung: [cong-cu.md](cong-cu.md).

1. **ohta-doc** — tệp khách → `--nhan-don` (in cột 注意) → đọc bản vẽ, hỏi người dùng Q1, Q2… → `ai\chi_tiet.json`.
   Sang bước 2 khi: không còn ô đoán mà chưa hỏi, mọi ý trong 注意 đã áp hoặc đã hỏi.
   注意 nêu mã đơn cũ (参考…, … 図面参考, リピート…) → chạy **ohta-thamkhao** trước bước 2. Đơn repeat hoàn toàn: xong ohta-thamkhao thì sang thẳng bước 4.
2. **ohta-ve** — `--ve-lai` → tự kiểm từng hình.
   Sang bước 3 khi: mọi tấm vẽ được, khớp bản vẽ khách, không còn 🔴, **và đã làm xong checklist dim của ohta-ve cho từng tấm (bảng đối chiếu dim khách ↔ dim mình: đủ số lượng, đúng giá trị, đúng hàng)**.
3. **ohta-cap** — chốt công ty tính giá → `--xuat-don` → CSV có giá + file A + PDF.
   Lỗi đỏ → quay lại bước 2. Sang bước 4 khi: `thanh_cong: true`.
   **Luôn tạo / đánh bango `<mã>-番号.pdf`** (nếu chưa có thì tạo từ PDF khách; đơn triển khai mới dùng **chữ đỏ, viền đỏ, nền trắng**, đóng ở dòng tấm trên đơn đặt hàng và cạnh từng tấm trên trang bản vẽ, chú ý xử lý đúng góc xoay trang PDF; **tuyệt đối không để tem bango che thông tin của tấm (vật liệu, chiều dày, số lượng, kích thước) hay chú thích của khách**, đặt xong phải mở ảnh/PDF kiểm tra lại; nếu tệp gốc đang mở bị khóa thì ghi bản `(2)`).
4. **Báo lại** — tấm (mã, M, T, Q, X × Y), tệp đã tạo, lỗi / cảnh báo còn lại, chỗ đã đoán, và **từng ý của 注意 đã áp ra sao**.
5. **ohta-gui** — chỉ khi người dùng bảo gửi.

Ghi đè `-番号.PDF` đã có bản người sửa — chỉ làm khi người dùng bảo.
Xong khi: thư mục đơn có CAP do lệnh xuất tạo và `ai\xuat_don.json` ghi `"thanh_cong": true`; đơn repeat hoàn toàn thì có `-rp.csv`, `.pdf`, `-番号.PDF` do `ref-build` tạo — hoặc người dùng đã nhận danh sách lỗi còn lại kèm lý do.
