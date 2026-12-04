# Rule riêng theo công ty khách

Mỗi công ty một mục `##`, tên đúng như khách ghi trên đơn đặt hàng. Rule ở đây thắng luật chung; 注意 của đơn thắng rule ở đây. Chỉ thêm điều người dùng đã chốt, kèm ngày và đơn.

## 三共機械工業 (株式会社三共機械工業)

- **Tên tấm** (`N=` của F-name, CSV, tem trên `<mã>-番号.pdf`) = `<mã đơn>-<mã khách>`, mã khách là số trong vòng tròn trên bản vẽ / cột 品名: mục 231 của đơn 131486-1 → `131486-1-231`, mục 331-A → `131486-1-331-A`. Không đánh `<mã>-1, -2…` (30/11/2026, đơn 131486-1).
  Lệnh vẽ hiện tự đặt `<mã>-n`: phải đổi sang tên trên trước khi CAP.
- **Công ty tính giá** (`cong_ty_gia`): `三共機械工業` (30/11/2026, đơn 131486-1).

## 正坂工業 (正坂工業有限会社)

- **Công ty tính giá** (`cong_ty_gia`): `正坂工業` — tên khách trên báo giá (30/11/2026, đơn 131498).
- Đơn theo báo giá (`見積No`): giá CSV = đúng giá @ đã báo cho từng mục, không tính lại (luật chung ở ohta-cap bước 1).

## タダノマニュファクチャリング (株式会社タダノマニュファクチャリング, Lists ghi `ﾀﾀﾞﾉﾏﾆｭﾌｧｸチャﾘﾝｸﾞ`)

- **Không tính giá, không cần lưu ý giá**: CSV giá mọi tấm = 0. Đã cố định trong code (`pricing::ly_do_khong_tinh_gia`, mọi tên chứa タダノ / TADANO): `lamdon cap-csv` tự ghi 0 và in một dòng lý do, không chặn vì "công ty chưa có trong database giá". Không chạy `--gia-bao-gia`, không hỏi giá (04/12/2026, đơn 131613).

## Công ty cấp 1 và cấp 2

- **Công ty cấp 1** = công ty đặt hàng trực tiếp với OHTA (người gửi mail đặt hàng, tên trên báo giá, cột `Công ty (cấp 1)` của đơn). Đây là công ty tính giá và là mục `##` của file này.
- **Công ty cấp 2** = khách cuối của công ty cấp 1 (công ty gốc ra bản vẽ, tên nằm trong mail chuyển tiếp / phiếu `材料明細書`). Rule theo cấp 2 chỉ áp khi tên cấp 2 xuất hiện trên đơn; ghi dưới mục của cấp 1.

## アムロン (株式会社アムロン, cấp 1) — khách cuối サンテック (株式会社サンテック, cấp 2)

- **Tên tấm / bango** (`N=` của F-name, CSV, tem trên `<mã>-番号.pdf`) luôn = **`<Job No>-<附番>`**, Job No lấy từ mail (`JOB.NO：250164A-KT`), 附番 từ cột 附番 của phiếu 材料明細書 (W-2, W-4…): đơn 131542 → `250164A-KT-W-2`, `250164A-KT-W-4`. Không đánh `<mã đơn>-n`. Nếu phiếu có **2 図面番号 khác nhau** thì `<Job No>-<図面番号>-<附番>` (vd `250164A-KT-R-3-W-2`). Chỉ áp cho đơn có `JOB.NO` (khách cuối サンテック); đơn アムロン khác không có Job No thì hỏi lại. Người dùng chốt 02/12/2026, đơn 131542 (người check bắt lỗi bango).
- **Chữ ケガキ khách yêu cầu** (`「Job No.」「O.D」「P.C.D.」をケガキ入れること`): tên trường chính là nội dung, **phải có trên bản vẽ**: Job No = bango (khắc theo mã khắc của tab Guro), O.D = Ø ngoài, P.C.D. = đường kính vòng lỗ. Đặt chữ khắc theo cỡ chữ / vị trí của mã khắc Guro (`DatMaKhacCad`, `lisp\guro_gro.lsp` mục 117), vừa trong hình tấm, không chạm nét và không đè lên nhau; không còn chỗ vừa thì hỏi người check. Câu hỏi về chữ khắc: ghi `ai\hoi_dap.json`, không tự quyết "không vẽ".
- **Đơn 見積No** (`注意` chỉ có `見積No,<mã>`): giá CSV = giá `@` trên phiếu / báo giá của OHTA, chạy `cap-csv … --gia-bao-gia "<tấm>=<giá>"` (đơn 131542: `@790` và `@830`; lần đầu tính lại ra 1350 / 1490 là sai).
- **Tấm chia cung (vành khăn chia 4 phần, 4分割…)**: khách chỉ **mô tả** (Ø ngoài / Ø trong / PCD / số lỗ), không có hình để so. Xem mục "Dạng vành chia cung" dưới.

## Dạng vành chia cung (mọi công ty, từ 02/12/2026, đơn 131542)

Khách chỉ cho mô tả (Ø ngoài / Ø trong, PCD, `n-φd`, chia k phần) nên **mọi kích thước khách mô tả phải được dim trên bản vẽ**, không để công cụ tự chuỗi dim toạ độ lỗ (người check xoá hết 30 dim đó). Mẫu chuẩn là tấm `N=250164A-KT-W-4` trong `D:\OneDrive - OFT\DTKY542i\gocY542-s.dxf` (bản người check sửa, tệp mẫu đã chép vào `ai\mau\` của đơn):
- **Xoay cung đối xứng qua trục đứng** (cung từ 45° đến 135° với vành chia 4; góc nhỏ hơn vẫn đối xứng quanh 90°), hai mép cắt về phía dưới.
- **Dim tổng khung bao**: hai dim (ngang = dây cung, đứng = chiều cao khung bao) đặt ở lớp `1-XY`.
- **Dim Ø**: Ø ngoài và Ø trong ghi bằng dim đường kính / đường dẫn chú thích `∅<Ø>` (lớp `1-SUNPOU`); cả hai cung vẽ nét tâm.
- **PCD**: vẽ một cung PCD (lớp `1-SUNPOU`) qua tâm các lỗ, dim bán kính / đường kính ghi `PCD<giá trị>`.
- **Lỗ**: dim `6-<>` (số lỗ × Ø) một lần; dấu giữa lỗ là chữ `×` (lớp `1-SUNPOU`), không dim toạ độ từng lỗ khi khách không cho.
- Vị trí lỗ khi khách không cho: lệch nửa bước từ mép cắt (7.5° + k·15° với 24 lỗ chia 4); ghi vào `CAN_CHECK`.
