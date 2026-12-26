---
name: ohta-kho
description: >
  Quản lý kho tri thức OHTA (tab Kho tri thức và Kho dữ liệu trong AHW): giải thích kho, tra và sửa vật liệu, bẻ, khuôn, giá,
  thuật ngữ, trường hợp, lỗi, luật, công ty và quy chuẩn; xử lý mục Chờ xác nhận; sao lưu, khôi phục, cài bản kho mới.
  Dùng khi người dùng bảo "thêm / sửa … trong kho", "kho đang có gì", "còn gì chờ xác nhận", "kho bị lỗi", "sao lưu kho".
  Tra kho trong lúc làm đơn thì theo `ohta-lamdon/tra-kho.md`; đưa đơn đã check vào kho thì theo `ohta-check` bước 6.
---

> Đường dẫn `OHTA_TOOL\…` tính từ thư mục chứa `.claude\skills` gốc. Skill cài bằng liên kết thì lấy nó từ `(Get-Item ~\.claude\skills\ohta-lamdon).Target` (PowerShell), bỏ phần `\.claude\skills\ohta-lamdon`.

# Quản lý kho tri thức

Kho là một tệp DuckDB trên máy chủ công ty, chỉ một dịch vụ được mở tệp đó. AHW, skill và skill này đều hỏi dịch vụ qua plugin `ohta-kho`. Không có đường SQL.

## Bốn cấp, năm mảng

| Cấp | Trả lời | Nằm ở |
|---|---|---|
| 1. Tên gọi | Gọi nó là gì | vật liệu, công ty, thuật ngữ, công đoạn, bề mặt, phân loại giá |
| 2. Quan hệ | Cái gì nối với cái gì | `dn_loai`, `dn_quan_he`, `dn_property` |
| 3. Dữ kiện | Thực tế là gì | đơn, tấm, khuôn, bảng bẻ, giá, trường hợp, lỗi |
| 4. Luật | Được phép không | `luat`, quy chuẩn riêng của khách |

Mảng: VL vật liệu, GC gia công, GIA giá, KH khách, DON đơn. Mỗi dòng có một mã ID (`ma_id`, ví dụ `T-TN-0001`) dùng để nối các cấp, và một **bằng chứng**. Dòng thiếu bằng chứng vẫn dùng được, chỉ mang dấu.

## Gọi kho

```powershell
python -I OHTA_TOOL\.claude\skills\ohta-kho\kho.py trang-thai
python -I OHTA_TOOL\.claude\skills\ohta-kho\kho.py <công cụ> <yêu cầu.json>
python -I OHTA_TOOL\.claude\skills\ohta-kho\kho.py <công cụ> <yêu cầu.json> --thay-mat "<người>" --luot "<việc đang làm>"
```

`OHTA_TOOL` là thư mục ghi ở dòng "Cài tự động từ OHTA_TOOL" đầu skill; đứng ở thư mục khác thì viết đường dẫn đầy đủ. Ghi yêu cầu ra tệp UTF-8 trong thư mục tạm rồi truyền đường dẫn, vì chữ Nhật và tiếng Việt gõ thẳng trên dòng lệnh dễ hỏng. Mỗi yêu cầu có ô `hanh_dong`. Công cụ, ô và ví dụ đã chạy được: [lenh.md](lenh.md), đọc trước khi ghi.

Bắt đầu mọi việc bằng `trang-thai`, rồi `du-lieu` với `{"hanh_dong": "ds"}` để biết kho đang có bảng và cột nào (câu trả lời dài khoảng 24 KB, ghi ra tệp rồi lọc).

## Tra

- Chưa biết nằm ở đâu: `du-lieu` `tim`. Đi theo liên kết: `mui-ten` `di`. Từ đơn: `kho-don` `ds` rồi `xem`.
- `xem` trả tối đa `gioi_han` dòng. So `tong` với số dòng nhận được, còn thiếu thì gọi tiếp với `tu`.
- Còn bao nhiêu dòng thiếu bằng chứng: `bang-chung` `dem`, cộng `thieu`; thiếu hẳn số liệu thì cộng `thieu_du_lieu`. `so_cho_duyet` ở `trang-thai` là đơn nghi ngờ, chuyện khác.
- Dòng mang lý do "Thiếu dữ liệu" (khổ tấm chưa ai trả lời, giới hạn gia công chưa có số): nói là chưa có số, không đoán. "Không có" thì khác: đã hỏi và biết là không có.
- Trả lời kèm mã ID và bằng chứng. Kho không có thì nói không có.
- `luat_ai` và `cua` đi kèm kết quả là luật phải theo cho chính câu trả lời đó.

## Sửa

1. **Đọc dòng đang có**: `du-lieu` `xem` và `bang-chung` `xem` (chỉ lệnh này cho thấy đề nghị đang treo). Thêm dòng mới thì `tim` theo tên, nghĩa và chữ Nhật trước; có dòng gần giống thì hỏi thêm mới hay ghi vào `goi_khac` của dòng cũ. Xong khi có `id`, `ma_id`, giá trị cũ, đề nghị đang treo.
2. **Tìm bằng chứng**: tin hoặc tệp của đơn, tệp gốc của công ty, trang web (chỉ cho nghĩa thuật ngữ), tấm bẻ thử (chỉ cho `be_thu`). Trích nguyên văn, kho đối chiếu với tin thật của đơn. Đoạn trích phải chứng minh đúng giá trị mới.
   **Lời đồng ý trong chat là quyền ghi, chưa phải bằng chứng.** Chỉ có lời người dùng thì gửi đề nghị (`loai` `nguoi`) và nói rõ kho chưa đổi, chờ họ bấm.
3. **Cho người dùng xem trong chat**: mã ID, giá trị cũ, giá trị mới, bằng chứng, số dòng bị ảnh hưởng. Chờ họ đồng ý đúng danh sách đó. Người dùng đã nêu rõ dòng và giá trị trong yêu cầu thì coi như đã đồng ý.
4. **Ghi** với `--thay-mat` là tên người vừa đồng ý, viết đúng như trong `bang-chung` `nguoi`. Giữ lại `su` hoặc `ban` trong câu trả lời: đó là số để hoàn tác. Đề nghị không có số này và AI không rút lại được, nên soát kỹ trước khi gửi.
5. **Đọc lại** từng dòng vừa ghi (`them` không trả mã ID: tìm lại bằng `xem` với `tim`). Xong khi giá trị và bằng chứng trong kho đúng như danh sách đã duyệt. Sai thì hoàn tác ngay và nói với người dùng.

Từ 20 dòng trở lên: thử một dòng trọn cả năm bước, rồi mới chạy phần còn lại.

## Phần chỉ người làm được

Kho từ chối AI ở: xác nhận bằng chứng, chọn giữa hai giá trị, sửa số giá, chốt định nghĩa hoặc luật, sửa danh sách người xác nhận. AI làm phần chuẩn bị: gửi đề nghị (`bang-chung` `them`, có `gia_tri` nếu đổi số), gửi danh sách vào chat cho người dùng xem, rồi chỉ chỗ bấm:

**AHW, Kho tri thức, tab Từ ngữ, mục Chờ xác nhận, nhánh Thiếu bằng chứng, dữ liệu.** Lọc được theo lý do. Mọi đề nghị đều nằm ở đây, kể cả số giá; dòng có đề nghị đổi giá trị mang nhãn "Hai bằng chứng khác nhau" và người phải chọn giá trị mới. Dòng "Thiếu dữ liệu" có ô giá trị, người trả lời, ngày, nút Duyệt và nút Không có. Từ lạ của đơn nằm ngay ở mục Chờ xác nhận.

Kho phân biệt người với AI bằng lời tự khai của nơi gọi. Vì vậy luôn gọi qua `kho.py`, nơi khai đúng là AI; lệnh `tab kho-tri-thuc` là đường của màn hình, để cho người bấm. Bị từ chối thì báo người dùng nguyên câu từ chối.

## Giữ kín

- Khóa, địa chỉ máy chủ và `settings.json` của plugin: chỉ chương trình đọc.
- Tên công ty, giá, mã đơn, quy chuẩn thật: chỉ ở kho và trong chat. Trong mã nguồn, test, PR, artifact thì dùng tên bịa.
- Hỏi giá theo công ty thì nêu một công ty mỗi lần.

## Máy chủ, sao lưu, đơn

Kho không trả lời, cần sao lưu, khôi phục, cài bản mới, cấp khóa cho máy, nạp lại đơn, hoặc sửa mã kho: [van-hanh.md](van-hanh.md).
