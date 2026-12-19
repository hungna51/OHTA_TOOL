# Checklist check đơn hằng ngày (rút từ đơn lỗi thật)

Số trong ngoặc là đơn đã từng lỗi ở điểm đó. Có đơn lỗi mới thì thêm vào đúng mục, đừng tạo mục trùng.

## A. Gom chỉ dẫn trước khi xem hình

- [ ] Đọc hết mail, 注意, mọi PDF gửi thêm (注意点, trả lời câu hỏi), lấy bản mới nhất. Liệt kê từng chỉ dẫn, mỗi dòng ghi đã áp vào tấm nào. (131095, 129638, 129767)
- [ ] Soi **chữ viết tay và chỗ tô màu** trên PDF khách, nhất là φ, キリ, 下穴, タップ, ピアス, ケガキ. Số viết tay thắng số in và số trong CAD khách. (131095: 10.2 phải là 13; 130882: 下穴)
- [ ] Phạm vi: phần gạch X, phần che thì không làm. "Chỉ cụm khoanh đỏ" chưa rõ thì hỏi. (129378, 129767, 130510-1)

## B. Số lượng

- [ ] Q = số trên bản vẽ × số bộ trong mail / 注意. Một bộ có mấy chi tiết (tấm ốp đôi). Cộng tổng rồi so CSV. (130790, 129788, 129378)

## C. Hình, lỗ, vật liệu

- [ ] **Chiều dài trải so với 材料表 của khách.** Lệch trên 1% phải giải thích được. (131355-3-011-2: bảng ghi 150×1850, trải 1665.94)
- [ ] Tấm lốc: chiều dài trải = bán kính giữa độ dày × góc (rad). Không lấy kích thước phủ bì / dây cung. (131355-3-011-2: 1665.94 là dây cung, đúng là 1837.44)
- [ ] Lỗ tap: vẽ lỗ mồi, không vẽ đường kính ren. Không bê nguyên đường tròn trong CAD khách. Đường kính lỗ mồi theo bảng TMT của công ty; khách chỉ định số khác hẳn thì theo khách. (130882-9: vẽ φ16, khách cần 下穴 14, bản sửa φ14.3)
- [ ] Lỗ nhỏ: so Ø với bảng mở lỗ TruLaser3060 (`_apps/OhtaTeams/data/quy_chuan/3_kiem_tra/02-laser-va-may-uon.md`, A-1-4); Ø ≥ Ø tối thiểu là mở được, không báo. (131883-3)
- [ ] Vị trí lỗ theo dim khách, không mặc định giữa bề rộng; bản quét mờ có 見積No thì lấy bản vẽ rõ ở đơn báo giá. (131891: dim 13 từ mép trên, vẽ nhầm 12.5)
- [ ] Tấm cặp / đối xứng (2枚: -A, -B): đọc kỹ ghi chú chỉ gia công lỗ một bên (`こちら側の板に加工のこと`), không tự copy lỗ/tap sang cả 2 tấm. (130582-25-6-2A/2B)
- [ ] Bo góc, vát: đếm đủ theo bản vẽ. (129471-1)
- [ ] Vật liệu, độ dày, bề mặt (No.1 / 2B). (129756, 130582-25-6-4: PL5 xuất nhầm T=6.0)
- [ ] Tấm tách hình: chạy `python -I "%USERPROFILE%\.claude\skills\ohta-ve\kiem_tach_hinh.py" <thư mục đơn>`, mọi `THIEU` của hình chi tiết phải giải thích được. Bản vẽ có hình lắp ráp + hình chi tiết cùng kích thước thì nguồn phải là hình chi tiết; vòng bóng số không phải lỗ. Rãnh nhỏ (3–4 mm) không nhìn bằng ảnh, phải so bằng script. (131611: thiếu 2 rãnh cắm 3.4×15.3, check bằng mắt bỏ sót, hàng đã giao)

## D. Bẻ và khắc

- [ ] Từng tấm bẻ: hướng V / N và mặt kegaki so hình chiếu khách. (130627, 130205, 130681-1, 131003)
- [ ] Số trừ trong `V=<khuôn>-<trừ>(<góc>)` tra lại bảng denta của công ty theo M / T / khuôn / góc; khuôn V theo quy chuẩn công ty (Guro: PL3.2 V25, PL4.5 V32, PL6 V40); tính lại trải. Không ghi "dùng nhất quán nên ổn" thay cho tra bảng (19/12/2026).
- [ ] Đường gióng của từng kích thước chạm góc trong hay ngoài; R là R trong hay R ngoài. Không suy từ phép cộng. (131665: báo lệch nhầm)
- [ ] Đường gióng chạm mép, góc hay **tâm cung** (chấm tâm, mũi tên R chỉ vào chấm). (131654-1: 65 tới tâm R27.5, vẽ tới góc → dài thừa 22.4)
- [ ] Triển khai cụm ghép hàn tấm mỏng (ホッパー, T ≤ 3.0): tránh triển khai giáp góc nhọn (`角付け`) gây hở/tốn công hàn; kiểm tra mặt ghép trong/ngoài theo bản vẽ. (130582-25-3)

## E. Đơn repeat / tham khảo

- [ ] So cũ với mới từng lỗ, đường bẻ, kích thước. Đổi dù một lỗ thì làm mới. (130859, 130205) Dữ liệu cũ không có sẵn thì tải gói đơn cũ bằng CLI (`files list/download <mã cũ>`, thử cả List năm trước), không ghi "chưa so được" khi chưa thử (19/12/2026).

## F. Trước khi nộp

- [ ] F-name không trùng giữa các tấm trong file đặt vật liệu. (129378: mất 1 tấm) Chạy `kiem_fname_trung.py <thư mục zip>`.
- [ ] Lỗi người check đã nêu: mở lại đúng bản sẽ nộp để xác nhận đã sửa; sửa tấm tách hình thì phải tách lại và chạy lại `kiem_tach_hinh.py`, không chỉ xem chỗ được báo. Người làm gửi hoàn thành trước khi người check trả lời lần gửi check cuối thì báo. (130627, 131611)
