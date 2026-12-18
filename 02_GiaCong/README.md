# 02_GiaCong — Tab Gia công (vẽ từ mẫu)

Tab **Gia công**: chọn một **mẫu biên dạng**, nhập thông số + F-name trong hộp thoại, bấm **Vẽ** → `ve.py` vẽ bản vẽ tấm → pick điểm để chèn vào bản vẽ đang mở. DLL riêng `GIACONGTOOL.dll`, chỉ máy Admin (`adminOnly`, beta).

- **Dùng chung `ve.py` của OhtaTeams tại chỗ**: `_apps/OhtaTeams/ve_dxf/ve.py`, thư viện mẫu `ve_dxf/thu_vien/<nhóm>/<mẫu>.py` (thêm mẫu ở đó là tab thấy ngay), bản chuẩn xưởng `_apps/OhtaTeams/data/quy_chuan/4_trien_khai/moi_truong/moi-truong-ve.dxf`.
- **Python**: tab chạy `ve.py --kiem` bằng `py -3` rồi `python`. Thiếu Python / ezdxf / môi trường vẽ → báo đỏ ở dòng trạng thái, không có nút cài.
- **Lệnh tắt `CN`**: gõ `CN` trên dòng lệnh CAD để mở nhanh cửa sổ **Tấm cuốn** (`TamCuonWindow`).
- **Lệnh tắt `VAT`**: gõ `VAT` trên dòng lệnh CAD (hoặc bấm mẫu **vat** trong tab **Gia công**) để mở cửa sổ **Tấm gia công vát (`TamVatWindow`)**: nhập thông số (`A`, `B`, góc vát `x`, cạnh vát, mặt trước/sau, F-name) kèm kiểm tra điều kiện máy vát VK-2000 và tính `k = t·tan(x)`, **hoặc** bấm **Chọn vùng bản vẽ** trên CAD để tự đọc kích thước + F-name rồi trình bày trực tiếp vào vùng đã chọn (`3-KEGAKI`, mặt cắt vát, dim `1-XY`, `2-F-NAME`, `KHUNG_IN`).
- **Hộp thoại**:
  - Nhóm **Tấm cuốn (`cuon`, đoạn thẳng hai đầu: tham số `l1` / `l2`)**: mở `TamCuonWindow` (chế độ `Cuộn toàn phần` / `Cuộn 1 phần`, xem `3D` xoay chuột bằng WPF `Viewport3D` + 3 hình chiếu `Z/Y/X`, chế độ `Hoàn thành`, tách riêng `Mặt đẹp (オモテ)` và `Triển khai theo R`, xuất 2D qua `ve.py` hoặc khối `Solid3d` qua `OHTAGC3D`).
  - Các mẫu khác: ô X, Y + thông số riêng của mẫu (điền sẵn theo `VI_DU`); ô danh sách (`be_x`, `doan_x`, `dinh`…) nhập `70, 230` hoặc JSON `[[0,0],[276,0]]`. F-name N / M / T / Q / Z (Z trống thì bỏ); T cũng là độ dày `t_day` khi vẽ. Ô **Chỉ hình** bỏ F-name + Khung_IN. Giá trị nhớ trong phiên CAD, đóng CAD thì mất.
- **Vẽ**: ghi `%TEMP%\ohta_giacong\<guid>\viec.json`, chạy `ve.py viec.json`. `loi` → báo trong hộp thoại, không chèn. Xong → lệnh nội bộ `OHTAGCCHEN` hỏi điểm góc dưới trái hình, chèn vào Model rồi xoá thư mục tạm. `thieu_dim` / `canh_bao` → vẫn chèn, báo vàng.
- **Chưa làm**: ô Góc (vát / bo), Khoét, ケガキ, dim khách; vẽ nhiều tấm một lần; đóng gói Python cho cả đội.

Lõi thuần (`Core/MauVe.cs`) có test `plugin/GiaCongTool.Tests` (build_ohta.ps1 tự chạy).
