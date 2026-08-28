use crate::ui::theme;

#[derive(Default)]
pub struct WalletApp;

impl WalletApp {
    pub fn new(creation_context: &eframe::CreationContext<'_>) -> Self {
        theme::install(&creation_context.egui_ctx);
        Self
    }
}

impl eframe::App for WalletApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(20.0);
            ui.horizontal(|ui| {
                ui.heading("EVM WALLET");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.monospace("PHASE 01 / OFFLINE");
                });
            });
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(28.0);
            ui.label(egui::RichText::new("WALLET STATUS").small());
            ui.add_space(8.0);
            ui.monospace(egui::RichText::new("■ LOCKED").size(24.0));
            ui.add_space(14.0);
            ui.label("Wallet import and network access are not enabled in this phase.");
        });
    }
}
