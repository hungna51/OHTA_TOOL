# Vận hành kho

## Cái gì ở đâu

| Thứ | Chỗ |
|---|---|
| Kho đang chạy | Máy chủ, vào bằng `ssh may-chu`: chương trình `D:\OhtaKho\ohta-plugin.exe`, dữ liệu `D:\OhtaKho\du-lieu\kho.duckdb`, bật bằng tác vụ Windows "AHW Kho don" |
| Tệp, chat của đơn hoàn thành | Máy chủ, `D:\KhoDon`; bản trên OneDrive của máy PO: `kho_don` trong `cai-dat.json` |
| Máy PO: đưa đơn vào, sao lưu | `D:\OhtaKho\kho-don` (`cong-cu`, `cai-dat.json`, `ban-ke`, `da-check.json`) |
| Bản sao ngoài máy chủ | Máy PO, thư mục `sao_luu.noi` trong `cai-dat.json` |
| Plugin trên mỗi máy | `%USERPROFILE%\AHWorkflow\plugins\ohta-kho` |
| Mã nguồn kho | GitHub `hungna51/ahw-ohta-ontology`; màn hình: `hungna51/ahworkflow` |

`D:\OhtaKho\du-lieu` trên máy PO là kho cũ trước khi chuyển, không dùng nữa, giữ tới khi PO bảo xóa. Việc trên máy chủ chỉ làm được ở máy vào được `ssh may-chu`. Lệnh và cài đặt đầy đủ: `README.md` của repo kho, mục "Chạy trên máy chủ" và "Vận hành".

`D:\OhtaKho` có ở cả hai máy với nội dung khác nhau: dưới đây `kho-don\…` là máy PO, còn lại là máy chủ.

## Kho không trả lời

1. `kho.py trang-thai`. "chưa cài plugin" hoặc "chưa có khóa": máy này chưa cài, không phải kho hỏng. Báo người dùng.
2. Kiểm mạng của chính máy này trước. Mất mạng nhìn giống hệt máy chủ hỏng.
3. `ssh may-chu`: xem tác vụ "AHW Kho don" có Running không, đọc cuối `D:\OhtaKho\serve.log` và `du-lieu\nhat-ky.log`. Tác vụ dừng thì bật lại bằng `Start-ScheduledTask`, chờ 30 giây, làm lại bước 1, rồi báo người dùng kho đã dừng từ lúc nào và vì sao.
4. Máy chủ hỏng hẳn: báo người dùng và đề nghị chạy tạm trên máy PO. Họ đồng ý mới gọi `khoi_phuc.py chay`.

```powershell
uv run --no-project --with ezdxf --with duckdb python D:\OhtaKho\kho-don\cong-cu\khoi_phuc.py thu D:\OhtaKho\kho-don\cai-dat.json
```

`thu` dựng thử từ bản sao rồi xóa. `chay` chạy tạm. `ve` trả kho về máy chủ đã sửa. Hai lệnh sau thay kho đang dùng, chỉ gọi khi PO bảo.

## Sao lưu

Check hằng ngày tự sao lưu ở cuối. Bản cuối và kết quả: `D:\OhtaKho\kho-don\sao-luu.json`. Giữ 30 bản ngày và 12 bản tháng; tệp của đơn không nằm trong bản sao.

Trước khi sửa hàng loạt hoặc cài bản mới thì lấy một bản riêng ngay trên máy chủ: chạy `D:\OhtaKho\sao-luu.cmd`, đọc `sao-luu.log` thấy `{"tep": …}`, rồi chép đúng tệp đó sang `D:\OhtaKho\sao-luu-tay\<lý do>-<ngày giờ>`. Kho tự xóa bớt bản ở `du-lieu\sao-luu`, không đụng `sao-luu-tay`.

## Đơn vào kho

Đường duy nhất là `ohta-check` bước 6. Đơn không đổi tệp thì lượt sau bỏ qua. `D:\OhtaKho\kho-don\dang-chay` là khóa: đang có lượt khác chạy thì chờ. Sau khi nạp lại nhiều đơn thì đo lại lỗ gần đường bẻ, chạy trên máy chủ với hai dòng `set` của `sao-luu.cmd`:

```
D:\OhtaKho\ohta-plugin.exe do-lo D:\KhoDon
```

## Sửa mã kho và cài bản mới

Kho đang dùng thật, nên theo đúng thứ tự:

1. Đọc `AGENTS.md` của repo. Sửa trong worktree riêng, chạy test, mở PR. Gộp và cài chỉ khi PO bảo.
2. Build trên `ssh ai-oft`, trong worktree tạm: `cargo build --release --locked -p ohta-plugin --bin ohta-plugin`. Thiếu `--bin` thì có thể chỉ build thư viện và để lại tệp chạy cũ: so giờ tạo và mã băm của `.exe`.
3. **Chạy thử trên bản sao** (mục dưới): bản mới mở được kho, ô `tong` của từng bảng trong `bang-chung` `dem` không giảm.
4. Chắc không ai đang nạp đơn (máy PO không có `kho-don\dang-chay`). Sao lưu ra `sao-luu-tay`, chép cả `ohta-plugin.exe` cũ vào đó.
5. Trên máy chủ: `Stop-ScheduledTask`, chờ hết tiến trình `ohta-plugin.exe` của `D:\OhtaKho`, thay tệp, đối chiếu mã băm, `Start-ScheduledTask`. Bản mới tự nâng giản đồ và để kho cũ ở `kho.ban-<số>.duckdb`.
6. `trang-thai` trả lời, `dem` khớp bước 3. Không khớp thì dừng tác vụ, trả cả tệp chạy và tệp kho cũ về, bật lại.
7. Thay cùng lúc `ohta-plugin.exe` và `plugin.toml` trong plugin của từng máy (giữ `settings.json`), và `cong-cu` trên máy PO nếu `tools/kho-don` đổi. Bản kho và bản AHW phải đi cùng nhau: màn hình cũ không hợp với kho mới.

## Thử trên bản sao

Đặt trong một thư mục tạm: `kho\kho.duckdb` (chép từ bản sao lưu) và `plugin\ohta-plugin.exe`. Đặt `AHW_SETTING_THU_MUC_KHO` là thư mục `kho`, `AHW_SETTING_DIA_CHI_NGHE` là `127.0.0.1:18461`, rồi:

1. Chạy nền `ohta-plugin.exe serve`.
2. `ohta-plugin.exe khoa tao thu` in JSON có ô `khoa`. Để chương trình ghi thẳng vào `plugin\settings.json`: `may_chu` = `https://127.0.0.1:18461`, `khoa_truy_cap`, `chung_chi` = `kho\may-chu.crt`.
3. Đặt `OHTA_KHO_PLUGIN` là thư mục `plugin`: từ đó `kho.py` hỏi kho thử. `trang-thai` phải ra số đơn của bản sao.

Xong thì dừng đúng tiến trình `serve` vừa bật, bỏ `OHTA_KHO_PLUGIN`, xóa thư mục tạm.

## Máy mới

Người quản trị chạy trên máy chủ `ohta-plugin.exe khoa tao <tên máy>`; khóa hiện một lần. Người dùng tự điền địa chỉ, khóa và tệp chứng chỉ vào phần cài đặt plugin trong AHW. Máy mất hoặc nghỉ dùng thì `khoa thu-hoi <tên máy>`.
