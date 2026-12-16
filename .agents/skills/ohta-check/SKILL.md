---
name: ohta-check
description: >
  Kiểm tra và đối chiếu một đơn OHTA đã có người triển khai: tải bản vẽ gốc, làm lại để đối chiếu với gói check của người làm
  (file S, F-name, -番号.pdf, CSV, 注意), rồi nhắn kết quả (OK / cần sửa) vào chuỗi đơn trên Teams có tag người làm.
  Dùng khi người dùng bảo "kiểm tra đơn <mã>", "check đơn … đã có … làm rồi", hoặc "so sánh bài của …".
---

# Check đơn OHTA

Công cụ và luật chung: [cong-cu.md](../ohta-lamdon/cong-cu.md) — đọc trước; lệnh CLI ở [cong-cu-lenh.md](../ohta-lamdon/cong-cu-lenh.md), xem / sửa DXF ở [cong-cu-cad.md](../ohta-lamdon/cong-cu-cad.md) (mở khi cần).

### 1. Lấy thông tin đơn & bài của người làm
- Chạy `cli-anything-ohta-teams.exe orders get <mã> --json` để xem `注意`, `NGƯỜI TRIỂN KHAI`, `TRẠNG THÁI`.
- Tải bản vẽ gốc (`files download <mã> --out-dir "<thư mục>\ai\goc" --json`) và đọc hội thoại (`chat read <mã> --json`).
- Lấy gói check của người làm (từ thư mục đơn hoặc tệp `.zip` người dùng tải từ tin nhắn Teams), giải nén vào thư mục riêng (ví dụ `DTK\<mã>_tuan`) để không ghi đè bài cũ.

### 1b. Phạm vi hàng (bắt buộc, làm TRƯỚC khi so hình học)
- Đọc **toàn bộ** mail khách (mọi tin trong chuỗi, danh sách tệp đính kèm, câu hỏi chưa trả lời) và chạy `python -I "%USERPROFILE%\.claude\skills\ohta-check\kiem_pham_vi.py" <tệp text mail + bản vẽ>` (hoặc `--test` để tự kiểm). Mail ghi `切板注文` mà bản vẽ có thép hình / ống (`L75×…ヶ`, `FB…`, `STK…本`) → báo "nghi ngoài phạm vi" cho người dùng, **không** gộp vào kết luận "khớp".
- Với từng tấm trong CSV hỏi: mail có đặt dòng này không? Tấm nào chưa chắc → liệt kê riêng, chờ xác nhận phụ trách.
- Tệp gốc khách liệt kê mà không tải được (`.jww`, `.dwg`) → ghi "chưa đối chiếu bản gốc: <lý do>" trong bảng và tin Teams, không viết "OK" trọn vẹn.

### 2. Làm lại & đối chiếu
- Bắt buộc rà đủ [checklist-loi.md](checklist-loi.md) (điểm rút từ đơn lỗi thật); báo mục nào lỗi và mục nào không kiểm được.
- Gói check gửi **trước khi CAP**: `<mã>-s.dxf`, `<mã>-番号.pdf`, `<mã>.csv` (chỉ khi đơn ghi Công ty (cấp 1)); đơn tham khảo thêm `-rp.csv` và `<mã>.pdf` tấm repeat. Không có file A / PDF CAP là đúng, không báo thiếu. Gói đơn GURO hoặc gói cũ có đủ CAP thì đối chiếu thêm tệp có.
- Đọc bản vẽ gốc (`131499.pdf` / `.dwg`), làm lại theo `ohta-doc` → `ohta-ve` → `lamdon cap-csv … --no-file-a --no-pdf` vào thư mục riêng.
- So sánh từng hạng mục giữa bài người làm và bản làm lại:
  - **File S (`0-KAKOU`):** số lượng `LINE` / `ARC` / `CIRCLE`, bán kính góc `R`, vị trí & kích thước lỗ, đường bẻ, dim so bản khách, không lẫn rác mẫu cũ.
  - **F-name:** `N=`, `M=`, `T=`, `Q=`, `Z=`.
  - **Lỗ taro / 下穴:** chạy `kiem_file_a.py` (tự so lỗ trong file A với chú thích `タップ` trong DXF khách, kể cả trong block). Lỗ bằng đúng cỡ ren (M16 → Ø16) là sai, phải là lỗ mồi theo bảng TMT (M16 → Ø14.3). Không có DXF khách → render vùng chú thích PDF ≥ 200 dpi và đọc từng ghi chú lỗ (đơn 130882: tấm -9 vẽ Ø16 thay vì 下穴 Ø14.3, check ngày 03/12 bỏ sót).
  - **CSV:** mã tấm, số lượng `Q`, vật liệu `M`, độ dày `T`, kích thước `X × Y`, đơn giá `単価` (kiểm cả công ty tính giá).
  - **`-番号.pdf`:** đủ trang, đã đánh bango tấm (đơn triển khai mới: chữ đỏ, viền đỏ, nền trắng) và áp đủ ý trong `注意`.

### 3. Báo kết quả & nhắn lên Teams
- Trình bày bảng so sánh chi tiết cho người dùng (khớp / lệch / lưu ý nhỏ).
- Khi người dùng chốt, gửi tin vào chuỗi đơn trên Teams kèm tên model AI đang check (`[AI-<tên model>(<mức nỗ lực>)]`) và tag người triển khai:
  `cli-anything-ohta-teams.exe chat reply <mã> --text "[AI-<tên model>(<mức nỗ lực>)] <nội dung> @<tên người triển khai>" --tag "<tên người triển khai>" --json`

> **Bẻ đặc biệt:** tấm SUS dày **đúng 14**, bẻ L 90°, lỗ nằm trong vùng Lmin sát đường bẻ → đọc `ohta-lamdon/be-dac-biet/00-gioi-thieu.md` (khoảng 300 token) rồi gợi ý người dùng; chỉ mở file ca khi được đồng ý (đơn 131352).

## Check hàng loạt đơn hoàn thành trong ngày (thêm 04/12/2026)

Dùng khi người dùng bảo "thống kê / check các đơn hoàn thành hôm nay (hoặc hôm qua)".
1. Liệt kê: `python -I <thư mục skill>\don_trong_ngay.py --ngay DD/MM/YYYY` (cột "Dữ liệu hoàn thành" bắt đầu bằng ngày đó; `--json` để xử lý tiếp, `--khong-lam-moi` dùng cache). Tên người: Giang / Lộc / Tuấn = "Nhóm nhân viên mới" (báo cáo vẫn ghi tên người), Nguyễn A Hùng = "AI làm", đơn không có người check = "Guro", mã đơn bắt đầu bằng C (ví dụ Ｃ131593) = "Dịch vụ CAD": không check như đơn thường, không đưa vào bảng vấn đề.
2. Mỗi đơn rà [checklist-loi.md](checklist-loi.md), theo thứ tự: CSV so S so PDF khách (có bản 訂正版 trong chat thì lấy bản đó; ảnh PDF khách render ≥ 200 dpi, không ghép nhỏ — 55 dpi không đọc được ghi chú lỗ); `python -I <thư mục skill>\kiem_file_a.py <thư mục đơn>` (Q/M/T từng tấm so CSV, layer ngoài 0-KAKOU / 3-KEGAKI / 4-SHT / 2-F-NAME, đối tượng cấm, đầu mút nét hở hoặc chồng, lỗ bằng cỡ ren mà khách ghi `タップ`; dòng `?` = chưa so được lỗ taro, phải tự đọc PDF). Chat nhắc sửa một tấm ("sửa file A tấm -n") → mở đúng tấm đó so với bản vẽ khách, không chỉ ghi "chưa rõ đã sửa".
   Mỗi lỗi bắt được ở bước 2 thì thêm một dòng vào [nhat-ky-bat-loi.md](nhat-ky-bat-loi.md); lỗi không có mục checklist nào khớp ghi `chưa có mục` rồi thêm mục mới vào checklist.
3. Quy chuẩn đã chốt: không xét luật "tấm thon dài để đứng"; "1 bộ = N chi tiết" nhân chéo số lượng; tấm bẻ và 展開図 O-1 là cùng một chi tiết; giá trống là bình thường khi đơn không có "Công ty (cấp 1)"; tấm có chữ GZ và mã đơn trong N (ví dụ `131679-GZ-1`) là tấm dưỡng cho thợ uốn (đánh dấu khi mặt khắc ケガキ nằm dưới lúc cắt, hoặc kiểm biên dạng sau uốn): trống giá là đúng, không báo lỗi; đơn repeat không có file S / A; kín hở dùng tool CSV / libkt / KT ở tab More, không soi bằng mắt.
4. Báo cáo: bảng cột mã đơn | người làm | người check | vấn đề | độ chắc chắn; vấn đề ≥ 50% phải chỉ rõ tấm nào, file nào, kèm ảnh để người dùng kiểm; liệt kê cả vấn đề còn tồn từ hôm trước. Tiến độ tính theo ngày cắt (cột `切断スタート納期`), không theo HẠN HOÀN THÀNH: **trễ hạn cắt** = đơn chưa xong khi đã quá 15:00 ngày cắt; **cảnh báo** = cắt trong ngày mà chưa có dữ liệu check; **lưu ý** = cắt trong ngày đang check. Đơn đã xong không đưa vào. Cột "Chậm tiến độ" trên List chỉ ghi cho đơn trễ hạn cắt. Báo cáo chia 3 tab Check / Tiến độ / AI; tab Tiến độ có thêm bảng kế hoạch ngày mai. Với đơn trễ hạn cắt: cập nhật trạng thái mới nhất, ghi ngày nhận / hạn / ngày cắt và lý do trễ từng đơn lấy từ chat (vào lúc mấy giờ, chờ ai, kẹt ở bước nào). Tỉ lệ AI tính theo số bản vẽ, dễ = KHÔNG BÓC TÁCH, khó = BÓC TÁCH; ghi rõ AI vẫn cần người xác nhận và hướng dẫn (giao việc, duyệt câu hỏi, chỉ sửa, người check duyệt), kèm ví dụ trong ngày.
5. Hỏi lại người phụ trách trên Teams chỉ sau khi người dùng duyệt tin (người trong công ty, đơn ≥ 2 câu: `ohta-hoi/hoi_html.py`; hỏi khách: PDF qua mail); câu hỏi luôn là tin riêng, không gộp vào tin báo kết quả check.

## Lỗi đã thoát tới khách

Khi chat hoặc phụ trách báo một đơn đã giao có lỗi (xưởng cắt, gia công theo file sai):
1. Ghi một dòng vào [so-loi.md](so-loi.md) theo các cột ở đó, kể cả cột "Vì sao check không bắt" và "Khâu bắt". Không biết thì ghi `chưa rõ`, không đoán.
2. Rà **mọi đơn cùng người làm và cùng kiểu tấm** (tấm lốc, tấm bẻ…) đã giao, không chỉ đơn lỗi; ghi kết quả vào cột "Đã quét đơn khác".
3. Nếu check đã bỏ sót vì **thiếu mục** → thêm vào đúng mục của [checklist-loi.md](checklist-loi.md) kèm mã đơn; nếu công cụ có thể kiểm tự động thì mở việc sửa công cụ (`ohta-ve/kiem_dim.py`, `kiem_file_a.py`), không chỉ thêm dòng checklist.
4. Viết 8D đầy đủ chỉ khi hỏng vật liệu / gia công lại, hoặc cùng nguyên nhân lần thứ hai. Phần nguyên nhân gốc chưa có bằng chứng ghi `NOT VALIDATED` kèm phép thử rẻ nhất, không nêu như kết luận.
5. Chưa đóng lỗi khi khách chưa xác nhận đã bỏ file cũ.
