---
name: ohta-hoi
description: >
  Gửi câu hỏi xác nhận của một đơn OHTA cho người phụ trách đơn (cột 担当者): tin tag người phụ trách kèm ảnh minh hoạ
  vào chuỗi đơn ở kênh OHTA-日本, rồi THÊM Trạng thái "Câu hỏi - xác nhận" (giữ trạng thái đang có).
  Dùng khi người dùng bảo "gửi câu hỏi Qn đơn <mã> cho phụ trách", "hỏi phụ trách xác nhận …", "gửi xác nhận kèm ảnh".
---

# Hỏi người phụ trách xác nhận

Công cụ và luật chung: [cong-cu.md](../ohta-lamdon/cong-cu.md) — đọc trước; lệnh CLI ở [cong-cu-lenh.md](../ohta-lamdon/cong-cu-lenh.md), xem / sửa DXF ở [cong-cu-cad.md](../ohta-lamdon/cong-cu-cad.md) (mở khi cần). Gửi tin thay người dùng: chỉ gửi thật sau khi người dùng duyệt nguyên tin và ảnh.

1. **Người nhận**: `orders get <mã> --refresh --json` → cột `担当者 (Phụ Trách)` (vd `チャック`). Tên tag Teams = tên người
   mà `lamdon send-done <mã> --dry-run` in ở dòng `tag …` (vd `ドー・フー・チャック`); biệt danh ở `%LOCALAPPDATA%\OHTA_TOOL\teams\biet_danh.json`.
   Chỉ tag người phụ trách, không tag người check (họ ở cùng chuỗi nên vẫn thấy).
2. **Ảnh minh hoạ** → `ai\hoi_<Qn>.png`: một ảnh ghép, trái = vùng cắt bản vẽ khách chỗ đang hỏi (PyMuPDF `get_pixmap(clip=…)`,
   chú ý góc xoay trang), phải = hình đang vẽ (`ai\ban_ve\<mã>-n.png`); mỗi bên khung đỏ + nhãn đỏ ngắn (không dấu nếu font thiếu).
   Mở ảnh kiểm trước khi gửi.
3. **Tin** (tiếng Việt, giữ nguyên từ Nhật trên bản vẽ): dòng `[AI-<model>(<mức nỗ lực>)]`, mã đơn, câu Qn, các phương án A / B…
   (ghi rõ hiện đang làm theo phương án nào), nhờ chọn. Cho người dùng xem nguyên tin + ảnh + kênh + người tag; chờ duyệt.
4. **Gửi**: `chat reply <mã> --channel <channel_id> --tag "<tên tag>" --image ai\hoi_<Qn>.png --text "@<tên tag> …<tin>"`.
   - `--channel` là **mã kênh** (`channel_id` của chuỗi OHTA-日本 trong `orders get … --json` → `hoi_thoai`), không phải tên nhóm.
   - Tin **phải chứa đúng `@<tên tag>`** — `--tag` chỉ biến chữ `@<tên>` có sẵn trong tin thành tag; thiếu thì tin lên mà không ai bị tag.
   - `chat reply` không có chạy thử — bước 3 là chạy thử. Gửi xong đọc lại `chat read <mã> --json`: tin có `<at id=…>` và ảnh.
5. **Trạng thái**: TRẠNG THÁI chọn được nhiều giá trị — THÊM "Câu hỏi - xác nhận", giữ giá trị đang có (vd đang check):
   `orders edit <mã> --set "TRẠNG THÁI=Đang check,Câu hỏi - xác nhận"` (giá trị cách nhau bằng dấu phẩy; lặp `--set` cùng cột chỉ giữ cái cuối).
   Kiểm lại bằng `orders get <mã> --refresh`.
6. **Hồ sơ**: sửa `tra_loi` của Qn trong `ai\chi_tiet.json` (`hoi_dap`) thành "Tạm … — đã hỏi phụ trách <ngày>, chờ trả lời",
   để lúc gửi hoàn thành (ohta-gui) hỏi lại đã được trả lời chưa.

Có câu trả lời: sửa `chi_tiet.json` theo phương án được chọn; phương án khác cái đang làm → vẽ lại (ohta-ve) + CAP (ohta-cap); bỏ "Câu hỏi - xác nhận" khỏi Trạng thái.
Xong khi: tin đã lên chuỗi đơn (có ảnh, tag đúng người phụ trách), Trạng thái có thêm "Câu hỏi - xác nhận", `hoi_dap` ghi đang chờ.
