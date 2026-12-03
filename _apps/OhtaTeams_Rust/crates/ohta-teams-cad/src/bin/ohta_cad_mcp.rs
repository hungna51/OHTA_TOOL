//! MCP CadCraft cho agent làm đơn OHTA (stdio, JSON-RPC mỗi dòng): xem / đo / sửa nhỏ DXF, không bao giờ ghi đè DXF đơn
//! (chỉ lưu bản sao "<tên> (n).dxf"). Đăng ký trong .mcp.json ở gốc OHTA_TOOL. Rào chắn: ohta_teams_cad::mcp_ohta.
fn main() {
    // worker đọc DWG (tool `open` một .dwg) — phải đứng đầu main
    if let Some(ma) = ohta_teams_cad::chuyen_dxf::lam_worker() {
        std::process::exit(ma);
    }
    if let Err(e) = ohta_teams_cad::mcp_ohta::chay_stdio() {
        eprintln!("ohta-cad-mcp: {e}");
        std::process::exit(1);
    }
}
