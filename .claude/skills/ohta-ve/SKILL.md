---
name: ohta-ve
description: >
  Vẽ lại DXF trải phẳng các tấm của một đơn OHTA từ ai\chi_tiet.json, gom <mã>-s.dxf và tự kiểm hình so với bản vẽ khách.
  Dùng khi người dùng bảo "vẽ lại đơn <mã>", "vẽ đơn …", hoặc sau ohta-doc trong ohta-lamdon.
---

# Vẽ đơn OHTA

Công cụ và luật chung: [cong-cu.md](../ohta-lamdon/cong-cu.md) — đọc trước. Cần `ai\chi_tiet.json` (chưa có → làm ohta-doc trước).

Chạy `--ve-lai <thư mục đơn>`. Đọc mọi dòng `@`; xem từng `ai\ban_ve\<mã>-n.png` so với bản vẽ khách: viền, lỗ, dim, F-name (M / Z đúng bảng, cỡ chữ theo cỡ tấm). Sai → sửa `chi_tiet.json` (hoặc mẫu vẽ) rồi chạy lại.
`<mã>-s.dxf` đã sửa tay → bản gom mới nằm ở `(2)`; báo người dùng, không ghi đè.

Xong khi: mọi tấm vẽ được (không dòng lỗi), mọi hình khớp bản vẽ khách, luật không còn vấn đề 🔴.
