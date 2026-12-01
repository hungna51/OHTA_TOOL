# 06. Luật Comment Khi Viết Code: Bỏ 99% Comment

> Thuộc bộ luật chung cấp dự án: [../GEMINI.md](../GEMINI.md)

Khi viết hoặc sửa code (`.lsp`, `.cs`, `.xaml`, `.py`, `.ps1`...) trong `OHTA_TOOL/`, **mặc định KHÔNG viết comment**. Chỉ giữ khoảng 1% comment thật sự cần.

## 1. Không Viết

- Comment nhắc lại điều code đã nói (`; tang i them 1`, `// goi ham ve`).
- Comment đánh dấu khu vực, banner, đường kẻ trang trí.
- Comment ghi lịch sử sửa, "mục NNN", tên người sửa, ngày sửa (đã có git log và `_docs/`).
- Code cũ bị comment-out. Xóa hẳn, cần thì lấy lại từ git.
- Docstring dài cho hàm mà tên hàm và tham số đã đủ rõ.

## 2. Được Giữ (khoảng 1%)

Chỉ một dòng ngắn, và chỉ khi nó giải thích **vì sao** mà code không tự thể hiện được:
- Lách một lỗi / khác biệt của ZWCAD hay AutoCAD (vd `ZWCAD: ssget "_CP" thiếu điểm cuối`).
- Ràng buộc ngầm có thể làm người sau sửa sai (thứ tự gọi, khóa file, encoding).
- Dòng bản quyền / giấy phép bắt buộc của mã bên thứ ba (vd `(c) Lee Mac`).

## 3. Ngoại Lệ: File Code Được Sao

File / đoạn code sao chép từ nguồn ngoài (thư viện, mã mẫu, `(c) Lee Mac`...) **KHÔNG dọn comment, không sửa comment**. Giữ nguyên để còn đối chiếu với bản gốc. Luật bỏ comment chỉ áp cho code do mình tự viết.

## 4. Cách Làm

1. Đặt tên biến, hàm rõ nghĩa thay cho comment.
2. Tách đoạn dài thành hàm có tên rõ thay vì chèn comment ngăn đoạn.
3. Khi sửa file có sẵn nhiều comment: không dọn hàng loạt ngoài phạm vi việc đang làm; chỉ không thêm comment mới, và xóa comment của đoạn mình sửa nếu nó thừa.
4. Comment `.lsp` vẫn phải ASCII thuần ([04](04-encoding-va-checklist-an-toan.md)).
