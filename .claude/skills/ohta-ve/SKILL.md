---
name: ohta-ve
description: >
  Vẽ lại DXF trải phẳng các tấm của một đơn OHTA từ ai\chi_tiet.json, gom <mã>-s.dxf và tự kiểm hình so với bản vẽ khách.
  Dùng khi người dùng bảo "vẽ lại đơn <mã>", "vẽ đơn …", hoặc sau ohta-doc trong ohta-lamdon.
---

# Vẽ đơn OHTA

Trong ohta-lamdon chạy chung một khối B (vẽ → tự kiểm → CSV); phần vẽ gồm **5a Vẽ** (`--ve-lai`, đọc dòng `@`, sửa `chi_tiet.json` / mẫu vẽ khi lỗi) và phần tự kiểm **5b** (xem ảnh render, checklist dim, `kiem_dim.py`; khi tự kiểm theo nhóm riêng thì chỉ ghi đề xuất sửa vào `aiban_giao.md`; trong khối B chạy một mình thì tự sửa và vẽ lại). Đối chiếu với khách bằng `ai\doc_text.md` và DXF khách; chỉ mở ảnh PDF khách khi chỗ đó là `khong_chac`.

Công cụ và luật chung: [cong-cu.md](../ohta-lamdon/cong-cu.md) — đọc trước; lệnh CLI ở [cong-cu-lenh.md](../ohta-lamdon/cong-cu-lenh.md), xem / sửa DXF ở [cong-cu-cad.md](../ohta-lamdon/cong-cu-cad.md) (mở khi cần). Cần `ai\chi_tiet.json` (chưa có → làm ohta-doc trước).

## Tấm tách hình (`bien_dang="tach_hinh"`, ADR 0014)

1. `--ve-lai` tự tách hình từ DXF khách thành `ai\ho_so\<tấm>\<tấm>.py` rồi xuất bản vẽ. Đọc `ai\ho_so\<tấm>\<tấm>-tach.txt` (lệnh vẽ không in cảnh báo): **dòng `CAN XAC NHAN` đứng đầu** = dim nghi vấn (chân dim không ứng với đỉnh / tâm / điểm cực nào của hình, hay chỉ nằm trên đường tâm; số khách hiện khác số đo; dung sai), dim nghi vấn đã **tô vàng** trong bản vẽ. Các dòng khác: vòng `DA CAT`, vòng sang `3-KEGAKI`, chú dẫn đã chép, nét chưa chép. Chữ dim, chú dẫn đã cao bằng chữ khách; ký hiệu ▽ (mài) không cần chép.
2. Tạo ảnh so: `python -I "<OHTA_TOOL>\_apps\OhtaTeamse_dxf	ach_hinh.py" --so <thư mục đơn>` (cắt từ `-番号.pdf`; chưa có thì cắt từ PDF khách). Mở từng `ai\ho_so\<tấm>\<tấm>-so.png` và đối chiếu: viền, lỗ, rãnh (cắt hay chỉ khắc), ケガキ, chú dẫn (`3-Ø6`, `2-C12`), giá trị dim. Dung sai: **ưu tiên lấy giá trị giữa** (vd `12 +0.15/+0.05` → 12.1; công cụ chỉ báo, không tự đổi hình) — sửa trong `.py` và nêu thành câu hỏi xác nhận; chưa có chỉ dẫn thì giữ theo DXF và báo. Chữ số trong ảnh không đọc rõ thì mở trang PDF.
3. Khác nhau: **PDF thắng, trừ khi có chỉ dẫn** (注意, mail, trả lời của phụ trách); DXF làm tròn ra đúng số PDF thì không coi là khác. Sửa **trong file `.py`** (kể cả F-name), chạy lại `--ve-lai`, và báo người dùng mọi chỗ đã sửa. `.py` không bao giờ bị dựng lại, dù ứng dụng báo "dựng lại"; đổi M / T / Q thì lệnh vẽ báo lỗi `F-name trong file .py … khac` → sửa dòng `nen.chu` trong `.py`. Muốn tách lại từ đầu thì xoá `.py` (đổi tên nếu cần giữ).
4. **Không** chạy checklist dim và `kiem_dim.py` cho tấm này (so dim chép từ DXF khách với chính DXF đó thì luôn đạt).
5. Báo `tach hinh khong duoc (…)` → đổi `bien_dang` sang mẫu biên dạng, đọc thêm `dinh` / `dim_khach` như ohta-doc, vẽ theo đường dưới đây.

## Tấm bẻ (người dùng chốt 07/12/2026, đơn 131563-1)

Luật đầy đủ ở `_apps\OhtaTeams\ve_dxf\QUY_CHUAN_VE.md` mục "Tấm bẻ" (đọc khi vẽ tấm có `m`); mẫu `tam_be/be_4canh.py` làm sẵn tấm bẻ 4 cạnh có khe góc. Tóm tắt:
- Hình trải khách **chỉ tham khảo** trừ khi denta ẩn của khách khớp một dao V trong `trav_90.csv`; không khớp thì tính lại theo kích thước ngoài 3D + dao V đầu tiên đủ Lmin, đường bẻ vẽ đúng vị trí (chân ngoài − denta). Không ghi `V16` / `DENTA` lên bản vẽ, chỉ dòng `V=` trong F-name.
- Mỗi đường bẻ có nhãn **`V(90°)` đỏ** (bẻ lên) hoặc **`N(90°)` xanh lá** (bẻ xuống), tâm chữ ở trung điểm đường bẻ, đường dọc xoay chữ, cỡ chữ theo `cao_fname`.
- Thêm (không xoá) 6 dim theo đường bẻ tô đỏ: mép → đường bẻ → đường bẻ → mép, mỗi hướng ba dim.
- Hình chiếu góc thứ ba: mặt cắt Y (Z) bên TRÁI hình trải, mặt cắt X (U) bên DƯỚI thẳng hàng; dim ngoài đáy + chân tô đỏ, dim độ dày giữa đáy, không chữ tên view; dim không được va nhau.

## Tấm vẽ bằng mẫu

Chạy `--ve-lai <thư mục đơn>`. Đọc mọi dòng `@`; xem từng `ai\ban_ve\<mã>-n.png` so với bản vẽ khách: viền, lỗ, **đủ dim + đúng vị trí dim theo bản khách** (kể cả nét đánh dấu `3-KEGAKI` / `マーキング`, dim `DIMALIGNED` vuông góc 2 đường song song, vát `2-C...`, dùng chung **1 kiểu `ISO-26`** với `dimdec=2, dimzin=8`). Sau khi sửa phải **kiểm tra so khớp từng chỉ số `DIMENSION` với DXF gốc của khách** và báo lại nếu PDF khách làm tròn khác số đo thực. F-name (M / Z đúng bảng, cỡ chữ theo cỡ tấm). Sai → sửa `chi_tiet.json` (hoặc mẫu vẽ / DXF) rồi chạy lại.
Nếu phải thêm dim nhỏ bổ sung (như dim lỗ dài `< 8 mm`, `R`) lên DXF: giữ đúng dimstyle `ISO-26` (cùng `dimscale` với bản vẽ), tách chữ đoạn hẹp (đoạn đầu/cuối lệch ngoài, đoạn giữa hạ xuống dưới đường dim), đặt `R` hướng vào khoảng trống, và kiểm tra lại ảnh PDF sau khi xuất.
**Dim lỗ tròn (bài học 131465-1, người check bắt lỗi):** tấm có 2 lỗ lệch tâm thì dim X như bản khách: mỗi lỗ một hàng riêng, đủ 2 đoạn `0 → tâm lỗ` và `tâm lỗ → mép đối diện` (lỗ trên ở hàng trên tấm, lỗ dưới ở hàng dưới tấm). Không dim chuỗi 3 đoạn (đoạn chênh tâm 13.03) và không bỏ hàng dưới. Vẽ xong đối chiếu từng dim với bản khách (đủ số lượng, đúng giá trị, đúng hàng) rồi mới báo.
**PCD (bài học 131303-1, người check sửa dim):** PCD = Pitch Circle Diameter (đường kính vòng chia): đường kính của một đường tròn tưởng tượng đi qua tâm của một nhóm lỗ (bu-lông, chốt định vị) bố trí quanh tâm chung, hoặc qua điểm ăn khớp lý thuyết của bánh răng. Khách ghi `PCD.Ø100`, `PCD100`, `P.C.D` → khai `dim_khach` `{"loai": "pcd", "gia_tri": 100, "tu": <tâm x>, "den": <tâm y>}` (`tu` / `den` = toạ độ x / y tâm vòng chia, cả hai = 0 thì lấy tâm khung bao tấm). `ve.py` vẽ vòng Ø100 nét CENTER trên `1-SUNPOU` + dim Ø ghi `PCD<giá trị>` và **không tự dựng chuỗi dim toạ độ từng lỗ** (đơn 131303-1: 8 dim 27.15 / 35.35 do tự sinh bị người check xoá). Không có `pcd` thì tool tự chuỗi dim toạ độ lỗ.
**Dim tự sinh không có trong phiếu khách (đơn không có DXF khách → không chạy được `kiem_dim.py`):** xoá trước khi gửi check, không để người check xoá. Ngoại lệ duy nhất: xoá dim đó làm tấm không còn cố định (kéo một nét / một lỗ đi chỗ khác mà các dim còn lại vẫn đúng) → giữ, ghi vào `CAN_CHECK`. Không tự thêm dim khách không ghi chỉ để CSV lấy X, Y: tấm tròn đã có dim `1-XY` Ø tự sinh; X, Y thành -1 / 0 thì tìm gốc (dim `actual_measurement` = -1, đã sửa trong `moi_truong.dim_phi` / `dim_r`), không sửa tay CSV.
**Checklist dim BẮT BUỘC cho từng tấm trước khi báo xong (bài học 131465-1, người check bắt lỗi dim 2 lần):**
1. Lập bảng dim khách (từ DXF khách trong `ai\goc` hoặc ảnh PDF): giá trị + hàng/cột nó nằm (trên / dưới / trái / phải tấm) + dim nào là chuỗi, dim nào là tổng.
2. Liệt kê dim của mình (`DIMENSION` + `get_measurement()` + `defpoint`) và so từng dòng: **đủ số lượng, đúng giá trị (không làm tròn), đúng hàng**. Thiếu dòng nào → thêm; dư hoặc thêm dim khách không có (vd chênh tâm 13.03) → bỏ.
3. Tấm 2 lỗ lệch tâm: mỗi lỗ một hàng X riêng (lỗ trên ở hàng trên tấm, lỗ dưới ở hàng dưới tấm), mỗi hàng đủ 2 đoạn `0 → tâm lỗ` và `tâm lỗ → mép đối diện`.
4. Tấm đối xứng (gương) vẫn phải dim lại theo bản khách của chính tấm đó, không copy nguyên từ tấm kia.
5. Xuất PDF, xem lại ảnh từng tấm so với bản khách; đồng bộ cả `-s.dxf` (sửa `ai\ban_ve` xong phải gom lại vào `-s.dxf`, không để hai nơi lệch nhau).
6. Báo người dùng bảng đối chiếu (khớp / làm tròn khác / khác biệt) trước khi gửi check.
7. Chạy `kiem_dim.py` (trong `.claude/skills/ohta-ve/`) cho từng tấm: `python -I kiem_dim.py <ban_ve.dxf> <goc.dxf> <xmin> <xmax> <ymin> <ymax>`; khung = **khung bao sát viền tấm** trên DXF khách (lấy từ toạ độ viền, cùng cỡ với viền `0-KAKOU`). Còn `SAI VI TRI` / `THIEU` / `DU` thì chưa được báo xong. Mã thoát 2 (`KHONG KIEM DUOC VI TRI`: khung lệch cỡ, hình khách xoay / trải phẳng khác) → sửa khung; không sửa được thì kiểm vị trí bằng mắt và ghi "chưa kiểm tự động vị trí dim: <lý do>" trong bảng báo. Công cụ không kiểm thứ tự hàng cùng một phía. Luật đầy đủ: `05_AI/rules/02-doi-chieu-dim.md`.
`<mã>-s.dxf` đã sửa tay → bản gom mới nằm ở `(2)`; báo người dùng, không ghi đè.
**Lỗ ren (taro, `lo[].taro`) — tô màu M-タップ (02/12/2026, đơn 131541):** sau khi gom `-s.dxf` và kiểm dim xong, đơn có lỗ ren thì chạy `OHTA_TOOL\_apps\OhtaTeams_Rust\bin\to-mau-tapu.exe <mã>-s.dxf` (đóng bản vẽ trong ZWCAD trước, nếu không ghi báo `Access is denied`). Công cụ tô hatch SOLID `TAPU_TMT` theo cỡ mũi mồi (M3…M20), thêm nhãn dim `<số lỗ>-∅<Ø mồi>` / gạch ngang / `Mxx-タップ` nền màu ngay dưới lỗ, xoá nhãn M cũ (`8-M8` + LEADER) trong khung; chạy lại thì ghi đè, không nhân đôi, sao lưu `<mã>-s.bak`. Rồi `lamdon render` xem ảnh, chạy CSV như thường. Có M20 thì nhắc người check (công cụ in `[CÓ M20]`).

Xong khi: mọi tấm vẽ được (không dòng lỗi), mọi hình khớp bản vẽ khách, luật không còn vấn đề 🔴.

> **Bẻ đặc biệt:** tấm SUS dày **đúng 14**, bẻ L 90°, lỗ nằm trong vùng Lmin sát đường bẻ → đọc `ohta-lamdon/be-dac-biet/00-gioi-thieu.md` (khoảng 300 token) rồi gợi ý người dùng; chỉ mở file ca khi được đồng ý (đơn 131352).
