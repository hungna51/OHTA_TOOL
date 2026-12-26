# Ghi lên Teams bằng AHW (tài khoản AI OFT)

Người dùng chốt 22/12/2026: tin, tệp đính, cột đơn gửi lên Teams phải đứng tên **AI OFT**. `cli-anything-ohta-teams.exe` chỉ có phiên của Nguyễn A Hùng, nên **không** dùng nó để gửi (`chat reply`, `lamdon send-check` / `send-done` không `--dry-run`, `files upload`). Đọc (`orders get`, `chat read` / `sync`, `files download`) và `--dry-run` vẫn dùng CLI.

```powershell
python -I OHTA_TOOL\.claude\skills\ohta-lamdon\ahw_teams.py <doc-don|sua-don|dinh-tep|gui-tin> <tham-so.json> [--thu]
```

`tham-so.json` (UTF-8, đặt trong `ai\`):

| Công cụ | Tham số |
|---|---|
| `gui-tin` | `don`, `noi_dung`, `tag` (tên đầy đủ), `tep` |
| `dinh-tep` | `don`, `tep` |
| `sua-don` | `don`, `sua` = {`trang_thai`, `han` (yyyy-MM-dd), `nguoi_lam`, `nguoi_check`, `do_kho`} |

- `don` là **id dòng** trên Lists (`orders get <mã> --json` → `data.summary.id`), không phải mã đơn.
- `tai_khoan` mặc định `AI`, `nguon` mặc định nguồn đầu tiên của AHW (注文書2026.1-VN). Đơn ở danh sách khác → báo người dùng.
- `--thu` in tham số, không gửi.
- Ảnh đi theo `tep` (đính tệp), không chèn được vào giữa tin.
- `gui-tin` kèm `.zip` của thư mục đơn tự chạy `kiem_goi_check.py`, không đạt thì chặn.

## Duyệt trước khi gửi

- **Trong Trợ lý của AHW** (có công cụ `mcp__ahw__…`): viết nguyên tin, người tag, tên tệp và cột sẽ đổi vào chat, rồi gọi lệnh gửi luôn. Thẻ hỏi của AHW là lần duyệt duy nhất, không dừng hỏi thêm bằng lời. Không hiện thẻ nghĩa là dòng `gui-khong-hoi` của skill đang dùng cho phép việc đó.
- **Ngoài AHW**: cho người dùng xem đủ như trên, họ đồng ý rồi mới chạy thật.
- Người dùng từ chối thẻ thì dừng, hỏi cần sửa gì.

## Gửi check

1. `lamdon send-check <mã> --ai "<model>(<mức>)" --tag "<tên>" --dry-run` → tạo `<mã>.zip`, in tin và các cột sẽ đổi. Duyệt như mục trên.
2. `gui-tin`: `noi_dung` = tin ở bước 1 (bỏ dòng `@…` đầu), `tag`, `tep` = `<mã>.zip`.
3. `sua-don`: `trang_thai`, `nguoi_check`. Cột khác mà bước 1 nêu → `orders edit <mã> --set "<cột>=<giá trị>"`.

## Gửi hoàn thành

1. `lamdon send-done <mã> --dry-run` → tin, người tag, cột sẽ đổi. Duyệt như mục trên. Phải CAP xong (không trông vào tự CAP).
2. `ai pack <mã>` → đóng `<mã>.zip`.
3. `dinh-tep` `<mã>.zip`, rồi `gui-tin` (không `tep`) với `noi_dung` + `tag` ở bước 1.
4. `sua-don`: `trang_thai` = `Đã hoàn thành`. `Dữ liệu hoàn thành`, `SỐ LƯỢNG BẢN VẼ` → `orders edit`.
