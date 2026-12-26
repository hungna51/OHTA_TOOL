# Công cụ của kho

Ô thừa, ô thiếu, giá trị lạ thì kho từ chối và nói rõ ô nào, chưa ghi gì. Đọc câu báo rồi sửa yêu cầu. `ds` của `du-lieu` cho tên bảng và cột đang có.

## Đọc

| Công cụ | `hanh_dong` và ô |
|---|---|
| `du-lieu` | `ds` · `xem` `bang` [`tim`, `loc` {cột: giá trị}, `can_xac_nhan`, `gioi_han`, `tu`] · `tim` `tim` · `theo-ma` `ma` · `luat-cua` `ma` · `cong-doan` `ten` · `be` `vat_lieu`/`khuon`, [`do_day`, `goc`] · `lich-su` [`bang`, `id`, `ma`, `gioi_han`] · `noi` (cột nào chưa nối được) |
| `bang-chung` | `xem` `ma` · `cho` [`bang`, `tim`, `vi` (một lý do, ví dụ `Thiếu dữ liệu`), `gioi_han` ≤ 1000, `tu`] · `dem` (mỗi bảng thiếu bao nhiêu) · `nguoi` |
| `cong-ty` | `xem` `tim` (công ty, nhóm, quy chuẩn) |
| `tu-vung` | `xem` (vật liệu, từ lạ, lịch sử; câu trả lời dài) |
| `quan-he` | `ds` · `xem` `ma` (đơn nào làm theo đơn nào) |
| `mui-ten` | `di` `tu` [`loai`, `don`, `buoc`, `quan_he`, `gioi_han`] · `gom` `ten` · `loai` `ten` · `quan-he` · `hoi` |
| `kho-don` | `ds` [`tim`, `can_xem`, `gioi_han`, `tu`] · `xem` `id` · `tam-cua` `cac_id` · `tim-chat` `tim` · `lo-gan-be` [`khach`, `vat_lieu`, `khuon`] |
| `kiem-tra` | `nhanh`, `so`, `soan-hoi`, `gia`: xem `../ohta-lamdon/tra-kho.md` |
| `cho-duyet` | `xem` (đơn nghi ngờ khi nạp) |

`xem` cũng nhận hai bảng không có trong `ds`: `vat_lieu`, `quy_chuan`.

## Ghi

Mọi lệnh ghi cần `--thay-mat`, `--luot`, và ô `bang_chung` (trừ hoàn tác, bỏ, gộp). Ví dụ dưới đây dùng tên bịa.

| Việc | Công cụ và yêu cầu |
|---|---|
| Thêm dòng | `du-lieu` `{"hanh_dong":"them","bang":"thuat_ngu","dong":{"nhom":"Bẻ","ten":"…","nghia":"…","nguon":"…"},"bang_chung":{…}}` |
| Sửa vài ô | `du-lieu` `{"hanh_dong":"sua","bang":"thuat_ngu","id":12,"dong":{"nghia":"…"},"bang_chung":{…}}`, chỉ gửi ô đổi |
| Bỏ dòng, gộp hai dòng | `du-lieu` `bo` `bang` `id`; `gop` `bang` `id` `vao` (`id` mất, mã ID cũ dẫn về `vao`) |
| Hoàn tác ở `du-lieu` | `du-lieu` `{"hanh_dong":"hoan-tac","su":<số>}` |
| Hoàn tác ở `tu-vung`, `cong-ty`, `quan-he` | `tu-vung` `{"hanh_dong":"hoan-tac","ban":<số>}`, chỉ thay đổi mới nhất |
| Đề nghị bằng chứng, hoặc giá trị mới | `bang-chung` `{"hanh_dong":"them","ma":"T-TN-0001","gia_tri":{"nghia":"…"},"bang_chung":{…}}`; dòng giữ giá trị cũ tới khi người chọn. Số giá: `"gia_tri":{"gia_tri":56,"nguon":"…","ngay_chot":"2026-12-25"}` |
| Có người trả lời cho dòng "Thiếu dữ liệu" | `bang-chung` `{"hanh_dong":"them","ma":"D-KT-0001","gia_tri":{"kho":"5x10; 7x20"},"bang_chung":{"loai":"nguoi","nguoi":"…","ngay":"2026-12-25","tra_loi":"…"}}`; OHTA không giữ hoặc không đặt được thì `"kho":"Không có"`; giới hạn gia công thì `"gia_tri":{"gia_tri":2500}` |
| Vật liệu mới, sửa vật liệu | `tu-vung` `muc-moi` / `sua` `ten` `mac` `loai` `do_day` [số] `ho` `be_mat` `che_do_cat` |
| Từ lạ là cách viết khác | `tu-vung` `{"hanh_dong":"bi-danh","cach_viet":"…","la":"<vật liệu>","bang_chung":{…}}`, thêm `"chu_sai": true` nếu là gõ sai |
| Quy chuẩn của khách | `cong-ty` `{"hanh_dong":"them-quy-chuan","cong_ty":{"ten":"…"},"nhom":"uon","noi_dung":"…","can_cu":"…","bang_chung":{…}}` |
| Bản thảo luật hoặc quan hệ | `du-lieu` `them` vào `luat` / `dn_quan_he`, có `nguoi_soan`, `ngay_soan`, `"trang_thai":"Chờ duyệt"`. Luật cần thêm `mang` `phan_viec` `ap_cho` `khi` `thi` `muc` (Chặn, Hỏi, Báo) `ai_kiem` `kiem_theo`: xem một dòng cùng loại rồi viết theo; ô `ma` để trống, kho tự cấp |

`nhom` của quy chuẩn: `ten` tên gọi, `vl` vật liệu, `uon` bẻ, `lo` lỗ, `bv` bản vẽ, `gia` giá, `khac` khi không thuộc các nhóm trên. `can_cu` là câu nói quy chuẩn này từ đâu ra. `mang` của luật và quan hệ: `VL`, `GC`, `GIA`, `KH`, `DON`, `Cả kho`.

## Bằng chứng

Mọi ô là chữ, kể cả số dòng: `{"loai":"tep","tep":"a.xlsx","tab":"x","dong":"1","ngay":"2026-12-25"}`, `{"loai":"don","don":"900112","tin":"4","trich":"…"}`.

| `loai` | Ô bắt buộc |
|---|---|
| `don` | `don`, `trich`, và đúng một trong `tin` (số tin) hoặc `tep` |
| `tep` | `tep`, `tab`, `dong`, `ngay` |
| `web` | `dia_chi`, `ngay`, `trich`; chỉ cho nghĩa thuật ngữ |
| `tam-thu` | `ma_tam`; chỉ cho bảng `be_thu` |
| `nguoi` | `nguoi`, `ngay`, `tra_loi`; AI chỉ gửi được qua đề nghị (`bang-chung` `them`) |

Ngày viết `2026-12-25`.

## Dễ sai

- **Quy chuẩn ghi ở một chi nhánh mặc định áp cho cả nhóm công ty.** Chỉ chi nhánh đó thì thêm `"ca_nhom": false`. Đọc lại bằng `cong-ty` `xem`: quy chuẩn phải nằm ở `cong_ty[].quy_chuan`, không ở `nhom_ct[].quy_chuan`.
- **`denta` trừ ở mỗi chân**: một đường bẻ 90° trừ 2 × denta. Tấm L 100 × 60 (đo ngoài), denta 4,8: trải phẳng 160 − 9,6 = 150,4.
- **Tên, loại và độ dày của vật liệu lấy từ Google Sheet FNAME DATA**: sửa ở Sheet, kho tự theo mỗi ngày. Mác, họ, bề mặt, chế độ cắt thì sửa ở kho.
- **Khi người bấm Xác nhận một dòng chưa có đề nghị nào**, kho tự lấy một tin của đơn có chữ đó làm bằng chứng. Vì vậy gửi đề nghị cho từng dòng trước khi nhờ người bấm.
- **Sửa một dòng thì bằng chứng cũ của nó hết hiệu lực**: gửi kèm bằng chứng cho giá trị mới.
- **Người thêm luật thì AI theo ngay; kho tự chặn theo luật mới thì phải sửa mã** (van-hanh.md).
