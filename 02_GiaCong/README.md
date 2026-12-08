# 02_GiaCong — Tab Gia công (vẽ từ mẫu)

Tab **Gia công**: chọn một **mẫu biên dạng**, nhập thông số + F-name trong hộp thoại, bấm **Vẽ** → `ve.py` vẽ bản vẽ tấm → pick điểm để chèn vào bản vẽ đang mở. DLL riêng `GIACONGTOOL.dll`, chỉ máy Admin (`adminOnly`, beta).

- **Dùng chung `ve.py` của OhtaTeams tại chỗ**: `_apps/OhtaTeams/ve_dxf/ve.py`, thư viện mẫu `ve_dxf/thu_vien/<nhóm>/<mẫu>.py` (thêm mẫu ở đó là tab thấy ngay), bản chuẩn xưởng `_apps/OhtaTeams/data/quy_chuan/4_trien_khai/moi_truong/moi-truong-ve.dxf`.
- **Python**: tab chạy `ve.py --kiem` bằng `py -3` rồi `python`. Thiếu Python / ezdxf / môi trường vẽ → báo đỏ ở dòng trạng thái, không có nút cài.
- **Hộp thoại**: ô X, Y + thông số riêng của mẫu (điền sẵn theo `VI_DU`); ô danh sách (`be_x`, `doan_x`, `dinh`…) nhập `70, 230` hoặc JSON `[[0,0],[276,0]]`. F-name N / M / T / Q / Z (Z trống thì bỏ); T cũng là độ dày `t_day` khi vẽ. Ô **Chỉ hình** bỏ F-name + Khung_IN. Giá trị nhớ trong phiên CAD, đóng CAD thì mất.
- **Vẽ**: ghi `%TEMP%\ohta_giacong\<guid>\viec.json`, chạy `ve.py viec.json`. `loi` → báo trong hộp thoại, không chèn. Xong → lệnh nội bộ `OHTAGCCHEN` hỏi điểm góc dưới trái hình, chèn vào Model rồi xoá thư mục tạm. `thieu_dim` / `canh_bao` → vẫn chèn, báo vàng.
- **Chưa làm**: ô Góc (vát / bo), Khoét, ケガキ, dim khách; vẽ nhiều tấm một lần; đóng gói Python cho cả đội.

Lõi thuần (`Core/MauVe.cs`) có test `plugin/GiaCongTool.Tests` (build_ohta.ps1 tự chạy).
