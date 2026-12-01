---
name: ohta-lamdon
description: >
  Làm một đơn gia công tấm OHTA từ đầu tới cuối trong Claude Code, thay các phòng AI của OhtaTeams, chia thành các khối
  chạy bằng subagent riêng để không dồn ảnh / văn bản đã đọc vào một hội thoại:
  nhận đơn → đọc (ohta-doc) → hỏi-đáp → tham khảo (ohta-thamkhao) → vẽ + tự kiểm (ohta-ve) → CAP (ohta-cap) → gửi check (ohta-gui).
  Dùng khi người dùng giao "làm đơn <mã>", "đọc và làm đơn …".
---

# Làm đơn OHTA

Hội thoại chính chỉ **điều phối**: gọi từng khối bằng Agent, đọc báo cáo ngắn, hỏi người dùng, chuyển khối. Không tự đọc ảnh bản vẽ ở hội thoại chính. Luật chung: [cong-cu.md](cong-cu.md).

## Bảng khối (model / mức chỉ áp cho Claude Code — Agent `model`, `effort`)

| # | Khối | Skill | Chạy ở | Model | Mức |
|---|---|---|---|---|---|
| 1 | Nhận đơn | `--nhan-don`, tải tệp, xuất `ai\doc_text.md` | subagent | haiku | low |
| 2 | Đọc bản vẽ | ohta-doc bước 2–3 → `chi_tiet.json` nháp + danh sách Q | subagent | sonnet | medium |
| 3 | Hỏi-đáp | hỏi người dùng, ghi `ai\hoi_dap.json`, chốt `chi_tiet.json` | hội thoại chính | giữ nguyên | giữ nguyên |
| 4 | Tham khảo | ohta-thamkhao (chỉ khi 注意 có mã đơn cũ) | subagent | sonnet | medium |
| 5a | Vẽ | ohta-ve: `--ve-lai`, đọc dòng `@`, sửa `chi_tiet.json` khi lỗi | subagent | sonnet | low |
| 5b | Tự kiểm hình + dim | ohta-ve: checklist dim, `kiem_dim.py`, xem ảnh render; chỉ đề xuất sửa | subagent (đơn > 6 tấm: mỗi nhóm ≤ 6 tấm một subagent) | sonnet | medium |
| 6 | CAP + 番号 | ohta-cap + tem bango | subagent | haiku | medium |
| 7 | Báo + gửi | báo lại, ohta-gui khi người dùng bảo gửi | hội thoại chính | giữ nguyên | giữ nguyên |

Đổi model / mức: sửa bảng này, không ghi cứng trong skill con. Khối tự kiểm (5b, 6) không đạt 2 lần liên tiếp → chạy lại **một** lần với model lên một bậc (haiku → sonnet → opus), trần là **opus, mức medium** (không lên cao hơn), rồi mới báo người dùng.

## Bàn giao giữa khối (thay cho context)

- Mỗi subagent **bắt đầu** bằng đọc `ai\ban_giao.md` + `ai\chi_tiet.json` (+ `ai\doc_text.md`, `ai\hoi_dap.json` nếu có); **không** đọc lại bản vẽ khách trừ khối 2 và chỗ `khong_chac`.
- Mỗi subagent **kết thúc** bằng ghi một mục `## Khối <số>` vào `ai\ban_giao.md` (tệp đã tạo, việc dở, câu hỏi; cả tệp ≤ 40 dòng, cũ thì gộp lại) và trả hội thoại chính **≤ 10 dòng**: xong / chưa, tệp tạo, lỗi, câu hỏi. Không dán JSON, bảng dài hay ảnh vào báo cáo.
- `ai\hoi_dap.json`: mỗi mục `{q, de_xuat, tra_loi, ngay}`. Câu đã có `tra_loi` thì không hỏi lại ở bất kỳ khối nào; khi gửi check, chép sang `hoi_dap` của `chi_tiet.json`.
- Prompt gọi subagent: tên skill cần đọc, thư mục đơn, số khối, "đọc ban_giao.md trước, ghi ban_giao.md sau". Không dán lại nội dung skill.

## Thứ tự

1. **Khối 1** → báo dòng `注意 (Chú ý) của đơn: …` nguyên văn.
2. **Khối 2** → trả danh sách Q (kèm đáp án đề xuất). Không còn ô đoán mà chưa hỏi.
3. **Khối 3** (hội thoại chính): hỏi theo vòng, ghi `hoi_dap.json`; nếu Q làm đổi dữ liệu thì gọi lại khối 2 với đáp án để chốt `chi_tiet.json`.
4. 注意 nêu mã đơn cũ (参考…, … 図面参考, リピート…) → **khối 4** trước khối 5. Đơn repeat hoàn toàn: xong khối 4 sang thẳng khối 7.
5. **Khối 5a** rồi **5b**. 5b còn 🔴 / `THIEU` / `DU` → quay 5a (tối đa 2 vòng), hết vòng thì báo người dùng.
6. **Khối 6**: lỗi đỏ → quay 5a. Xong khi `thanh_cong: true`.
   **Luôn tạo / đánh bango `<mã>-番号.pdf`** (nếu chưa có thì tạo từ PDF khách; đơn triển khai mới dùng **chữ đỏ, viền đỏ, nền trắng**, đóng ở dòng tấm trên đơn đặt hàng và cạnh từng tấm trên trang bản vẽ, chú ý xử lý đúng góc xoay trang PDF; **tuyệt đối không để tem bango che thông tin của tấm (vật liệu, chiều dày, số lượng, kích thước) hay chú thích của khách**, đặt xong phải mở ảnh/PDF kiểm tra lại; nếu tệp gốc đang mở bị khóa thì ghi bản `(2)`).
7. **Khối 7** — báo lại: tấm (mã, M, T, Q, X × Y), tệp đã tạo, lỗi / cảnh báo còn lại, chỗ đã đoán, và **từng ý của 注意 đã áp ra sao**. **ohta-gui** chỉ khi người dùng bảo gửi.

Ghi đè `-番号.PDF` đã có bản người sửa — chỉ làm khi người dùng bảo.
Xong khi: thư mục đơn có CAP do lệnh xuất tạo và `ai\xuat_don.json` ghi `"thanh_cong": true`; đơn repeat hoàn toàn thì có `-rp.csv`, `.pdf`, `-番号.PDF` do `ref-build` tạo — hoặc người dùng đã nhận danh sách lỗi còn lại kèm lý do.
