---
name: ohta-lamdon
description: >
  Làm một đơn gia công tấm OHTA từ đầu tới cuối trong Claude Code, thay các phòng AI của OhtaTeams, làm ở phiên chính,
  chỉ bước check độc lập chạy bằng subagent:
  nhận đơn → đọc (ohta-doc) → hỏi-đáp → tham khảo (ohta-thamkhao) → vẽ + tự kiểm (ohta-ve) → CSV (ohta-cap) → gửi check (ohta-gui).
  CAP làm sau khi người check đồng ý. Dùng khi người dùng giao "làm đơn <mã>", "đọc và làm đơn …".
---

> Đường dẫn `OHTA_TOOL\…` tính từ thư mục chứa `.claude\skills` gốc. Skill cài bằng liên kết thì lấy nó từ `(Get-Item ~\.claude\skills\ohta-lamdon).Target` (PowerShell), bỏ phần `\.claude\skills\ohta-lamdon`.

# Làm đơn OHTA

**Gửi / ghi lên Teams đứng tên AI OFT: theo [ghi-teams.md](ghi-teams.md)** — thay mọi lệnh gửi bằng CLI ghi bên dưới.

Hội thoại chính **tự làm mọi bước**, đọc skill con tương ứng rồi làm luôn. **Chỉ check độc lập (bước 5) chạy bằng subagent**, không gọi Agent cho việc nào khác. Luật chung: [cong-cu.md](cong-cu.md).

## Bảng bước

| # | Bước | Làm gì | Chạy ở |
|---|---|---|---|
| 1 | Nhận + đọc | `--nhan-don --nguoi "AI OFT"` (luôn ghi Người triển khai = AI OFT, không để mặc định là người đăng nhập), tải tệp, xuất `ai\doc_text.md`, ohta-doc bước 2–3 → `chi_tiet.json` nháp + danh sách Q + tem 番号 | phiên chính |
| 2 | Hỏi-đáp | hỏi người dùng, ghi `ai\hoi_dap.json`, chốt `chi_tiet.json` | phiên chính |
| 3 | Tham khảo | ohta-thamkhao (chỉ khi 注意 có mã đơn cũ) | phiên chính |
| 4 | Vẽ + tự kiểm + CSV | ohta-ve (`--ve-lai`, checklist dim, `kiem_dim.py`, xem ảnh render; còn lỗi thì sửa `chi_tiet.json` và vẽ lại, tối đa 2 vòng) rồi CSV (ohta-cap, mục "CSV để gửi check") | phiên chính |
| 5 | Check độc lập | [check_doc_lap.md](check_doc_lap.md): subagent mới, không đọc `chi_tiet.json` / `ban_giao.md`, tự lấy lại số từ bản khách so với gói gửi check → `ai\check_doc_lap.json` | subagent (`model: opus`, `effort: medium`) |
| 6 | Báo + gửi | báo lại, ohta-gui khi người dùng bảo gửi | phiên chính |

## Ghi chép giữa các bước

- Xong mỗi bước ghi một mục `## Bước <số>` vào `ai\ban_giao.md` (tệp đã tạo, việc dở, câu hỏi; cả tệp ≤ 40 dòng, cũ thì gộp lại) để làm tiếp được khi hội thoại bị tóm tắt hoặc mở phiên mới. Đã đọc bản vẽ khách ở bước 1 thì sau đó chỉ mở lại chỗ `khong_chac`.
- **Chat Teams (03/12/2026)**: thư mục đơn đã có `ai\chat.md` + `ai\chat\`. Bước nào cũng **bắt đầu** bằng `cli-anything-ohta-teams.exe chat sync <mã> --json`; có `moi` thì đọc tin mới (mở ảnh) và báo người dùng nếu nó đổi kết luận. Bước 1 bắt buộc đọc cả `ai\chat.md` (xem ohta-doc).
- **Ảnh của câu hỏi (02/12/2026)**: mỗi câu hỏi ứng với **một ảnh** đã tách / cắt sẵn (vùng bản vẽ khách, `ai\ho_so\<tấm>\<tấm>-so.png`, `ai\hoi_<Qn>.png`…). **Không xoá ảnh sau khi tách**: lưu trong `ai\`, ghi tên tệp vào mục `anh` của câu hỏi (`ai\hoi_dap.json`), và nhắc đúng tên ảnh khi đặt câu hỏi. Việc đính ảnh vào tin sẽ do OhtaTeams làm bằng code (đọc `anh`); khi gửi câu hỏi: đơn **1 câu** → một tin kèm ảnh câu đó; đơn **≥ 2 câu** → một tin tag phụ trách đính PDF câu hỏi tiếng Việt (`pdf_hoi.py`; bản Nhật chỉ khi gửi khách), không gửi nhiều tin (luật đầy đủ ở `ohta-hoi`). Ảnh câu hỏi đóng khung đỏ, mỗi khung chỉ một tấm (xem `ohta-hoi` bước 2).
- `ai\hoi_dap.json`: mỗi mục `{q, de_xuat, anh, tra_loi, ngay}`. Câu đã có `tra_loi` thì không hỏi lại ở bất kỳ bước nào; khi gửi check, chép sang `hoi_dap` của `chi_tiet.json`.

## Thứ tự

1. **Bước 1** → báo dòng `注意 (Chú ý) của đơn: …` nguyên văn và dòng `Công ty (cấp 1): …` (có cảnh báo công ty mới thì báo người dùng ngay), trả danh sách Q (kèm đáp án đề xuất). Không còn ô đoán mà chưa hỏi.
   **Luôn tạo / đánh bango `<mã>-番号.pdf`** (nếu chưa có thì tạo từ PDF khách; đơn triển khai mới dùng **chữ đỏ, viền đỏ, nền trắng**, đóng ở dòng tấm trên đơn đặt hàng và cạnh từng tấm trên trang bản vẽ, chú ý xử lý đúng góc xoay trang PDF; **tuyệt đối không để tem bango che thông tin của tấm (vật liệu, chiều dày, số lượng, kích thước) hay chú thích của khách**, đặt xong phải mở ảnh/PDF kiểm tra lại; nếu tệp gốc đang mở bị khóa thì ghi bản `(2)`). Làm ngay trong bước 1, sau khi ghi `chi_tiet.json` (ảnh so của tấm tách hình cắt từ tệp này); đã có người đóng sẵn thì dùng luôn.
2. **Bước 2**: **mẫu câu hỏi chuẩn là trang HTML** (người dùng chốt 04/12/2026, đơn 131686). Từ `ai\hoi_dap.json` + ảnh `ai\hoi_<Qn>.png` (ảnh khoanh đỏ chỗ đang hỏi), ghi `ai\hoi_html.json` theo [hoi_html.md](../ohta-hoi/hoi_html.md): `gui_cho` = tên tag người phụ trách, `khach` = PDF khách có `local` + `url` (lấy từ `files list`), mỗi câu có `xem` trỏ đúng trang. Chạy `python -I <thư mục ohta-hoi>\hoi_html.py ai\hoi_html.json --out ai\<mã>-hoi.html`, gửi tệp cho người dùng (SendUserFile, `display: render`), thêm thư mục `ai` của đơn vào phiên (`mcp__ccd_directory__request_directory`) rồi mở tệp ở khung Files (`show_pane` file) để người dùng mở được; trong chat chỉ tóm tắt mỗi câu một dòng kèm đường dẫn tuyệt đối của tệp HTML. Tool tối đa 3 câu: câu quan trọng (số lượng / giá, hướng cuộn, vị trí…) mỗi câu một `chon`; các câu chỉ cần xác nhận đề xuất thì gộp vào một câu `bang` "Xác nhận các điểm còn lại" (mỗi điểm một hàng, cột Đúng / Sai). Mẫu thật: `D:\OneDrive - OFT\DTK\131686\ai\hoi_html.json`. Câu không có ảnh thì chưa được hỏi. Người dùng trả lời trong chat hoặc dán khối "Sao chép câu trả lời". Ghi `hoi_dap.json`; nếu Q làm đổi dữ liệu thì áp đáp án rồi chốt `chi_tiet.json`.
3. 注意 nêu mã đơn cũ (参考…, … 図面参考, リピート…) → **bước 3** trước bước 4. Đơn repeat hoàn toàn: xong bước 3 sang thẳng bước 6.
4. **Bước 4**: vẽ → tự kiểm (🔴 / `SAI VI TRI` / `THIEU` / `DU`, hoặc ảnh so của tấm tách hình lệch phiếu, thì sửa, vẽ lại, tối đa 2 vòng) → CSV (ohta-cap, mục "CSV để gửi check"; **注意 / mail có `見積No` hoặc phiếu có giá `@` thì BẮT BUỘC `--gia-bao-gia` theo giá báo, không để công ty tự tính — đơn 131542 sai vì bỏ sót**). **Không CAP.** Lỗi đỏ của lệnh CSV thì quay lại vẽ.
5. **Bước 5** (bắt buộc trước MỌI lần gửi check, kể cả gửi lại sau khi sửa): gọi subagent theo [check_doc_lap.md](check_doc_lap.md), prompt chỉ có đường dẫn tệp đó + thư mục đơn + mã. Không tự check thay. Vấn đề subagent báo: phiên chính tự kiểm lại trên bản vẽ gốc; đúng thì sửa ở phiên chính rồi gọi lại subagent check (tối đa 2 vòng); sai (subagent hiểu nhầm) hoặc phụ trách đã chốt thì ghi lý do vào `xac_nhan` của `check_doc_lap.json`. `kiem_goi_check.py` (hook) chặn `send-check` khi chưa có `check_doc_lap.json`, tệp cũ hơn gói, hoặc `ket_qua` khác OK mà `xac_nhan` trống (đơn 131611: tự check nên CSV X 2015.5 khác dim khách 2015.4 vẫn gửi đi).
6. **Bước 6** — báo lại: tấm (mã, M, T, Q, X × Y), tệp đã tạo, lỗi / cảnh báo còn lại, chỗ đã đoán, và **từng ý của 注意 đã áp ra sao**. **ohta-gui** chỉ khi người dùng bảo gửi.
7. **Sau khi người check đồng ý** (người dùng báo): **ohta-cap** mục "CAP" (repeat một phần thì chạy lại `ref-build`), rồi **ohta-gui** gửi hoàn thành khi người dùng bảo.

Ghi đè `-番号.PDF` đã có bản người sửa — chỉ làm khi người dùng bảo.

Xong khi: thư mục đơn có `-s.dxf`, `-番号.pdf` và `<mã>.csv` (đơn ghi Công ty (cấp 1)); đơn repeat hoàn toàn thì có `-rp.csv`, `.pdf`, `-番号.PDF` do `ref-build` tạo — hoặc người dùng đã nhận danh sách lỗi còn lại kèm lý do.
