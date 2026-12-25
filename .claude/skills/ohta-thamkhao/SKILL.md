---
name: ohta-thamkhao
description: >
  Đối chiếu đơn tham khảo OHTA (注意 có 参考<mã>, <mã> 図面参考, リピート<mã>) với đơn gốc trong kho đơn hoàn thành, để người dùng chốt
  từng tấm repeat / làm mới, rồi tạo -rp.csv, PDF, -番号. Dùng khi người dùng bảo "đối chiếu đơn <mã>", "đơn repeat / tham khảo …",
  hoặc sau ohta-doc trong ohta-lamdon khi 注意 nêu mã đơn cũ.
---

> Đường dẫn `OHTA_TOOL\…` tính từ thư mục chứa `.claude\skills` gốc. Skill cài bằng liên kết thì lấy nó từ `(Get-Item ~\.claude\skills\ohta-lamdon).Target` (PowerShell), bỏ phần `\.claude\skills\ohta-lamdon`.

# Đơn tham khảo OHTA

Công cụ và luật chung: [cong-cu.md](../ohta-lamdon/cong-cu.md) — đọc trước; lệnh CLI ở [cong-cu-lenh.md](../ohta-lamdon/cong-cu-lenh.md), xem / sửa DXF ở [cong-cu-cad.md](../ohta-lamdon/cong-cu-cad.md) (mở khi cần). Cần `ai\chi_tiet.json` (chưa có → ohta-doc trước).
Đơn chưa chốt xong thì lệnh vẽ, CAP và gửi đều bị chặn. Kho đơn hoàn thành chỉ đọc.

### 1. Đối chiếu
Chạy `lamdon ref <thư mục đơn> --note "<nguyên văn 注意>" --json`. Đọc `don_neu` (đơn được nêu), mỗi tấm có `ung_vien` (tấm gốc, `giong` / `khac` / `khong_ro`, `khac`, `khong_ro`, `de_xuat`), `can_xem` (🔴).
Báo "chưa đặt Thư mục đơn hoàn thành" → nhờ người dùng đặt ở ⚙ → Thư mục đơn.
**Đơn cũ trong kho tri thức** ([tra-kho.md](../ohta-lamdon/tra-kho.md)): `tra_kho.py ohta-thamkhao <thư mục đơn> --don-cu "<khách>"` ra đơn cũ cùng khách, vật liệu, độ dày cho từng tấm. Đưa vào bảng ở bước 3 thành **đề nghị thêm**, kèm ngày xong, tách khỏi mã ghi ở 注意 và nói rõ là kho đề nghị. Đơn có `loi` thì không đề nghị. Muốn dùng thì vẫn xem tận mắt như bước 2; người dùng vẫn chốt từng tấm.
Xong khi: mỗi tấm có kết quả so, hoặc biết vì sao không có tấm gốc.

### 2. Xem tận mắt
Code chỉ so M, T, Z, kích thước, số và Ø lỗ. Với mỗi ứng viên chưa `khac`, đọc bằng Read:
- phiếu mới (`ai\goc`), phiếu của đơn được nêu và đơn gốc (`<mã>-番号.pdf`), bản vẽ tấm gốc (`<mã>.pdf`);
- so từng mục: M, T, Z, biên dạng, kích thước, vị trí lỗ, taro / sara, đường bẻ, góc bo / khoét, dung sai, mặt đẹp, ケガキ, ghi chú.
Phiếu hai bên giống mà bản vẽ đã làm khác phiếu cũ = đơn cũ từng sửa → hỏi. Ô nào không đọc rõ → không coi là giống.
Xong khi: có bảng so sánh mới / cũ cho từng tấm.

### 3. Người dùng chốt
Đưa bảng so sánh kèm đề xuất, chờ người dùng trả lời **từng tấm** — không tự chốt, kể cả khi `giong`.
- Giống hệt → `lamdon ref-decide <thư mục đơn> --plate <stt> --repeat <tên tấm gốc>`
- Khác / chỉ tham khảo → `lamdon ref-decide <thư mục đơn> --plate <stt> --new`
- `can_xem` (không thấy đơn gốc, có thể nhầm mã, dữ liệu gốc lỗi): hỏi; người dùng bảo bỏ qua → `lamdon ref-skip <thư mục đơn> --reason "<lời người dùng>"`. Nghi nhầm mã thì không đoán mã khác.
- Đơn mới không ghi M / T… → đề xuất theo đơn gốc; người dùng đồng ý thì ghi vào `chi_tiet.json` (`da_sua`) rồi chạy lại bước 1.
Xong khi: `con_chan` là null.

### 4. Tạo tệp
- Mọi tấm repeat: `lamdon ref-build <thư mục đơn>`; không vẽ, không CAP.
- Repeat một phần: ohta-ve → xuất CSV cho tấm mới (ohta-cap, mục "CSV để gửi check"; không CAP), rồi `lamdon ref-build` — `<mã>.pdf` lúc này chỉ gồm tấm repeat. Người check đồng ý → CAP rồi chạy lại `ref-build` để `<mã>.pdf` gộp cả hai.
- Không tấm nào repeat: đi tiếp ohta-ve như đơn thường.
Xem lại bằng Read: `<mã>-rp.csv` (tên tấm gốc, số lượng đơn mới, giá trống), `<mã>.pdf` (N giữ tên tấm gốc, Q mới), `<mã>-番号.PDF` (ô xanh đúng dòng, trang đơn được nêu có nhãn 参考).
Báo lại `canh_bao` — nhất là ô mã đặt ở lề, cần người kéo về đúng dòng — và tệp ghi ra "(2)".
Ô mã = tên tấm gốc (vd `128561-1`), xanh, trên dòng tấm của 注文書 (`vung_phieu`) và cạnh hình (`vung`). Cảnh báo "ở lề" / "chưa có vung_phieu" → ghi hai ô đó vào tấm trong `chi_tiet.json` (xem ohta-doc mục 2, mở ảnh trang để ước tỉ lệ) rồi chạy lại `ref-build`, không kéo tay.
Xong khi: ba tệp có và đúng, người dùng đã nhận cảnh báo.
