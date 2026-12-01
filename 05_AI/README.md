# 05_AI — Tab **AI** & Cửa sổ nổi **Photo to DXF**

> **Chỉ hiển thị trên máy Admin** (`"adminOnly": true`) · DLL riêng `AITOOL.dll` ([ADR 0006](../_docs/adr/0006-tab-ai-dll-rieng.md)) · Từ 26/11/2026 nâng cấp thành **AI Hub** trên bảng `OHTA` và cửa sổ nổi **Photo to DXF** (`v0.4 beta`).

Tab **AI** đóng vai trò trung tâm các tính năng AI cho CAD (mỗi tính năng là một thẻ riêng; hiện có **Photo to DXF**, lệnh tắt `P2D` / `OHTAP2D`). Bộ icon dùng vector nét phác tay theo [rules/05-icon-va-ui.md](../rules/05-icon-va-ui.md).

> **Luật của mục:** [rules/00-muc-luc-ai.md](rules/00-muc-luc-ai.md) — đọc [rules/01-schema-ai.md](rules/01-schema-ai.md) **trước khi thêm / đổi ô AI trả về** (schema quá lớn → API lỗi "compiled grammar too large", cả lượt đọc hỏng).

## Dùng

1. `OHTA` → tab **AI** → bấm thẻ **Photo to DXF** (hoặc gõ thẳng lệnh **`P2D`** trên dòng lệnh CAD) để mở cửa sổ nổi `Photo to DXF`.
   - Cửa sổ có nút **`Ghim`** nổi trên CAD, nút thu gọn **`Cột trái`**, icon `P2D` riêng dưới Taskbar.
   - Bấm **`✕`** chỉ ẩn cửa sổ — nếu hàng chờ đang chạy thì vẫn tiếp tục chạy ngầm và báo tiến độ trên thẻ của tab **AI**.
2. **Dán ảnh (Ctrl+V)** / **Chọn tệp** (chọn nhiều tệp) / kéo thả nhiều tệp vào cửa sổ:
   - Xếp thẳng vào **Hàng chờ** ngay cả khi AI đang đọc tấm khác.
   - Có thể bấm vào từng mục **Đang chờ** ở cột trái để thêm/sửa thông tin bổ sung, đổi thứ tự `↑ / ↓` hoặc huỷ/xoá trước khi đến lượt chạy.
   - Bật **Hỏi ghi chú trước khi xếp** nếu muốn hiện khung nhập ghi chú ngay khi dán ảnh.
   - Bật **Tự kiểm lại sau khi vẽ** nếu muốn mỗi tấm sau khi vẽ tự chạy thêm 1 lượt AI đối chiếu Ảnh gốc và Hình vừa vẽ.
   - Khi một tấm xong trong lúc bạn đang xem/thao tác tấm khác, màn hình không bị giật chuyển mà chỉ gắn nhãn **Mới xong** ở cột trái.
3. **Code Python riêng của từng tấm (`ai\ho_so\TN-1\TN-1.py`)**:
   - Ngay khi vẽ xong lần đầu từ mẫu thư viện, phần mềm tự sinh tệp `<bango>.py` dùng các hàm `NenVe` (`moi_truong.py`) lưu ngay trong hồ sơ của tấm (độc lập hoàn toàn với mẫu `thu_vien`).
   - Bấm **Sửa code** (hoặc mở mục **Code Python của tấm**) để xem/sửa trực tiếp toạ độ, đường nét rồi bấm **Vẽ lại** (chạy thẳng `<bango>.py`, không gọi AI).
4. **AI kiểm & tinh chỉnh** & **Hoàn tác**:
   - Bấm **AI kiểm & tinh chỉnh** trên thanh thao tác dưới → gõ yêu cầu chỉnh sửa (hoặc để trống để AI tự rà điểm lệch giữa Ảnh gốc và Hình phần mềm vẽ) → xếp vào hàng chờ.
   - AI sửa trực tiếp `TN-1.py`, tự sao lưu bản cũ sang `TN-1.bak.py` và vẽ lại. Nếu chưa ưng, bấm **Hoàn tác** để khôi phục bản trước đó ngay lập tức.
5. **Chèn vào bản vẽ** (lệnh `OHTADXFCHEN`) → bấm điểm đặt **góc dưới trái biên dạng**. Sau khi chèn xong, tấm được đánh dấu **Đã chèn**.
6. Menu **`⋯`** gồm: *Đọc lại từ đầu (AI)*, *Mở thông số gốc (`chi_tiet.json`)*, *Dựng lại `.py` từ mẫu thư viện*, *Mở thư mục hồ sơ*, *Xoá lần thử*. Nút **Cài đặt** trên header mở cửa sổ **Thử nhanh của OhtaTeams**.

**Các lần thử** dùng chung thư mục `%LOCALAPPDATA%\OHTA_TOOL\thu_nhanh` với cửa sổ Thử nhanh — làm bên nào cũng thấy bên kia.

## Cách chạy (`OhtaTeams_Rust.exe` CLI)

CAD không tự gọi AI: tab & cửa sổ nổi chạy ẩn `_apps\OhtaTeams_Rust\bin\OhtaTeams_Rust.exe` (`crates/ohta-teams-app/src/cs_cli.rs`), cùng luồng tạo lần thử → AI đọc → vẽ.

| Lệnh exe | Việc |
|---|---|
| `--thu-nhanh-moi TEP [--ghi-chu-tep F] [--tu-kiem]` | tạo lần thử, AI đọc + chọn mẫu, vẽ & sinh `TN-1.py` (có `--tu-kiem` thì kiểm & tinh chỉnh thêm 1 lượt) |
| `--thu-nhanh-doc-lai TM [--ghi-chu-tep F]` | AI đọc lại rồi dựng lại `TN-1.py` |
| `--thu-nhanh-ve TM` | chạy thẳng `TN-1.py` của tấm (hoặc vẽ từ `chi_tiet.json` nếu chưa có `.py`, không gọi AI) |
| `--thu-nhanh-dung-lai TM` | dựng lại `TN-1.py` từ `chi_tiet.json` + mẫu thư viện (sao lưu `.bak.py`) |
| `--thu-nhanh-tinh-chinh TM [--ghi-chu-tep F]` | AI đối chiếu Ảnh gốc & Hình vừa vẽ, tinh chỉnh `TN-1.py` (sao lưu `.bak.py`) |
| `--thu-nhanh-hoan-tac TM` | khôi phục `TN-1.bak.py` → `TN-1.py` và vẽ lại |
| `--thu-nhanh-viet-mau TM` | AI viết mẫu thử cho hình chưa có mẫu rồi vẽ & sinh `TN-1.py` |
| `--thu-nhanh-ds` | liệt kê các lần thử |
| `--thu-nhanh` | mở cửa sổ Thử nhanh |

Stdout UTF-8, mỗi dòng: `@ tiến độ` · `#TM thư mục` · `#KQ json` · `#LOI lỗi` (đọc bằng `Core/ThuNhanh.cs`, có test).

## Tệp

```
05_AI/
├── module.json                  tabTitle: "AI", v0.4 beta
├── data/ai.key                  key Claude dùng chung với OhtaTeams (gitignore ai.key*)
└── plugin/AiTool.Plugin/
    ├── AiOhtaTab.cs             cửa vào tab (DllTabLoader)
    ├── AiCommands.cs            P2D, OHTAP2D, OHTADXFCHEN
    ├── Core/ThuNhanh.cs         đọc dòng exe, LanThu, HangChoCore, DuongDan (test: AiTool.Tests)
    ├── Services/
    │   ├── ChayExe.cs           chạy OhtaTeams_Rust.exe ẩn, huỷ = giết tiến trình
    │   └── PhotoToDxfHost.cs    quản lý cửa sổ nổi modeless (nhớ vị trí, chạy ngầm khi ẩn)
    ├── CadServices/ChenDxf.cs   DxfIn + Database.Insert dời gốc (0,0) → điểm bấm
    ├── ViewModels/
    │   ├── AiHubViewModel.cs
    │   └── PhotoToDxfViewModel.cs
    └── Views/
        ├── KoboyoIcons.xaml     từ điển icon SVG Geometry theo rules/05-icon-va-ui.md
        ├── AiTabControl.xaml    giao diện Tab AI Hub
        └── PhotoToDxfWindow.xaml cửa sổ nổi Photo to DXF (2 cột + hàng chờ + editor .py)
```
