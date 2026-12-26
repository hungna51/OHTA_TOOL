# OHTA TOOL

Bộ công cụ CAD (ZWCAD / AutoCAD) chuẩn bị bản vẽ gia công kim loại tấm: từ bản vẽ thiết kế đến dữ liệu cắt laser, khắc mã và in.

## Bản vẽ đầu vào

**Tấm**:
Một phôi kim loại được cắt ra thật, với một bango, một F-name và số lượng Q bản.
_Avoid_: chi tiết, phôi, plate

**Hình**:
Đường biên dạng vẽ trên CAD; thường ứng với một tấm, nhưng một cặp mirror chung một hình và một tấm gộp có thể bị chia thành nhiều tấm.
_Avoid_: tấm (khi nói về nét vẽ), biên dạng

**Cặp mirror**:
Hai tấm đối xứng 本図/逆図 vẽ chung một hình; người dùng phải xử lý xong rồi mới lấy đối xứng, chưa tự động được.
_Avoid_: tấm thuận nghịch, tấm mirror

**Ghi chú**:
Chữ người thiết kế ghi cạnh hình, chứa độ dày `t=`, số lượng, vật liệu; là nguồn dữ liệu để đánh số.
_Avoid_: note, text ghi chú

**Khung bao**:
Polyline người dùng quét chọn để giới hạn phạm vi lệnh GRO xét tới; nằm ngoài cùng.
_Avoid_: vùng, khung tấm

**Vùng**:
Polyline nằm bên trong khung bao, chỉ quyết định thứ tự đánh số, không đổi phạm vi.
_Avoid_: khung bao, zone

## Đầu ra

**CAP**:
Bộ ba tệp đầu ra của một đơn: CSV có tính giá, file A và PDF. "CAP đơn" là xuất cả ba, làm sau khi người check đồng ý; xuất riêng CSV để gửi check chưa phải là CAP.
_Avoid_: xuất đơn (khi chỉ nói một tệp)

**File S**:
Bản vẽ trải phẳng gom mọi tấm mới của đơn (`<đơn>-s.dxf`), kèm F-name; là bản người check kiểm.
_Avoid_: file -s, bản vẽ gom

**Bản vẽ tấm**:
Bản vẽ trải phẳng của riêng một tấm; các bản vẽ tấm gom lại thành file S.
_Avoid_: file S của tấm

**Tách hình**:
Lấy hình và dim của một tấm từ bản vẽ CAD của khách làm bản vẽ tấm, thay cho vẽ lại.
_Avoid_: trích xuất, copy CAD

**Mẫu biên dạng**:
Hình chuẩn có tham số (tấm 4 cạnh, đa giác, tấm bẻ, hộp, tấm cuốn…); nhập số đo là ra hình trải phẳng theo bản chuẩn xưởng.
_Avoid_: template, mẫu vẽ

**Vẽ từ mẫu**:
Tạo bản vẽ tấm bằng cách chọn một mẫu biên dạng và điền tham số, thay cho vẽ tay hay tách hình.
_Avoid_: gia công nhanh, vẽ nhanh

**Chú dẫn**:
Chữ có đường chỉ vào lỗ, vát hoặc dấu khắc của một tấm (`3-Ø6`, `2-C12`, `マーキング`). Khác **Ghi chú** (chữ cạnh hình ghi độ dày, số lượng, vật liệu).
_Avoid_: ghi chú lỗ, leader

**Dim nghi vấn**:
Dim mà chân dim (dóng theo hướng đo) không ứng với đỉnh, tâm hay điểm cực nào của hình, hoặc chỉ nằm trên đường tâm, hoặc số khách hiện khác số đo trên hình; luôn phải được xác nhận.
_Avoid_: dim sai, dim lơ lửng

**Phiếu bango**:
PDF phiếu và bản vẽ khách đã đóng tên từng tấm (`<đơn>-番号.pdf`).
_Avoid_: file 番号, tem bango (khi nói cả tệp)

**File A**:
Bản vẽ DXF của đơn cho khâu cắt (`<đơn>-A.dxf`), chữ đã tách thành nét.
_Avoid_: file cắt, -A

**Bango**:
Số thứ tự GRO đánh cho từng tấm trên bản vẽ (番号).
_Avoid_: số tấm, số thứ tự

**F-name**:
Khối các dòng `N=`, `M=`, `T=`, `Q=`, `Z=` (và dòng phụ như `V=`) trên layer `2-F-NAME`, mô tả một tấm cho khâu cắt.
_Avoid_: Fname, F-NAME, FN

**Tên tấm**:
Tên tự do của một tấm, ghi ở dòng `N=` của F-name; mặc định là `<đơn>-<bango>` nhưng người dùng đổi được.
_Avoid_: tên chi tiết, mã bản vẽ, mã tấm

**MText thông tin tấm**:
MText trên layer `KHUNG_IN` trong mỗi khung in, do nút "Xuất thông tin tấm" của tab CSV ghi: 12 dòng cố định (lỗ, tappu, sara, pitchi, vát, loại gia công, chế độ tính, giá…) + các dòng đường bẻ; EXPORT đọc lại để ghi CSV.
_Avoid_: text báo giá, text KHUNG_IN

**Dim tổng**:
Hai dim thẳng (hoặc một dim phi) trên layer `1-XY` trong khung in, cho kích thước X × Y của tấm khi xuất CSV.
_Avoid_: dim bao, dim XY

**Mã khắc**:
Mã ngắn đặt bên trong hình để khắc lên tấm khi cắt.
_Avoid_: khắc chữ, mã khắc chữ

**Khung tấm**:
Hình chữ nhật bao quanh một hình cùng mọi dữ liệu của nó (ghi chú, dim, F-name, mã khắc); không dùng để in.
_Avoid_: Khung_IN, khung in

## Công cụ

**Mục con**:
Một thư mục con của OHTA TOOL, hiện thành một tab trên bảng OHTA.
_Avoid_: module, nhóm, tab (khi nói về thư mục)

**Guro**:
Mục con chứa bộ lệnh đánh số tấm; lệnh chính của nó là `GRO`.
_Avoid_: GURO, GRO (khi nói về cả bộ)

**CadCraft**:
Phần mềm CAD thuần Rust mà OhtaTeams dùng để đọc và render DXF (sau này là CAP và sửa tay). Không thay ZWCAD/AutoCAD trong việc check.
_Avoid_: craft cad, CAD (khi nói riêng về CadCraft)

**Cổng đọc DXF**:
Phép kiểm chỉ đọc trên các thư mục đơn: CadCraft phải đọc đủ thực thể trên các layer OHTA, so với ezdxf, thì mới được dùng CadCraft vào CAP hay sửa tay.
_Avoid_: test DXF, kiểm CadCraft

## Đơn

**Đơn**:
Một yêu cầu gia công của khách, là một dòng trong danh sách đơn trên Teams; có thư mục đơn và một chuỗi trao đổi.
_Avoid_: order, job

**Chỉ dẫn**:
Yêu cầu nằm ngoài bản vẽ khách (cột 注意, mail khách, trả lời của người phụ trách) làm tấm khác với bản vẽ; chỉ dẫn được ưu tiên hơn bản vẽ.
_Avoid_: ghi chú (đã dùng cho chữ cạnh hình)

**Đơn tham khảo**:
Đơn mới mà cột 注意 nêu mã đơn làm trước (`参考128125`, `120177 図面参考`) để đối chiếu. Đối chiếu xong mới biết đơn lặp lại toàn bộ, lặp lại một phần, chỉ để xem, hay người tạo đơn ghi nhầm mã.
_Avoid_: đơn repeat (khi chưa đối chiếu), đơn cũ

**Đơn được nêu**:
Đơn có mã ghi trong 注意 của đơn tham khảo. Chưa chắc giữ dữ liệu, vì chính nó có thể là đơn repeat.
_Avoid_: đơn gốc (khi chưa biết dữ liệu nằm ở đâu), đơn cũ

**Đơn gốc**:
Đơn thật sự giữ dữ liệu đã làm của một tấm được lặp lại. Các tấm của một đơn tham khảo có thể có đơn gốc khác nhau.
_Avoid_: đơn được nêu, đơn cũ

**Repeat**:
Kết quả đối chiếu: tấm của đơn mới giống hệt tấm ở đơn gốc nên dùng lại tên tấm và dữ liệu cũ, chỉ đổi số lượng. Đơn repeat hoàn toàn là đơn mà mọi tấm đều repeat; nó không chứa bản vẽ, chỉ trỏ về đơn gốc.
_Avoid_: tham khảo (khi đã xác định giống hệt)

**Công ty tính giá**:
Công ty khách mà bảng giá dùng để tính giá của đơn, ghi ở cột `Công ty (cấp 1)` của đơn. Khác cột `CÔNG TY` (vd GURO).
_Avoid_: công ty (khi không nói rõ cột nào)

**Công ty cấp 1**:
Công ty đặt hàng trực tiếp với OHTA (người gửi mail đặt hàng, tên trên báo giá). Chính là công ty tính giá; rule riêng ghi ở `~/.claude/skills/ohta-lamdon/cong-ty.md`.
_Avoid_: khách (khi không nói cấp nào)

**Công ty cấp 2**:
Khách cuối của công ty cấp 1, công ty gốc ra bản vẽ (vd アムロン cấp 1, サンテック cấp 2). Rule theo cấp 2 chỉ áp khi tên nó xuất hiện trên đơn.
_Avoid_: khách cuối, công ty gốc

**Danh sách đơn**:
Danh sách trên Teams (tab ở kênh đơn, vd 注文書2026.1-VN) mà mỗi dòng là một đơn.
_Avoid_: list, tab đơn

**Báo giá**:
Một yêu cầu báo giá của khách, là một dòng trong danh sách báo giá. Chưa có quy trình làm (đọc → vẽ → gửi check → CAP) như đơn.
_Avoid_: đơn (khi nói về báo giá)

**Danh sách báo giá**:
Danh sách trên Teams (tab BÁO GIÁ ở kênh 見積り của OHTA-日本) mà mỗi dòng là một báo giá.
_Avoid_: danh sách đơn (khi nói về báo giá)

**Kênh đơn**:
Kênh Teams có tab danh sách đơn (vd 注文書 - 新規 của OHTA-日本). Có thể có nhiều kênh đơn, mỗi kênh một danh sách đơn riêng, cột có thể khác nhau. Trao đổi về đơn và gửi check diễn ra ở kênh đơn chứa đơn đó.
_Avoid_: kênh chat, nhóm (khi nói về kênh)

**Kênh nhận đơn**:
Kênh khách / bên bán gửi đơn vào (OHTA-受注); tin ở đây được chuyển tiếp sang kênh đơn.
_Avoid_: kênh đơn (khi nói về OHTA-受注)

**Người triển khai**:
Người làm đơn (đọc bản vẽ, vẽ, xuất). Khi AI làm thay thì là người giao việc cho AI. Được điền khi bắt đầu làm đơn.
_Avoid_: người làm, người vẽ

**Người check**:
Người kiểm lại đơn đã triển khai trước khi giao. Là người được tag khi gửi check.
_Avoid_: người duyệt, reviewer

**Gửi check**:
Trả lời vào chuỗi trao đổi của đơn ở kênh đơn (chưa có thì mở trao đổi mới), tag người check để nhờ kiểm trước khi CAP. Kèm file S, phiếu bango và CSV có giá (chỉ khi đơn đã ghi công ty tính giá). Đơn repeat một phần kèm thêm PDF tấm repeat và CSV repeat. Đơn repeat hoàn toàn không có file S nên kèm phiếu bango, PDF tấm và CSV repeat. Đơn GURO theo quy trình riêng.
_Avoid_: gửi duyệt, nộp

**Gửi hoàn thành**:
Giao dữ liệu đã xong của đơn: đính kèm gói đơn vào chính đơn trong danh sách đơn và tag người phụ trách. Cùng với gửi check là hai loại gửi đơn.
_Avoid_: gửi đơn (khi chỉ nói một trong hai loại)

**Người phụ trách**:
Người phía Nhật phụ trách đơn, theo lựa chọn ở cột 担当者 của đơn. Là người được tag khi gửi hoàn thành.
_Avoid_: người triển khai, người check

**Lô đơn**:
Nhóm nhiều đơn người dùng giao cùng lúc để làm song song, mỗi đơn một phiên con, do một phiên điều phối quản lý. Người check hỏi một lần cho cả lô.
_Avoid_: đợt đơn, danh sách đơn (khi nói về bảng đơn trên Teams)

**Phòng AI**:
Nơi làm một đơn cùng AI: thư mục đơn, thông tin đơn và hội thoại đơn đặt cạnh nhau. Ba bước tiếp nhận, đọc và kiểm, triển khai nằm trong đó.
_Avoid_: trợ lý, phòng 1 / 2 / 3 (khi nói cả Phòng AI)

**Hội thoại đơn**:
Cuộc trao đổi giữa người và AI về đúng một đơn; mỗi đơn một cuộc. Khác chuỗi trao đổi của đơn là nơi đồng nghiệp nói chuyện trên Teams.
_Avoid_: chat đơn, đoạn chat trao đổi đơn

**Trợ lý**:
Cuộc trao đổi với AI không gắn với đơn nào: giao đơn, tra cứu, sửa nhiều đơn.
_Avoid_: phòng AI, hội thoại đơn

**Trạng thái đơn**:
Đơn đang ở bước nào; một đơn có thể mang nhiều giá trị cùng lúc. Các giá trị chính: Chưa triển khai (chưa ai làm), Đang triển khai (từ lúc bắt đầu làm, thay cho Chưa triển khai), Câu hỏi - xác nhận (đang chờ khách trả lời), Đang check (từ lúc gửi check, thay cho Đang triển khai), Đã hoàn thành, STOP (đơn dừng). Đơn đã hoàn thành hoặc STOP thì không tự đổi nữa.
_Avoid_: status, ステータス (cột trạng thái tiếng Nhật là cột khác)
