---
name: ohta-dieuphoi
gui-khong-hoi: gui-check
description: >
  Điều phối một lô nhiều đơn OHTA: mở mỗi đơn một phiên con chạy ohta-lamdon song song, tự quyết câu hỏi xác nhận,
  hỏi người dùng người check (một lần cho cả lô) nếu chưa nói, gửi check, rồi báo bảng kết quả cả lô.
  Dùng khi người dùng đưa nhiều mã đơn một lúc: "làm các đơn A B C", "điều phối đơn …", "tách đơn … thành các phiên song song".
---

> Đường dẫn `OHTA_TOOL\…` tính từ thư mục chứa `.claude\skills` gốc. Skill cài bằng liên kết thì lấy nó từ `(Get-Item ~\.claude\skills\ohta-lamdon).Target` (PowerShell), bỏ phần `\.claude\skills\ohta-lamdon`.

# Điều phối lô đơn OHTA

**Gửi / ghi lên Teams đứng tên AI OFT: theo [ghi-teams.md](../ohta-lamdon/ghi-teams.md)** — thay mọi lệnh gửi bằng CLI ghi bên dưới.

Phiên này chỉ **điều phối**: mở phiên con, đọc báo cáo ngắn, hỏi người dùng, gửi check, báo kết quả. Không tự đọc bản vẽ khách. Làm một đơn thì dùng thẳng [ohta-lamdon](../ohta-lamdon/SKILL.md). Công cụ và luật chung: [cong-cu.md](../ohta-lamdon/cong-cu.md), lệnh CLI: [cong-cu-lenh.md](../ohta-lamdon/cong-cu-lenh.md).

## Việc làm theo thứ tự

1. **Lập lô.** Lấy danh sách mã đơn từ lời người dùng (mã có hậu tố như `131303-1` giữ nguyên). Tối đa **5 phiên cùng lúc**; dài hơn thì chia đợt, có phiên xong thì mở đơn kế.
2. **Hỏi người check — một lần cho cả lô.** Người dùng chưa nói ai check thì **luôn hỏi**, không đoán và không bỏ trống. Trước khi hỏi, chạy thử `lamdon send-check <một mã trong lô> --ai "<model>(<mức>)" --tag "<tên>" --dry-run --json` để biết tên có khớp đúng một người không; tên ngắn hay khớp nhầm (ví dụ "Hoàn" ra người khác), nên gợi ý **tên đầy đủ** để người dùng chọn. Người dùng đã nói rõ người check thì khỏi hỏi, nhưng vẫn chạy thử để xác nhận tên khớp đúng một người.
3. **Hỏi lệnh gửi.** Người dùng chưa nói rõ "gửi check luôn" thì hỏi một lần: gửi ngay khi xong hay chờ duyệt tin chạy thử. Chỉ gửi thật khi đã có lời đồng ý của người dùng trong phiên này.
4. **Phiên con không bao giờ gửi ra ngoài (người dùng chốt 05/12/2026).** Mọi lệnh ra Teams — `chat reply`, `lamdon send-check`, `lamdon send-done`, `orders assign` — phiên con chỉ chạy `--dry-run` (lệnh không có dry-run thì soạn tin vào `ai\tin_*.txt`) rồi báo về. **Phiên điều phối** chạy lệnh thật, vì lời đồng ý của người dùng nằm ở hội thoại này. Auto mode luôn chặn phiên con gửi khi lời đồng ý chỉ tới qua tin giữa các phiên, kể cả có quy tắc allow trong settings. Lệnh đã bị chặn ở phiên con thì phiên điều phối không chạy thay: nhờ người dùng duyệt trong phiên con đó.
5. **Mở phiên con** (`start_session`, `initiation: user_asked`, `context: fresh`, `use_worktree: false`, `wake_when_done: true`). Mỗi đơn một phiên, chỉ ghi vào `DTK\<mã>`. Lời dặn dùng mẫu ở mục "Mẫu lời dặn".
6. **Nhận báo cáo.** Phiên con ngừng vì lý do nào thì xử lý theo "Khi phiên con không xong". Không dán lại JSON hay ảnh của phiên con vào hội thoại này.
7. **Gửi check / nộp / nhắn.** Phiên con đã dry-run xong: phiên điều phối chạy `lamdon send-check <mã> --ai "<model>(<mức>)" --tag "<tên đầy đủ>" --json` lần lượt từng đơn, bằng `OHTA_TOOL\_apps\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe`. Đọc dòng "Đã gửi lên chuỗi đơn" và các cột đơn đã đổi (Người check, Trạng thái "Đang check"). Lệnh bị chặn quyền thì báo lý do, **không lách**; nhờ người dùng chạy hoặc cấp quyền.
8. **Báo cuối lô** (mục dưới).

**Luật chạy thẳng (người dùng chốt 02/12/2026):** đơn nào đọc xong mà **không còn câu hỏi nào cần xác nhận** (không có Q, hoặc mọi Q đã có `tra_loi`) thì phiên con **chạy thẳng** vẽ → tự kiểm → CSV → đóng tem 番号 → gửi check, không dừng chờ người dùng, rồi mới báo. Đơn còn câu hỏi thì dừng ở câu hỏi (kèm đường dẫn ảnh tuyệt đối), người dùng chốt xong thì phiên con cũng chạy thẳng tới gửi check. Chỉ dừng giữa chừng ở các chỗ "vẫn phải dừng" (công ty chưa có trong database giá, đơn STOP, tệp khách thiếu, mã không có) hoặc khi người dùng chưa nói người check / lệnh gửi (bước 2–3). Lời dặn mở phiên: không ghi "chỉ tới hết bước đọc" trừ khi người dùng bảo chốt câu hỏi trước khi vẽ.

**Luật phản hồi xác nhận (người dùng chốt 02/12/2026):** mỗi khi một phiên con cần xác nhận (có câu hỏi Qn, phiên con báo "đang chờ người dùng", dừng ở nhóm "vẫn phải dừng", hoặc nhờ quyết định), phiên điều phối **phản hồi người dùng ngay trong lượt đó**, không để dồn lại tới cuối lô: nêu đơn, từng câu hỏi, đề xuất, **đường dẫn ảnh tuyệt đối** (và gửi tệp ảnh bằng SendUserFile), kết bằng một câu hỏi chốt. Trả lời của người dùng chép nguyên vào `tra_loi` rồi nhắn lại đúng phiên con. Phiên con chỉ báo "chờ gửi" (đã dry-run) thì không phải câu hỏi: phiên điều phối gửi thay như bước 7.

**Luật độ khó 1 (người dùng chốt 11/12/2026):** đơn có cột **Độ khó (1-5)** = 1 thì được **tự quyết hết** và **nộp check luôn**, không hỏi xác nhận, không chờ duyệt tin chạy thử (thay cho bước 3 và Luật phản hồi xác nhận). Phiên con vẫn chỉ `--dry-run`, phiên điều phối gửi thật như bước 7; mọi chỗ tự quyết ghi vào tin gửi check. Vẫn phải dừng ở nhóm "vẫn phải dừng" bên dưới; chưa biết người check thì vẫn hỏi (bước 2). Chỉ áp cho **gửi check**, không áp cho gửi hoàn thành. Cột trống hoặc từ 2 trở lên: như cũ.

## Mẫu lời dặn cho phiên con

Mỗi phiên con nhận (thay `<mã>`, `<người check>`):

> Chạy skill `ohta-lamdon` (gọi Skill tool) cho đơn **<mã>** từ nhận đơn tới CSV. **Tự quyết** mọi câu hỏi xác nhận (chọn đáp án đề xuất hợp lý nhất, không hỏi người dùng); ghi `ai\hoi_dap.json` và các quyết định này vào tin gửi check. Quy tắc này **ghi đè** bước "hỏi người dùng" của ohta-lamdon. Người check: **<người check>**. Mọi lệnh ra Teams (gửi check, nộp, nhắn, giao) chỉ chạy `--dry-run` / soạn tin vào `ai\tin_*.txt`, không gửi thật: phiên điều phối gửi. Không CAP. Đơn repeat/tham khảo: theo mục "Đơn repeat" của ohta-dieuphoi. Hết hạn mức: ghi `ai\ban_giao.md` rồi dừng, báo ngay. Mọi thông báo bằng tiếng Việt. Cuối báo ≤ 10 dòng: tệp tạo, lỗi còn lại, chỗ đã tự quyết, đã gửi chưa.

## Tự quyết và chỗ vẫn phải dừng

Tự quyết được: tên tấm, vị trí lỗ trên đường tâm, bán kính góc, bỏ hình tham khảo không có số lượng / vật liệu, giá lấy theo báo giá. Mọi quyết định đều ghi vào tin gửi check.

Cột **Công ty (cấp 1)** trên Teams trống (người dùng chốt 05/12/2026): tra trên **web zumen** bằng trình duyệt có sẵn (đã đăng nhập): `https://zume-n.com/freeword_search?query=<mã>&searchType=drawing&sort%5Btype%5D=created_at_desc`, chờ ~3 giây cho bảng tải rồi đọc cột **Tên khách hàng** (cột Ghi chú = 注意). Không vào được thì vẫn hỏi người dùng (đưa thành một câu hỏi xác nhận, gợi ý tên từ người gửi mail), không tự lấy từ bản vẽ. Có tên thì ghi `cong_ty_gia` trong `ai\tiep_nhan.json`.

Phiên con **dừng và báo lên** (không tự quyết): công ty (cấp 1) chưa có trong database giá (không xuất được CSV), đơn bị STOP, tệp khách thiếu hoặc không đọc được, mã đơn không có trong danh sách đơn.

## Đơn repeat / tham khảo

注意 có mã đơn cũ (参考…, … 図面参考, リピート…) thì phiên con làm ohta-thamkhao nhưng **tự chốt từng tấm**: khớp hình và kích thước với đơn gốc thì repeat, không khớp thì làm mới; ghi vào tin gửi check.

Đơn gốc phải đủ `<mã>-s.dxf`, `<mã>.csv`, `<mã>-番号.pdf`, `<mã>.pdf`. Thiếu tệp nào thì dựng lại bằng `lamdon cap-csv` và `lamdon ref-build` trước khi đối chiếu. Dựng lại không được thì dừng báo lên.

## Khi phiên con không xong

| Phiên con báo | Phiên điều phối làm |
|---|---|
| Hết hạn mức | Đặt hẹn giờ (`ScheduleWakeup`, tối thiểu 20–30 phút, hoặc theo giờ reset nếu biết), rồi nhắn từng phiên "làm tiếp từ `ai\ban_giao.md`". Không mở phiên mới từ đầu. |
| Bị chặn quyền gửi | Làm theo bước 7. Không bảo phiên con chạy lại lệnh bị chặn: nó không coi tin của phiên khác là lời đồng ý của người dùng. |
| Cần quyết định thuộc nhóm "vẫn phải dừng" | Hỏi người dùng, rồi nhắn lại phiên đó bằng lời của người dùng. |
| Lỗi khác | Báo người dùng, không tự thử lại quá một lần. |

## Báo cuối lô

Bảng ngắn, mỗi đơn một dòng: mã, số tấm, tệp đã tạo, **số chỗ đã tự quyết**, đã gửi check chưa, người check. Dưới bảng: lỗi hoặc cảnh báo cần người dùng xem (đơn dừng, đơn thiếu quyền, đơn repeat dựng lại dữ liệu đơn gốc). Báo rõ phần chưa kiểm.

## Chế độ 2: hoàn thành lô (chưa bật)

Khi người dùng nói "đơn A, B, C check OK rồi", điều phối sẽ chạy song song **ohta-cap** (CAP đầy đủ) rồi **ohta-gui** gửi hoàn thành (`lamdon send-done`) cho từng đơn. Mục này mới viết sẵn; chưa dùng cho tới khi người dùng yêu cầu bật.

## Xong khi

Mỗi đơn của lô ở một trong ba trạng thái và đã báo người dùng: **đã gửi check** (có dòng "Đã gửi lên chuỗi đơn"), **đã làm xong, chờ gửi** (kèm lý do), hoặc **dừng** (kèm lý do và việc cần người dùng làm).
