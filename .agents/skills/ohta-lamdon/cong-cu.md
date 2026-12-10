# Công cụ làm đơn OHTA (phần chung, ngắn)

Một đơn = một **thư mục đơn** (tên chứa mã đơn, nằm dưới thư mục ⚙ Thư mục đơn của OhtaTeams, ≤ 3 cấp; thường `%OneDrive%\DTK\<mã>`). Thuật ngữ (tấm, hình, F-name, bango, CAP, file A, Người triển khai…) theo `GLOSSARY.md`. Trả lời tiếng Việt.

Mở thêm CHỈ khi cần: [cong-cu-lenh.md](cong-cu-lenh.md) (lệnh CLI / exe), [cong-cu-cad.md](cong-cu-cad.md) (xem / sửa DXF bằng MCP).

## Luật chung

- Bản vẽ / tệp người đã sửa tay không bao giờ bị ghi đè: công cụ ghi bản `(2)` và báo. Xuất luôn theo `<mã>-s.dxf` (bản sửa tay thắng).
- `ai\chi_tiet.json` đã có → đọc trước, giữ các ô `da_sua` (người đã sửa), chỉ bổ sung / sửa chỗ sai. Định dạng: `06_Teams\plugin\TeamsTool.Plugin\Core\ChiTietTam.cs` (`LoiDan`, `Schema`).
- Script ghi tệp viết bằng Write rồi chạy `python -I` (heredoc bash làm hỏng `\\`, chữ Nhật, tiếng Việt).
- **Rule riêng theo công ty khách**: [cong-ty.md](../ohta-lamdon/cong-ty.md) — biết tên công ty là mở đọc; công ty có mục thì theo mục đó, không hỏi lại.
- **DWG gốc của khách bắt buộc đọc** (đọc / làm / check đơn): lấy toạ độ viền, lỗ, dim từ `<tên>.dxf` cạnh DWG trong `ai\goc` (phần mềm tự chuyển khi tải, ADR 0013). Chưa có DXF → chạy `cad to-dxf`. Vẫn không đọc được → ghi **"chưa đối chiếu DWG: <lý do>"** ngay trong bảng kết quả và trong tin Teams; không kết luận "khớp" / "check OK" khi còn thiếu bước này. Không bỏ cuộc sau một lần lỗi (đơn 131503, 30/11/2026).

- **Phạm vi hàng trước hình học** (bài học đơn 130840, 1/12/2026): mail khách ghi `切板注文` thì hàng đặt = **tấm** (đơn vị `枚`, `PL-`, `t…`). Dòng **thép hình / ống** trong bản vẽ khách (`L75×75×6t ８ヶ`, `FB75×6t`, `山形鋼`, `平鋼`, `STK…本`, đơn vị `ヶ` / `本`) không phải 切板: **không tự coi là tấm bẻ rồi làm**, hỏi người phụ trách xác nhận trước (khách 三友鋼材 sau đó báo -6…-9 không cần). Khi check: mỗi tấm phải trả lời được "mail có đặt dòng này không?" — chỉ khớp hình học mà chưa trả lời câu đó thì **không kết luận "khớp / OK"**. Công cụ: `python -I %USERPROFILE%\.claude\skills\ohta-check\kiem_pham_vi.py <tệp text mail+bản vẽ>`.
- **Đọc hết mail và tệp đính kèm khách liệt kê** (130840: `.jww` gốc không tải được → ghi rõ "chưa đối chiếu bản gốc"), kể cả câu hỏi khách chưa được trả lời (納期).

## Đã chốt với người dùng — không hỏi lại, không ghi vào "nhờ check kỹ"

- **Dấu ケガキ / マーキング / 罫書き của khách luôn giữ**, vẽ đúng hình và vị trí trên `3-KEGAKI`. Chỉ bỏ khi 注意 hoặc khách ghi rõ. Câu trả lời "bỏ qua マーキング" ở đơn 131465-1 là nhầm, không lấy làm tiền lệ (30/11/2026).
- **`nキリ`** (vd `17キリ`) = lỗ cắt Ø n như lỗ tròn thường (30/11/2026).
- **Toạ độ / kích thước DWG lệch dưới 0.01 mm** so với số khách ghi → lấy số khách ghi (30/11/2026).
- **Đơn có báo giá** (`見積No`, giá `@` từng mục): công ty tính giá = tên khách trên báo giá; giá CSV lấy đúng giá đã báo, không tính lại: chạy `lamdon cap-csv … --gia-bao-gia "131498-1=47000" --gia-bao-gia "131498-2=45200"` (mỗi tấm một cờ, ghi làm giá tay; không dùng thì công cụ tự tính và lệch báo giá) (30/11/2026, đơn 131498).
- **Đọc kỹ chú thích lỗ trước khi hỏi** (đơn 131536, 02/12/2026): trước khi đặt câu hỏi về lỗ (số lượng, chia phần, vị trí bỏ, góc, PCD), render lại vùng chú thích ở độ phân giải cao và đọc nguyên văn (`n-Ød`, `chia n phần`, dấu bỏ, ký hiệu chỉ vị trí). Chỉ hỏi khi chú thích vẫn không xác định được; câu hỏi phải nêu chú thích đã đọc.
- **File ĐVL (Đặt Vật Liệu)** (10/12/2026, đơn 131768/131950): tạo `<mã>-dvl.dxf` giống file A (`<mã>-A.dxf`) nhưng đổi mọi dòng `N=<tên tấm>` trên `2-F-NAME` thành `N=dvl` (xoá `<mã>-A.dxf` tạm nếu đơn chưa CAP).
