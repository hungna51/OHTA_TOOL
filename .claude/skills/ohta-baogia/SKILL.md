---
name: ohta-baogia
gui-khong-hoi: gui-tin
description: >
  Báo giá một đơn OHTA: lấy giá từng tấm ở <mã>.csv, viết khối báo giá theo mẫu (tên tấm / @giá x n枚 / loại gia công /
  note gia công / vật liệu PLt), ghi thành callout đỏ chỉ vào từng tấm ngay trên file bango <mã>-番号.pdf của khách,
  rồi gửi người cần báo giá trên chuỗi đơn khi người dùng bảo. Dùng khi người dùng bảo "báo giá đơn <mã>",
  "tính giá và trình bày báo giá", "ghi giá vào file bango", "gửi báo giá cho …".
---

> Đường dẫn `OHTA_TOOL\…` tính từ thư mục chứa `.claude\skills` gốc. Skill cài bằng liên kết thì lấy nó từ `(Get-Item ~\.claude\skills\ohta-lamdon).Target` (PowerShell), bỏ phần `\.claude\skills\ohta-lamdon`.

# Báo giá đơn OHTA

**Gửi / ghi lên Teams đứng tên AI OFT: theo [ghi-teams.md](../ohta-lamdon/ghi-teams.md)** — thay mọi lệnh gửi bằng CLI ghi bên dưới.

Trả lời tiếng Việt. Thư mục đơn thường `%OneDrive%\DTK\<mã>`. Mẫu thật: đơn 131871 (`ai\bao_gia.txt`, `131871-番号.pdf`), đơn 131665 trang 40–49 của `ai\goc\131665.pdf`.

## 1. Giá

Giá lấy từ `<mã>.csv` (cột `単価`, `数量`) do ohta-cap xuất (mục "CSV để gửi check"). CSV cũ hơn `-s.dxf` hoặc chưa có → xuất lại trước. Đơn có `見積No` / giá `@` của khách thì CSV phải đã chạy `--gia-bao-gia`. Còn câu hỏi xác nhận chưa trả lời làm đổi tấm → báo giá là **tạm**, nói rõ khi báo người dùng.

## 2. Khối báo giá — `ai\bao_gia.txt`

`python -I <thư mục skill>\tao_bao_gia.py <thư mục đơn> [--vat-lieu-khach] [--chi-cat <tấm>]… [--chi-uon <tấm>]…`
đọc `data\<mã>-data.csv` + `<mã>.csv`, ghi mỗi tấm một khối, khối cách nhau một dòng trống, giữa các cột là **tab**:

```
<tên tấm>
@<đơn giá có dấu phẩy>	x<số lượng>枚
<loại gia công>
<note gia công — chỉ khi có>
<vật liệu>	PL<độ dày>
```

Loại gia công (người dùng chốt 08/12/2026):

| Tấm | Dòng |
|---|---|
| Tấm phẳng, cắt (có / không gia công lỗ) | `切板(材料,レーザー)` |
| Bẻ | `曲げ(材料＋加工)` |
| Pitch (non kakumaru) | `ピッチ(材料＋加工)` |
| Cuộn | `ロール(材料＋加工)` |
| Kết hợp | `曲げ+ピッチ+ロール(材料＋加工)` — thừa cái nào bỏ cái đó |
| Chỉ uốn | `曲げのみ` (`--chi-uon <tấm>`) |
| Chỉ cắt | `切断賃のみ` (`--chi-cat <tấm>`) |

Note gia công: `タップ+皿加工+開先加工` (tap M, sara, vát), thừa cái nào bỏ cái đó; không có thì bỏ cả dòng. Lỗ ピアス, lỗ cắt laser thường không ghi note.

Vật liệu khách cung cấp (`--vat-lieu-khach`): bỏ "材料" khỏi dòng loại gia công (`切板(レーザー)`, `曲げ(加工)`…) và thêm dòng cuối `材料支給無償として`.

Ví dụ:
```
21321-1
@1,890	x1枚
切板(材料,レーザー)
タップ+皿加工+開先加工
SPCC	PL1
```

Đọc lại tệp: script suy loại gia công từ data CSV; tấm nào sai (vd chỉ cắt / chỉ uốn) thì chạy lại với cờ hoặc sửa tay.

## 3. Ghi lên file bango — `<mã>-番号.pdf`

Không làm PDF 御見積書 riêng: báo giá ghi thẳng lên file bango của khách (người dùng chốt 08/12/2026).

1. Chép bản đang có sang `ai\cu\<mã>-番号.truoc_bao_gia.pdf` (giữ bản gốc).
2. Render từng trang bản vẽ ở 72 dpi (`page.get_pixmap(dpi=72)` → toạ độ ảnh = point theo trang đang nhìn, kể cả trang xoay), tìm **khoảng trống** gần từng tấm.
3. Ghi `spec.json` (scratchpad): mỗi tấm một mục `{"tam", "trang", "x", "y", "co", "tu", "den"}` — hộp đặt ở chỗ trống, `tu` = điểm mép hộp, `den` = điểm trên **viền tấm** (hình chính hoặc hình cạnh). Cỡ chữ ~12 nếu rộng chỗ (mẫu 131665 dùng 14), trang chật thì 8.
4. `python -I <thư mục skill>\callout_bango.py <ai\cu\…truoc_bao_gia.pdf> <thư mục đơn>\<mã>-番号.pdf ai\bao_gia.txt <spec.json> <scratchpad>` → chữ đỏ, khung đỏ không tô nền, mũi tên đỏ.
5. Mở ảnh `xem_bao_gia_<trang>.png` (phóng to vùng chật) kiểm: **khung không đè chữ, số đo, ghi chú, tem bango của khách**; chỉ mũi tên được cắt ngang nét. Đè thì dời hộp / đổi cỡ chữ, chạy lại từ bản `truoc_bao_gia`.

## 4. Gửi

Chỉ khi người dùng bảo gửi, cho ai. Tên tag lấy đúng tên Teams (vd `Lê Xuân Ước`, `ドー・フー・チャック`; biệt danh ở `%LOCALAPPDATA%\OHTA_TOOL\teams\biet_danh.json`, hoặc tìm trong `ai\chat.md` các đơn cũ). Tin ngắn, không chép lại giá:

```
@<tên tag>
Em gửi báo giá đơn <mã> (ghi trên file bango), anh xem giúp em.
```

Lưu `ai\tin_bao_gia.txt`, rồi gửi vào chuỗi đơn bằng công cụ AHW **`teams_gui_tin`** (ngoài AHW thì `ahw_teams.py gui-tin`), kèm `tag` và `tep: ["<thư mục đơn>\<mã>-番号.pdf"]`. Gửi xong đọc lại bằng `teams_doc_don` / `teams_doc_chuoi` (ngoài AHW thì `chat read <mã> --json`), kiểm tin có `<at id=…>` và tệp đính kèm.

Phiên con trong ohta-dieuphoi: chỉ soạn tin, phiên điều phối gửi.

## Xong khi

`ai\bao_gia.txt` + `<mã>-番号.pdf` có callout đã kiểm ảnh; đã báo người dùng tổng tiền, giá tạm hay chốt; đã gửi nếu người dùng bảo.
