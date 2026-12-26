---
name: ohta-phanloai
gui-khong-hoi: sua-don
description: >
  Đọc và phân loại độ khó (1-5) cho các đơn OHTA dựa trên trình độ kinh nghiệm cần thiết,
  thời gian phân tích, độ phức tạp hình học gia công và số lượng tấm; đồng thời tạo thư mục đơn
  và cập nhật cột Độ khó (1-5) trên Microsoft Lists. Dùng khi người dùng bảo "phân loại độ khó",
  "đọc và phân loại đơn", hoặc điều chỉnh tiêu chí OHTA-phanloai.
---

> Đường dẫn `OHTA_TOOL\…` tính từ thư mục chứa `.claude\skills` gốc. Skill cài bằng liên kết thì lấy nó từ `(Get-Item ~\.claude\skills\ohta-lamdon).Target` (PowerShell), bỏ phần `\.claude\skills\ohta-lamdon`.

# Phân loại độ khó đơn OHTA (`OHTA-phanloai`)

**Gửi / ghi lên Teams đứng tên AI OFT: theo [ghi-teams.md](../ohta-lamdon/ghi-teams.md)** — thay mọi lệnh gửi bằng CLI ghi bên dưới.

## 1. Thang tiêu chí đánh giá độ khó (1–5)

Trục chính để đánh giá là **khả năng xử lý theo kinh nghiệm & thời gian đọc/phân tích bản vẽ** (người mới nhìn làm được ngay hay phải thợ nhiều kinh nghiệm phân tích lâu); **số lượng tấm** là yếu tố bổ trợ.

Thứ tự độ khó hình học đặc trưng:
`Cuộn ống tròn` (Mức 2) < `Tấm pichi` (Mức 3) < `Ensui / 円錐 (côn)` (Mức 3–4) < `Kakumaru / 角丸 (vuông–tròn)` (Mức 4–5).

| Mức | Tên mức | Khả năng xử lý & thời gian phân tích | Đặc điểm nhận diện |
|---|---|---|---|
| **1** | **Rất dễ** | **Người mới nhìn phát làm được ngay**, hầu như không cần phân tích. | • Ít tấm (1–5 tấm) phẳng đơn giản (chữ nhật, lỗ/vát cơ bản).<br>• Có sẵn **DXF/DWG tách hình** sạch sẽ.<br>• Hoặc đơn **repeat hoàn toàn** (`参考…` / `リピート…`) rõ ràng. |
| **2** | **Dễ** | **Người mới tự làm được**, tốn thêm chút thời gian thao tác/kiểm cho khỏi sót. | • Bản vẽ CAD/PDF rõ nét, đủ kích thước, ít `注意` phức tạp.<br>• Tấm phẳng nhiều lỗ/vát cơ bản, **bẻ L/U đơn giản (1–2 cạnh)**, hoặc **cuộn ống tròn đơn giản**. |
| **3** | **Trung bình** | **Cần người có kinh nghiệm cơ bản**, phải dừng lại đọc kỹ & tính toán/trải phẳng. | • **Tấm pichi**, **ensui (円錐)** cơ bản, bẻ nhiều cạnh / hộp, đa giác phức tạp, PCD, ケガキ / マーキング, **SIMA (縞板)** xác định mặt gân.<br>• Bản vẽ tay hoặc bản scan hơi mờ.<br>• `注意` có ràng buộc phải lọc bỏ chi tiết, hoặc đơn nhiều tấm (khoảng 21–45 tấm) dễ sót. |
| **4** | **Khó** | **Cần người nhiều kinh nghiệm**, tốn nhiều thời gian phân tích & kiểm soát rủi ro. | • **Kakumaru (角丸)** (chuyển tiếp vuông–tròn), **ensui** lệch tâm hoặc có nhiều lỗ/giao tuyến.<br>• Có **dung sai dồn chuỗi**, bản vẽ mờ/thiếu nhiều kích thước phải suy luận hoặc lập câu hỏi xác nhận.<br>• Bóc tách cụm mức vừa, hoặc đơn lớn nhiều tấm (khoảng 46–80 tấm) cần rà soát chặt. |
| **5** | **Rất khó** | **Cần thợ cứng nhất / nhiều năm kinh nghiệm**, phân tích rất tốn thời gian & dễ sai nếu non tay. | • Đơn phải **dựng 3D / bóc tách từ bản vẽ lắp tổng thể, tự tính trừ liên kết – ghép nối** giữa các tấm.<br>• Nhiều cụm **kakumaru** / kết cấu lắp ghép nhiều trang chồng chéo.<br>• Hoặc đơn khổng lồ (~80–100+ tấm) cần kiểm soát hệ thống. |

> **Quy tắc chọn mức:** Nếu một đơn có nhiều yếu tố, lấy theo **mức cao nhất** mà bản vẽ hoặc `注意` đòi hỏi.

---

## 2. Quy trình thực hiện cho danh sách đơn

1. **Lấy danh sách đơn cần phân loại** (mặc định lọc `TRẠNG THÁI` chứa `Chưa triển khai` trong kênh đang chọn, không đổi `TRẠNG THÁI` trên Lists):
   - Xoá biến proxy nếu chạy ngoài sandbox (`$env:http_proxy=$null; $env:https_proxy=$null`).
   - Gọi công cụ AHW **`teams_liet_ke_don`** (lọc theo nguồn đơn); ngoài AHW thì `cli-anything-ohta-teams.exe orders list --kenh "注文書2026.1-VN" --limit 1000 --json`.
2. **Tạo thư mục đơn & tải dữ liệu gốc** tại `D:\OneDrive - OFT\DTK\<mã>`:
   - Gọi **`teams_doc_don`** (ngoài AHW thì `orders get <mã> --kenh "注文書2026.1-VN" --json`) để lấy `注意 (Chú Ý)`, `加工 (Gia Công)`, `SỐ LƯỢNG BẢN VẼ`, `Công ty (cấp 1)`.
   - Tải tệp khách vào `D:\OneDrive - OFT\DTK\<mã>\ai\goc\` bằng `files download <mã> --kenh "注文書2026.1-VN" --out-dir "D:\OneDrive - OFT\DTK\<mã>\ai\goc" --json` (chuyển DWG sang DXF bằng `cad to-dxf` nếu có DWG).
   - Đồng bộ chat Teams (`chat read <mã> --json` / `chat download <mã> --json`) và lưu tóm tắt vào `ai\chat.md` nếu có tin nhắn.
3. **Đọc bản vẽ & ghi thông tin vào thư mục đơn**:
   - Đọc `注意`, chat Teams, PDF/DXF khách trong `ai\goc\`.
   - Ghi nhận xét phân loại, danh sách tệp, tóm tắt tấm/gia công, `注意`, câu hỏi nghi vấn (nếu có) vào `ai\ban_giao.md` (và `ai\chi_tiet.json` nếu đọc đủ chi tiết từng tấm).
4. **Cập nhật Microsoft Lists** (giữ nguyên `TRẠNG THÁI` hiện tại):
   - Ghi `Độ khó (1-5)=<mức>` bằng công cụ AHW **`teams_sua_don`** (vai `do_kho`); ngoài AHW thì `ahw_teams.py sua-don`.
   - Nếu đọc được số lượng bản vẽ/tấm mà cột `SỐ LƯỢNG BẢN VẼ` đang trống thì bổ sung luôn.
5. **Báo cáo bảng tổng hợp** theo từng mức 1 → 5 kèm lý do ngắn gọn để người dùng rà soát và phản hồi điều chỉnh tiêu chí.

---

## 3. Lịch sử điều chỉnh tiêu chí (Feedback log)

- **09/12/2026 (khởi tạo):**
  - Lấy **kinh nghiệm cần thiết & thời gian phân tích** làm trục chính; số tấm chỉ là yếu tố phụ.
  - Đơn > 100 tấm phải dựng 3D, bóc tách tự trừ liên kết xếp **Mức 5**.
  - Khoảng cách độ khó giữa các mức 1–5 phân bố đều, không nhảy vọt từ 2 lên 3–4–5.
  - Thứ tự hình học đặc trưng: `cuộn ống tròn` (2) < `pichi` (3) < `ensui / 円錐` (3–4) < `kakumaru / 角丸` (4–5).
