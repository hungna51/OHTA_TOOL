use clap::Parser;
use ohta_teams_app::cli::{chay_lenh, ket_qua_json, CliRoot};
use ohta_teams_app::repl::run_repl;

fn main() {
    // worker đọc DWG của `cad to-dxf` (trước khi phân tích tham số)
    #[cfg(feature = "cadcraft")]
    if let Some(ma) = ohta_teams_cad::chuyen_dxf::lam_worker() {
        std::process::exit(ma);
    }
    #[cfg(feature = "cadcraft")]
    let _ = ohta_teams_ai::pipeline::CHUYEN_DWG.set(|tm| ohta_teams_cad::chuyen_dxf::tu_chuyen_thu_muc(tm).1);
    let cli = CliRoot::parse();
    ohta_teams_app::cli::dat_kenh(cli.kenh.clone());
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Khong khoi tao duoc Tokio runtime");

    let code = rt.block_on(async move {
        let Some(cmd) = cli.command else {
            return run_repl().await;
        };
        match chay_lenh(cmd).await {
            Ok((data, human)) => {
                if cli.json {
                    println!("{}", ket_qua_json(true, data, None));
                } else if !human.is_empty() {
                    println!("{human}");
                }
                0
            }
            Err(err) => {
                if cli.json {
                    println!("{}", ket_qua_json(false, serde_json::Value::Null, Some(&err)));
                } else {
                    eprintln!("Lỗi: {err}");
                }
                1
            }
        }
    });
    std::process::exit(code);
}
