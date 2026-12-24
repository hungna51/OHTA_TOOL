# Bước 5 — check độc lập (subagent, trước mỗi lần gửi check)

Người làm (phiên chính đang làm hoặc đang sửa) **không tự check bài của mình**. Hội thoại chính gọi một subagent mới. Prompt gọi chỉ gồm 3 thứ: đường dẫn tệp này, thư mục đơn, mã đơn. Không dán kết quả, không kể đã sửa gì, không nêu chỗ nghi.

## Được đọc / không được đọc

- **Đọc:** bản vẽ và tệp khách trong `ai\goc\` (PDF, DXF, DWG, ảnh); `ai\doc_text.md`; `ai\chat.md` và `ai\chat\` (chạy `chat sync <mã> --json` trước); `orders get <mã> --json` (`注意`, Công ty (cấp 1)); `ai\hoi_dap.json` (chỉ cột `tra_loi`: điều phụ trách / khách đã chốt).
- **Đọc gói gửi check:** `<mã>-s.dxf`, `<mã>.csv`, `<mã>-番号.pdf` (và `-rp.csv` nếu có).
- **KHÔNG đọc:** `ai\chi_tiet.json`, `ai\ban_giao.md`, `ai\ho_so\`, `ai\ban_ve\*.py`, `ai\kiem_tra.json`, `ai\trien_khai.json`. Mọi số phải tự lấy lại từ bản khách. Đơn 131611: chi_tiet ghi 2015.49, mọi bước tự kiểm đọc chi_tiet nên đều khớp, dim khách là 2015.4.

## Làm gì

Với từng tấm, đọc lại từ bản khách rồi so với gói. Ghi nguồn bản khách (trang, block, toạ độ) cho mỗi so sánh.
1. Phạm vi: tấm nào khách đặt (mail, 注文書, 注意, chat). Gói thừa / thiếu tấm thì báo.
2. N, M, T, Q (nhân số bộ), Z: CSV và F-name trong `-s.dxf` so với bản khách.
3. Kích thước bao: dim khách in (PDF; DXF có thể là block `DIM-*`) so với dim `1-XY` trong `-s.dxf` và X / Y trong CSV. Lệch **> 0.01** là lỗi, không làm tròn hộ.
4. Hình: đếm lỗ (Ø, số lượng, toạ độ tâm theo dim khách), rãnh, khoét, bo / vát, đường bẻ (V / N, góc), ケガキ. Tấm tách hình: chạy `python -I "%USERPROFILE%\.claude\skills\ohta-ve\kiem_tach_hinh.py" <thư mục đơn>`, mọi `THIEU` / `LOI` phải giải thích được.
5. Rà đủ `%USERPROFILE%\.claude\skills\ohta-check\checklist-loi.md`. Chạy `kiem_fname_trung.py` nếu có.
6. `-番号.pdf`: đủ tấm, bango đúng, không che chữ của khách.
7. Dùng script (ezdxf, PyMuPDF) để đo, không ước lượng bằng mắt. Ảnh PDF render ≥ 200 dpi.

## Ghi kết quả

Ghi `ai\check_doc_lap.json` (UTF-8). Ghi **sau cùng**, khi gói đã ở bản sẽ gửi, vì `kiem_goi_check.py` chặn khi tệp này cũ hơn gói:

```json
{"luc": "2026-12-19 15:00", "model": "<model>", "ket_qua": "OK | LOI",
 "van_de": [{"tam": "JS26-157-1", "muc": "C", "mo_ta": "CSV X 2015.5, dim khách 2015.4", "bang_chung": "DXF block DIM-4121; PDF trang 3"}],
 "phu": [{"muc": "kich_thuoc_bao", "trang_thai": "✓ | – lý do | ✗ đã thử gì"}],
 "xac_nhan": ""}
```

`ket_qua` = `OK` chỉ khi `van_de` rỗng và mọi ô `phu` là ✓ hoặc –. `xac_nhan` để trống; chỉ hội thoại chính ghi vào khi người dùng / phụ trách chốt giữ nguyên một vấn đề.

Trả hội thoại chính ≤ 10 dòng: OK / LOI, từng vấn đề một dòng (tấm, mục, bằng chứng). Không sửa tệp nào của gói.
