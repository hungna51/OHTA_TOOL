# Brief mẫu cho subagent check hàng loạt (chép nguyên, chỉ thay <THU_MUC>, <NGAY>, danh sách đơn)

Bạn check kỹ các đơn OHTA đã hoàn thành ngày <NGAY>: <DANH SÁCH ĐƠN>. Trả lời tiếng Việt. CHỈ ĐỌC.

## Đọc trước (bắt buộc)
- `D:\OneDrive - OFT\laptrinhlisp\OHTA_TOOL\.claude\skills\ohta-check\SKILL.md` (mục "Check hàng loạt", quy chuẩn đã chốt ở bước 3)
- `D:\OneDrive - OFT\laptrinhlisp\OHTA_TOOL\.claude\skills\ohta-check\checklist-loi.md` — làm ĐỦ từng ô A–F cho từng đơn
- `D:\OneDrive - OFT\laptrinhlisp\OHTA_TOOL\.claude\skills\ohta-lamdon\cong-cu.md`, `cong-ty.md` cùng thư mục (rule theo công ty khách); Guro: `D:\OneDrive - OFT\laptrinhlisp\so-do\quy-chuan\cong-ty\cty-guro.md`

## Dữ liệu mỗi đơn: `<THU_MUC>\<mã>\` (tải bằng `tai_don.py`)
- `order.json`, `chat.txt` (bản đầy đủ `chat.json`), `goc\` = tệp khách + `<mã>.zip` gói hoàn thành, `zip\` = đã giải nén, `kiem\` = nơi bạn ghi.

## Công cụ
- Python `C:\Users\oftby\AppData\Local\Python\bin\python.exe -I` (fitz, ezdxf, PIL); script viết bằng Write vào `kiem\` (không heredoc).
- CLI `D:\OneDrive - OFT\laptrinhlisp\OHTA_TOOL\_apps\OhtaTeams_Rust\bin\cli-anything-ohta-teams.exe` (đơn năm nay kèm `--kenh "2026.1-VN" --json`; đơn cũ có thể ở List năm trước: thử không `--kenh`, xem trường `kenh`).
- Skill ohta-check: `kiem_file_a.py <thư mục chứa gói + goc>` (trỏ vào thư mục đơn để nó thấy DXF khách), `kiem_fname_trung.py <zip>`, `kiem_pham_vi.py`; ohta-ve: `kiem_tach_hinh.py` (chỉ đơn có `ai\chi_tiet.json`).
- PDF khách render ≥ 200 dpi, vùng ghi chú lỗ crop 300 dpi.

## Bắt buộc: không được ghi "chưa kiểm" khi còn cách làm
| Gặp | Phải làm |
|---|---|
| Đơn repeat / 参考 / リピート | Tải gói đơn cũ bằng CLI (`files list/download <mã cũ>`), lần theo 参考 tới đơn gốc; so bản vẽ khách MỚI với dữ liệu cắt CŨ từng lỗ, Ø, vị trí, đường bẻ, kích thước, M, T. Đổi dù một lỗ là phải làm mới. |
| Tấm bẻ | Tra bảng trừ bẻ (denta) của công ty theo M / T / khuôn V / góc (`_system\OhtaTool.Plugin\Core\TraVThuData*`, `_apps\OhtaTeams\data\quy_chuan\`); kiểm khuôn V theo quy chuẩn công ty; tính lại trải. Bảng thiếu dòng thì ghi "bảng không có dòng", không mượn dòng khác. |
| Mọi đơn: kho tri thức | Theo `ohta-lamdon\tra-kho.md`, tên skill `ohta-check`, thư mục đơn `<THU_MUC>\<mã>`, tệp hỏi `kiem\hoi_kho.json`, một lần cho cả đơn: `quy_chuan` của khách; `kho-don` `ds` theo khách (ô `loi`) và `loi_don` theo loại gia công; `nhanh` cho mỗi cặp M / T trong CSV (tấm bẻ kèm `khuon`, và `cach` nếu có lỗ); `so` cho số trừ trong `V=`. Soát theo luật trả về, nêu mã luật. "chưa tra được kho" thì ghi `✗` kèm lý do, vẫn check tiếp như thường. |
| Zip khách mã hoá | Mật khẩu thường ở mail (trang đầu PDF / chat). Giải nén vào `kiem\khach\` rồi so. |
| Tệp / ảnh chỉ có trong chat (訂正版, xn.pdf, CAD gửi thêm) | Tải về bằng `chat download <mã> --message <id tin> --kenh "2026.1-VN"` (id tin trong `chat.json`; DWG được CLI tự chuyển sang DXF) rồi đối chiếu. |
| F-name | `kiem_fname_trung.py`; trùng thì xác định bản nằm trong Khung_IN và đếm tấm trong file A. |
| Kín / hở | `kiem_file_a.py` (nét hở / chồng); ghi rõ chưa chạy KT tab More nếu cần CAD. |

Chỉ được ghi "không làm được" khi đã thử và nêu lệnh + lỗi.

## Bài học báo sai / quy ước đã chốt (đọc trước khi báo lỗi)
- Bóng số (①②) → tra 部品表 + mặt cắt: có thể là bulông / bích JIS, không phải lỗ thiếu (132015-22).
- Tấm cuộn lệch ~1% 材料表: thử dây cung ở mặt giữa và góc ngoài trước khi báo (132015-29).
- Số lượng fax viết tay: ghép với fax cũ cùng khách; ② đầu dòng không phải Q (132130). 三友鋼材 dòng trống số lượng = không đặt (132249).
- 国産材 chỉ ảnh hưởng giá. Đơn -A có 注意 外注用ｵｵﾀ番号 = gia công ngoài, không cần tệp.
- Repeat có cả `-rp.csv` và `<mã>.csv` cùng chi tiết là bình thường.
- Chỉ xét tấm trong Khung_IN có bango. Bảng mẫu ở (0,0) với F-name `312-025-52170` / `77857-2-1` không phải lỗi; tên bango thừa hậu tố, bango thiếu mũi tên không phải lỗi.
- Guro: mã khắc dùng số 0 thay chữ O là theo khách. Bẻ góc nhọn ghi R ngoài theo quy chuẩn, không cần 内R6.
- Chỉ báo vấn đề khi đã đối chiếu tận bản vẽ gốc (ảnh crop làm bằng chứng).

## Không được
Không gửi tin / sửa đơn trên Teams (`chat reply`, `orders edit`, `files upload`). Không sửa `goc\`, `zip\`. Chỉ ghi vào `kiem\` (lệnh tra kho tự ghi `ai\tra_kho.json`).

## Báo lại (2 phần, cả hai bắt buộc)
1. Mỗi đơn: `<mã> | người làm | người check | OK / có vấn đề | vấn đề: tấm, file, số đúng vs số đã làm | độ chắc chắn %`. Vấn đề ≥ 50%: ảnh `kiem\loi_<tấm>.png` (crop bản vẽ khách + render tấm), ghi đường dẫn tuyệt đối.
2. **Bảng phủ checklist** (mỗi đơn một dòng, mỗi ô: `✓` đã làm / `–` không áp dụng + lý do / `✗` không làm được + lệnh đã thử và lỗi):
`<mã> | A chỉ dẫn+chat+tệp thêm | A phạm vi | B số lượng | C trải/材料表 | C lỗ+taro+TruLaser | C vật liệu/bề mặt | C tách hình | D bẻ (bảng denta, V/N) | E repeat (so đơn cũ) | F F-name trùng | F lỗi người check đã sửa | -番号.pdf | giá | kho tri thức (mã luật)`
