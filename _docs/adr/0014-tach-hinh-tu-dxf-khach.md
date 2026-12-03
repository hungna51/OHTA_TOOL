# Tách hình từ DXF khách làm bản vẽ tấm, thay cho vẽ lại bằng mẫu

Đơn có DXF/DWG của khách hiện vẫn vẽ lại bằng mẫu từ số đọc được, rồi lấy DXF khách so lại. Chép đỉnh viền và dim tốn token, và dim hay bị đặt sai chỗ (đơn 131465-1). Chốt ngày 02/12/2026:

- **Phạm vi:** chỉ tấm phẳng tìm được hình kín trong DXF khách. Còn lại (bẻ, cuốn, không tìm được) đi đường cũ.
- **Trình tự:** đọc PDF và ghi vùng từng tấm → đóng tên lên phiếu bango (đã có người đóng thì dùng luôn) → định vị trên CAD theo layout hoặc khung bản vẽ, vùng, kích thước và lỗ → tách hình thành `ai\ho_so\<tấm>\<tấm>.py` → xuất bản vẽ tấm → gom file S → so từng tấm với ảnh cắt từ phiếu bango.
- **Không hỏi vị trí trước:** nhiều ứng viên thì chọn hình khớp dim nhất; chọn nhầm sẽ lộ ở bước so cuối.
- **Dim:** chép dim của khách, đổi sang `ISO-26`, thêm dim tổng; dim bị bỏ phải báo.
- **Khi DXF khác PDF:** PDF thắng, trừ khi có chỉ dẫn khác. Mọi chỗ sửa làm trong file `.py` của tấm và báo người dùng. Số DXF làm tròn ra đúng số trên PDF thì không coi là khác.
- **File `.py` của tấm đã tách là bản gốc:** không bao giờ tự dựng lại từ mẫu khi số liệu tấm đổi. Muốn tách lại thì chạy tách hình, bản cũ giữ ở `.bak.py`.
- **Đối chiếu:** kích thước bao, số lỗ và giá trị dim so với số đọc từ PDF, vì so dim chép từ DXF khách với chính DXF khách thì luôn đạt. Đơn khách đặt bằng CAD, không có PDF bản vẽ: in DXF ra PDF để đóng tên, không đối chiếu.
- **Nghiệm thu trước khi đưa vào skill:** thử trên bản sao đơn 131465-1, 131486-2, 131539; không sai hình hoặc dim so với bản đã duyệt, token khối đọc và vẽ (không tính cache) giảm ít nhất 30%, thời gian không tăng. Không đạt thì bỏ.

Khảo sát ngày 02/12/2026 (18 đơn DTK có `chi_tiet.json`): 24/77 tấm thuộc đơn có DXF/DWG; trong 19 bản vẽ tấm của 4 đơn có DXF, 13 tìm được hình kín cùng cỡ và số lỗ sau khi bỏ nét trùng, nét cụt (phép thử dùng sẵn kích thước đúng).

## Bản thử (02/12/2026)

`_apps\OhtaTeams\ve_dxf\tach_hinh.py` (chưa nối vào skill hay ứng dụng), chạy trên bản sao 3 đơn nghiệm thu:

- Tách được 15/17 tấm phẳng (131539-4, -5 không có hình riêng đúng cỡ); viền, lỗ, rãnh trùng bản đã duyệt 15/15, ケガキ trùng ở cả 4 tấm có dấu. Script chạy 6–18 giây mỗi đơn.
- Rãnh hay dấu khắc phân theo kiểu nét: vòng kín trong tấm cùng layer và màu với viền thì cắt; khác kiểu nét và bản vẽ có chữ マーキング / ケガキ / 罫書 thì sang `3-KEGAKI`; còn lại chỉ báo. Bản vẽ có chữ đó mà không vòng nào khác kiểu nét thì không cắt. Rủi ro còn lại: khách vẽ dấu khắc cùng kiểu nét với viền và không ghi chữ thì dấu bị cắt (có báo `DA CAT`).
- Chưa chép, chỉ báo hoặc phải xem ảnh so: dung sai nằm trong khối vẽ của dim (`12 +0.15 +0.05`), ghi chú lỗ bằng leader (`3-φ6`), ký hiệu ▽, dấu khắc dạng hở.
- Dim khác bản đã duyệt còn lại do bản duyệt đặt khác phía so với DXF khách (131465-1-3, 131486-2-2…5) hoặc tự thêm dim lỗ (131539).
- Chưa có: định vị theo layout / vùng (mới tìm theo cỡ, lỗ, số dim).

Đã nối vào luồng vẽ (chưa đo token và thời gian cả quy trình):

- Tấm có `bien_dang="tach_hinh"` thì `ve.py` tự tách khi chưa có `.py`; đã có thì chỉ chạy lại. `lamdon redraw` bản đóng gói hiện tại chạy được, không phải build lại ứng dụng.
- Ứng dụng vẫn in "dựng lại <tấm>.py" và chép đè `.bak.py` khi số liệu tấm đổi, dù `ve.py` giữ nguyên `.py`. Sửa câu báo này cần build lại ứng dụng.
- `lamdon redraw` không in cảnh báo của `ve.py`: cảnh báo tách hình ghi ở `<tấm>-tach.txt`; F-name trong `.py` lệch số liệu tấm (trừ `N=`) là lỗi vẽ.
- Ảnh so: `tach_hinh.py --so <thư mục đơn>`, cắt từ `-番号.pdf` (tìm trang theo hình trang). Phiếu bango chuyển sang đóng ngay trong khối đọc.

## Chốt thêm (02/12/2026, sau đo lần 1)

- Chữ dim và chú dẫn cao bằng chữ của khách; F-name giữ luật theo cỡ tấm.
- Chép chú dẫn có đường chỉ chạm vào tấm (khối, LEADER, hoặc chữ rời + nét chỉ); chú dẫn ケガキ phải chỉ vào dấu khắc. **Ký hiệu ▽ (mài) không chép**: cắt laser không cần.
- Dung sai: chép đúng chữ khách; ưu tiên lấy giá trị giữa nhưng luôn phải xác nhận. Công cụ chỉ báo, không tự đổi hình; sửa trong `.py`.
- Dim nghi vấn, ngưỡng 0.01 mm, mọi loại dim: chân dim (dóng theo hướng đo) phải ứng với đỉnh, mút cung, tâm / điểm cực của cung và lỗ; chỉ trùng đường tâm là nghi. Số khách hiện phải khớp số đo (làm tròn chỉ ghi chú). Nghi vấn thì tô vàng và nêu thành câu hỏi ngay ở khối đọc (`tach_hinh.py --thu`).

## Đo lần 1 (02/12/2026, đơn 131539, một lần chạy mỗi cách, sonnet medium)

| | Cách cũ: đọc + vẽ | Tách hình: đọc + vẽ |
|---|---|---|
| Token không tính cache | 244k + 274k = 518k | 177k + 210k = 387k (−25%) |
| Thời gian | 6.0 + 9.5 = 15.5 phút | 2.7 + 6.9 = 9.6 phút (−38%) |

Chưa đạt ngưỡng token 30%. Hai cách không làm cùng phạm vi (cách cũ có ghi Teams và CAP; lần mới không xuất CSV vì Công ty (cấp 1) trống), nên mức giảm thật có thể thấp hơn. Viền, lỗ, rãnh trùng bản đã duyệt 5/5 tấm. Khối vẽ còn phải sửa tay: chữ dim đè nhau ở cỡ mặc định (hạ `ti_le` 0.25), dung sai, ghi chú lỗ, ▽. Dim `5` lệch tâm cung R6 chỉ được phát hiện ở khối vẽ, cách cũ hỏi ngay ở khối đọc.

## Đo lần 2 (02/12/2026, đơn 131539, sau khi sửa cỡ chữ, chú dẫn, dung sai, dim nghi vấn)

Cách đếm đã sửa: tính cả phần nền của lượt đầu kể cả khi cache nóng (cách cũ đếm thiếu khoảng 40k mỗi lần). Số cũ theo cách mới: cách cũ 244k + 311k = **555k**, 15.5 phút; tách hình lần 1 (trước khi sửa) 177k + 249k = 426k (−23%), 9.6 phút.

| Tách hình, lần 2 | Token | Thời gian |
|---|---|---|
| Khối đọc (có đóng tem 番号) | 154k | 3.9 phút |
| Khối vẽ | 101k | 1.1 phút |
| **Tổng** | **255k (−54%)** | **5.0 phút (−68%)** |

Đạt ngưỡng 30%, nhưng mới hai lần chạy và một đơn; lần 1 và lần 2 chênh nhiều (−23% / −54%) nên chưa đủ kết luận. Hình, lỗ, rãnh trùng bản duyệt 5/5. Lần chạy đầu của khối đọc bỏ sót dim `5` dù công cụ đã báo; `--thu` nay in sẵn khối `CAU HOI` và skill bắt chép từng dòng. Chưa làm: tự dịch hình theo dung sai giữa (khối vẽ chỉ nhận xác nhận), xếp tem 番号 cho tấm dùng chung một hình.

## Considered Options

- **Giữ cách vẽ lại bằng mẫu, chỉ thêm kiểm vị trí dim** (đã làm trong `kiem_dim.py`): ít rủi ro, nhưng vẫn tốn công chép hình và dim.
- **Hỏi người dùng xác nhận vị trí tấm trước khi tách:** bắt lỗi sớm, nhưng thêm một lần chờ; so ảnh cuối đã bắt được.
- **Làm cả tấm bẻ, cuốn:** phải tính trải nên không chép thẳng được; chỉ 1/77 tấm trong khảo sát là tấm bẻ.
