---
name: ohta-doc
description: >
  Đọc bản vẽ khách của một đơn OHTA và ghi ai\chi_tiet.json (tấm, M/T/Q, trải phẳng, hình viền, lỗ, câu hỏi xác nhận).
  Dùng khi người dùng bảo "đọc đơn <mã>", "đọc bản vẽ đơn …", hoặc là bước đầu của ohta-lamdon.
---

# Đọc đơn OHTA

Công cụ và luật chung: [cong-cu.md](../ohta-lamdon/cong-cu.md) — đọc trước; lệnh CLI ở [cong-cu-lenh.md](../ohta-lamdon/cong-cu-lenh.md), xem / sửa DXF ở [cong-cu-cad.md](../ohta-lamdon/cong-cu-cad.md) (mở khi cần).
Kết thúc khi `ai\chi_tiet.json` đủ mọi tấm, không còn ô đoán mà chưa hỏi.

### 1. Lấy tệp khách
Tệp khách ở `ai\goc\` (phòng 1 tải về) hoặc ngay thư mục đơn. Chưa có tệp → dừng, nhờ người dùng bấm ▶ Bắt đầu ở phòng 1 (OhtaTeams) hoặc chép tệp vào.
Chạy `--nhan-don <mã>`; báo lại các dòng cột đơn đổi và **nguyên văn dòng `注意 (Chú ý) của đơn: …`**.
Không thấy dòng 注意 (exe cũ / lệnh lỗi) → `cli-anything-ohta-teams.exe orders get <mã> --json`, đọc cột 注意 trong `tat_ca`. Đọc được cột mới đi tiếp.

**Chat Teams của đơn — bắt buộc đọc** (đơn 131663, 03/12/2026: người phụ trách ghi "bỏ kích thước trải của khách" trong chat, khối A không đọc nên hỏi thừa). Phần mềm tạo thư mục đơn đã tải chat vào `ai\chat\` (chữ `tin_<id>.txt`, ảnh, tệp) và `ai\chat.md` (bỏ kênh OHTA-受注 báo giá). Đầu khối, chạy `cli-anything-ohta-teams.exe chat sync <mã> --json` để tải lại và báo **tin mới** từ lần trước. Chưa có `ai\chat.md` (thư mục tạo từ bản cũ) thì chạy lệnh đó cũng được. Đọc hết `ai\chat.md`; **mỗi ảnh của người phụ trách (`ai\chat\tin_*.png`) phải mở xem** rồi ghi lại điều thấy (gạch chéo, khoanh, mũi tên). Chỉ đạo trong chat thắng bản vẽ khách khi hai bên khác nhau; trái 注意 thì hỏi người dùng. Không để câu hỏi mà chat đã trả lời.

**注意 là yêu cầu bắt buộc của người giao đơn** — xét từng ý, áp vào mọi tấm liên quan:
- Nêu mã đơn cũ (`参考128125`, `130852-1 図面参考`, `リピート124725`) = đơn tham khảo: đọc phiếu mới xong chạy **ohta-thamkhao** để đối chiếu với đơn gốc. Mã sau `見積No` / `前回` không phải. Thông số phiếu không ghi thì để trống, không lấy theo đơn cũ ở bước này.
- 注意 trái bản vẽ hoặc không rõ → hỏi người dùng ở bước 2.
- Ghi lại: nguyên văn + cách đã áp vào `ghi_chu_don` (khoá `注意`); ý cần người check xem → `CAN_CHECK`.
Xong khi: đã báo nguyên văn 注意 (hoặc "trống"), mỗi ý có cách áp hoặc câu hỏi, và biết đủ danh sách tệp bản vẽ và trang của từng tấm.

### 1b. Xuất văn bản (khối 1, chạy bằng ohta-lamdon)
Ghi `ai\doc_text.md`: cuối tệp có mục `## Chat Teams` chép từ `ai\chat.md` (kèm điều thấy trong từng ảnh chat); phần trên là toàn bộ chữ và `DIMENSION` (giá trị, vị trí) lấy từ DXF/DWG khách trong `ai\goc`, cộng text layer của PDF nếu có (đơn mà mọi tấm đều **tách hình** thì chỉ cần chữ, không cần xuất `DIMENSION`). Từ khối 3 trở đi đọc file này, không đọc lại ảnh; chỉ trang quét mờ mới phải đọc ảnh.

### Tấm tách hình (ADR 0014) — xét trước khi đọc chi tiết
Đơn có **DXF/DWG của khách** (`<tên>.dxf` trong `ai\goc`) và tấm **phẳng** (không bẻ, cuốn) → `bien_dang="tach_hinh"`, `kieu_td="phang"`. Hình, dim, ケガキ lấy thẳng từ DXF khách lúc vẽ, nên **chỉ ghi**: tên, M, T, Q, `kich_thuoc`, `td_x` / `td_y`, `lo` (`d`, `so_luong`, `vi_tri` — công cụ dùng đúng các số này để chọn hình, đọc từ PDF), `tep` / `trang`, **`vung` (bắt buộc)**, `vung_phieu`. **Không** chép `dinh`, `dim_khach`, `ke_gaki`, `khoet`, và không đọc toạ độ từ DXF. Số lượng, vật liệu, chiều dày, 注意, chỉ dẫn vẫn đọc kỹ như mọi tấm. Đơn không có PDF bản vẽ (khách đặt bằng CAD): lấy danh sách tấm từ mail / phiếu đặt hàng, in DXF khách ra PDF để đóng tên. **Sau khi ghi `chi_tiet.json` chạy thử tách:** `python -I "<OHTA_TOOL>\_apps\OhtaTeamse_dxf	ach_hinh.py" --thu <thư mục đơn>` (không ghi gì vào đơn). Tấm báo `DI DUONG CU` thì đổi sang mẫu biên dạng. Cuối đầu ra có khối `=== CAU HOI`: **chép từng dòng `Q:` thành một mục của `ai\hoi_dap.json` (kèm đề xuất đã ghi), không bỏ dòng nào**; dòng nào bỏ thì ghi lý do vào `ban_giao.md`. Đó là dim nghi vấn (chân dim lệch hình), dung sai, số hiện ≠ số đo — bỏ sót là lỗi nặng nhất của cách tách hình (ví dụ dim `5` lệch tâm cung R6 đơn 131539).

### 2. Đọc bản vẽ
Đọc từng trang (PDF: Read theo `pages`; ảnh: Read). Với tấm **không** tách hình, nếu đơn có tệp **DXF/DWG gốc của khách**, đọc trực tiếp tọa độ viền, lỗ, vát C/R, nét đánh dấu `マーキング` (`3-KEGAKI`) và **toàn bộ `DIMENSION`** từ DXF/DWG đó để không bỏ sót kích thước. Với **mỗi tấm**: tên, M (đúng một dòng `catalog.csv` — Z lấy theo M), T, Q, `kich_thuoc`, `td_x` / `td_y` (trải phẳng; tấm phẳng = kích thước bao), mẫu vẽ `bien_dang` (`_apps\OhtaTeams\ve_dxf\thu_vien\*\*.py`: `4canh`, `da_giac` — đỉnh viền ở ô `dinh` `[[x, y] | [x, y, R], …]`, `be`, `hop`, `cuon`, `dai_lom_loi`; đầu mỗi tệp mẫu có ví dụ tham số), lỗ (`d`, `so_luong`, `vi_tri` tâm từ góc trái dưới, `kieu`), `dim_khach` (đủ chuỗi dim khách ghi kể cả dim `マーキング` và giữ nguyên vị trí đặt dim theo bản khách).
**PCD** (Pitch Circle Diameter, đường kính vòng chia) = đường kính của đường tròn tưởng tượng đi qua tâm một nhóm lỗ (bu-lông, chốt định vị) quanh tâm chung, hoặc qua điểm ăn khớp lý thuyết của bánh răng. Khách ghi `PCD.Ø100` / `PCD100` → **phải** có trong `dim_khach`: `{"loai": "pcd", "gia_tri": 100, "tu": <tâm x>, "den": <tâm y>}` (ở loại `pcd`, `tu` / `den` là **toạ độ x / y tâm vòng chia**, không phải điểm đầu / cuối; cả hai = 0 thì `ve.py` lấy tâm khung bao tấm) (đơn 131303-1 bỏ sót, tool tự sinh 8 dim toạ độ lỗ mà khách không ghi). Lỗ khai ở `lo` như thường; mọi kích thước khách ghi (Ø ngoài, Ø trong, PCD, n-Ød) đều phải có dòng riêng trong `dim_khach`.
**Hình không phải chữ nhật (tròn, vành khăn, có tai, chữ T / L…): `bien_dang="da_giac"` + ô `dinh`, không để `chua_co`** (`chua_co` làm khối vẽ lỗi, đơn 131498 phải tự viết mẫu). Đỉnh đi vòng, gốc (0, 0) = góc trái dưới khung bao, `[x, y, R]` = cạnh tới đỉnh kế là cung R > 0 lồi. Ví dụ đã vẽ được: đĩa Ø1100 có tai 100×200 ở đỉnh, vát C20 hai góc tai: `dinh = [[500, 1097.72, 550], [0, 550, 550], [550, 0, 550], [1100, 550, 550], [600, 1097.72], [600, 1280], [580, 1300], [520, 1300], [500, 1280]]` (1097.72 = 550 + √(550² − 50²): chỗ mép tai cắt vòng tròn); lỗ giữa và lỗ tai để ở `lo`.
**Vị trí trên phiếu (cho tem `-番号`)**, tỉ lệ 0–1 theo trang **đang nhìn** (đã xoay, gốc trên-trái): `vung` = `{"x0","y0","x1","y1"}` hình tấm kèm dim trên trang bản vẽ (`tep` / `trang` của tấm; ô mã đặt ngay dưới vùng này); `vung_phieu` = `{"tep","trang","x0","y0","x1","y1"}` một **ô trống** trên dòng tấm của tờ đặt hàng (注文書, vd nửa dưới ô 鋼種 dưới chữ vật liệu) — ô mã đặt vừa trong ô này nên không được trùm chữ. Thiếu thì `ref-build` đặt ô mã ở lề và tờ đặt hàng không có mã (đơn 131520, 01/12/2026).
Bản vẽ tay: kích thước gần như luôn là đường ngang / dọc — vẽ theo số ghi, không theo nét vẽ.
**Chữ số mờ, nhoè hoặc bị vệt đè (bản quét, fax, bản chụp)**: không tự chốt số đọc được. Ghi ô đó vào `khong_chac`, hỏi Q kèm các số có thể (vd 1415 / 1418), và nêu trong `CAN_CHECK`. Số lớn nhầm 1 chữ số cuối vẫn làm cả tấm sai kích thước (đơn 131498, 01/12/2026: Ø1418 đọc thành 1415).
Chỗ không chắc → **hỏi người dùng** theo vòng: đánh số Q1, Q2…, mỗi câu kèm đáp án đề xuất **và ảnh `ai\hoi_<Qn>.png` (khoanh đỏ chỗ hỏi) — ghi đường dẫn ảnh tuyệt đối vào mục `anh` và nêu trong báo cáo để người trả lời bấm xem**, hỏi hết các câu hỏi được trong một vòng, chờ trả lời rồi mới ghi. Mỗi câu đã hỏi + câu trả lời ghi vào `ai\hoi_dap.json` (`{q, de_xuat, anh, tra_loi, ngay}`; câu đã có `tra_loi` thì không hỏi lại) và chép vào `hoi_dap` của `chi_tiet.json` (gửi kèm tin check). Chạy bằng subagent thì không hỏi trực tiếp: trả danh sách Q cho hội thoại chính (khối 3 của ohta-lamdon). Chuyện phải hỏi khách thì ghi vào `nghi_van`.
Xong khi: mọi tấm có đủ M, T, Q, kích thước trải phẳng, hình viền, vị trí lỗ — không còn ô đoán mà chưa hỏi.

### 3. Ghi `ai\chi_tiet.json`
Chép [mau_chi_tiet.py](mau_chi_tiet.py) ra scratchpad, sửa danh sách tấm, `HOI_DAP`, `CAN_CHECK` (chỗ người check cần xem kỹ: hình vẽ tay, chỗ đã đoán), chạy bằng `python -I`.
Xong khi: `python -I -c "import json;json.load(open(r'<tệp>',encoding='utf-8'))"` chạy được và số tấm đúng.

> **Bẻ đặc biệt:** tấm SUS dày **đúng 14**, bẻ L 90°, lỗ nằm trong vùng Lmin sát đường bẻ → đọc `ohta-lamdon/be-dac-biet/00-gioi-thieu.md` (khoảng 300 token) rồi gợi ý người dùng; chỉ mở file ca khi được đồng ý (đơn 131352).
