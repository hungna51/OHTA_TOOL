# Xem / sửa DXF bằng MCP cadcraft-ohta

Chỉ mở khi cần xem, đo hoặc sửa nhỏ DXF. Luật chung: [cong-cu.md](cong-cu.md).

MCP đăng ký ở `.mcp.json` gốc OHTA_TOOL (exe `_apps\OhtaTeams_Rust\bin\ohta-cad-mcp.exe`, build bằng `build_rust.ps1`). Đây là MCP của CadCraft chạy headless, bọc thêm rào chắn "không ghi đè DXF đơn":

- `open` một DXF đơn (`<mã>-s.dxf`, file A, `ai\ban_ve\*.dxf`) thực ra mở bản sao `<tên> (n).dxf` (đang sửa dở thì mở lại đúng bản đó). `open` một DWG gốc của khách thì mở thẳng để đọc (không tạo bản sao; `save` không bao giờ ghi `.dwg`).
- `save` không đường dẫn ghi vào bản sao đó. Có đường dẫn thì chỉ cho bản `(n)`, PNG / SVG, hoặc PDF chưa có.
- Lệnh lưu / xuất / in / mở gõ qua `command_line`, `script`, `execute` bị chặn.
- Dùng để:
  - đọc chữ (`find_text`), lọc nét theo layer / vùng (`query_entities`);
  - xem ảnh một khung (`render` với `window`, `plot_style: "monochrome.ctb"`);
  - sửa nhỏ (`command_line`: MOVE, TRIM, LINE…) trên bản sao.
- Không dùng để ghi / sửa nhãn bẻ `V(..)` / `N(..)`: dùng `_apps\OhtaTeams\ve_dxf\ky_hieu_be.py` (`chuan` / `dat`, luật ở ohta-ve) — đúng lệnh VN tab More (V đỏ, N xanh, cao theo tỉ lệ bản vẽ (`cao_vn`), căn giữa đường bẻ).
- Không dùng để vẽ tấm mới: vẽ vẫn qua `ve.py` (`lamdon redraw`). Sửa xong thì báo người dùng mở bản `(n)` trên ZWCAD kiểm rồi thay tay. Không tự thay bản gốc, vì CadCraft lưu lại dim góc sai số đo (ADR 0012).
