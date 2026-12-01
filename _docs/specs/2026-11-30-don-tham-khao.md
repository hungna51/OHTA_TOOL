# Đơn tham khảo (参考) — spec

Thuật ngữ: `GLOSSARY.md` (Đơn tham khảo, Đơn được nêu, Đơn gốc, Repeat). Chỉ làm ở OhtaTeams bản Rust và skill Claude Code.
Phạm vi: (A) quy trình làm đơn tham khảo, rồi đơn mẫu 121703 trong kho. Kho lưu trữ cho mọi đơn làm sau.

## Dữ kiện (30/11, danh sách 注文書2026.1-VN, 3.143 đơn)
- 571 đơn có 参考 kèm mã; khoảng một nửa mã không còn trong danh sách. 注意 có thể ghi nhầm mã.
- Mẫu: 131474 → 参考128125 (đơn repeat, `-rp.csv` = `121703-1,10,`) → đơn gốc 121703.

## Quy trình
1. **Nhận diện** mã trong 注意: `参考<mã>`, `<mã>… 図面参考`, `リピート<mã>`; xét mọi mã, mã có thể kèm `-n`. Không lấy số sau `見積No` và `前回`.
2. **Truy gốc** trong "Thư mục đơn hoàn thành" (⚙, nhiều đường dẫn, quy trình A chỉ đọc; hiện là `E:\OneDrive - OFT\DonHang_DaHoanThanh`): thư mục tên đúng mã, tối đa 3 cấp. Mã `130566-5`: thư mục `130566-5`, không có thì tấm `-5` của thư mục `130566`. Có `<mã>-rp.csv` thì nhảy thẳng theo mã tấm tới đơn gốc, không lần từng đời.
3. **So từng tấm** với cả phiếu khách cũ và dữ liệu đã làm: M, T, Z, biên dạng, kích thước, lỗ, taro/sara, đường bẻ, góc bo/khoét, dung sai, mặt đẹp, ケガキ. Kết quả: giống / khác / không rõ; ô không đọc rõ thì không coi là giống. Phiếu giống mà DXF cũ lệch → hỏi. Khác công ty, hoặc không tấm nào giống → 🔴 "có thể nhầm mã", làm như đơn mới, không đoán mã khác.
   Số lượng theo đơn mới. Đơn mới không ghi M/T… → đề xuất theo đơn gốc, chờ xác nhận.
4. **Người xác nhận** từng tấm, cuối phòng 1 (hoặc skill `ohta-thamkhao`, giữa đọc và vẽ). Chưa xác nhận, hoặc không thấy đơn gốc mà chưa bấm bỏ qua, thì chặn vẽ và CAP.
5. **Tệp** (toàn bộ bằng code):
   - Tấm repeat: giữ tên tấm gốc; lấy `data\<tấm>.dxf` hoặc `.py` của đơn gốc (chưa có `data\` thì tách từ `-S.dxf`), thay Q, in PDF. Không sửa kho.
   - `<mã>-rp.csv`: UTF-8 BOM, không tiêu đề, `mã tấm,số lượng,` (giá luôn trống). Cùng tấm nhiều dòng: cộng lại, trừ khi khác ngày giao / 品番.
   - Repeat một phần: tấm mới đánh số liên tục từ 1, đi quy trình thường (`<mã>.csv`, `-s.dxf`, `-A.dxf`); `-rp.csv` riêng; `<mã>.pdf` gộp cả hai; một `-番号.PDF`.
   - `data\<mã>-rp.json`: đơn được nêu, đơn gốc, số lượng từng tấm, tên công ty.
6. **`-番号.PDF`**: trang đơn mới trước, ô mã tấm repeat xanh da trời (chữ, viền, mũi tên; chú thích FreeText) cạnh `vung` của tấm và vừa trong `vung_phieu` (ô trống trên dòng tấm của 注文書) — không có `vung` thì đặt ở lề và báo, không có `vung_phieu` thì báo. Rồi chỉ trang phiếu của chính đơn được nêu, giữ nguyên, thêm nhãn đỏ nền trắng `<mã> 参考` dưới dòng đầu fax (như mẫu 128125). Tô màu kiểm tra do người làm.
7. **Gửi check**: dòng `Repeat: 121703-1 ×10 (đơn được nêu 128125)`; tấm khác / không rõ vào "Nhờ check kỹ". Zip của đơn repeat hoàn toàn chỉ có `-番号.PDF`, `.pdf`, `-rp.csv`. Từ 02/12/2026 gửi check trước CAP: repeat một phần gửi `-s.dxf`, `-番号.PDF`, `.csv` (tấm mới), `-rp.csv`, `.pdf` (tấm repeat); `ref-build` không đòi CAP trước. Không tự ghi cột LOẠI ĐƠN.

## Tách tấm (đơn mẫu 121703)
- Chỉ lấy hình trong `Khung_IN` có `N=` trùng mã trong CSV của đơn. `-S.dxf` còn phần mẫu có F-name rác, và bản không dim nằm ngoài khung: không lấy.
- Báo lỗi, không ghi tệp của tấm khi: mã trong CSV không có trong bản vẽ; tấm trong khung không có trong CSV; một mã nằm ở nhiều `Khung_IN`.
- Chỉ thêm `data\`: `121703-1.dxf`, `121703-1.py` (Q trống), `121703-data.csv`, `121703-gia.json`. `gia.json` có tên công ty. Không sửa tệp cũ.

## Thứ tự và kiểm
A → mẫu 121703 → thử trọn 131474 ở thư mục tạm. Không ghi Teams, không gửi tin, không thay bản 131474 đã có.
Đạt khi 131474 ra: đơn được nêu 128125, đơn gốc 121703, `-rp.csv` = `121703-1,10,`, PDF có N=121703-1 / Q=10, `-番号` có trang 131474 rồi trang 128125.
