use minimal_evm_wallet::app::WalletApp;

fn main() -> eframe::Result {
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
    )
}
