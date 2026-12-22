---
name: ohta-lamdon
description: >
  Làm một đơn gia công tấm OHTA từ đầu tới cuối trong Claude Code, thay các phòng AI của OhtaTeams, chia thành các khối
  chạy bằng subagent riêng để không dồn ảnh / văn bản đã đọc vào một hội thoại:
  nhận đơn → đọc (ohta-doc) → hỏi-đáp → tham khảo (ohta-thamkhao) → vẽ + tự kiểm (ohta-ve) → CSV (ohta-cap) → gửi check (ohta-gui).
  CAP làm sau khi người check đồng ý. Dùng khi người dùng giao "làm đơn <mã>", "đọc và làm đơn …".
---

# Làm đơn OHTA

**Gửi / ghi lên Teams đứng tên AI OFT: theo [ghi-teams.md](ghi-teams.md)** — thay mọi lệnh gửi bằng CLI ghi bên dưới.

Hội thoại chính chỉ **điều phối**: gọi từng khối bằng Agent, đọc báo cáo ngắn, hỏi người dùng, chuyển khối. Không tự đọc ảnh bản vẽ ở hội thoại chính. Luật chung: [cong-cu.md](cong-cu.md).

## Bảng khối (model / mức chỉ áp cho Claude Code — Agent `model`, `effort`)

| # | Khối | Làm gì | Chạy ở | Model | Mức |
|---|---|---|---|---|---|
| A | Nhận + đọc | `--nhan-don --nguoi "AI OFT"` (luôn ghi Người triển khai = AI OFT, không để mặc định là người đăng nhập), tải tệp, xuất `ai\doc_text.md`, ohta-doc bước 2–3 → `chi_tiet.json` nháp + danh sách Q + tem 番号 | subagent | sonnet | medium |
| 3 | Hỏi-đáp | hỏi người dùng, ghi `ai\hoi_dap.json`, chốt `chi_tiet.json` | hội thoại chính | giữ nguyên | giữ nguyên |
| 4 | Tham khảo | ohta-thamkhao (chỉ khi 注意 có mã đơn cũ) | subagent | sonnet | medium |
| B | Vẽ + tự kiểm + CSV | ohta-ve (`--ve-lai`, checklist dim, `kiem_dim.py`, xem ảnh render; còn lỗi thì sửa `chi_tiet.json` và vẽ lại, tối đa 2 vòng) rồi CSV (ohta-cap, mục "CSV để gửi check") | subagent | sonnet | medium |
| C | Check độc lập | [check_doc_lap.md](check_doc_lap.md): subagent mới, không đọc `chi_tiet.json` / `ban_giao.md`, tự lấy lại số từ bản khách so với gói gửi check → `ai\check_doc_lap.json` | subagent | opus | medium |
| 7 | Báo + gửi | báo lại, ohta-gui khi người dùng bảo gửi | hội thoại chính | giữ nguyên | giữ nguyên |

Mỗi subagent tốn ~70–80k token cố định (đo ở đơn 131498), nên chỉ tách khối khi có lý do: cần hỏi người dùng (3), cần đơn cũ (4), hoặc đơn > 6 tấm (khối B tách: mỗi nhóm ≤ 6 tấm một subagent **chỉ kiểm và đề xuất sửa**, một subagent B khác sửa, vẽ lại, xuất CSV).

Đổi model / mức: sửa bảng này, không ghi cứng trong skill con. Khối B không đạt 2 lần liên tiếp → chạy lại **một** lần với model lên một bậc (haiku → sonnet → opus), trần là **opus, mức medium** (không lên cao hơn), rồi mới báo người dùng.

## Bàn giao giữa khối (thay cho context)

- Mỗi subagent **bắt đầu** bằng đọc `ai\ban_giao.md` + `ai\chi_tiet.json` (+ `ai\doc_text.md`, `ai\hoi_dap.json` nếu có); **không** đọc lại bản vẽ khách trừ khối A và chỗ `khong_chac`.
- **Chat Teams (03/12/2026)**: thư mục đơn đã có `ai\chat.md` + `ai\chat\`. Khối nào cũng **bắt đầu** bằng `cli-anything-ohta-teams.exe chat sync <mã> --json`; có `moi` thì đọc tin mới (mở ảnh) và báo hội thoại chính nếu nó đổi kết luận. Khối A bắt buộc đọc cả `ai\chat.md` (xem ohta-doc); prompt gọi khối A phải nhắc việc này.
- Mỗi subagent **kết thúc** bằng ghi một mục `## Khối <số>` vào `ai\ban_giao.md` (tệp đã tạo, việc dở, câu hỏi; cả tệp ≤ 40 dòng, cũ thì gộp lại) và trả hội thoại chính **≤ 10 dòng**: xong / chưa, tệp tạo, lỗi, câu hỏi. Không dán JSON, bảng dài hay ảnh vào báo cáo.
- **Ảnh của câu hỏi (02/12/2026)**: mỗi câu hỏi ứng với **một ảnh** đã tách / cắt sẵn (vùng bản vẽ khách, `ai\ho_so\<tấm>\<tấm>-so.png`, `ai\hoi_<Qn>.png`…). **Không xoá ảnh sau khi tách**: lưu trong `ai\`, ghi tên tệp vào mục `anh` của câu hỏi (`ai\hoi_dap.json`), và nhắc đúng tên ảnh khi đặt câu hỏi. Việc đính ảnh vào tin sẽ do OhtaTeams làm bằng code (đọc `anh`); khi gửi câu hỏi: đơn **1 câu** → một tin kèm ảnh câu đó; đơn **≥ 2 câu** → một tin tag phụ trách đính PDF câu hỏi tiếng Việt (`pdf_hoi.py`; bản Nhật chỉ khi gửi khách), không gửi nhiều tin (luật đầy đủ ở `ohta-hoi`). Ảnh câu hỏi đóng khung đỏ, mỗi khung chỉ một tấm (xem `ohta-hoi` bước 2).
- `ai\hoi_dap.json`: mỗi mục `{q, de_xuat, anh, tra_loi, ngay}`. Câu đã có `tra_loi` thì không hỏi lại ở bất kỳ khối nào; khi gửi check, chép sang `hoi_dap` của `chi_tiet.json`.
- Prompt gọi subagent: tên skill cần đọc, thư mục đơn, số khối, "đọc ban_giao.md trước, ghi ban_giao.md sau". Không dán lại nội dung skill.

## Thứ tự

1. **Khối A** → báo dòng `注意 (Chú ý) của đơn: …` nguyên văn và dòng `Công ty (cấp 1): …` (có cảnh báo công ty mới thì báo người dùng ngay), trả danh sách Q (kèm đáp án đề xuất). Không còn ô đoán mà chưa hỏi.
   **Luôn tạo / đánh bango `<mã>-番号.pdf`** (nếu chưa có thì tạo từ PDF khách; đơn triển khai mới dùng **chữ đỏ, viền đỏ, nền trắng**, đóng ở dòng tấm trên đơn đặt hàng và cạnh từng tấm trên trang bản vẽ, chú ý xử lý đúng góc xoay trang PDF; **tuyệt đối không để tem bango che thông tin của tấm (vật liệu, chiều dày, số lượng, kích thước) hay chú thích của khách**, đặt xong phải mở ảnh/PDF kiểm tra lại; nếu tệp gốc đang mở bị khóa thì ghi bản `(2)`). Làm ngay trong khối A, sau khi ghi `chi_tiet.json` (ảnh so của tấm tách hình cắt từ tệp này); đã có người đóng sẵn thì dùng luôn.
2. **Khối 3** (hội thoại chính): **mẫu câu hỏi chuẩn là trang HTML** (người dùng chốt 04/12/2026, đơn 131686). Từ `ai\hoi_dap.json` + ảnh `ai\hoi_<Qn>.png` (ảnh khoanh đỏ chỗ đang hỏi), ghi `ai\hoi_html.json` theo [hoi_html.md](../ohta-hoi/hoi_html.md): `gui_cho` = tên tag người phụ trách, `khach` = PDF khách có `local` + `url` (lấy từ `files list`), mỗi câu có `xem` trỏ đúng trang. Chạy `python -I <thư mục ohta-hoi>\hoi_html.py ai\hoi_html.json --out ai\<mã>-hoi.html`, gửi tệp cho người dùng (SendUserFile, `display: render`), thêm thư mục `ai` của đơn vào phiên (`mcp__ccd_directory__request_directory`) rồi mở tệp ở khung Files (`show_pane` file) để người dùng mở được; trong chat chỉ tóm tắt mỗi câu một dòng kèm đường dẫn tuyệt đối của tệp HTML. Tool tối đa 3 câu: câu quan trọng (số lượng / giá, hướng cuộn, vị trí…) mỗi câu một `chon`; các câu chỉ cần xác nhận đề xuất thì gộp vào một câu `bang` "Xác nhận các điểm còn lại" (mỗi điểm một hàng, cột Đúng / Sai). Mẫu thật: `D:\OneDrive - OFT\DTK\131686\ai\hoi_html.json`. Câu không có ảnh thì chưa được hỏi. Người dùng trả lời trong chat hoặc dán khối "Sao chép câu trả lời". Ghi `hoi_dap.json`; nếu Q làm đổi dữ liệu thì gọi lại khối A với đáp án để chốt `chi_tiet.json`.
3. 注意 nêu mã đơn cũ (参考…, … 図面参考, リピート…) → **khối 4** trước khối B. Đơn repeat hoàn toàn: xong khối 4 sang thẳng khối 7.
4. **Khối B**: vẽ → tự kiểm (🔴 / `SAI VI TRI` / `THIEU` / `DU`, hoặc ảnh so của tấm tách hình lệch phiếu, thì sửa, vẽ lại, tối đa 2 vòng) → CSV (ohta-cap, mục "CSV để gửi check"; **注意 / mail có `見積No` hoặc phiếu có giá `@` thì BẮT BUỘC `--gia-bao-gia` theo giá báo, không để công ty tự tính — đơn 131542 sai vì bỏ sót**). **Không CAP.** Lỗi đỏ của lệnh CSV thì quay lại vẽ.
5. **Khối C** (bắt buộc trước MỌI lần gửi check, kể cả gửi lại sau khi sửa): gọi subagent theo [check_doc_lap.md](check_doc_lap.md), prompt chỉ có đường dẫn tệp đó + thư mục đơn + mã. Không tự check thay. Vấn đề C báo: hội thoại chính tự kiểm lại trên bản vẽ gốc; đúng thì giao khối B sửa rồi gọi lại C (tối đa 2 vòng); sai (C hiểu nhầm) hoặc phụ trách đã chốt thì ghi lý do vào `xac_nhan` của `check_doc_lap.json`. `kiem_goi_check.py` (hook) chặn `send-check` khi chưa có `check_doc_lap.json`, tệp cũ hơn gói, hoặc `ket_qua` khác OK mà `xac_nhan` trống (đơn 131611: tự check nên CSV X 2015.5 khác dim khách 2015.4 vẫn gửi đi).
6. **Khối 7** — báo lại: tấm (mã, M, T, Q, X × Y), tệp đã tạo, lỗi / cảnh báo còn lại, chỗ đã đoán, và **từng ý của 注意 đã áp ra sao**. **ohta-gui** chỉ khi người dùng bảo gửi.

Ghi đè `-番号.PDF` đã có bản người sửa — chỉ làm khi người dùng bảo.
7. **Sau khi người check đồng ý** (người dùng báo): **ohta-cap** mục "CAP" (repeat một phần thì chạy lại `ref-build`), rồi **ohta-gui** gửi hoàn thành khi người dùng bảo.

Xong khi: thư mục đơn có `-s.dxf`, `-番号.pdf` và `<mã>.csv` (đơn ghi Công ty (cấp 1)); đơn repeat hoàn toàn thì có `-rp.csv`, `.pdf`, `-番号.PDF` do `ref-build` tạo — hoặc người dùng đã nhận danh sách lỗi còn lại kèm lý do.
