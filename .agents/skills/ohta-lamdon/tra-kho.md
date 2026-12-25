# Tra kho tri thức khi làm đơn (chỉ đọc)

```powershell
python -I OHTA_TOOL\.claude\skills\ohta-lamdon\tra_kho.py <tên skill> <thư mục đơn> [ai\hoi_kho.json] [--kiem "<khách>" [--khuon <tấm>=V16 …]] [--don-cu "<khách>"]
```

- `ai\hoi_kho.json` (tính từ thư mục đơn): danh sách câu hỏi, mỗi câu `{"cong_cu": …, "hanh_dong": …, <ô>, "tam": "<tên tấm>"}` (`tam` chỉ để ghi hồ sơ). Chỉ gửi ô có trong bảng dưới; thừa ô thì kho từ chối. `do_day`, `cach` là số.
- `--kiem`: kiểm mọi tấm của `ai\chi_tiet.json` (vật liệu, độ dày, `cach_duong_be` nhỏ nhất). Tấm bẻ thì kèm `--khuon`, và mỗi lỗ phải có `cach_duong_be` thật (-1 là chưa đo, lệnh báo CHƯA KIỂM). **Bắt buộc chạy trên `chi_tiet.json` đã ghi xong.**
- `--don-cu`: đơn cũ cùng khách, vật liệu, độ dày cho từng tấm, kèm ngày xong.

| `cong_cu` | `hanh_dong` và ô | Đọc gì |
|---|---|---|
| `du-lieu` | `tim`: `tim` | `muc[].bang[].dong[]`: tên chuẩn, `ma_id` |
| `du-lieu` | `xem`: `bang` = `vat_lieu` / `thuat_ngu` / `truong_hop` / `loi_don`, `tim`; `bang` = `quy_chuan`, `loc` = `{"cong_ty": "<khách>"}` | `dong[]`; có `can_xac_nhan` thì nói rõ "kho chưa xác nhận", có `thieu_bang_chung` thì nói rõ "chưa có bằng chứng". Không ra thì thử từ ngắn hơn |
| `du-lieu` | `luat-cua`: `ma` = `ma_id` của dòng | luật áp cho dòng đó. Cần `ma_id` nên hỏi ở lượt hai; các dòng cùng bảng ra cùng luật, hỏi một dòng là đủ |
| `du-lieu` | `be`: `vat_lieu`, `do_day`, `khuon` | `denta`, `l_min`. `denta` trừ ở **mỗi chân**, một đường bẻ 90° trừ 2 × denta (L 100×60, denta 4.8 → trải 150.4) |
| `kho-don` | `ds`: `tim`; `xem`: `id`; `tam-cua`: `cac_id` | đơn cũ, `loi` của đơn, tấm |
| `kho-don` | `lo-gan-be`: `khach`, `vat_lieu`, `khuon` | `cach`, `l_min`, `rach_slit`, `don` |
| `kiem-tra` | `nhanh`: `khach`, `vat_lieu`, `do_day`, `khuon`, `cach` (mép lỗ tới đường bẻ), `don` | `ket_luan`, `vuong`, `chua_kiem`; `--kiem` tự gửi câu này |
| `kiem-tra` | `so`: `so` = `[{"gia_tri", "cot", "bang", "loc"}]` | `sai` thì nói `so_kho` |
| `kiem-tra` | `soan-hoi`: `khach`, `vat_lieu`, `do_day`, `don`, và `khuon` + `cach` (lỗ gần đường bẻ) hoặc `nhom` + `noi_dung` | `cau_hoi`, `tham_khao`, `nguoc` |

## Luật dùng chung

- **"chưa tra được kho"** (kho không trả lời trong 10 giây, máy không có khóa, kho từ chối…): làm như khi không có kho (denta theo `trav_90.csv`, từ lạ theo cách cũ của skill, không vì kho mất mà hỏi thêm), ghi nguyên dòng đó vào kết quả báo người dùng. Không dừng đơn, không coi là đã kiểm. Kho từ chối vì gửi sai ô thì sửa câu hỏi, hỏi lại một lần.
- `ket_luan`: Được, Báo thì làm tiếp (Báo thì nêu ra). Hỏi thì hỏi người. Chặn thì không làm theo cách đó, báo người dùng. "Chưa đủ số để kết luận" và mọi mục `chua_kiem` là **chưa kiểm**, không ghi là đạt (tấm phẳng không có khuôn thì `phần bẻ` chưa kiểm là đúng).
- Nguồn khác nhau thì theo thứ tự: 注意 của đơn, quy chuẩn riêng của khách, luật của kho, quy tắc chung trong skill. Nói rõ đã theo nguồn nào. Quy chuẩn riêng lấy ở kho và ở [cong-ty.md](cong-ty.md); hai nơi khác nhau thì hỏi.
- Tấm SUS dày đúng 14: xét "Bẻ đặc biệt" trước, rồi mới tới kết luận của kho về bẻ (kể cả khi kho nói "chưa có số" vì bảng chưa có dòng dày 14).
- Trước khi nói hoặc dùng một số có trong kho (denta, L nhỏ nhất…) thì hỏi `so` với đúng số định nói.
- Không tra giá, không ghi vào kho. Lệnh tự từ chối cả hai.
- Lệnh tự ghi `ai\tra_kho.json`: `lan_tra` (đã hỏi gì, luật nào áp, câu nào chưa tra được) và `ket_luan` (Hỏi, Chặn của `nhanh` và `soan-hoi`; kiểm lại đủ số thì câu chưa ai trả lời của tấm đó được thay). Có người trả lời thì điền vào đúng mục `ket_luan` đó: `nguoi_tra_loi`, `tra_loi`, và `dau_vet.thay_mat` = người duyệt. Không tự xóa mục nào.
