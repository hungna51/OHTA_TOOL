# OhtaTeams đọc nhiều danh sách đơn / báo giá do người dùng tích chọn, không tự quét

Đơn nằm ở nhiều **kênh đơn**, mỗi kênh một danh sách đơn riêng và cột có thể khác nhau. Trước đây app và CLI `cli-anything-ohta-teams` chỉ đọc một tab (`tab_chon`, thêm `tab_chon_o2` cho báo giá ở giao diện), nên tra mã đơn ở kênh khác báo "Không tìm thấy". Nay lưu **một danh sách tab do người dùng tích chọn**: các danh sách đơn và danh sách báo giá. Mọi lệnh tra mã, tải tệp, đọc chuỗi trao đổi và thông báo đều chạy trên tất cả các tab đó. Lần đầu chạy bản mới, `tab_chon` và `tab_chon_o2` cũ được chuyển vào danh sách này.

Không tự quét mọi team/kênh/tab có URL `…/Lists/…` vì hai lý do. Thứ nhất, quét như vậy kéo cả những List không phải đơn. Thứ hai, mỗi lần mở phải gọi Graph qua mọi kênh. Người dùng biết kênh nào chứa đơn.

- Chuỗi trao đổi, link mở đơn, gửi check và chuyển tin từ kênh nhận đơn đều theo **kênh của danh sách chứa đơn**, không theo một kênh đang chọn.
- Mã có ở nhiều danh sách đơn thì lấy dòng sửa gần nhất và cảnh báo. Có `--kenh` để chỉ rõ. Mã có ở cả danh sách đơn và danh sách báo giá là dữ liệu lỗi: tool báo lỗi, không tự chọn.
- Báo giá vẫn là báo giá: có nhãn riêng và không đi vào quy trình làm đơn.
- Cột chính của từng danh sách dò riêng theo tên hiển thị ([ADR 0008](0008-tab-teams-graph-api.md)). Bảng "Tất cả kênh" chỉ hiện và cho sửa các cột chung.
