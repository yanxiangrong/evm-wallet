use minimal_evm_wallet::app::WalletApp;
use minimal_evm_wallet::{infrastructure::config::AppConfig, ui::theme};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args_os().any(|argument| argument == "--smoke-test") {
        run_headless_smoke_test()?;
        return Ok(());
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("EVM Wallet")
            .with_inner_size([920.0, 620.0])
            .with_min_inner_size([720.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "EVM Wallet",
        options,
        Box::new(|creation_context| Ok(Box::new(WalletApp::new(creation_context)))),
    )?;
    Ok(())
}

fn run_headless_smoke_test() -> Result<(), Box<dyn std::error::Error>> {
    AppConfig::default().validate()?;
    let context = egui::Context::default();
    theme::install(&context);
    Ok(())
}
