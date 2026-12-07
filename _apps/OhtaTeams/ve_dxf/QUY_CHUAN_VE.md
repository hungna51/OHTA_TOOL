# QUY CHUẨN VẼ BẢN TRẢI PHẲNG (theo bản chuẩn xưởng, chốt 12/11/2026)

Áp dụng cho mọi bản vẽ phòng 3 (Triển khai & Vẽ) vẽ trên `moi-truong-ve.dxf`. Phần chung do `ve.py` (`them_chung`) tự làm; mẫu biên dạng (`thu_vien/<nhóm>/*.py`) chỉ vẽ hình và dim riêng của hình. Tệp này gửi kèm khi AI viết mẫu vẽ mới.

## Mẫu biên dạng phải đủ thông số
- Mỗi mẫu khai `THAM_SO = [("x", "ý nghĩa", "tự tính"), ("y", …), ("r1", "Bán kính cung lồi", "y/2"), …]`: ĐỦ mọi thông số hình cần, tên chữ cái ngắn (x, y, x1, y1, r1, r2, a1…). x, y do chương trình tính (trải phẳng); thông số riêng có mặc định (chữ mô tả) hoặc `None` = bắt buộc.
- `VI_DU = {"x": …, "y": …, "tham_so": {…}}` — số ví dụ, mọi số khác nhau. `ve.py --huong-dan` vẽ ảnh `<ten>.png` cạnh mẫu: dim nào bằng số của thông số thì ghi tên thông số (x, y, r1…) — ảnh hướng dẫn nhập.
- Mẫu đọc thông số riêng từ `t["tham_so"]`, thiếu thì dùng mặc định; số không hợp lệ (vd R < nửa bề rộng) → `raise ValueError` giải thích. Thiếu thông số bắt buộc → `ve.py` báo, không vẽ.
- Lúc đọc bản vẽ, AI điền `tham_so` cho tấm theo danh sách thông số của mẫu đã chọn; người kiểm ở ✎ Sửa thông số → Thông số mẫu (`r1=45; r2=38`) và xem ảnh ở 📚 Thư viện mẫu.

## Viền cắt — layer `0-KAKOU`
- Cạnh thẳng và cung vẽ **rời**: LINE (`nen.duong`) + ARC thật (`nen.cung`). **Không** chia cung thành nhiều đoạn thẳng, không dùng polyline xấp xỉ cung.
- Tấm toàn cạnh thẳng được dùng polyline kín (`nen.vien`, `nen.chu_nhat`).
- Đường bẻ: LINE `0-KAKOU`, nét DASHED (`nen.duong_be`).

## Phần AI tự suy — tô VÀNG (25/11, `chua_chac.py`)
- Khách không ghi số mà AI lấy theo hình (vd R bo góc khoét, vị trí lỗ không có dim) → AI ghi `chua_chac` [{o, so, noi_dung}] + nghi vấn 🟡 hỏi khách. `ve.py` tô nét vẽ từ mục đó màu **vàng (ACI 2)** — `o` = lo / khoet / goc / dinh / ke_gaki, `so` = thứ tự mục (0 = cả ô), hậu tố `.r` = chỉ cung bo R. Ô người dùng đã sửa (✎) = đã xác nhận → không tô. Ô khác (kich_thuoc…) chỉ ghi chú.

## Dim
- **Chân dim chạm đối tượng (25/11, `chan_dim.py`)**: mỗi chân gióng phải đặt vào đúng đối tượng dim đo — đỉnh / mút đoạn viền hoặc đường bẻ, cạnh thẳng đứng / ngang trùng đường gióng, điểm cực của cung, tâm lỗ, tâm ケガキ — sai số **0.05 mm**, chọn điểm gần đường dim nhất. Không có đối tượng nào → **không vẽ** dim đó, báo "chân dim không chạm hình" (dòng cam) để người vẽ xem. Áp cho mọi dim `ve.py` vẽ: dim khách, chuỗi tự dựng, dim tổng X / Y.
- **Chỉ dim như khách + dim tổng X / Y**: ngang, dọc, R, Ø, **xiên** (`dim_khach.loai = "xien"`, `diem` = 2 đầu cạnh — dim theo cạnh, đường dim ra phía ngoài hình) và **góc** (`"goc"`, `diem` = [điểm cạnh 1, đỉnh, điểm cạnh 2]). Điểm không nằm trên hình, hoặc số đo lệch số khách (> 0.5 mm / 0.5°) → không vẽ, báo thiếu.
- **Vát / bo góc, khoét trong** (`goc_khoet.py`, chung mọi mẫu): vát = đoạn thẳng LINE `0-KAKOU`, bo = ARC thật, cùng layer viền; nhãn gom theo nhóm bằng leader `n-C10` / `n-R5` (không thêm dim R riêng — dim khách R trùng nhãn coi là đủ). Khoét = viền kín `0-KAKOU` (bo R mỗi góc nếu có); **không** thêm chuỗi dim riêng — chỉ dim như khách dim (`dim_khach`).
- **Luôn đủ kích thước của khách**: mọi kích thước khách ghi trên bản vẽ còn đúng trên hình trải phẳng (`dim_khach`, AI đọc lúc đọc bản vẽ) phải có trên bản vẽ OHTA, cùng số. `ve.py` so với các dim đã vẽ: thiếu dim ngang / dọc → tự thêm một hàng dim (sau chuỗi dim, trước dim tổng); thiếu R → dim R chỉ khi bản vẽ có đúng cung R đó, không có thì báo **lệch** (không dim sai); còn lại (Ø lỗ, góc…) báo "còn thiếu dim của khách" để bổ sung trên CAD.
- **Dim tổng** X (dưới cùng) và Y (bên phải): layer **`1-XY`**, kiểu `ISO-26` — `ve.py` tự thêm.
- **Dim theo khách (18/11)**: khách có dim vị trí (`dim_khach` ngang / dọc có tu, den) → vẽ **đúng từng chuỗi của khách**, mỗi chuỗi một hàng — chuỗi ngang ở **TRÊN**, chuỗi dọc ở **PHẢI** (như bản khách), chuỗi ngắn sát tấm, chuỗi dài ra ngoài, dim tổng `1-XY` ngoài cùng; không tự dựng chuỗi, chỉ thêm dim tổng khi khách thiếu. Vẽ **đường tâm** (nét CENTER, `1-SUNPOU`) ngang + dọc qua tâm tấm — chi tiết không có dim ra mép là đối xứng qua đây. Nhãn lỗ / ケガキ đặt xuống dưới tấm. Không có dim khách → tự dựng chuỗi dưới / phải như dưới đây.
- **Lỗ khoá / 変形孔** (`kieu` "khoa D d k G nho|lon"): Ø lớn D + Ø nhỏ d, k = khoảng cách hai tâm; vị trí lỗ = **tâm khách dim tới** (nho / lon = tâm Ø nhỏ hay Ø lớn), G = hướng từ tâm đó sang tâm kia — **mọi lỗ cùng hướng như hình chi tiết của khách** (thiếu G: Ø nhỏ bên trái); viền = 2 cung thật hợp lại. Vẽ thêm **hình chi tiết A (5:1)** bên trái tấm (layer `1-SUNPOU`, không cắt) như hình khách: nét mép tấm, đường tâm, nhãn Ø lớn / Ø nhỏ, dim "mép tấm → tâm khách dim tới" | "tâm → tâm kia" (khách 130996-thử 18/11: 10 | 6); khoanh lỗ tham chiếu trên tấm + chữ A.
- **Chỗ đặt dim**: `dim_khach.tai` = toạ độ đường dim khách đặt (ngang: y, dọc: x) — dim đặt đúng chỗ đó, **được nằm trong hình** như bản khách; không có `tai` thì xếp hàng ngoài tấm.
- **Tỉ lệ dim theo cỡ tấm (18/11)**: cạnh lớn ≥ 400 mm → cỡ gốc; nhỏ hơn thu theo (cạnh / 400, không dưới 0.35 — vd tấm 100 × 50 dùng 0.35): DIMSCALE của kiểu dim (chữ + mũi tên dim, leader), cỡ chữ ghi chú, khoảng viền → dim / giữa các hàng dim, vị trí nhãn lỗ, ngưỡng dim ngắn, hình chi tiết. F-name theo bậc riêng (xem mục F-name).
- **Đường dẫn nhãn (leader)**: mũi tên chạm **mép lỗ** (lỗ khoá: mép Ø lớn) theo hướng ra điểm gãy, không chỉ vào giữa lỗ; đoạn cuối nằm ngang dài bằng chữ (đo bằng font thật của kiểu chữ) làm **gạch chân**, chữ ngồi trên; chữ **gắn** vào leader (annotation) để kéo trong CAD leader đi theo.
- **Theo bản người sửa 18/11**: đường tâm tấm chỉ theo hướng có dim khách đo từ tâm; mọi lỗ có **dấu tâm** (chữ thập, mỗi nhánh r + 1.6; lỗ khoá: đoạn qua 2 tâm + đoạn vuông góc tại mỗi tâm); **nối tâm** các lỗ hàng / cột ngoài cùng của nhóm bằng nét CENTER **chỉ khi bản khách có vẽ** (`lo.noi_tam`); nhóm lỗ tròn thường ghi **dim đường kính `n-Øx`** (chỉ vào lỗ gần góc trên-trái, kéo xuống phải, chữ ngang) thay đường dẫn; nhãn lỗ khác (khoá, taro, 皿, lỗ dài) kéo từ lỗ gần chỗ đặt nhãn nhất; dim **ngắn hơn 25 mm ở đầu / cuối chuỗi** đưa chữ ra ngoài 2 bên (vd `10` sang trái, `15` sang phải), dim giữa chuỗi giữ thẳng hàng.
- **Chuỗi dim chi tiết**: layer `1-SUNPOU`, giữa tấm và dim tổng — chuỗi ngang **phía dưới**, chuỗi dọc **bên phải**. Mốc: mép tấm, đường bẻ, dấu ケガキ, tâm cung có ghi R, mốc mẫu thêm (`nen.moc_x`, `nen.moc_y`). `ve.py` tự dựng.
- Khoảng cách: viền → chuỗi dim 80 (`LE_DIM`), mỗi hàng dim sau cách thêm 44 (`BUOC_DIM`); dim tổng luôn ở hàng ngoài cùng (có chuỗi dim: 124).
- **Cung cần ghi R**: `nen.cung(..., dim=True)` — dim R (kiểu `ISO-26`, CAD tự dùng `ISO-26$4`), chữ ra ngoài phía trên-phải, tâm cung vào chuỗi dim. Nhiều cung cùng R chỉ ghi một lần.
- Đầu tấm là cung bán nguyệt: 2 dim nửa chiều cao (mép → tâm cung → mép) phía đầu đó, cách viền `LE_DIM`, chữ đưa ra ngoài (dưới / trên) bằng `vi_tri_chu`.
- Không đặt dim chi tiết phía trên tấm.

## Tấm bẻ — hình trải, nhãn V / N, dim đường bẻ, hình chiếu (người dùng chốt 07/12/2026, đơn 131563-1; mẫu `tam_be/be_4canh.py`)
Nguồn quy chuẩn xưởng: `so-do\quy-chuan\tam-uon.md` ("Thêm hướng bẻ (V) hoặc (N)", "Đổi màu các kích thước và chú ý quan trọng").
- **Hình trải của khách chỉ để tham khảo** trừ khi denta ẩn của khách khớp MỘT dao V trong `01_Fname\data\trav_90.csv` (denta ẩn = (tổng kích thước ngoài − flat) / số chỗ bẻ). Không khớp → tính lại theo kích thước NGOÀI 3D và dao V đầu tiên đủ Lmin (L_saitei ≤ chân ngắn nhất): flat mỗi hướng = Σ đoạn ngoài − 2 × denta × số chỗ bẻ của hướng đó; vị trí đường bẻ tính từ mép tấm = chân ngoài − denta. Kích thước 3D (khe 6, bề rộng cánh, khoảng lỗ) giữ nguyên, mép phụ thuộc đường bẻ tính lại. Ví dụ 131563-1: khách trừ 5.2 mỗi chỗ bẻ, SUS t3 V16 trừ 2.7 × 2 → không khớp → flat 859.2 × 738.2.
- **Góc khay 4 cạnh bẻ cùng một phía (người dùng chốt 07/12/2026, đơn 131852-1, máy vẽ sai: chân cánh rộng 620.71 vượt qua đường bẻ dọc 615.88 nên 4 cánh cấn nhau)**:
  - Cánh **thụt theo độ dày T** (không phải khe 6 cố định; chỉ dùng số khác khi khách ghi khe), **chỉ ở góc mà 2 cánh kề bẻ cùng phía** (vướng nhau). Hai cánh kề bẻ ngược chiều thì không thụt, giữ đúng kích thước khách. Tuỳ chọn liên kết: **hở** = cả 2 cặp cánh thụt; **kín** = chỉ 1 cặp (trái / phải) thụt.
  - **Cánh nghiêng ra góc tù (vd 99.95°) luôn liên kết hở, kích thước cánh là chạm trong**: mép cánh = mép ngoài − 2 × T·cos(góc − 90°) (131852-1: 660 → 653.7, 1010 → 1003.7). Lấy 660 làm chiều dài ở đường bẻ là sai.
  - **Biên dạng cạnh bên cánh (sơ đồ người dùng 07/12/2026)**: trên hình trải, cạnh bên đi xiên hết đoạn **a** = chiều dài mặt trong cánh (từ đầu cánh tới góc trong với mặt trong đáy; 131852-1: 113.05), độ dốc sin(góc − 90°); rồi đi **thẳng** (vuông góc đường bẻ) đoạn **c** = khoảng mép → đường bẻ − a (131852-1: 113.68 − 113.05 = 0.63) tới đường bẻ. Cánh 90°: a = chân − T.
  - **Lỗ thoát góc**: **Ø2.5 khi T ≥ 3.2, Ø1.5 khi T < 3.2**, **tâm = giao điểm hai đoạn c** của hai cánh kề (131852-1: lệch 0.63 / 0.63 so với giao hai đường bẻ). Cạnh bên nối vào lỗ bằng **bo R1**. Đường bẻ dừng ở mép lỗ.
  - **Góc hai cánh kề bẻ ngược chiều (V/N, người dùng chốt 07/12/2026)**: không thụt; **lỗ thoát tâm = giao hai đường bẻ** (không theo luật đoạn c); nối từ giao hai đường bẻ tới giao hai mép ngoài cánh bằng **một khe** = đường thẳng offset mỗi bên r lỗ thoát (rộng 2r, đầu tròn r quanh giao đường bẻ, nằm trên nét viền 0-KAKOU, không dùng slit), hai góc nhọn chỗ khe gặp mép cánh **bo R1**. Đường bẻ dừng ở mép lỗ. Mẫu đúng: bản người dùng sửa `thu-vn.dxf` (kiểm trong `thu_be_4canh.py`).
  - **Dim bắt buộc**: dim mép cánh (653.7 / 1003.7) trên hình trải và trên hình chiếu. Cánh nghiêng thêm dim cánh xiên 115.74 (đỏ), dim góc 99.95°, dim lệch 20, dim cao 114, dim mép ngoài 660 và mép trong 653.7. Người xem so các dim này với kích thước bẻ tô đỏ + denta để biết bẻ có đúng không.
- **Không ghi tên dao (`V16`) hay `DENTA` lên bản vẽ.** Dao V + denta chỉ nằm ở dòng `V=16-2.7(90°)` của F-name.
- **Nhãn hướng bẻ trên MỖI đường bẻ** (4 đường dùng chung một quy tắc): `V(90°)` = chân bẻ lên (về phía người xem hình trải) **màu đỏ** (ACI 1); `N(90°)` = chân bẻ xuống (ra xa người xem) **màu xanh lá** (ACI 3). Góc luôn trong ngoặc. Tâm chữ đặt đúng **trung điểm đường bẻ**, chữ được đè lên nét đứt; đường bẻ dọc thì **xoay chữ 90° theo đường**. Cao chữ theo cỡ tấm: `moi_truong.cao_fname(cạnh lớn)` (6 / 12 / 24).
- **6 dim theo đường bẻ, tô đỏ, thêm vào dim cũ (không xoá)**: mỗi hướng ba dim nối tiếp mép → đường bẻ → đường bẻ → mép (131563-1: 47.3 / 543.6 / 147.3 và 67.3 / 724.6 / 67.3). Đặt ngoài các hàng dim cũ (cột dọc bên trái, hàng ngang phía dưới). Tô màu dim bằng ghi đè `dimclrd` / `dimclre` / `dimclrt` = 1 (bọc `nen.ov`, xem `do()` trong mẫu).
- **Hình chiếu theo góc thứ ba, hình trải là hình chính**: mặt cắt theo Y (dạng Z / U / L, trục dài dọc) đặt **bên TRÁI** hình trải, xoay dọc, đáy thẳng hàng theo y với hai đường bẻ ngang; mặt cắt theo X (trục dài ngang, thường dạng U) đặt **bên DƯỚI**, căn giữa theo x. Chân bẻ lên (V) hướng về phía hình trải (view trái: sang phải; view dưới: lên trên), chân bẻ xuống (N) hướng ra xa. Kích thước chân là kích thước ngoài đo từ mặt ngoài của đáy (chân lên) hoặc mặt đối diện (chân xuống), vd 150 + đáy 549 + 50 = 749 = 738.2 + 4 × 2.7.
- **Dim trên hình chiếu**: dim ngoài của đáy và của từng chân (ứng với 6 dim ở hình trải) **tô đỏ**; dim độ dày (T) ở giữa đáy, nằm trong khoảng trống của hình; dim tổng hai đầu (vd 197) và dim trong (vd 724) để màu thường. **Không có chữ tên view** ("MAT CAT…") — tiếng Việt không dấu bị xoá theo yêu cầu.
- **Dim không được va vào nhau**: hình chiếu cách dim của hình trải ≥ 60; leader `n-Ø` của lỗ không cắt qua hàng dim (đặt hướng vào trong tấm); dim độ dày không nằm sát cột dim của hình trải. Vẽ xong xem ảnh render, còn chạm thì dời.

## Lỗ — layer `0-KAKOU` (phần chung `ve_lo`, mẫu không tự vẽ)
- Mỗi nhóm lỗ của bảng tấm: `d`, `so_luong`, `taro`, `sara`, `d_sara`, `loai` (`tron` / `dai`: `rong`, `dai`, `goc`), `vi_tri` = tâm từng lỗ trên hình trải phẳng (gốc trái dưới).
- Lỗ tròn: CIRCLE Ø `d`. Taro: CIRCLE **Ø mồi theo bảng TMT** (M3 2.6 · M4 3.4 · M5 4.3 · M6 5.1 · M8 6.9 · M10 8.6 · M12 10.5 · M14 12.2 · M16 14.3 · M20 17.7). 皿: CIRCLE Ø lỗ thông, nhãn kèm Ø miệng côn. Lỗ dài: 2 cạnh + 2 cung thật.
- Mỗi nhóm một leader `1-SUNPOU` nhãn `n-Ø10` / `n-M6` / `n-皿Ø6.6 (Ø12)` / `n-10×20` (như cách khách ghi); nhãn Ø đủ cho dim khách Ø.
- Tâm lỗ vào chuỗi dim dưới (x) và phải (y); lỗ thẳng hàng chỉ một mốc. Chuỗi dim quá 12 đoạn → tách thêm hàng (`MOC_TOI_DA`).
- Nhóm lỗ chưa có vị trí → không vẽ, báo để nhập ở ✎ Sửa thông số → Lỗ.

## Dấu khắc vạch ケガキ — layer `3-KEGAKI`
- Mỗi dấu: chữ thập 10 mm (2 LINE) tại tâm dấu (`ke_gaki` của bảng tấm, toạ độ trên hình trải phẳng, gốc góc trái dưới).
- Một leader `1-SUNPOU` từ dấu giữa chéo lên trên-phải (≈ +23, cao hơn mép trên 53), chữ **`n-ケガキ`**. Bản khách ghi `マーキング` / `罫書き` vẫn ghi `ケガキ`.

- **Dấu tam giác / chữ V (25/11)**: `ke_gaki` mục `[x, y, đáy, hướng, cao]` — **mũi tại (x, y)** (chỗ khách dim tới), mũi chỉ `hướng` độ (0 phải, 90 lên; dấu quanh tâm tròn chỉ vào tâm), đáy rộng `đáy` lùi sau mũi một đoạn `cao` (0 = tam giác đều). Hai góc đáy nằm trên mép tấm → vẽ **chữ V 2 nét** (đáy là mép — như bản xưởng Desktop/test.dxf 25/11); không thì tam giác kín 3 nét. `[x, y]` vẫn là chữ thập 10 mm. Chân dim chạm được mũi, 2 góc đáy và giữa đáy.
- **Tấm tròn** (mọi đỉnh `dinh` trên vòng tâm khung bao, mọi cạnh là cung bán kính đó): dim tổng là **Ø** (1-XY) thay cho X / Y.
- **Tấm tròn / vành khăn** (mẫu `da_giac`): 2 đỉnh đối nhau, cả hai có R — Øn: `[[0, n/2, n/2], [n, n/2, n/2]]`; lỗ giữa ở `lo`.

## Đường tâm khách dim từ đó (25/11, Drawing7)
- `duong_tam`: mỗi mục `[x1, y1, x2, y2]` = đường tâm (CENTER, `1-SUNPOU`) khách lấy làm gốc dim — vd đường tâm xiên 45° qua tâm lỗ, dim góc 45° và dim khoảng cách tới cạnh cắt góc song song. Chân dim chạm được đường này.

## スリット — layer `4-SHT` (25/11)
- Nhãn leader `スリット` (nhiều nét: `n-スリット`) từ giữa nét đầu ra ngoài bên trái tấm.
- `slit`: mỗi mục `[x1, y1, x2, y2]` = một nét cắt đơn (LINE `4-SHT`), vd vành tròn cắt đứt: từ mép trong tới mép ngoài theo bán kính. Chân dim chạm được hai mút. Khách không ghi vị trí → `chua_chac {o: "slit"}` → nét slit tô vàng.

## F-name — layer `2-F-NAME`
- TEXT kiểu chữ `Text` (MS PGothic), **cao theo cạnh lớn tấm** (27/11, bản người sửa 131464): < 100 → 6, < 400 → 12, còn lại 24 (`cao_fname`); dòng cách 1,67 × cao; chỗ đặt (cách mép trái 100, dưới dim tổng X ≈ 98, ở cỡ 24) và lề `Khung_IN` thu cùng tỉ lệ. M / Z trong F-name luôn đúng một dòng `catalog.csv` của tab Fname (chương trình chuẩn hoá, Z lấy theo M).
- `N=` (số bản vẽ / tên; không có thì bango tạm `<mã>-<số>`), `M=`, `T=` (luôn có phần thập phân: 12.0, 1.6), `Q=`, các dòng `V=` / ấn 1 lần, `Z=`.

## Khung_IN
- LWPOLYLINE kín 4 đỉnh, bao hết tấm + dim + ケガキ + F-name, lề tối thiểu 30, nới đều cho đủ tỉ lệ **khổ A nằm ngang (√2 : 1)**.
- **PCD (Pitch Circle Diameter, đường kính vòng chia)**: `dim_khach` `{"loai": "pcd", "gia_tri": d, "tu", "den"}` (tâm; 0 = tâm khung bao) → `moi_truong.vong_pcd`: vòng Ø d nét CENTER + dim Ø chữ `PCD<>` (1-SUNPOU); có `pcd` thì không tự dựng chuỗi dim toạ độ lỗ. Dim Ø / R ghi `actual_measurement` (ezdxf không ghi → CSV đọc -1).
