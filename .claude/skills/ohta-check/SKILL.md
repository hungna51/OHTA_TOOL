---
name: ohta-check
description: >
  Kiểm tra và đối chiếu một đơn OHTA đã có người triển khai: tải bản vẽ gốc, làm lại để đối chiếu với gói check của người làm
  (file S, F-name, -番号.pdf, CSV, 注意), rồi nhắn kết quả (OK / cần sửa) vào chuỗi đơn trên Teams có tag người làm.
  Check hằng ngày cả lô đơn hoàn thành; đơn đạt, không còn vấn đề thì đưa vào kho đơn.
  Dùng khi người dùng bảo "kiểm tra đơn <mã>", "check đơn … đã có … làm rồi", hoặc "so sánh bài của …".
---

> Đường dẫn `OHTA_TOOL\…` tính từ thư mục chứa `.claude\skills` gốc. Skill cài bằng liên kết thì lấy nó từ `(Get-Item ~\.claude\skills\ohta-lamdon).Target` (PowerShell), bỏ phần `\.claude\skills\ohta-lamdon`.

# Check đơn OHTA

**Gửi / ghi lên Teams đứng tên AI OFT: theo [ghi-teams.md](../ohta-lamdon/ghi-teams.md)** — thay mọi lệnh gửi bằng CLI ghi bên dưới.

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

- **Kho tri thức** ([tra-kho.md](../ohta-lamdon/tra-kho.md), tên skill `ohta-check`): chạy `--kiem "<khách>"` trên `chi_tiet.json` của bản làm lại (tấm bẻ kèm `--khuon` theo `V=` trong F-name); `xem` `quy_chuan` của khách; lỗi đã gặp: `kho-don` `ds` theo khách (ô `loi`) và `xem` `loi_don` với `tim` là loại gia công của tấm (lỗ, bẻ…), rồi soát đúng các lỗi đó. Đọc thêm `ai\tra_kho.json` của người làm nếu có: Hỏi / Chặn chưa có `tra_loi` là vấn đề phải nêu.

### 3. Báo kết quả & nhắn lên Teams
- Trình bày bảng so sánh chi tiết cho người dùng (khớp / lệch / lưu ý nhỏ), kèm mã luật của kho đã soát, mục kho chưa kiểm, hoặc dòng "chưa tra được kho: …".
- Khi người dùng chốt, gửi tin vào chuỗi đơn trên Teams kèm tên model AI đang check (`[AI-<tên model>(<mức nỗ lực>)]`) và tag người triển khai:
  `cli-anything-ohta-teams.exe chat reply <mã> --text "[AI-<tên model>(<mức nỗ lực>)] <nội dung> @<tên người triển khai>" --tag "<tên người triển khai>" --json`

> **Bẻ đặc biệt:** tấm SUS dày **đúng 14**, bẻ L 90°, lỗ nằm trong vùng Lmin sát đường bẻ → đọc `ohta-lamdon/be-dac-biet/00-gioi-thieu.md` (khoảng 300 token) rồi gợi ý người dùng; chỉ mở file ca khi được đồng ý (đơn 131352).

## Check hàng loạt đơn hoàn thành trong ngày (thêm 04/12/2026)

Dùng khi người dùng bảo "thống kê / check các đơn hoàn thành hôm nay (hoặc hôm qua)", "check hằng ngày". Check hằng ngày chỉ xong khi đã làm bước 6 (đưa đơn đạt vào kho).
1. **Đơn còn vấn đề của những hôm trước: luôn check lại trước (PO chốt 24/12/2026).** Lấy mọi mã có `"dat": false` trong `D:\OhtaKho\kho-don\da-check.json` (`ly_do` = vấn đề, `tu` = ngày mở, `lam` / `check` = người làm / người check), tải lại bằng `tai_don.py` và xem đúng vấn đề đó đã sửa chưa, trên gói đính ở đơn chứ không chỉ theo lời trong chat.
   Liệt kê: `python -I <thư mục skill>\don_trong_ngay.py --ngay DD/MM/YYYY` (cột "Dữ liệu hoàn thành" bắt đầu bằng ngày đó; `--json` để xử lý tiếp, `--khong-lam-moi` dùng cache). Tên người: Giang / Lộc / Tuấn = "Nhóm nhân viên mới" (báo cáo vẫn ghi tên người), Nguyễn A Hùng = "AI làm", đơn không có người check = "Guro", mã đơn bắt đầu bằng C (ví dụ Ｃ131593) = "Dịch vụ CAD": không check như đơn thường, không đưa vào bảng vấn đề.
   Tải: `python -I <thư mục skill>\tai_don.py --out <DTK>\_check_<ddmm> <mã> …` (order, tệp khách, gói zip đã giải nén, chat.txt, kèm `--kenh 2026.1-VN`; zip lỗi mã hoá thì tìm mật khẩu trong mail).
   Giao subagent: **chép nguyên [BRIEF_mau.md](BRIEF_mau.md)**, chỉ thay thư mục / ngày / danh sách đơn, không tự viết brief rút gọn (19/12/2026: brief rút gọn làm sót tra bảng bẻ, so repeat với đơn cũ, tách hình, F-name trùng, tệp gửi thêm trong chat, zip khách mã hoá). Subagent phải trả **bảng phủ checklist** (mỗi đơn × mỗi mục: ✓ / – không áp dụng + lý do / ✗ đã thử gì + lỗi).
   **Trước khi báo người dùng**: gộp bảng phủ của mọi subagent; ô ✗ hoặc "chưa kiểm" mà còn cách làm (tải đơn cũ, tra bảng, mở zip, tải tệp chat) thì tự làm bù hoặc giao thêm subagent; chỉ báo xong khi mọi ô là ✓ / – , hoặc ✗ có lý do không làm được. Báo cáo kèm bảng phủ này. Mọi vấn đề subagent báo phải tự kiểm lại trên bản vẽ gốc trước khi vào bảng.
2. Mỗi đơn rà [checklist-loi.md](checklist-loi.md), theo thứ tự: CSV so S so PDF khách (có bản 訂正版 trong chat thì lấy bản đó; ảnh PDF khách render ≥ 200 dpi, không ghép nhỏ — 55 dpi không đọc được ghi chú lỗ); `python -I <thư mục skill>\kiem_file_a.py <thư mục đơn>` (Q/M/T từng tấm so CSV, layer ngoài 0-KAKOU / 3-KEGAKI / 4-SHT / 2-F-NAME, đối tượng cấm, đầu mút nét hở hoặc chồng, lỗ bằng cỡ ren mà khách ghi `タップ`, X×Y CSV so khung bao tấm trong file A lệch > 0.1, nét cắt 0-KAKOU file A so file S (`<mã>-s.dxf` cùng thư mục) lệch > 0.1 kể cả lỗ / đường bẻ / dấu tâm thừa, chỉ trong **vùng chính** của S = cụm Khung_IN chứa đủ mọi tấm CSV mỗi tấm đúng 1 lần, vùng khác là nháp; dòng `~` = có bản nháp lệch; dòng `?` = chưa so được lỗ taro hoặc chưa có file S, phải tự đọc). Có khác biệt A–S: `kiem_file_a.py --tach-s <thư mục đơn> <thư mục ra>` (tách vùng chính ra `-s.dxf` riêng) → `lamdon cap-a <thư mục ra>` → `kiem_file_a.py --so-a <A nộp> <A vừa tạo>`; từng chỗ khác thì AI tự đối chiếu mặt cắt / dim trong DXF khách để biết bên nào đúng rồi mới báo. Chat nhắc sửa một tấm ("sửa file A tấm -n") → mở đúng tấm đó so với bản vẽ khách, không chỉ ghi "chưa rõ đã sửa". Thêm `python -I <thư mục skill>\kiem_fname_trung.py <thư mục zip>` (F-name trùng trong S / A / CSV; trùng thì xem bản nào trong Khung_IN, file A có tấm trùng là cắt thừa).
3. Quy chuẩn đã chốt (không báo lỗi): Guro khắc số 0 thay chữ O theo khách; bẻ góc nhọn ghi R ngoài theo quy chuẩn, không cần 内R6; bảng mẫu ở (0,0) của file S (F-name `312-025-52170` / `77857-2-1`); tên bango thừa hậu tố, bango thiếu mũi tên; không xét luật "tấm thon dài để đứng"; "1 bộ = N chi tiết" nhân chéo số lượng; tấm bẻ và 展開図 O-1 là cùng một chi tiết; giá trống là bình thường khi đơn không có "Công ty (cấp 1)", và luôn đúng với đơn Guro (CÔNG TY = GURO, không báo "chưa nhập giá", không thêm tag "Đã nhập giá"); tấm có chữ GZ và mã đơn trong N (ví dụ `131679-GZ-1`) là tấm dưỡng cho thợ uốn (đánh dấu khi mặt khắc ケガキ nằm dưới lúc cắt, hoặc kiểm biên dạng sau uốn): trống giá là đúng, không báo lỗi; đơn repeat không có file S / A; đơn vừa báo giá / repeat vừa làm mới có 2 CSV là bình thường: `<mã>-rp.csv` (tên tấm gốc, số lượng, giá trống) và `<mã>.csv` (tấm làm mới và giá của đơn này), kể cả khi hai tệp cùng ghi một chi tiết, không báo trùng / tính 2 lần; chỉ báo khi số lượng hoặc chi tiết giữa hai tệp lệch nhau (đơn 131997, 131883-1-2); kín hở dùng tool CSV / libkt / KT ở tab More, không soi bằng mắt.
4. Báo cáo: bảng cột mã đơn | người làm | người check | vấn đề | độ chắc chắn; vấn đề ≥ 50% phải chỉ rõ tấm nào, file nào, kèm ảnh để người dùng kiểm; liệt kê cả vấn đề còn tồn từ hôm trước. Tiến độ tính theo ngày cắt (cột `切断スタート納期`), không theo HẠN HOÀN THÀNH: **trễ hạn cắt** = đơn chưa xong khi đã quá 15:00 ngày cắt; **cảnh báo** = cắt trong ngày mà chưa có dữ liệu check; **lưu ý** = cắt trong ngày đang check. Đơn đã xong không đưa vào. Cột "Chậm tiến độ" trên List chỉ ghi cho đơn trễ hạn cắt. Tab Tiến độ có thêm bảng kế hoạch ngày mai. Với đơn trễ hạn cắt: cập nhật trạng thái mới nhất, ghi ngày nhận / hạn / ngày cắt và lý do trễ từng đơn lấy từ chat (vào lúc mấy giờ, chờ ai, kẹt ở bước nào). Tỉ lệ AI tính theo số bản vẽ, dễ = KHÔNG BÓC TÁCH, khó = BÓC TÁCH; ghi rõ AI vẫn cần người xác nhận và hướng dẫn (giao việc, duyệt câu hỏi, chỉ sửa, người check duyệt), kèm ví dụ trong ngày.
   **Báo cáo hằng ngày: một mẫu cố định `bao_cao_mau.py`, chỉ đổi dữ liệu, không tự thiết kế lại mỗi hôm** (người dùng chốt 18/12/2026). `python -I bao_cao_mau.py --mau <thư mục>` ghi `du_lieu.json` mẫu; điền xong chạy `python -I bao_cao_mau.py <thư mục>` ra `index.html`; ảnh để `<thư mục>\img\<mã đơn>.jpg`; đăng bằng `publish_files` (index.html + img), cập nhật cùng slug + `base_version`. 5 tab cố định:
   1. **Hôm nay (N):** thẻ từng đơn (s = d đã báo / đang xử lý, w lưu ý nhỏ, o ổn, g Guro / ngoài; ảnh bằng chứng), rồi bảng Giá (Nhóm | Đơn | Ghi chú) và ghi chú cách kiểm (đơn nào soi hình, đơn nào chỉ đối chiếu dữ liệu).
   2. **Tồn đọng · giá:** "Đơn còn việc (mở <ngày>)" (Đơn | Làm / check | Việc cần làm) + một dòng "Đã đóng <ngày>: …"; "Đơn hoàn thành chưa nhập giá (n)" (Nhóm | Đơn | Làm | Ghi chú; nhóm tag x đỏ chờ giá / thiếu giá, o xanh đã thêm tag, xám bỏ). Đơn đã xử lý thì bỏ khỏi bảng, không để lại. Đơn chưa có giá trong CSV (kể cả đã thêm tag theo yêu cầu) vẫn nằm trong bảng chưa nhập giá.
   3. **Tiến độ:** 4 thẻ số (trễ hạn cắt, cảnh báo, lưu ý, đơn cắt ngày mai), bảng đơn xong sau giờ cắt khách yêu cầu (giờ VN, JP = VN + 2), bảng cắt hôm nay (Mức | Đơn | Làm / check | Trạng thái | Ghi chú), kế hoạch ngày mai, ghi chú nguồn số liệu.
   4. **AI:** 4 thẻ số (đơn AI làm, % bản vẽ AI, % bỏ Guro, bản vẽ khó), bảng bản vẽ theo người làm × dễ / khó, chất lượng đơn AI, danh sách "AI vẫn cần người xác nhận và hướng dẫn".
   5. **Kho tri thức:** lệnh ở bước 6 tự ghi (`tab5`), không điền tay: đơn vào kho, đơn chưa vào được, việc cần người xem, phần kho còn trống, sao lưu. Có thẻ đỏ ở đầu tab thì báo người dùng.
   Muốn thêm mục mới thì thêm khối vào `du_lieu.json` (h2, bang, kpis, note, p, ol), không sửa HTML.
4b. Giá (làm cùng mỗi lần check hàng loạt; chốt 16/12/2026): `python -I <thư mục skill>\gia_tag.py --tu-id 3300 --out <thư mục check>\_gia` tải zip mọi đơn đã xong chưa có tag "Đã nhập giá" (List 2026.1-VN), đọc cột 単価 của CSV mang mã đơn (bỏ CSV đơn cũ trong `cad/`), chia 3 nhóm: **chưa nhập giá** / **đủ giá – cần tag** / **bỏ qua theo quy chuẩn** (Guro, không có Công ty (cấp 1), repeat chỉ có `-rp.csv` / `-rp.csv.xlsx`; tấm GZ không tính thiếu). Nhóm bỏ qua không đưa vào báo cáo, chỉ ghi số đơn. `--that` thêm tag "Đã nhập giá" cho nhóm đủ giá (giữ trạng thái cũ, kèm `--etag`) rồi đọc lại List xác nhận. Tadano giá 0 là đúng. Đơn chưa nhập giá: tính được thì tính luôn theo ohta-cap (file S có khung nháp đơn cũ thì bỏ vùng đó trước khi `cap-csv`, báo công ty tính, mã bản vẽ, khối lượng tấm đơn / tấm bẻ); không tính được (thiếu giá vật liệu trong database, thiếu tên công ty) thì soạn tin nêu lý do, người dùng duyệt mới nhắn lên đơn. Trước khi nhắn "thiếu giá" mở zip xem lại: có `-rp.csv.xlsx` / 参考 là đơn repeat, không nhắn (đơn 131758). Đơn trống mã thì mọi lệnh `orders` / `files` / `chat` kèm `--kenh "2026.1-VN"` (ID trùng List năm cũ).
5. Hỏi lại người phụ trách trên Teams chỉ sau khi người dùng duyệt tin (trong Trợ lý AHW: thẻ hỏi của app là lần duyệt, xem mục "Duyệt trước khi gửi" của [ghi-teams.md](../ohta-lamdon/ghi-teams.md)) (người trong công ty, đơn ≥ 2 câu: `ohta-hoi/hoi_html.py`; hỏi khách: PDF qua mail); câu hỏi luôn là tin riêng, không gộp vào tin báo kết quả check.
6. **Đưa đơn đạt vào kho đơn (bước cuối, PO chốt 24/12/2026).** Đây là đường duy nhất đơn mới vào kho; không còn lượt quét 20:00. Chỉ máy có `D:\OhtaKho\kho-don` mới chạy được.
   1. Mọi đơn còn vấn đề ở mục 1 phải có kết quả hôm nay: đã sửa thì vào `kho_dat`, chưa sửa thì vào `kho_cho`. Thêm cả các dòng `chưa check:` của lần chạy trước vào phạm vi check.
   2. Điền vào `du_lieu.json`:
      | Kết quả | Vào kho | Ghi |
      |---|---|---|
      | `o` ổn | Có | Không cần thêm gì |
      | `g` Guro / ngoài | Chỉ khi đã so khớp với CAD khách | Bắt buộc `"kho": true` hoặc `"kho": false` (không check sâu, gửi ngoài) |
      | `w` lưu ý nhỏ | Chưa | Chỉ thêm `"kho": true` khi người dùng nói cho qua |
      | `d` đã báo, đang chờ | Chưa | Không được ghi `"kho": true` |
      | Đơn hôm trước nay đã đóng | Có | Thêm mã vào danh sách `"kho_dat": ["<mã>", …]` ở ngoài cùng tệp |
      | Đơn hôm trước vẫn còn vấn đề | Chưa | Thêm vào `"kho_cho": {"<mã>": "<vấn đề mới nhất, đã nhắc ai lúc nào>"}` ở ngoài cùng tệp |

      `k` của đơn chưa đạt là lý do hiện trong kho, viết rõ tấm nào, sai gì. Chưa kiểm được thì không ghi đạt.
      Kết luận Hỏi / Chặn đi cùng đơn đạt: `python -I <thư mục skill>\..\ohta-lamdon\tra_kho.py gom <du_lieu.json> "<người đang bảo check>" <thư mục đơn> …` chép `ket_luan` từ `ai\tra_kho.json` của các đơn có tệp đó (cả thư mục đơn của người làm lẫn thư mục check). Đơn không có tệp thì bỏ qua, không viết bù.
      Từ lạ về vật liệu, gia công của đơn tự vào Chờ xác nhận khi nạp, không ghi tay. Câu trả lời của phụ trách (`ghi_tra_loi` đã điền `cach_lam` trong `lan_tra`): liệt kê đủ đơn, nội dung, câu trả lời cho người dùng ghi vào Trường hợp ở màn Kho tri thức; skill không tự ghi.
   3. Chạy nền (vài phút tới nửa giờ, tùy số đơn): `uv run --no-project --with ezdxf --with duckdb --with pymupdf --with pillow --with numpy --with shapely python D:\OhtaKho\kho-don\cong-cu\kho_don.py check D:\OhtaKho\kho-don\cai-dat.json "<thư mục báo cáo>\du_lieu.json"`. Lệnh nạp đơn đạt, cập nhật đơn đã trong kho có tin mới, mở khóa đơn trong kho mà check thấy vấn đề và khóa lại khi đã sửa. Nạp xong, lệnh sao lưu kho sang `D:\OneDrive - OFT\SaoLuu-KhoTriThuc` (giữ 30 bản ngày, 12 bản tháng) và ghi `tab5` vào `du_lieu.json`. Lệnh chỉ đọc Teams. Chạy lại không nạp trùng.
      Lệnh tự lưu đơn `d`, `w` và `kho_cho` vào `da-check.json` cho lần check sau. In ra `chưa check lại: <mã>` là còn bỏ sót: check đơn đó, bổ sung `du_lieu.json` rồi chạy lại. Bảng "Đơn còn việc" ở `tab2` phải khớp danh sách này.
   4. Chạy xong mới dựng và đăng báo cáo, vì tab Kho tri thức lấy từ lần chạy này. Dòng `chưa check:` đưa vào phạm vi check lần sau. Dòng `LỖI` (đơn hoặc sao lưu) thì báo người dùng; đơn lỗi lần sau lệnh tự thử lại.
   5. Máy chủ kho hỏng: lệnh khôi phục là `khoi_phuc.py` cùng thư mục với `kho_don.py`, chỉ chạy khi người dùng bảo.
