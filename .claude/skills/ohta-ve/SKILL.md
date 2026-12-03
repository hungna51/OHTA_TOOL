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

## Tấm vẽ bằng mẫu

Chạy `--ve-lai <thư mục đơn>`. Đọc mọi dòng `@`; xem từng `ai\ban_ve\<mã>-n.png` so với bản vẽ khách: viền, lỗ, **đủ dim + đúng vị trí dim theo bản khách** (kể cả nét đánh dấu `3-KEGAKI` / `マーキング`, dim `DIMALIGNED` vuông góc 2 đường song song, vát `2-C...`, dùng chung **1 kiểu `ISO-26`** với `dimdec=2, dimzin=8`). Sau khi sửa phải **kiểm tra so khớp từng chỉ số `DIMENSION` với DXF gốc của khách** và báo lại nếu PDF khách làm tròn khác số đo thực. F-name (M / Z đúng bảng, cỡ chữ theo cỡ tấm). Sai → sửa `chi_tiet.json` (hoặc mẫu vẽ / DXF) rồi chạy lại.
Nếu phải thêm dim nhỏ bổ sung (như dim lỗ dài `< 8 mm`, `R`) lên DXF: giữ đúng dimstyle `ISO-26` (cùng `dimscale` với bản vẽ), tách chữ đoạn hẹp (đoạn đầu/cuối lệch ngoài, đoạn giữa hạ xuống dưới đường dim), đặt `R` hướng vào khoảng trống, và kiểm tra lại ảnh PDF sau khi xuất.
**Dim lỗ tròn (bài học 131465-1, người check bắt lỗi):** tấm có 2 lỗ lệch tâm thì dim X như bản khách: mỗi lỗ một hàng riêng, đủ 2 đoạn `0 → tâm lỗ` và `tâm lỗ → mép đối diện` (lỗ trên ở hàng trên tấm, lỗ dưới ở hàng dưới tấm). Không dim chuỗi 3 đoạn (đoạn chênh tâm 13.03) và không bỏ hàng dưới. Vẽ xong đối chiếu từng dim với bản khách (đủ số lượng, đúng giá trị, đúng hàng) rồi mới báo.
**Checklist dim BẮT BUỘC cho từng tấm trước khi báo xong (bài học 131465-1, người check bắt lỗi dim 2 lần):**
1. Lập bảng dim khách (từ DXF khách trong `ai\goc` hoặc ảnh PDF): giá trị + hàng/cột nó nằm (trên / dưới / trái / phải tấm) + dim nào là chuỗi, dim nào là tổng.
2. Liệt kê dim của mình (`DIMENSION` + `get_measurement()` + `defpoint`) và so từng dòng: **đủ số lượng, đúng giá trị (không làm tròn), đúng hàng**. Thiếu dòng nào → thêm; dư hoặc thêm dim khách không có (vd chênh tâm 13.03) → bỏ.
3. Tấm 2 lỗ lệch tâm: mỗi lỗ một hàng X riêng (lỗ trên ở hàng trên tấm, lỗ dưới ở hàng dưới tấm), mỗi hàng đủ 2 đoạn `0 → tâm lỗ` và `tâm lỗ → mép đối diện`.
4. Tấm đối xứng (gương) vẫn phải dim lại theo bản khách của chính tấm đó, không copy nguyên từ tấm kia.
5. Xuất PDF, xem lại ảnh từng tấm so với bản khách; đồng bộ cả `-s.dxf` (sửa `ai\ban_ve` xong phải gom lại vào `-s.dxf`, không để hai nơi lệch nhau).
6. Báo người dùng bảng đối chiếu (khớp / làm tròn khác / khác biệt) trước khi gửi check.
7. Chạy `kiem_dim.py` (trong `.claude/skills/ohta-ve/`) cho từng tấm: `python -I kiem_dim.py <ban_ve.dxf> <goc.dxf> <xmin> <xmax> <ymin> <ymax>`; khung = **khung bao sát viền tấm** trên DXF khách (lấy từ toạ độ viền, cùng cỡ với viền `0-KAKOU`). Còn `SAI VI TRI` / `THIEU` / `DU` thì chưa được báo xong. Mã thoát 2 (`KHONG KIEM DUOC VI TRI`: khung lệch cỡ, hình khách xoay / trải phẳng khác) → sửa khung; không sửa được thì kiểm vị trí bằng mắt và ghi "chưa kiểm tự động vị trí dim: <lý do>" trong bảng báo. Công cụ không kiểm thứ tự hàng cùng một phía. Luật đầy đủ: `05_AI/rules/02-doi-chieu-dim.md`.
`<mã>-s.dxf` đã sửa tay → bản gom mới nằm ở `(2)`; báo người dùng, không ghi đè.

Xong khi: mọi tấm vẽ được (không dòng lỗi), mọi hình khớp bản vẽ khách, luật không còn vấn đề 🔴.

> **Bẻ đặc biệt:** tấm SUS dày **đúng 14**, bẻ L 90°, lỗ nằm trong vùng Lmin sát đường bẻ → đọc `ohta-lamdon/be-dac-biet/00-gioi-thieu.md` (khoảng 300 token) rồi gợi ý người dùng; chỉ mở file ca khi được đồng ý (đơn 131352).
