# Trang HTML câu hỏi xác nhận (`hoi_html.py`)

AI chỉ ghi dữ liệu câu hỏi (JSON); `hoi_html.py` kiểm tra rồi dựng một file HTML tự chứa (ảnh nhúng sẵn) để gửi người phụ trách. Người nhận chọn đáp án, bấm **Sao chép câu trả lời** rồi dán vào chuỗi Teams. Không thu câu trả lời tự động.

```
python -I <thư mục skill>\hoi_html.py <tệp json> [--out <tệp>.html]
python -I <thư mục skill>\hoi_html.py --test
```

Mẫu chạy được: [mau_hoi_html/mau.json](mau_hoi_html/mau.json) (đơn 131548). Đường dẫn ảnh, PDF trong json tính từ thư mục chứa tệp json.

## Khuôn dữ liệu

```json
{
  "don": "131548",
  "muc": "chan",
  "han": "14:00 04/12",
  "gui_cho": ["Nguyễn Hoàng Anh"],
  "neu_khong_tra_loi": "Em làm theo phương án có dấu Đề xuất.",
  "khach": [
    {"ten": "...pdf", "nguon": "chat", "nguoi": "岡田", "luc": "02/12 08:59", "local": "anh/x.pdf", "url": "https://..."}
  ],
  "cau_hoi": [ {"tieu_de": "...", "tom_tat": "...", "lua_chon": [...]} ]
}
```

- `muc`: `chan` (phải trả lời mới nộp được) hoặc `bao` (chỉ cần biết).
- `mau: true` hiện dải "BẢN MẪU" (chỉ để thử).
- `khach`: file khách của đơn. `nguon` là `don` (thư mục đơn) hoặc `chat` (file mới trong chat, bắt buộc `nguoi`). PDF có `local` thì mở luôn từng trang trên tab **Dữ liệu của khách** (PDF nhiều hơn 12 trang phải ghi `trang: [..]`); ảnh `local` hiện trực tiếp; file khác (DXF, DWG, ZIP) chỉ có nút **Mở trên Teams** nên cần `url` (link SharePoint lấy từ `files list` và `chat read`). Không có `khach` thì không có tab 2.

## Dạng câu hỏi (`loai`, mặc định `chon`)

| `loai` | Người nhận làm | Trả lời ra |
|---|---|---|
| `chon` | Chọn 1 phương án (đúng 1 `de_xuat`) | `1. A` |
| `nhieu_chon` | Tick nhiều phương án | `1. -5,-6` |
| `van_ban` | Đọc `van_ban`, bấm Đúng hoặc sửa thẳng trong ô | `Đúng, dùng nguyên văn` / `Sửa thành: ...` |
| `so` | Nhập số kèm `don_vi`, có `de_xuat_so`, nhãn `nhan` | `669.3 mm` |
| `bang` | Mỗi `hang` (`ma`, `ten`, `de_xuat`) chọn một `cot` (`ma`, `chu`) | `Tấm -2: Giữ; Tấm -5: Bỏ` |
| `danh_dau` | Bấm lên đúng 1 ảnh để đặt dấu đánh số, có ghi chú từng dấu, nút tải ảnh đã đánh dấu | `dấu 1 (x 25%, y 50%): ...` |

Mỗi câu đều có ô "Bổ sung thông tin" (tắt bằng `"ghi_chu": false`).

Tuỳ chọn dùng cho mọi câu:
- `anh`: tối đa 2 ảnh (`danh_dau` đúng 1 ảnh).
- `so_sanh`: `{"anh": [a, b], "nhan": [nhãn a, nhãn b]}` đặt hai ảnh cạnh nhau.
- `phai_xem: true`: phải tick "Tôi đã xem" mới trả lời được.
- `xem`: `[{"file": "<ten trong khach>", "trang": 3, "nhan": "..."}]` thành nút chuyển sang tab 2 đúng trang.
- `lua_chon[i].hoi_them`: câu phụ hiện khi chọn phương án đó; `bat_buoc: true` thì phải điền mới tính là đã trả lời.
- `chi_tiet`: tối đa 8 dòng, gấp lại.

## Giới hạn do tool ép (vượt thì báo lỗi, không sinh file)

Đơn có hơn 3 câu (người dùng chốt 04/12/2026, đơn 131686): câu cần chọn giữa các phương án thì mỗi câu một `chon`; các câu chỉ xác nhận đề xuất gộp vào một câu `bang` "Xác nhận các điểm còn lại" (mỗi điểm một `hang`, `cot` Đúng / Sai, ảnh tối đa 2, ảnh thừa nêu trong `chi_tiet`). Câu `bang` dễ khó hiểu (đơn 131686 người dùng không hiểu): `tom_tat` nói rõ "Mỗi dòng là một điều em đang hiểu; Đúng = em làm như vậy, Sai = ghi cách đúng vào ô bổ sung"; mỗi `ten` là một câu ngắn có chủ ngữ (vd "Kích thước 1132 × 913.5 là trải phẳng"), không viết tắt kiểu `A → B`; `cot` ghi "Đúng, làm vậy" / "Sai". Câu nào có thể đổi bản vẽ hoặc giá (vật liệu, bo góc) thì tách thành `chon` riêng, không gộp.

Tối đa 3 câu hỏi; tiêu đề 60 ký tự; tóm tắt 140 ký tự (phần dài vào `chi_tiet`); `chon` có đúng 1 `de_xuat`; ảnh, PDF, `local` phải có thật; `xem` phải trỏ tới PDF có `local` trong `khach`.

## Cách trang chạy

- Nút **Sao chép câu trả lời** chỉ bật khi mọi câu đã có đáp án; câu chưa trả lời hiện `?`.
- **Điền hết theo đề xuất** điền `chon`, `nhieu_chon`, `van_ban`, `so`, `bang`; `danh_dau` luôn do người nhận làm.
- **In PDF**: chỉ in trang câu hỏi (ẩn tab dữ liệu khách, thanh trả lời, nút), mở sẵn phần chi tiết, cuối trang có khối "Câu trả lời".
- Cần `pillow` và `pymupdf` (đã cài cùng bộ công cụ OHTA); có `node` thì tự kiểm cú pháp JavaScript khi chạy `--test`.

Việc gửi lên Teams vẫn theo [SKILL.md](SKILL.md): cho người dùng duyệt nguyên tin và file trước, đính `--file <tệp>.html`.
