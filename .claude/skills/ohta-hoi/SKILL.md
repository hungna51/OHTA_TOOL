---
name: ohta-hoi
description: >
  Gửi câu hỏi xác nhận của một đơn OHTA cho người phụ trách đơn (cột 担当者): tin tag người phụ trách kèm ảnh minh hoạ
  vào chuỗi đơn ở kênh OHTA-日本, rồi THÊM Trạng thái "Câu hỏi - xác nhận" (giữ trạng thái đang có).
  Dùng khi người dùng bảo "gửi câu hỏi Qn đơn <mã> cho phụ trách", "hỏi phụ trách xác nhận …", "gửi xác nhận kèm ảnh".
---

> Đường dẫn `OHTA_TOOL\…` tính từ thư mục chứa `.claude\skills` gốc. Skill cài bằng liên kết thì lấy nó từ `(Get-Item ~\.claude\skills\ohta-lamdon).Target` (PowerShell), bỏ phần `\.claude\skills\ohta-lamdon`.

# Hỏi người phụ trách xác nhận

**Gửi / ghi lên Teams đứng tên AI OFT: theo [ghi-teams.md](../ohta-lamdon/ghi-teams.md)** — thay mọi lệnh gửi bằng CLI ghi bên dưới.

Công cụ và luật chung: [cong-cu.md](../ohta-lamdon/cong-cu.md) — đọc trước; lệnh CLI ở [cong-cu-lenh.md](../ohta-lamdon/cong-cu-lenh.md), xem / sửa DXF ở [cong-cu-cad.md](../ohta-lamdon/cong-cu-cad.md) (mở khi cần). Gửi tin thay người dùng: chỉ gửi thật sau khi người dùng duyệt nguyên tin và ảnh.

1. **Người nhận**: `orders get <mã> --refresh --json` → cột `担当者 (Phụ Trách)` (vd `チャック`). Tên tag Teams = tên người
   mà `lamdon send-done <mã> --dry-run` in ở dòng `tag …` (vd `ドー・フー・チャック`); biệt danh ở `%LOCALAPPDATA%\OHTA_TOOL\teams\biet_danh.json`.
   Chỉ tag người phụ trách, không tag người check (họ ở cùng chuỗi nên vẫn thấy).
1b. **Câu hỏi về cách làm tấm** (lỗ gần đường bẻ, khoét, gia công…; không phải giá, không phải số khách ghi thiếu): soạn bằng kho trước, theo [tra-kho.md](../ohta-lamdon/tra-kho.md), tên skill `ohta-hoi`: `kiem-tra` `soan-hoi` với `khuon` + `cach`, hoặc `nhom` + `noi_dung` lấy đúng chữ ở bảng `truong_hop`.
   - Dùng nguyên `cau_hoi` (mã đơn, công ty, ngày hoàn thành ở `tham_khao`; đơn làm ngược lại ở `nguoc`) làm câu tiếng Việt của tin, không thêm đơn khác; các phần còn lại của tin vẫn theo bước 3.
   - `cau_hoi` trống: có `quy_chuan` thì làm theo, không hỏi; có luật Chặn hoặc `chua_kiem` thì báo người dùng.
   - Tấm SUS dày đúng 14: xét "Bẻ đặc biệt" trước, chưa xét thì chưa hỏi rạch slit.
   - Kho chỉ soạn. Người dùng vẫn duyệt nguyên tin và ảnh ở bước 3 rồi mới gửi. Chưa tra được kho thì tự soạn như dưới và nói rõ.
2. **Ảnh minh hoạ** → `ai\hoi_<Qn>.png`: một ảnh ghép, trái = vùng cắt bản vẽ khách chỗ đang hỏi, khung đỏ quanh đúng
   số / nét đang hỏi; phải = **sơ đồ phóng to so sánh các phương án**: đang làm = nét xanh liền, phương án khác = đỏ đứt,
   dim ghi số của từng bên, nhãn chỉ vào chỗ khác nhau. Nhãn bằng **tiếng Nhật** (chuyển thẳng cho khách được).
   - Viết `ai\hoi_<Qn>.json` theo mẫu [mau_anh_hoi.json](mau_anh_hoi.json) (chép rồi sửa) → `python -I <thư mục skill>\anh_hoi.py <tệp json>`.
   - Toạ độ sơ đồ lấy từ DXF khách (mm, y lên), không ước lượng bằng mắt. `cat` / `khung` = tỉ lệ 0..1 của trang PDF.
   - Câu không so được bằng hình (vật liệu, số lượng…): chỉ cần vùng cắt + hình đang vẽ (`ai\ban_ve\<mã>-n.png`).
   - **Khung đỏ (người dùng chốt 02/12/2026, đơn 131542):** ảnh câu hỏi phải **đóng khung đỏ** (nét dày ~2.5) quanh từng tấm / từng chỗ đang hỏi để nhìn là hiểu ngay; **mỗi khung chỉ chứa thông tin của MỘT tấm** (tiêu đề tấm + phần hình liên quan), hỏi nhiều tấm thì mỗi tấm một khung trong cùng ảnh (hoặc mỗi tấm một ảnh). Không để hai tấm chung một khung. Chữ khắc / nét vẽ lại từ DXF phải đủ đậm để đọc được (đừng để xám nhạt). Mẫu: `ai\hoi_khac.png` của đơn 131542.
   - Mở ảnh kiểm trước khi gửi: khung đỏ đúng chỗ, chữ không đè nét / đè nhau.
**Số câu và người nhận quyết cách hỏi (người dùng chốt 02/12, sửa 04/12/2026):** đơn chỉ **1 câu** → một tin, một ảnh theo mẫu bên dưới. Đơn **từ 2 câu trở lên** → không gửi nhiều tin: hỏi người trong công ty bằng trang HTML (mục "Chọn định dạng theo người nhận" cuối file); hỏi khách bằng PDF `python -I pdf_hoi.py <thư mục đơn>` (cùng thư mục skill) ra `ai\<mã>-hoi-xac-nhan-VI.pdf` (chỉ câu chưa có `tra_loi`, `--tat-ca` nếu cần đủ), bản tiếng Nhật `<mã>-hoi-xac-nhan-JA.pdf` để gửi mail cho khách. Luôn cho người dùng duyệt nguyên tin + tệp + đường dẫn tuyệt đối trước khi gửi.
3. **Mỗi câu hỏi một tin nhắn riêng, một ảnh** (chỉ khi đơn có đúng 1 câu; quy chuẩn 02/12/2026): ảnh lấy từ `ai\` (giữ lại, không xoá sau khi tách; tên tệp ghi ở mục `anh` của câu trong `ai\hoi_dap.json` và nhắc tên đó trong tin). Không gộp nhiều câu vào một tin. Khi trình người dùng duyệt, nêu kèm **đường dẫn ảnh tuyệt đối** của từng câu để xem ngay. Phần đính ảnh sẽ do OhtaTeams làm bằng code; đến khi có thì dùng `--image` như bước 4.
   **Tin** (tiếng Việt, giữ nguyên từ Nhật trên bản vẽ), đọc `chat read <mã> --json` trước để không hỏi lại điều đã trả lời
   (trả lời mới làm đổi bản vẽ thì báo người dùng). Mẫu:
   ```
   @<tên tag>
   [AI-<model>(<mức nỗ lực>)]
   Đơn <mã>, câu Qn: nhờ <xưng hô> hỏi khách giúp.
   Tấm <n>, <chỗ nào>: <hai nguồn lệch nhau bao nhiêu>.
   A: <phương án, kèm số đo> (đang vẽ theo A)
   B: <phương án, kèm số đo>

   Câu để chuyển khách:
   <công ty> <người liên hệ>様
   いつもお世話になっております。
   部品<n>（<材質 板厚>）の<箇所>について確認させてください。
   <図面とCADの違い>。
   A：<案> ※現状はAで作図しています
   B：<案>
   添付図をご確認のうえ、どちらが正しいかご指示をお願いいたします。
   ```
   **Mẫu hỏi đường kính lỗ không ghi (người dùng chốt 02/12/2026, đơn 131601)** — phần Nhật giữ nguyên chữ, chỉ thay mã báo giá / tên hàng / vật liệu / kích thước / mã đơn; phần Việt 1 câu cho phụ trách:
   ```
   @<tên tag>
   [AI-<model>(<mức nỗ lực>)]
   Đơn <mã>, câu Qn: nhờ <xưng hô> hỏi khách giúp. Tấm <tên> (<vật liệu> <t>, <kích thước>) không ghi đường kính <số> lỗ (khung đỏ trong ảnh).

   Câu để chuyển khách:
   <công ty> <người liên hệ> 様

   いつもお世話になっております。
   ご注文ありがとうございます。
   御見積No.<mã báo giá>（品名 <tên hàng>、<材質 板厚>、<kích thước>）の図面について確認させてください。
   <N>か所の穴の直径が図面に記載されておりません。
   添付図の赤枠の穴について、直径（φ）をご指示をお願いいたします。

   オオタNo.　<mã đơn>

   よろしくお願いいたします。

          ㈱オオタ　藤本
                            チャック
   ```
   Ảnh: khoanh đỏ đúng các lỗ đang hỏi. Loại thiếu số khác (rãnh, bán kính…): giữ khung này, đổi dòng nêu chỗ thiếu và "（φ）".
   Cho người dùng xem nguyên tin + ảnh + kênh + người tag; chờ duyệt (trong Trợ lý AHW: thẻ hỏi của app là lần duyệt, xem mục "Duyệt trước khi gửi" của [ghi-teams.md](../ohta-lamdon/ghi-teams.md)). Lưu tin vào `ai\tin_hoi_<Qn>.txt`.
4. **Gửi** (`--text "$(cat ai/tin_hoi_<Qn>.txt)"` trong bash): `chat reply <mã> --channel <channel_id> --tag "<tên tag>" --image ai\hoi_<Qn>.png --text "@<tên tag> …<tin>"`.
   - `--channel` là **mã kênh** (`channel_id` của chuỗi OHTA-日本 trong `orders get … --json` → `hoi_thoai`), không phải tên nhóm.
   - Tin **phải chứa đúng `@<tên tag>`** — `--tag` chỉ biến chữ `@<tên>` có sẵn trong tin thành tag; thiếu thì tin lên mà không ai bị tag.
   - `chat reply` không có chạy thử — bước 3 là chạy thử. Gửi xong đọc lại `chat read <mã> --json`: tin có `<at id=…>` và ảnh.
5. **Trạng thái**: TRẠNG THÁI chọn được nhiều giá trị — THÊM "Câu hỏi - xác nhận", giữ giá trị đang có (vd đang check):
   `orders edit <mã> --set "TRẠNG THÁI=Đang check,Câu hỏi - xác nhận"` (giá trị cách nhau bằng dấu phẩy; lặp `--set` cùng cột chỉ giữ cái cuối).
   Kiểm lại bằng `orders get <mã> --refresh`.
6. **Hồ sơ**: sửa `tra_loi` của Qn trong `ai\chi_tiet.json` (`hoi_dap`) thành "Tạm … — đã hỏi phụ trách <ngày>, chờ trả lời",
   để lúc gửi hoàn thành (ohta-gui) hỏi lại đã được trả lời chưa.

Có câu trả lời cho câu soạn bằng kho: trong `ai\tra_kho.json` điền `nguoi_tra_loi`, `tra_loi`, `dau_vet.thay_mat` ở mục `ket_luan` của tấm, và `cach_lam` ở `ghi_tra_loi` của lần `soan-hoi` (lỗ gần đường bẻ: đúng chữ `Rạch スリット` hoặc `Không rạch スリット`). Không ghi vào kho ở đây; ohta-check chuyển đi cùng đơn.
Có câu trả lời: sửa `chi_tiet.json` theo phương án được chọn; phương án khác cái đang làm → vẽ lại (ohta-ve) + xuất lại CSV, đã CAP rồi thì CAP lại (ohta-cap); bỏ "Câu hỏi - xác nhận" khỏi Trạng thái.
Xong khi: tin đã lên chuỗi đơn (có ảnh, tag đúng người phụ trách), Trạng thái có thêm "Câu hỏi - xác nhận", `hoi_dap` ghi đang chờ.

## Chọn định dạng theo người nhận (người dùng chốt 04/12/2026)

- **Hỏi người trong công ty (người phụ trách, người check đơn)**, đơn từ 2 câu trở lên: dùng trang HTML. Ghi json câu hỏi theo [hoi_html.md](hoi_html.md) (mẫu [mau_hoi_html/mau.json](mau_hoi_html/mau.json)), chạy `python -I <thư mục skill>\hoi_html.py <json> --out ai\<mã>-hoi.html`, rồi gửi một tin ngắn tag người nhận đính tệp đó bằng `chat reply … --file`. Người nhận chọn đáp án, bấm "Sao chép câu trả lời" và dán vào chuỗi Teams; đọc lại `chat read <mã> --json` để lấy câu trả lời.
- **Hỏi khách**: dùng PDF tĩnh, vì khách chỉ nhận qua mail và mở được PDF, không gửi được HTML: tờ hỏi ghép mỗi câu một trang (`hoi_ghep.py`, mục "Tờ hỏi khách" bên dưới), duyệt bản Việt trước rồi mới làm bản Nhật.
- Tool tự giới hạn 3 câu, tiêu đề 60 và tóm tắt 140 ký tự: vượt thì rút gọn, phần dài vào `chi_tiet`.
- Mỗi câu có ô bổ sung thông tin; dạng câu có nhánh, nhập số, xác nhận văn bản, chọn theo tấm, đánh dấu trên ảnh: xem `hoi_html.md`.
- Tab "Dữ liệu của khách": điền `khach` từ `files list` (tệp trong đơn) và `chat read` (tệp mới trong chat, kèm người gửi); PDF tải về mở luôn, tệp khác có nút mở trên Teams.
- Vẫn cho người dùng duyệt nguyên tin và tệp trước khi gửi (cách duyệt như bước 3), kèm đường dẫn tuyệt đối của tệp HTML.
- Đơn chỉ 1 câu hỏi người trong công ty vẫn theo bước 3 (một tin, một ảnh, ADR 0015).
- Câu hỏi luôn gửi thành tin riêng, không gộp chung vào tin gửi check (ohta-gui) hay báo kết quả check; một câu thì một tin một ảnh, nhiều câu thì một tin ngắn đính trang HTML.

## Tờ hỏi khách (người dùng chốt 05/12/2026 đơn 131733, sửa 08/12/2026 đơn 131871)

Khi người phụ trách bảo "hỏi khách" (khách nhận qua mail / FAX), làm tờ hỏi **dạng ghép, mỗi câu một trang**. Câu hỏi không được rải ở hai nơi (phiếu một chỗ, bản vẽ một chỗ):

- **Một trang = một câu** (A4 ngang): tiêu đề `オオタNo. <mã>　お問い合わせ（n）`; đoạn cắt **phiếu (注文書)** có dòng tấm đang hỏi, phóng to ở trên; đoạn cắt **bản vẽ của khách** có chỗ đang hỏi ở dưới / bên phải; một **callout** (ô viền đỏ, nền trắng) chứa câu hỏi ở khoảng trống.
- **Khung đỏ** quanh đúng con số / ký hiệu đang hỏi, ở **cả phiếu lẫn bản vẽ** (vd `16.00X146` trên phiếu và số `12` trên hình cạnh), không khoanh cả hình.
- **Mũi tên gấp khúc** (đoạn ngang / dọc): đi ra từ **một gốc ở giữa một cạnh** của callout, rẽ nhánh tới từng khung. Đường đi chạy trong khoảng trống / cột trống (vd cột `単価` trống của phiếu), **né chữ của tấm** (vật liệu, độ dày, số lượng, trọng lượng, chú thích khách); chỉ được cắt ngang đường kẻ bảng / nét vẽ. Không dùng mũi tên chéo dài đè lên số.
- Nội dung mỗi câu: `①…どちらでしょうか。` + `A：… ※現状はAで作図しています` + `B：…` + dòng `※…前提です。` cho điều đang ngầm hiểu + `ご指示をお願いいたします。` (script tự thêm dòng cuối).
- **Duyệt tiếng Việt trước**: chạy `vi` → `ai\<mã>-hoi-khach-VI.pdf`, gửi người dùng (SendUserFile) duyệt nội dung + mũi tên; duyệt xong mới chạy `ja` → `ai\<mã>-お問い合わせ.pdf`. Font tiếng Việt (Arial) không có ①② và kana: bản VI ghi `(1)(2)`, `pierce`.
- Lệnh: `python -I <thư mục skill>\hoi_ghep.py ai\hoi_ghep.json vi|ja`. Mẫu json: [mau_hoi_ghep.json](mau_hoi_ghep.json) (đơn 131871). Toạ độ `vung` / `khung` = point trên trang khách **đã xoay** — render `page.get_pixmap(dpi=72)` thì pixel = point. Toạ độ `hop` / `qua` = point trên trang ghép 842×595; điểm `qua` viết được `"g"`, `"g+15"` (theo gốc), `"k"` (theo điểm đích) để một json chạy đúng cho cả hai thứ tiếng (hộp tiếng Nhật rộng khác). Mở `<tên>-<trang>.png` kiểm từng trang: khung đúng số, mũi tên không đè chữ của tấm, callout không đè hình.
- **Gửi**: một tin ngắn tag người phụ trách **và người check**, đính cả bản Nhật + bản Việt: `chat reply <mã> --channel … --tag "<phụ trách>" --tag "<người check>" --file ai\<mã>-お問い合わせ.pdf --file ai\<mã>-hoi-khach-VI.pdf --text "@<phụ trách> @<người check>\nEm gửi file hỏi khách đơn <mã> (bản Nhật + bản Việt), anh xác nhận giúp em rồi chuyển khách ạ."`. Không chép lại nội dung câu hỏi vào tin. Ghi `hoi_dap.json`: `tra_loi` = "<phụ trách> <ngày>: hỏi khách (<tệp>)".
- Phụ trách bảo tạm làm theo một phương án trong khi hỏi khách: **hỏi người dùng** vẽ lại ngay hay chờ khách (đơn 131871: người dùng chọn chờ khách); ghi vào `ai\ban_giao.md`.
- `hoi_tren_phieu.py` (viết thẳng lên trang phiếu) chỉ còn dùng cho câu đơn giản chỉ cần phiếu, không cần bản vẽ.
