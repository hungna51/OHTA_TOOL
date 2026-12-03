# Tự chuyển DWG của khách sang DXF ngay khi tải tệp đơn

Khi check đơn 131503 (30/11/2026), AI không đọc được DWG gốc của khách. MCP `cadcraft-ohta` không bật worker đọc DWG, còn các skill không nhắc tới lệnh `cad to-dxf`. AI chỉ đối chiếu theo PDF mà vẫn báo "check OK". DWG là nguồn toạ độ chính xác nhất (lỗ không có dim, đường xiên), nên bước đọc DWG không được phụ thuộc vào việc AI có nhớ tự chuyển hay không.

- **Chuyển lúc tải, không chờ lúc làm đơn.**
  - Có 3 chỗ ghi tệp đơn vào thư mục đơn:
    - app tạo thư mục đơn, phòng AI tiếp nhận và CLI `ai init` / `ai intake`: cả ba đi qua `tiep_nhan_don`;
    - `files download --out-dir`;
    - `chat download`.
  - Ở cả 3 chỗ, mọi `.dwg` có thêm `<tên>.dxf` cùng thư mục (`ai\goc`).
  - DXF đã có và không cũ hơn DWG thì bỏ qua. DXF cũ hơn DWG thì ghi đè, vì DXF ở đây chỉ là bản chuyển, không ai sửa tay.
  - Bấm mở tệp tạm để xem thì không chuyển.
- **Lỗi không chặn việc tải.** DWG vẫn được tải. Lỗi chuyển được báo ở:
  - `loi` của "tạo thư mục đơn";
  - nhật ký phòng AI;
  - `canh_bao` của CLI.

  Luật trong `cong-cu.md`: không đọc được DWG thì ghi rõ "chưa đối chiếu DWG" và không được kết luận "check OK".
- **Đọc DWG trong tiến trình con.** CadCraft có thể sập khi gặp DWG lạ. Vì vậy cả 3 exe (`OhtaTeams_Rust.exe`, `cli-anything-ohta-teams.exe`, `ohta-cad-mcp.exe`) đều gọi `chuyen_dxf::lam_worker()` ở đầu `main` và dùng chính mình làm worker.
- **Cắm hàm, không thêm phụ thuộc.** `ohta-teams-ai` không phụ thuộc CadCraft (CadCraft nằm sau feature `cadcraft`, [ADR 0012](0012-tich-hop-cadcraft-vao-ohtateams.md)). Vì vậy `tiep_nhan_don` gọi hàm cắm `pipeline::CHUYEN_DWG`, do các exe có CadCraft đặt lúc khởi động. Bản build không có CadCraft thì đơn giản là không chuyển.
- **MCP mở DWG để đọc.** `open` một `.dwg` mở thẳng tệp, không tạo bản sao `(2)`. `save` không bao giờ ghi ra `.dwg`.
