# Thành phần bên thứ ba

## CADCraft — https://github.com/storytold/cadcraft

Copyright (c) 2026 ArtCraft Team and the CADCraft contributors. Dùng theo MIT License hoặc
Apache License 2.0, tuỳ chọn.

- Crate `ohta-teams-cad` liên kết thư viện CadCraft (`cadcraft-doc`, `cadcraft-io` và các crate chúng kéo theo,
  gồm craft-libs của storytold) vào `OhtaTeams_Rust.exe` / `cli-anything-ohta-teams.exe`.
- `bin\cadcraft\cadcraft.exe` là app CadCraft build nguyên bản, không sửa, từ commit ghim trong
  `crates/ohta-teams-cad/Cargo.toml`.
- acadrust (đọc/ghi DWG, qua craft-dwg) dùng giấy phép Mozilla Public License 2.0, không sửa; mã nguồn ở
  crates.io và https://github.com/hakanaktt/acadrust.

Toàn văn: [third_party/cadcraft/NOTICE](third_party/cadcraft/NOTICE),
[LICENSE-MIT](third_party/cadcraft/LICENSE-MIT), [LICENSE-APACHE](third_party/cadcraft/LICENSE-APACHE).
Danh sách phụ thuộc đầy đủ ở `Cargo.lock`.
