# Nhật ký phiên bản OHTA TOOL

Mỗi bản phát hành có một mục `## vX.Y.Z` ở đầu file. `release_ohta.ps1` lấy nội dung mục đó làm ghi chú Release trên GitHub, và hộp thoại "Có bản mới" trên máy đội cũng hiện đúng nội dung này — viết ngắn, cho người dùng xưởng đọc.

## v1.5.3

- **Giá vật liệu đặt ngoài / tiền VL nhập tay tính lại** (tool CSV, `lamdon cap-csv` và web tính tiền): tổng = tiền VL × hệ số (**1.3** thép đen; **1.2** inox SUS, nhôm, đồng) + cắt + gia công; lấy tiền VL **chưa nhân hệ số** chia tổng: thép > 55 % → VL × 20/11, inox SUS > 68 % → VL × 25/17, còn lại = tổng; **làm tròn lên** 10 yên. Chỉ cần ghi tiền VL vào cột `Tien vat lieu(nhap san)`, không phải tính tay rồi ghi đè giá. Vật liệu có giá trong database tính như cũ. Ví dụ đơn 132026 (SUS304 t19, VL 100,320) = 147,530 yên.
- **CSV nhận `E=` trong F-name** là dòng dao nhấn.
- **Tách hình chi tiết chắc hơn** (đơn 131611): lấy đúng hình chi tiết, không lấy nhầm hình lắp ráp; dim tổng theo số đo hình khách, báo khi lệch.
- Skill `ohta-lamdon` / `ohta-check`: check độc lập bằng subagent trước mỗi lần gửi check.

## v1.5.2

- **GRO ghép hình chính chắc hơn**: chọn vùng có diện tích giao lớn nhất với hộp text (text lệch nhẹ không bị xếp vào vùng nhỏ hơn), ghi chú gia công không gộp vào hộp text khi tạo khung, sửa lỗi `eInvalidResBuf` khi gọi ghép hình chiếu, thêm chẩn đoán text không có hình chính.

- **Kiểm dim bắt được dim đặt sai chỗ**: `kiem_dim.py` của skill `ohta-ve` so thêm hướng đo, phía đặt đường dim, hai chân dim và tâm dim Ø / R theo từng tấm, báo `SAI VI TRI`; trước đây dim đúng số nhưng nằm sai phía vẫn qua.
- **Gửi check trước khi CAP**: gói gửi check đơn mới chỉ còn `<mã>-s.dxf`, `<mã>-番号.pdf` và `<mã>.csv` (đơn repeat một phần thêm `-rp.csv` và `<mã>.pdf` tấm repeat; repeat hoàn toàn và GURO giữ nguyên). AI gửi thì thiếu tệp hoặc CSV cũ hơn `-s.dxf` bị chặn; người tự gửi trong ứng dụng không bị chặn vì tệp. `--text-file` giờ vẫn đóng gói tệp. CAP làm sau khi người check đồng ý; gửi hoàn thành không đổi.
- **Công ty tính giá lấy từ cột Công ty (cấp 1)**: ô trống thì không xuất CSV khi gửi check; công ty chưa có trong database giá được báo lúc nhận đơn và `lamdon cap-csv` không ghi CSV cho tới khi thêm vào.
- **`lamdon ref-build` đơn repeat một phần chạy được khi chưa CAP**: `<mã>.pdf` gồm các tấm repeat; CAP xong chạy lại thì gộp cả tấm mới.
- **Xoá ứng dụng OhtaTeams bản C#** (`_apps\OhtaTeams` chỉ còn `ve_dxf`, `data`): tab AI và tab Teams trên CAD chỉ gọi `OhtaTeams_Rust.exe`.
- **`-番号` của đơn repeat đặt ô mã đúng chỗ**: `lamdon ref-build` đặt ô mã tấm gốc lên dòng tấm của tờ đặt hàng (注文書, ô `vung_phieu` mới trong `chi_tiet.json`) và cạnh hình trên trang bản vẽ (`vung`). Trước đây tờ đặt hàng không có mã, còn đọc đơn bằng Claude Code không ghi `vung` nên ô mã rơi ra lề phải (đơn 131520). `ohta-doc` nay ghi hai ô này.
- **`lamdon cap-csv --gia-bao-gia "<tên tấm>=<giá>"`**: đơn có báo giá (見積) ghi giá báo làm giá tay, tính lại không đè (trước đây công cụ tự tính và lệch báo giá, phải sửa tay CSV). `ohta-doc` ghi rõ hình tròn / có tai dùng `da_giac` + `dinh`, không để `chua_co`.
- **Skill làm đơn chia khối để tiết kiệm token**: `ohta-lamdon` thành điều phối, chạy 8 khối (nhận đơn, đọc, hỏi-đáp, tham khảo, vẽ, tự kiểm dim, CAP + 番号, báo + gửi) bằng subagent riêng, mỗi khối có model / mức riêng ghi ở một bảng; bàn giao qua `aiban_giao.md`, `ai\doc_text.md` (văn bản thay ảnh), `ai\hoi_dap.json` (câu đã hỏi không hỏi lại). `cong-cu.md` tách còn phần chung 2,5 KB + `cong-cu-lenh.md` + `cong-cu-cad.md` (mở khi cần). `kiem_dim.py` chuyển vào `.claude\skills\ohta-ve`. Chạy thử đơn 131498 (bản copy, không ghi Teams): 5 khối tách nhỏ tốn 460k token (mỗi subagent ~70k cố định); gộp còn khối A (nhận + đọc, 101k) và khối B (vẽ + tự kiểm + CAP, 125k) tốn 226k, giảm khoảng 2 lần; chưa có số của quy trình cũ một hội thoại để so.
- **Ứng dụng OHTA chính chuyển sang bản Rust** (`_apps\OhtaTeams_Rust\bin\OhtaTeams_Rust.exe`): cùng đăng nhập, dữ liệu và cờ dòng lệnh với `OhtaTeams.exe` cũ, nên không phải đăng nhập lại. Nút mở ứng dụng trên tab Teams và tab Photo-to-DXF tự dùng bản mới; máy chưa có bản mới thì vẫn chạy bản cũ. Kèm `cli-anything-ohta-teams.exe`: lệnh `lamdon cap-csv` làm CAP (CSV có giá + file A + PDF) không cần mở ZWCAD.

- **OhtaTeams xuất đơn không cần mở CAD**: phòng 3 vẽ xong thì tự gom bản vẽ thành `<đơn>-s.dxf` và để ZWCAD chạy ẩn xuất `<đơn>.csv` có tính tiền, file A và PDF (có ô tắt, có nút **📦 Gom & xuất**). Còn lỗi đỏ thì không tạo file A / PDF, phòng 3 hiện lỗi. File A / PDF đã sửa tay không bị ghi đè (ghi bản `(2)`).
- Tab CSV: lệnh **`OHTA_XUAT_DON`** chạy cả lượt quét → CSV có giá → file A → PDF không hỏi gì; PDF tự động in giữ màu layer (cyan, trắng in đen). Chữ ケガキ / スリット viết bằng font mặc định được đổi sang font viền TXT trước khi tách nét.
- Phòng AI: **F-name nhỏ theo cỡ tấm** (tấm nhỏ dưới 100 chữ cao 6, dưới 400 cao 12) thay vì luôn cao 24; **M và Z lấy đúng bảng tab Fname** (AI ghi `SUS304` thì tự thành `SUS304 No.1` / `2B` theo độ dày, Z theo M, kèm nhắc 🟡 kiểm lại; không có trong bảng → 🔴).
- Phòng 1 có ô **Công ty (tính giá)**: tự điền từ cột Công ty của đơn, gợi ý tên chuẩn của bảng giá, bấm **✓ Xác nhận** thì lúc xuất CSV mới tính giá.
- **Cột đơn tự cập nhật**: bấm ▶ Bắt đầu ở phòng 1 (hoặc dòng lệnh `--nhan-don <mã>`) ghi Người triển khai = người đăng nhập và đổi Trạng thái "Chưa triển khai" thành "Đang triển khai"; gửi check bằng `--gui-chuoi-don` ghi Người check = người được tag, đổi "Đang triển khai" thành "Đang check". Người cũ bị ghi đè được báo lại; đơn Đã hoàn thành / STOP không đổi Trạng thái.
- OhtaTeams dòng lệnh **`--gui-chuoi-don <mã> --ai "<model>(<mức>)" --tag <tên>`**: tự soạn tin trả lời chuỗi đơn theo mẫu `_apps\OhtaTeams\data\mau_tin_don.txt` (nhãn AI, sửa tay -s.dxf, chỗ nhờ check kỹ, câu hỏi đã xác nhận, chuyện còn phải hỏi khách) và tự đóng gói `<mã>.zip`; `chi_tiet.json` thêm `hoi_dap` (câu hỏi Q1, Q2… + trả lời) và `can_check`.
- Bảng triển khai của AI chuyển vào `ai\<đơn>-ai.csv`; `<đơn>.csv` ở thư mục đơn giờ là CSV có tính tiền.

## v1.5.1

- **GRO không còn biến nét dim thành nét cắt**: bước dọn nét trùng không nối các đoạn dim nối đuôi nhau nữa. Sửa thêm lỗi mất tấm khi lọc cạnh khung, và ghi CSV vẫn được khi máy lỗi ADODB.Stream.
- **Tab Guro không tự quét khi chuyển sang bản vẽ khác đơn Guro**: chỉ tự quét khi tab đang mở và bản vẽ đã chạy GRO.
- **Tab CSV**: tự thu gọn khung MText của F-name trước khi quét; khung in không có F-name thì báo ở tab Error (trước đây bỏ qua tấm mà không báo); thêm nút **Kiểm tra lại**; báo rõ lý do khi không tải được danh sách công ty; không còn cắt mất chữ N đầu mã tấm; Khung_IN tự nới khi F-name dài hơn.
- **Tab Gia công mới**: vẽ từ mẫu biên dạng rồi chèn vào bản vẽ.
- **Tab More thêm 6 lệnh**: `BN` bẻ nhanh, `DSC` đặt DIMSCALE, `FQD` sắp lại chữ dim sau QDIM, `NMK` tạo mã khắc từ F-name, `MC` mirror cụm quanh tâm, `DSL` vẽ spline nhanh.
- **OhtaTeams**: tải được đơn ở mọi kênh đã chọn.

## v1.5.0

- **Tab CSV mở cho mọi máy, bỏ nhãn beta** (v6.1): quét theo vùng / toàn bản vẽ, tính giá tự động, file A, PDF, kiểm Fname, báo lỗi theo từng tấm. Cần chuỗi kết nối bảng giá (⚙ của tab CSV) mới tính được tiền; xin quản lý.
- **Tab More thêm 3 lệnh**: **`VN`** tạo ký hiệu bẻ theo góc bẻ, **`S2A`** tạo file A nhanh từ file S, **`XT`** EXPTEXT nhiều text cùng lúc không lỗi nét (ZWCAD). Lệnh **`KT`** kiểm tra kín hở vẫn ở tab More.
- **Web hướng dẫn tương tác** `_docs\huong-dan\huong-dan-v1.5.0.html`: KT / VN / S2A / XT, quy trình CSV, cách tính tiền (có máy tính thử), phần cài đặt, Guro và Google Sheet (Fname), so bản mới với bản cũ. Mở bằng trình duyệt, không cần mạng.

## v1.4.5

- Tab **Guro v1.7** — lệnh mới **`KT`**: kiểm tra nét cắt kín / hở và nét chưa ByLayer trong cửa sổ nổi riêng (không cần mở tab Guro): quét chọn, bấm lỗi để zoom tới (khoanh đỏ), chuyển nhanh về ByLayer.
- Guro: chữ khắc nhận đủ hơn (chữ `C` đứng một mình, `C3` trong dãy `A3 B3 C3 D3`, mọi chữ trong hình); chữ trông như kích thước (`C3`, `R5`…) thì báo nghi vấn, mỗi tấm một dòng.
- Guro: cặp `t9*本図 1本 / t9*逆図 1本` ghép đối xứng đúng (chữ 本 đếm không còn làm dòng 逆図 bị hiểu là 本図).
- Guro trên AutoCAD: sửa lỗi "bad DXF group (7 . T)" ở bước xếp cụm.

- **Tab CSV chạy hoàn toàn bằng C#**, bỏ lisp xuất CSV: quét chỉ đọc bản vẽ (không tạo text, không đổi màu khung, không tạo file -ERROR.dwg), một tấm lỗi không dừng cả lượt, mọi lỗi nằm trong danh sách trên tab, bấm để zoom tới đúng vị trí.
- **Tab CSV (chỉ máy admin, thử nghiệm)**: thay lisp `xuat_csv` — nút **Quét theo vùng** / **Quét toàn bản vẽ** phân tích tấm và lưu thông tin vào `data\<đơn>-data.csv` (không còn để text thông tin trên bản vẽ; mỗi lần quét là một lần làm mới), **Xuất CSV** tạo file cuối `<đơn>.csv` (10 cột gửi nhà máy, có cột 曲げ) — còn tấm lỗi hoặc Excel đang mở file thì không ghi; khung chú thích / bảng mẫu tự bỏ qua. Chế độ tính chọn bằng 3 nút Thường / Gia công / VL khách ở cuối tab. **Danh sách tấm** dạng thẻ như bảng giấy (rút gọn: Q · M · T · X × Y · gia công · giá tiền; nút **Xem chi tiết** mở thêm lỗ · tapu & sara · pitchi · vát · đường bẻ), sửa thẳng F-name (N/Q/M/T), MText thông tin tấm và giá báo giá; bấm tấm lỗi thì zoom tới và khoanh vòng đỏ tạm. Gõ `CSV` để mở tab.
- **OhtaTeams — khu 🤖 AI gộp lại còn 3 phòng**: **1 Nhận & Đọc** (mỗi bản vẽ chỉ gửi AI một lần, đọc luôn cả tiết diện và các điểm nghi vấn — nhanh hơn, tốn ít hơn khoảng 3 lần), **2 Kiểm tra & Hỏi** (luật kiểm tự chạy lại sau mỗi ô sửa; sửa cả tiết diện ngay trên bảng; kiểm lại câu trả lời chỉ gửi chữ), **3 Triển khai & Vẽ** (không gọi AI nữa).
- **Phòng 2 gọn lại theo bản vẽ → tấm**: mỗi tấm một mục tên `<đơn>-1, -2…` với M · T · Q, ảnh cắt từ bản vẽ khách, ghi chú đặc biệt và câu hỏi của chính tấm đó; sửa thông số trong khung riêng. Mẫu vẽ trong thư viện được tìm ngay lúc đọc và hiện ở phòng 2; hình chưa có mẫu thì AI đề xuất mẫu luôn tại phòng 2. Bấm ✓ Xác nhận là app tự vẽ DXF, không phải bấm thêm.
- **Cấu trúc thư mục đơn mới**: bản nháp `<đơn>-番号.PDF` và bảng triển khai `<đơn>.csv` (trước là `ai\trien_khai.csv`) nằm ngay **thư mục đơn**; hồ sơ **mỗi tấm một thư mục** `ai\ho_so\<đơn>-n\` (`<đơn>-n.md`, ảnh cắt `<đơn>-n.png`, sơ đồ đỉnh `<đơn>-n-dinh.png`, vùng cắt `anh.json`); ghi chú chung `_don.md` vẫn ở `ai\ho_so\`. Đơn làm trước đó tự chuyển tệp sang chỗ mới khi mở phòng AI của đơn.
- Bản vẽ DXF **tự căn tỉ lệ dim theo cỡ tấm**: tấm nhỏ (cạnh < 400 mm) thu nhỏ chữ / mũi tên dim, chữ ghi chú, khoảng cách các hàng dim và nhãn (tấm 100 × 50 còn 0.35 lần) — không còn dim to quá so với hình; tấm lớn giữ như cũ, F-name giữ cỡ.
- **🤖 Phòng AI làm nhiều đơn cùng lúc**: nút **🤖 Phòng AI** trên đầu tab Teams mở màn hình tổng 3 cột (Phòng 1 · Nhận & Đọc, 2 · Kiểm tra & Hỏi, 3 · Triển khai & Vẽ) — mỗi đơn hiện ⏳ chờ hàng / ⚙ AI đang làm (kèm thời gian) / 👤 chờ người / ✓ xong; nhấp đúp mở phòng AI của đơn. Mỗi phòng có **hàng đợi**, chạy một đơn một lúc, 3 phòng song song: phòng 1 đọc xong đơn A thì A sang phòng 2 chờ người, phòng 1 lấy ngay đơn B. Đưa đơn vào phòng 1: chuột phải đơn → **➕ Đưa vào phòng AI**, hoặc tích nhiều đơn → **➕ Đưa vào phòng AI** trên thanh đơn đã chọn. Mọi nút trong phòng AI của đơn cũng vào hàng của phòng tương ứng (Huỷ: bỏ khỏi hàng / dừng). Dưới màn hình: **nhật ký** việc từng phòng và **luồng suy nghĩ của AI** (ô *Hiện suy nghĩ của AI*, mặc định tắt — tốn thêm token: key API Claude gửi kiểu streaming hiện dần tóm tắt suy nghĩ + chữ AI viết; Claude Code / Antigravity hiện dần dòng CLI in ra). Đóng app thì hàng đợi mất, trạng thái từng đơn vẫn đọc lại từ thư mục đơn.
- Đường dẫn nhãn lỗ: mũi tên chạm mép lỗ (không chỉ vào giữa), có gạch chân dài bằng chữ, chữ gắn với đường dẫn.
- Bản vẽ theo bản người sửa (18/11): dấu tâm mọi lỗ, nối tâm các lỗ khi bản khách có vẽ, nhóm lỗ tròn ghi dim `n-Øx`, đường dẫn nhãn ngắn từ lỗ gần nhất, chữ dim ngắn ở 2 đầu chuỗi ra ngoài, đường tâm tấm chỉ theo hướng có dim từ tâm.
- **Dim giống bản khách**: khách có dim vị trí thì bản vẽ chép **đúng từng chuỗi dim của khách** (mỗi chuỗi một hàng, ngang ở trên, dọc ở phải, vd `10|150|155|155|150|15` và `190|120` riêng), chỉ thêm dim tổng nếu thiếu; có **đường tâm** qua tâm tấm. **Lỗ khoá / 変形孔** (Ø lớn + Ø nhỏ, mọi lỗ cùng hướng như hình chi tiết A) vẽ đúng hình, nhãn `12-変形孔 Ø12+Ø7`, kèm **hình chi tiết A (5:1)** bên trái tấm. Dim đặt **đúng chỗ khách đặt** (AI đọc toạ độ đường dim — được nằm trong hình, vd `190 | 120`, `190 | 190`).
- **Tách đọc bản vẽ làm 2 bước**: **bước 1** (phòng 1) chỉ đọc cả trang (thông số, lỗ, dim, vùng, nghi vấn) + **cắt ảnh từng tấm**, chưa chọn mẫu vẽ; **bước 2** ở phòng 2 — xem ảnh cắt đúng tấm rồi bấm **🔍 Đọc kỹ & chọn mẫu** (mỗi tấm thêm nút 🔍 Đọc kỹ lại): AI đọc kỹ ảnh cắt (PDF và cả DXF) rồi **chọn mẫu vẽ + thông số mẫu**, sau đó vẽ sơ đồ đỉnh. ✓ Xác nhận khoá khi còn tấm chưa qua bước 2. Đơn đã đọc kiểu cũ (đã có mẫu) coi như xong bước 2.
- **🧪 Thử nhanh** (nút trên đầu tab Teams, không cần đơn): dán ảnh chụp MỘT hình (Ctrl+V), kéo thả hoặc chọn ảnh / PDF / DXF → AI đọc kỹ hình + chọn mẫu (bước 2, không đọc cả trang) → vẽ **chỉ hình + dim** ngay (không F-name, Khung_IN); 📐 Mở DXF. Chưa ưng: **✎ Sửa thông số** (chi_tiet.json) hoặc **📄 Mã mẫu** rồi **🔁 Vẽ lại** (không tốn AI); chưa có mẫu → **✨ AI viết mẫu**; máy Admin **➕ Thêm vào thư viện**. Cột trái **Các lần đã thử** (ảnh nhỏ + giờ + mẫu + kích thước): bấm để xem / vẽ lại, **🤖 Đọc lại (AI)**, **🗑 Xoá lần thử**. Lưu ở `%LOCALAPPDATA%\OHTA_TOOL\thu_nhanh\<giờ>` (không mất khi dọn %TEMP%; lần thử cũ trong %TEMP% vẫn hiện).
- Mẫu tấm phẳng chữ nhật **đổi tên `phang` → `4canh`** (đơn cũ tự đổi khi mở). Bản vẽ theo bản chuẩn 130996-3: lỗ tròn đứng một mình ghi **dim Ø** (không leader `1-Ø39`); đường gióng dim kéo từ **tâm lỗ**; chuỗi dim chỉ một mốc giữa thì chỉ dim mép → mốc; khoảng dim theo cỡ tấm (tấm nhỏ 32, tấm lớn 80 / 44); **F-name** đặt bên phải tấm nếu Khung_IN gọn hơn (không thì dưới tấm như cũ).
- **Thư viện mẫu vẽ chia thư mục theo nhóm** (`ve_dxf\thu_vien\tam_don`, `tam_be`, `tam_cuon`…) để dễ tìm khi thư viện lớn; 📚 Thư viện mẫu hiện `nhóm / tên`, danh sách mẫu gửi AI kèm `[nhóm]`, mẫu AI viết khai `NHOM` và ➕ Thêm vào thư viện chép vào đúng thư mục nhóm. Đơn cũ không ảnh hưởng (chỉ ghi tên mẫu).
- **📚 Thư viện mẫu vẽ**: mỗi mẫu khai đủ thông số bằng chữ cái (x, y, r1, r2…) kèm ảnh hướng dẫn; bấm vào mẫu để xem ảnh, bảng thông số cần nhập và vẽ thử với số tuỳ ý. Cùng một mẫu nhưng số khác (vd bán kính cung) thì AI đọc thông số lúc đọc bản vẽ; dim khách lệch với hình vẽ thì báo lệch.
- **Bản vẽ DXF có lỗ**: AI đọc vị trí tâm từng lỗ; mọi mẫu đều vẽ được lỗ tròn, lỗ taro (Ø mồi theo bảng TMT), lỗ 皿, lỗ dài, kèm nhãn `n-Ø10` / `n-M6` và dim vị trí. Sửa lỗ / ケガキ ở ✎ Sửa thông số. Chuỗi dim dài quá 12 đoạn tự tách hàng.
- Sửa lỗi đọc bản vẽ báo **"The compiled grammar is too large"**: mẫu JSON gửi AI đã phình quá giới hạn của API — làm gọn lại (tiết diện, thông số mẫu dạng chữ; toạ độ dạng cặp số; chỗ bẻ suy từ tiết diện; lỗ dài / 皿 gom vào một ô).
- Đơn chỉ có **đơn đặt hàng, không có bản vẽ** (vd レーザー品(角) 2.50 × 84.7 × 804.0): AI tạo tấm phẳng từ dòng hàng (vật liệu, độ dày, kích thước, số lượng, bề mặt, ghi chú) thay vì bỏ qua.
- **Đọc phóng to từng tấm**: bản vẽ dày đặc (fax A3) trước đây AI đọc sót lỗ, nhầm số (vd 140 → 1400) vì API đọc trang PDF ở độ phân giải thấp — nay sau lượt đọc cả trang, AI xem lại ảnh cắt rõ nét của từng tấm để sửa kích thước, vị trí lỗ, dim; ghi chú và dim lệch nhau thì hỏi khách. Ảnh tấm cắt rộng hơn nên không còn hụt khung hình.
- ⚙ → 🤖 AI → **Nguồn AI = Ling** (dùng chung key + model với tab AI trên CAD): việc chữ (kiểm lại câu trả lời, rút bài học, đọc DXF dạng chữ) chạy bằng Ling; Ling chỉ đọc chữ nên lượt đọc bản vẽ PDF / phóng to vẫn gọi Claude bằng key Claude của máy.
- **Vát C / bo R góc và khoét trong cho MỌI hình** (như lỗ, không còn là thông số riêng của mẫu): ở ✎ Sửa thông số có ô **Góc vát / bo** — `trai_duoi C10; 3 R5; 120,40 C5` (đỉnh ghi bằng số trên **sơ đồ đỉnh**, tên góc hoặc toạ độ x,y) — và ô **Khoét trong** — `□40x60 R5 G30 @ 100,50; 300,50` (chữ nhật, bo R, xoay G) hoặc `[0,0 40,0 40,20 0,20] @ 100,50` (đa giác), nhiều khoét cách nhau `|`. Mỗi tấm có ảnh **sơ đồ đỉnh** (viền + số đỉnh, 1 = trái dưới theo chiều kim đồng hồ; đỉnh khoét k1.1…) cạnh ảnh cắt. Bản vẽ ghi nhãn gom `2-C10`, `4-R5`; vát / bo quá cạnh, đỉnh không có, đỉnh giữa cạnh thẳng và cung → báo lỗi; khoét vượt viền, đè lỗ / khoét khác, mép còn lại mỏng hơn T → cảnh báo sau khi vẽ. ケガキ nhập gọn `120,27.5; 180,27.5`. Đơn cũ ghi c1…c4 ở thông số mẫu phẳng tự chuyển sang ô Góc.
- Bản vẽ DXF dim giống bản khách hơn: chuỗi lỗ bước đều ghi gộp `100P×5=500`; không thêm hàng dim thừa cho cạnh vát C, rộng × dài lỗ dài (đã có trên nhãn). Ảnh cắt tấm gọn hơn (nới 30% thay vì 100%) để AI phóng to thấy rõ — và AI được dặn xét từng góc, vì khách thường chỉ ghi nhãn C ở một góc.
- Phòng 2: **🔄 Cập nhật theo câu trả lời** — trả lời đủ câu hỏi rồi bấm, AI sửa thông số tấm theo câu trả lời (vật liệu, kích thước, tiết diện, mẫu vẽ, thông số mẫu, lỗ…), câu đã áp tự ✓ Đã xử lý, câu mơ hồ thì hỏi lại; dòng trạng thái liệt kê từng ô đã đổi, ô đổi có dấu ↺ và không tính vào bài học. Mỗi tấm có **hồ sơ `.md`** (thông số, mô tả chi tiết, câu hỏi + trả lời) — phòng 3 gửi hồ sơ này cho AI khi cần viết mẫu vẽ mới. `N=` của F-name luôn là tên tấm `<đơn>-n`.
- **Bản vẽ DXF giống bản chuẩn xưởng**: cung vẽ cung thật (không còn chia nhỏ thành đoạn), dim tổng X / Y trên layer `1-XY` (X dưới, Y phải), chuỗi dim chi tiết phía dưới, dim bán kính R, dấu **ケガキ** (chữ thập + `n-ケガキ`, AI đọc vị trí dấu từ bản vẽ khách), F-name dưới tấm (`N=` lấy bango khi thiếu, `T=12.0`), Khung_IN tỉ lệ khổ A. **Luôn đủ kích thước của khách**: AI đọc mọi dim khách ghi, bản vẽ thiếu dim nào thì tự thêm (ngang / dọc / R), không thêm được thì báo sau khi vẽ.
- **Bài học đọc bản vẽ**: khi xác nhận, AI xem những ô bạn đã sửa, chỉ ra mình đọc sai ở đâu và đề xuất bài học; máy Admin duyệt thì lần đọc sau AI áp dụng. Chọn thư mục bài học dùng chung ở ⚙ → 🤖 AI để mọi máy cùng học.

- **OhtaTeams** — khu **🤖 AI** trong chi tiết đơn (máy Admin, đang thử): **▶ Bắt đầu** tải mọi tệp của đơn (đính kèm + chat) về thư mục đơn, gộp bản nháp `<mã>-番号.PDF`, rồi AI đọc từng bản vẽ PDF / DXF ra bảng tấm (vật liệu, độ dày, số lượng, kích thước, bẻ, lỗ, ghi chú JP + VI). Sửa thẳng trong bảng; ô ⚠ là AI không chắc.
- Khu AI nằm ở khung bên phải danh sách đơn: **chuột phải vào đơn → 🤖 Mở trong phòng AI**. ⚙ Cài đặt chia tab, có tab **🤖 AI** (key Claude, model, quy chuẩn).
- Phòng **Kiểm tra**: xác nhận bảng tấm → **▶ Kiểm tra** tìm cạnh bẻ ngắn / lỗ gần đường bẻ (Lmin bảng TV), R uốn, cuộn, taro, độ dày cần xác nhận, thiếu kích thước, mâu thuẫn… chia **Hỏi khách / Hỏi nội bộ / Tự xử lý**; soạn お問い合わせ / 連絡します và gửi lên chuỗi đơn; ô **Trả lời** cho từng vấn đề.
- ⚙ → 🤖 AI → **Nguồn AI**: chạy AI bằng **Claude Code** hoặc **Antigravity** đã cài và đăng nhập trên máy thay cho key API (tính trong gói của người dùng, chậm hơn).
- Phòng **Triển khai**: AI đọc tiết diện, chương trình trải phẳng theo bảng TV (V, δ như tab Fname; ấn 1 lần, cuộn), ra **X × Y** và **trien_khai.csv**, đổi V từng tấm, gửi bảng tóm tắt lên chuỗi đơn để người check kiểm. Nút **📐 Vẽ DXF** vẽ bản trải phẳng (ezdxf, trên môi trường vẽ của xưởng: layer, kiểu chữ, dim, F-name thật) cho từng tấm theo thư viện mẫu biên dạng; gặp hình chưa có mẫu thì AI đề xuất mẫu mới, máy Admin duyệt thêm vào thư viện. Máy cần Python + ezdxf (app hỏi cài).

## v1.4.4

- **Guro 1.6.4**: cặp tấm 本図 / 逆図 ghi số lượng kiểu dấu nhân (`本図 ｔ6*2` + `逆図 ｔ6*2`, không có 枚) nay ra đúng số lượng và tách đủ 2 tấm — trước đây CSV để trống Q và báo `Error Q!!!`. Dòng quy cách thép dẹt `FB6*50` không bị nhầm là số lượng.

## v1.4.3

- Tab **Print (`OI` v2.1)**: tự động thêm ô **`材料寸法チェック`** vào góc trên-trái mỗi trang PDF khi in chế độ **Theo khung**, tự tính kích thước theo tỷ lệ từng khung `Khung_IN` (mặc định `150 × 50 mm CAD`, chỉnh/bật-tắt trong **⚙ Cài đặt in**), và thu nhỏ nhẹ hình in gốc xuống dưới để không bị đè.
- Sửa lỗi mất/cắt hình khi trang PDF tạm từ CAD xoay 90°/270°.
- Sửa lỗi `Cannot append to plot stamp log file.` và tối ưu tốc độ khi in nhiều khung trên AutoCAD 2027.

## v1.4.2

- Tab **Guro v1.6.3** — **GRO chạy nhanh hơn nhiều**: bản vẽ lớn từ ~67 giây còn ~27 giây (ghép hình chiếu, cung bo góc, đọc text số, khớp dim, chuyển layer nay chạy bằng C#).
- Tab Guro có **thanh tiến độ** khi đang chạy GRO: hiện bước đang làm và % hoàn thành.
- Chân dim góc dài hơn 45 mm cũng được chuyển sang `1-SUNPOU`.
- Tấm gộp có đầu nhô cao không còn bị báo nhầm "khung vẽ nhầm".
- Dấu độ kiểu `45ﾟ` không còn bị báo là "ghi chú tiếng Nhật mới". 裏 đứng một mình không còn bị hiểu là 逆図.
- Cảnh báo khi máy còn nạp DLL GURO cũ (GROZWCAD / ZwCadPlugin) gây trùng lệnh.
- Tab **Fname**: góc bẻ thử nhập kèm thông số dao (最長 / L / Z / Rend), tự gợi ý theo dữ liệu có sẵn.
- Sau khi cập nhật, **đóng ZWCAD rồi mở lại**.

## v1.4.1

- Tab **AI**: thêm **💬 Chat với AI (Ling)** — hỏi đáp trực tiếp trong tab, chữ trả lời hiện dần, bật/tắt "Hiện suy nghĩ", hiện tên model đang dùng.
- **📎 Gửi khung**: quét chọn khung in để AI đọc kèm (cả toạ độ từng đối tượng, AI tự đo được kích thước).
- Lịch sử chat lưu trong thư mục **`OHTA_AI`** cạnh bản vẽ (mỗi cuộc một file, mở lại được); nút **📝 Xuất mô tả** cũng ghi vào `OHTA_AI\mo-ta`.
- Nút ⚙ có mục **Ling API**: nhập key, đổi tên model, kiểm tra kết nối.
- Phần **▶ Kiểm tra** chạy được bằng Ling: ô **Model** chọn `Ling (model trong ⚙)`.

## v1.4.0

- Tab **AI v0.2 (beta)** *(mở thử nghiệm cho các máy Admin)*: kết hợp mô hình **Kev-0.8B** chạy mạng LAN (`http://NGUYEN-A-HUNG:8008`) và **Claude API** để kiểm tra bản vẽ.
- **Tự phân loại tấm gia công sau cắt laser**: dán nhãn `[BE]`, `[VAT]`, `[CUON]`, `[SARA]`, `[TAPU]`, `[PHANG]` (hoặc ghép nhiều công đoạn) ở góc trên-trái khung trên layer `AI-PHAN-LOAI`.
- **Kiểm tra F-name, ghi chú & chuẩn xuất CSV**: đối chiếu `M= / T= / Z=` theo bảng vật liệu chuẩn, tấm nhám `SIMA` / `CPL`, số lượng `Q=`, trùng tên `N=`, trộn `TEXT` + `MTEXT` trên `2-F-NAME`, đối tượng lạ trên `0-KAKOU`, chú thích đường bẻ và khối MText Bước 1 xuất CSV.
- **Tự đồng bộ luật AI qua mạng LAN**: máy Admin không cần cài Kev hay Python — chỉ cần cập nhật từ GitHub là chạy ngay chế độ Kev (LAN) và tự tải bộ luật `.md` mới nhất từ máy chủ mỗi lần kiểm tra.
- Bổ sung quy tắc hướng dẫn xử lý lỗi ZWCAD treo giữa chừng khi chạy GRO do còn lisp GURO cũ trong Startup Suite.

## v1.3.3

- Tab **Guro v1.6.2** — sửa lỗi ZWCAD trên một số máy: bấm **Chạy GRO** báo "buoc nhannet (C#) loi: undefined function" và dừng, NETRELOAD cũng không hết. Sau khi cập nhật, **đóng ZWCAD rồi mở lại**.
- Nhật ký báo lỗi ghi thêm các DLL đã nạp vào CAD để sửa lỗi nhanh hơn.

## v1.3.2

- **Báo lỗi gửi ở nền**: bấm Gửi là form đóng ngay, vẫn làm việc tiếp được. Tiến trình gửi (% tải lên, Huỷ gửi) hiện ở khung **BÁO LỖI** trên tab Info; gửi xong có thông báo trên dòng lệnh.
- Nhật ký gửi kèm báo lỗi ghi đầy đủ hơn (lệnh đã chạy, từng bước và thông báo của GRO, cài đặt GRO) để sửa lỗi nhanh hơn. Lỗi GRO thì tự tick sẵn gửi kèm bản vẽ (bỏ tick được).
- Tab **Guro v1.6.1**: khi một bước C# của GRO lỗi (hộp "buoc ... (C#) loi") cũng hỏi gửi báo lỗi cho admin.

## v1.3.1

- Vá bảo mật cho bản ZWCAD: cập nhật thư viện mã hoá đi kèm tab **PRINT** (gộp PDF) lên bản đã sửa 2 lỗi có thể làm treo chương trình. Không đổi cách dùng.

## v1.3.0

- **Báo lỗi cho admin**: nút **🐞 Báo lỗi** trên tab Info (hoặc gõ lệnh `OHTABUG`). Viết mô tả, chọn mức độ, tool tự gửi kèm ảnh cửa sổ CAD, phiên bản và nhật ký; tuỳ chọn gửi kèm bản vẽ / CSV.
- Khi một lệnh (hoặc **Chạy GRO**) gặp lỗi, tool hỏi "Gửi báo lỗi cho admin?" — bấm Có là form điền sẵn lỗi. Bấm Esc huỷ lệnh thì không hỏi.
- Mất mạng lúc gửi: báo lỗi được lưu lại và tự gửi ở lần mở bảng OHTA sau.
- Tab **Guro v1.6**: GRO ghi nhật ký và nối vào báo lỗi.
- Tab **Guro v1.6** — sửa lỗi tách tấm: thanh vẽ liền nhiều tấm (vd `570 | 240`, `390 | 840 | 725`) mà ghi chú dài hơn đoạn ngắn thì không cắt, một tấm ôm cả hai hình, tấm kia không có hình. Nay cắt đúng. Sau khi cập nhật, đóng CAD rồi mở lại.

## v1.2.3

- Tab **Guro v1.5.3** — sửa lỗi ZWCAD (từ v1.2.2): bấm **Chạy GRO** báo "buoc nhannet (C#) loi: undefined function" và dừng, nhất là với bản vẽ có chữ Nhật. Sau khi cập nhật, đóng ZWCAD rồi mở lại.

## v1.2.2

- Tab **Guro v1.5.2** — sửa lỗi:
  - ZWCAD bấm **Chạy GRO** báo lỗi "consp nil" và dừng.
  - Chữ Nhật trong ghi chú hiện thành dấu "?".
  - Tab **Nét Chưa Đổi** (bảng DST) liệt kê nhầm bango, tên bản vẽ, khung bao.
  - Tab **Thông Tin** chỉ ghi "xem chi tiết ở dòng lệnh" — nay hiện rõ từng cảnh báo (dòng số lượng không ghép được kèm vị trí, ghi chú không đọc được số lượng…).
  - Bấm nút trên tab Guro không còn in 2 dòng nạp lisp lên dòng lệnh.

## v1.2.1

- Tab **Guro v1.5.1**: chạy GRO trên bản vẽ mới chưa lưu giờ báo "Bản vẽ chưa lưu" và dừng, không ghi CSV / PDF vào thư mục tạm nữa. Lưu bản vẽ (Ctrl+S) rồi chạy lại.

## v1.2.0

- Tab **Print** mới (lệnh `OI` v2.0, thay lisp OI cũ): in khung `Khung_IN` / vùng quét / extents ra PDF, gộp 1 file, không cần Ghostscript.
- Cấu hình in tự đặt tên (vd "Đen trắng" dùng ctb khác) ở nút ⚙; mục "Theo bản vẽ" lấy máy in / khổ / ctb của bản vẽ nếu có.
- File PDF đã có: hỏi Ghi đè / Lưu thành (1) / Huỷ in.
- Tab **Fname v1.2**: bổ sung **T thực** của tấm ngay trong cửa sổ "Bổ sung vật liệu" (kèm 1–3 ảnh bằng chứng, người xác nhận, ghi chú); máy gửi dùng được ngay, T thực bổ sung có dấu `*` và chú thích ở cuối bảng.
- Fname: dữ liệu T thực hiển thị tách sang bảng `tam` riêng (vd SUS SIMA T=6 → T thực 6.2); Sheet có thể đặt phiên bản tối thiểu — bản cũ hơn sẽ không ghi được lên Sheet.
- Fname: mục Cài đặt > Bổ sung dữ liệu chia rõ 3 phần (vật liệu / góc bẻ thử / T thực), có cảnh báo khi liên kết dữ liệu lỗi.
- Tab Guro: sửa lỗi máy khác bấm **Chạy GRO** báo không tìm thấy `guro_gro.lsp`.

## v1.1.1

- Tab **Info** mới (cuối bảng OHTA): nhà phát triển, phiên bản Tool, phiên bản từng tab (Fname, Guro, More), số lisp / lệnh của mỗi tab.
- Nút **Kiểm tra cập nhật** và **Quay về bản trước** ngay trong tab Info.
- Đầu mỗi tab hiện kèm phiên bản, vd `GURO · v1.5`.

## v1.1.0

- Tự cập nhật từ GitHub: mỗi lần mở bản vẽ, nếu có bản mới sẽ hỏi "Cập nhật ngay / Để sau".
- Lệnh `OHTAUPDATE` kiểm tra bản mới ngay; `OHTAROLLBACK` quay về bản trước lần cập nhật gần nhất.
- Lisp / nút bạn tự thêm bằng nút ＋ được giữ nguyên khi cập nhật.
- Tab Guro: lệnh GRO mở tab, `GROCHAY` đánh số; cài đặt GURO 2 tab Chung + Ghi chú.
