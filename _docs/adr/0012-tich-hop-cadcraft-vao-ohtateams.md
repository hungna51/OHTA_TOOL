# Tích hợp CadCraft vào OhtaTeams_Rust: xem trước, rồi thay dần ZWCAD trong CAP

[CadCraft](https://github.com/storytold/cadcraft) là phần mềm CAD viết thuần Rust (MIT OR Apache-2.0, đang phát triển sớm). Nó đọc DXF R12–2018 và DWG, render ra PNG/SVG, plot ra PDF, và có kênh điều khiển JSON cùng MCP. OhtaTeams_Rust ([ADR 0011](0011-chuyen-doi-ohtateams-sang-rust-dioxus.md)) đang phải mở một ZWCAD riêng để CAP. Trên máy dùng bản ZWCAD Trial thì CAP bị chặn.

- **Thứ tự hướng đi:**
  1. Xem / render bản vẽ ngay trong OhtaTeams.
  2. Thay ZWCAD trong CAP.
  3. Sửa tay bằng app CadCraft.
  4. Agent đọc / sửa DXF qua MCP của CadCraft.
- **ZWCAD/AutoCAD vẫn là công cụ sửa và check chính.** CadCraft không bao giờ ghi đè `<mã>-s.dxf` hay DXF người đã sửa tay. Khi sửa tay, CadCraft lưu ra bản `(2)` cạnh tệp gốc, giống quy tắc của `ve.py`/`gom_s`. Chỉ cho ghi đè, kèm `.bak`, khi đã qua **cổng đọc DXF** và đã kiểm round-trip trên các đơn thật.
- **Phụ thuộc:** dùng git dependency ghim theo commit, và chỉ dùng các crate headless `doc`, `io`, `render`, `engine`. Không kéo `ui-egui`/egui vào app Dioxus. Toàn bộ mã nằm trong crate `ohta-teams-cad`, sau cargo feature `cadcraft` (mặc định bật), để khi CadCraft đổi API thì chỉ phải sửa một chỗ. Cargo bỏ qua `[patch]` của dependency, nên mỗi lần đổi commit ghim phải chép lại khối `[patch.crates-io]` của CadCraft vào workspace gốc.
- **Xem trước:** OhtaTeams gọi crate `render` của CadCraft (render bằng CPU), hiện PNG trong Dioxus và có lệnh CLI `lamdon render`. Có thêm nút "Mở trong CadCraft" nếu tìm thấy exe `cadcraft` trong `bin/`. Giai đoạn đầu chỉ render ảnh **mới**: `<mã>-s.png` và ảnh file A. `<bango>.png` do matplotlib của `ve.py` vẽ vẫn giữ nguyên, vì tab `05_AI`, `ohta-ve` và AI tinh chỉnh đang dùng nó. Chỉ thay khi so trên nhiều đơn thấy ảnh CadCraft đúng hơn.
- **Cổng đọc DXF** (bắt buộc trước bước 2 và 3) là một công cụ chỉ đọc, chạy trên các thư mục đơn. Với mỗi `-s.dxf`, `-A.dxf` và `<bango>.dxf`:
  - so số thực thể theo loại và layer giữa CadCraft và ezdxf;
  - ghi lại các mục `skipped` / `readNotes`;
  - render PNG để xem bằng mắt.

  Bước 2 chỉ bắt đầu khi số thực thể bị bỏ trên các layer OHTA dùng là 0. Công cụ là exe `kiem-cong-dxf` trong crate `ohta-teams-cad`. Lần chạy 29/11/2026 trên `DTK`, CadCraft commit `348ab51`: 102/102 tệp đạt, không thiếu thực thể, không có mục bỏ qua.
- **Bước 2 (thay ZWCAD trong CAP)** port 1:1 phần lõi CSVTOOL (`PhanTichHinh`, `PhanTichKhung`, `CsvXuat`, `TinhGia`, `PostgresDoc`, `XuatDon`) sang Rust. Phần CadServices (~1,3k dòng gọi API CAD) đổi thành truy vấn trên tài liệu CadCraft. Làm golden với bản C# giống Pha 3: CSV và file A phải giống từng byte thì mới bỏ đường ZWCAD.
  Phần quét khung (`csv_khung.rs`: F-name + dim → N, M, T, Q, X, Y) và phần hình học (`csv_hinh.rs`: lỗ nhỏ / lớn, Tapu, Sara, loại gia công, 8 cặp bẻ, cuộn) đã khớp golden `data\<mã>-data.csv`: 59/59 tấm trên 16 đơn DTK (exe `so-csv-khung`).
  - Golden chỉ có lỗ, đường bẻ và 1 tấm cuộn. Tapu, Sara, pitchi, 発押し, leader mới được kiểm bằng các ca port từ `TestHinh.cs`.
  - Leader: CadCraft không giữ chữ gắn với leader (DXF 340). Rust lấy chữ gần đỉnh cuối nhất, ghi là `shortcut:` trong mã.
  - Phần ghi CSV + giá (`csv_xuat.rs`, `cap.rs`, `tinh_gia.rs`, `nguon_gia.rs`, lệnh `lamdon cap-csv`):
    - Chạy lại không tính giá trên bản sao 16 đơn DTK (exe `so-cap`): 15/16 khớp `<mã>.csv` và `data\<mã>-data.csv`. Đơn còn lại (131311) có `-s.dxf` sửa sau lần xuất.
    - Hai cài đặt của máy ghi golden phải đặt lại khi so: sắp xếp theo tên, chế độ tính 2 ở 131441.
    - Công thức giá khớp 8 ca mẫu của web price-calc (`TestGia.cs`).
    - So với database thật (29/11/2026, `lamdon cap-csv` có tính giá trên bản sao 16 đơn DTK): **59/59 tấm khớp 単価**.
      - 52 tấm tính lại bằng công thức (11 công ty, có tấm bẻ `m` và cuộn `r1`), 9 tấm giá sửa tay giữ nguyên.
      - Đường đọc Postgres của Rust (TLS + SCRAM qua `tokio-postgres`, tài khoản `ohta_doc`) chạy được.
      - Máy mới phải được mở IP trên máy chủ trước (script mở IP cho `ohta_doc` ở máy chủ), không thì báo hết thời gian chờ.
    - Bản sao bảng giá Rust ghi riêng `csv_bang_gia.rs.bin`. Bản của C# chỉ đọc, vì định dạng DateTime khác nhau.
  - File A (`file_a.rs`, `lamdon cap-csv` tạo luôn `<mã>-A.dxf` trừ khi có `--no-file-a`):
    - So theo nội dung với 21 file A golden (exe không có; script ezdxf: loại theo layer, hình `0-KAKOU`, chữ F-name, tổng dài nét khắc).
      - 15 đơn khớp.
      - 2 đơn (131152, 131310) golden còn LWPOLYLINE, ghi trước khi C# thêm quy tắc "dạng đơn".
      - 4 đơn không phải CSVTOOL làm: không có `data\`, dim không ở `1-XY`.
    - TXTEXP chữ khắc bằng `txt.shx` thật (thư mục Fonts của ZWCAD qua đăng ký COM, `OHTA_SHX_DIR` ghi đè) khớp ZWCAD tuyệt đối: 131432 / 131434 / 131485 cùng số đoạn (141 / 472 / 655) và cùng tổng dài.
    - Giữ quy tắc không ghi đè của Q7: `moc_a` gộp vào `ai\xuat_don.json`; file A đã sửa tay thì ghi `(2)`.
    - Vị trí TEXT khi tách MTEXT F-name tính theo khoảng cách dòng mặc định (`shortcut:` trong mã); nội dung đã kiểm.
  - Hai bẫy khi đo "nằm trọn trong khung":
    - `entity_bounds` của crate `doc` chỉ ước lượng bề rộng chữ. Phải đo bằng font thật (`cadcraft_render::place_text_entity` / `layout_mtext_entity`). Dim phải đo bằng hợp các đối tượng trong khối `*D`, vì `entity_bounds` của dim cộng thêm lề.
    - `MS PGothic` nằm trong `msgothic.ttc`. CadCraft chỉ tìm được nó theo tên họ trong thư mục font người dùng (tối đa 200 tệp), nên chép `msgothic.ttc` / `msmincho.ttc` sang `%LOCALAPPDATA%\OHTA_TOOL\cadcraft_fonts` rồi gọi `set_font_dirs`.
- **PDF của CAP (Q10, đã làm ngày 29/11/2026):** CadCraft đọc được SHX của ZWCAD, và bảng nét dựng ngay trong mã. Vì vậy `lamdon cap-csv` in luôn `<mã>.pdf` (`pdf_cap.rs`, `--no-pdf` để bỏ):
  - Mỗi tấm một trang A3, cửa sổ = `Khung_IN`, vừa trang, căn giữa, tấm gia công in trước.
  - Lề máy in đặt bằng 0. Nếu để page setup Model của bản vẽ S thì nội dung nhỏ đi 4,5%.
  - Bảng nét: `ohta_mau` (giữ màu, ACI 4/7 in đen) hoặc `--pdf-gro` (đen hết, màu 1 giữ đỏ, như `03_Guro/plot/gro.ctb`).
  - Ô `材料寸法チェック` đóng bằng `lopdf` theo `PrintCheckBoxLayout`; chữ vẽ bằng đường viền glyph MS Gothic nên không cần nhúng font.
  - So với 16 PDF golden (`--pdf-gro`, ghép trang giống nhất):
    - Cùng số trang, hộp bao nội dung trùng đến từng pixel.
    - Pixel lệch 2–12%, gần như toàn bộ do nét Rust đậm hơn nét mảnh khử răng cưa của ZWCAD.
    - 131311 lệch 30% vì golden cũ hơn bản vẽ.
    - Thứ tự trang khác ở 5 đơn do cài đặt sắp xếp của máy.
  - Còn khác: khung đứng in ra trang A3 dọc, trong khi ZWCAD xoay 90° trên giấy ngang (`shortcut:` trong mã). Khổ giấy cố định A3, chưa đọc profile in của tab PRINT.
- **Bước 4 (MCP):** `ve.py`/ezdxf vẫn là đường chính sinh DXF. Agent chỉ dùng MCP để xem, đo và sửa nhỏ trên bản `(2)`.
  - Làm ngày 29/11/2026: exe `ohta-cad-mcp` nhúng `cadcraft_mcp::Server` + `Headless` (đọc / ghi qua cadcraft-io như `cadcraft-cli`) và bọc rào chắn trong `mcp_ohta.rs`:
    - `open` DXF đơn → bản sao `(n)`;
    - `save` chỉ cho bản `(n)` / ảnh / PDF mới;
    - SAVE / EXPORT / PLOT / OPEN gõ qua `command_line` / `script` / `execute` bị chặn.
  - Đăng ký ở `.mcp.json` gốc repo. `AutomationRoots` của CadCraft chỉ giới hạn theo thư mục, không đủ vì bản gốc và bản `(n)` cùng một thư mục.
  - Đã thử như agent trên bản sao 131427: mở, tìm F-name, lọc khung, render, chặn ghi đè, lưu bản sao; tệp gốc không đổi một byte.
- **Cổng Q7 → (b) "ghi đè có `.bak`" — CHƯA QUA** (exe `kiem-round-trip`, 29/11/2026, 102 DXF trong DTK):
  - Số thực thể theo LAYER|LOẠI và nội dung (toạ độ, chữ) khớp 102/102.
  - CadCraft ghi lại **số đo dim góc thành 2π** (5 dim trong 131326, 131347, 131434, 131485). ZWCAD tính lại thì chữ dim có thể thành 360°.
  - Dim thẳng thì ngược lại, có lợi: CadCraft ghi số đo thật thay cho 0 của ezdxf.
  - Giữ (a): chỉ ghi bản `(n)`. Chạy lại `kiem-round-trip` khi đổi commit CadCraft; hết lệch dim góc thì mới mở (b).
- **Đóng gói:** exe `cadcraft` build từ đúng commit ghim, đặt trong `_apps/OhtaTeams_Rust/bin/`, kèm `THIRD_PARTY_NOTICES` ghi giấy phép của CadCraft và các fork craft-libs / egui.
- **Lộ trình:**
  1. Crate `ohta-teams-cad` và công cụ kiểm cổng.
  2. `lamdon render` và `<mã>-s.png` hiện trong Dioxus.
  3. Nút "Mở trong CadCraft".
  4. Port CSV và file A.
  5. Sửa tay và MCP.

## Considered Options

- **Mở app CadCraft (egui) làm cửa sổ xem duy nhất:** không cần render trong app, nhưng người dùng phải rời OhtaTeams, và AI không có ảnh để tự kiểm.
- **Viết lại CAP từ đầu trên CadCraft:** không dính tới mã C# cũ, nhưng không còn golden để so, dễ sai giá và CSV.
- **Cho CadCraft ghi đè `-s.dxf` ngay:** nhanh, nhưng CadCraft bỏ những thực thể nó không mô hình được khi lưu, nên có thể mất dữ liệu của đơn.
- **MCP thay `ve.py`:** phải làm lại toàn bộ hệ mẫu vẽ, `tinh_chinh` và `ve_tam(nen)`.
- **Vendor mã nguồn CadCraft vào repo:** không phụ thuộc mạng, nhưng khó cập nhật một dự án đang thay đổi nhanh.
