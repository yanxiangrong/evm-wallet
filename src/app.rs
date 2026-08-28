use std::{path::PathBuf, str::FromStr, sync::mpsc};

use alloy::primitives::Address;

use crate::{
    infrastructure::{config::AppConfig, filesystem::default_config_path},
    model::{
        account::parse_public_address,
        chain::ChainConfig,
        network::{NetworkSnapshot, RpcStatus},
    },
    ui::theme,
    util::amount::format_units_trimmed,
    worker::{self, WalletCommand, WalletEvent},
};

pub struct WalletApp {
    config: AppConfig,
    config_path: Option<PathBuf>,
    config_message: Option<String>,
    address_input: String,
    address: Option<Address>,
    address_error: Option<String>,
    rpc_url_input: String,
    show_rpc_url: bool,
    network: NetworkSnapshot,
    next_request_id: u64,
    active_request_id: u64,
    command_tx: mpsc::Sender<WalletCommand>,
    event_rx: mpsc::Receiver<WalletEvent>,
}

impl WalletApp {
    pub fn new(creation_context: &eframe::CreationContext<'_>) -> Self {
        theme::install(&creation_context.egui_ctx);
        let (config, config_path, config_message) = load_config();
        let rpc_url_input = config
            .chains
            .iter()
            .find(|chain| chain.chain_id == config.current_chain_id)
            .map(|chain| chain.rpc_url.clone())
            .unwrap_or_default();
        let channels = worker::spawn(creation_context.egui_ctx.clone());
        Self {
            config,
            config_path,
            config_message,
            address_input: String::new(),
            address: None,
            address_error: None,
            rpc_url_input,
            show_rpc_url: false,
            network: NetworkSnapshot::default(),
            next_request_id: 1,
            active_request_id: 0,
            command_tx: channels.command_tx,
            event_rx: channels.event_rx,
        }
    }

    fn current_chain(&self) -> &ChainConfig {
        self.config
            .chains
            .iter()
            .find(|chain| chain.chain_id == self.config.current_chain_id)
            .unwrap_or(&self.config.chains[0])
    }

    fn refresh(&mut self) {
        let Some(address) = self.address else {
            self.address_error = Some("Enter a public address before refreshing.".into());
            return;
        };
        let request_id = self.next_request_id;
        self.next_request_id = self.next_request_id.saturating_add(1);
        self.active_request_id = request_id;
        self.network = NetworkSnapshot {
            status: RpcStatus::Loading,
            ..Default::default()
        };
        if self
            .command_tx
            .send(WalletCommand::Refresh {
                request_id,
                chain: self.current_chain().clone(),
                address,
            })
            .is_err()
        {
            self.network = NetworkSnapshot {
                status: RpcStatus::Error,
                message: Some("Wallet worker is unavailable.".into()),
                ..Default::default()
            };
        }
    }

    fn apply_address(&mut self) {
        match parse_public_address(&self.address_input) {
            Ok(address) => {
                self.address = Some(address);
                self.address_input = format!("{address:#x}");
                self.address_error = None;
                self.refresh();
            }
            Err(error) => self.address_error = Some(error.to_string()),
        }
    }

    fn select_chain(&mut self, chain_id: u64) {
        if chain_id == self.config.current_chain_id {
            return;
        }
        self.config.current_chain_id = chain_id;
        self.rpc_url_input = self.current_chain().rpc_url.clone();
        self.network = NetworkSnapshot::default();
        self.save_config();
        if self.address.is_some() {
            self.refresh();
        }
    }

    fn save_rpc_url(&mut self) {
        let chain_id = self.config.current_chain_id;
        if !self.rpc_url_input.trim().is_empty() {
            let valid = url::Url::from_str(self.rpc_url_input.trim())
                .is_ok_and(|url| matches!(url.scheme(), "http" | "https"));
            if !valid {
                self.config_message = Some("RPC URL must be a valid HTTP(S) URL.".into());
                return;
            }
        }
        if let Some(chain) = self
            .config
            .chains
            .iter_mut()
            .find(|chain| chain.chain_id == chain_id)
        {
            chain.rpc_url = self.rpc_url_input.trim().to_owned();
        }
        self.save_config();
        if self.address.is_some() {
            self.refresh();
        }
    }

    fn save_config(&mut self) {
        let Some(path) = &self.config_path else {
            self.config_message = Some("Application data directory is unavailable.".into());
            return;
        };
        self.config_message = match self.config.save(path) {
            Ok(()) => Some("Configuration saved.".into()),
            Err(_) => Some("Configuration could not be saved.".into()),
        };
    }

    fn consume_events(&mut self) {
        while let Ok(event) = self.event_rx.try_recv() {
            match event {
                WalletEvent::NetworkUpdated {
                    request_id,
                    snapshot,
                } if request_id == self.active_request_id => self.network = snapshot,
                WalletEvent::NetworkUpdated { .. } => {}
            }
        }
    }

    fn show_header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("EVM WALLET");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.monospace("PHASE 02 / READ ONLY");
            });
        });
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(14.0);
        let selected = format!(
            "{} / CHAIN {}",
            self.current_chain().name.to_uppercase(),
            self.current_chain().chain_id
        );
        let chains: Vec<_> = self
            .config
            .chains
            .iter()
            .filter(|chain| chain.enabled)
            .map(|chain| (chain.chain_id, chain.name.clone()))
            .collect();
        let mut selected_chain_id = self.config.current_chain_id;
        egui::ComboBox::from_label("NETWORK")
            .selected_text(selected)
            .show_ui(ui, |ui| {
                for (chain_id, name) in chains {
                    ui.selectable_value(
                        &mut selected_chain_id,
                        chain_id,
                        format!("{name} / CHAIN {chain_id}"),
                    );
                }
            });
        self.select_chain(selected_chain_id);
    }

    fn show_account(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("PUBLIC ACCOUNT").small());
        ui.horizontal(|ui| {
            let response = ui.add_sized(
                [500.0, 28.0],
                egui::TextEdit::singleline(&mut self.address_input)
                    .font(egui::TextStyle::Monospace)
                    .hint_text("0x + 40 hex characters"),
            );
            if ui.button("APPLY").clicked()
                || (response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)))
            {
                self.apply_address();
            }
        });
        if let Some(error) = &self.address_error {
            ui.colored_label(egui::Color32::from_rgb(230, 120, 100), error);
        }
        ui.label("Read-only development address. No private key is loaded or stored.");
    }

    fn show_balance(&self, ui: &mut egui::Ui) {
        let chain = self.current_chain();
        ui.label(egui::RichText::new("NATIVE BALANCE").small());
        let balance = self
            .network
            .native_balance
            .map(|value| {
                format!(
                    "{} {}",
                    format_units_trimmed(value, chain.native_currency.decimals, 8),
                    chain.native_currency.symbol
                )
            })
            .unwrap_or_else(|| "—".into());
        ui.monospace(egui::RichText::new(balance).size(28.0));
    }

    fn show_rpc(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("RPC CONNECTION").small());
        ui.horizontal(|ui| {
            ui.add_sized(
                [500.0, 28.0],
                egui::TextEdit::singleline(&mut self.rpc_url_input)
                    .password(!self.show_rpc_url)
                    .hint_text("https://your-rpc-endpoint"),
            );
            ui.checkbox(&mut self.show_rpc_url, "SHOW");
            if ui.button("SAVE & TEST").clicked() {
                self.save_rpc_url();
            }
            if ui
                .add_enabled(self.address.is_some(), egui::Button::new("REFRESH"))
                .clicked()
            {
                self.refresh();
            }
        });
        let (label, color) = status_label(&self.network.status);
        ui.horizontal(|ui| {
            ui.colored_label(color, label);
            if let Some(latency) = self.network.latency_ms {
                ui.monospace(format!("LATENCY {latency} ms"));
            }
        });
        ui.monospace(format!(
            "EXPECTED CHAIN ID  {}",
            self.current_chain().chain_id
        ));
        if let Some(actual) = self.network.actual_chain_id {
            ui.monospace(format!("ACTUAL CHAIN ID    {actual}"));
        }
        if let Some(message) = &self.network.message {
            ui.label(message);
        }
        if let Some(message) = &self.config_message {
            ui.label(message);
        }
    }
}

impl eframe::App for WalletApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.consume_events();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(20.0);
            self.show_header(ui);
            self.show_account(ui);
            ui.add_space(24.0);
            self.show_balance(ui);
            ui.add_space(24.0);
            self.show_rpc(ui);
            ui.add_space(20.0);
            ui.separator();
            ui.horizontal(|ui| {
                ui.monospace("■ LOCKED / READ ONLY");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("SIGNING DISABLED");
                });
            });
        });
    }
}

fn load_config() -> (AppConfig, Option<PathBuf>, Option<String>) {
    match default_config_path() {
        Ok(path) => match AppConfig::load_or_default(&path) {
            Ok(config) => (config, Some(path), None),
            Err(_) => (
                AppConfig::default(),
                Some(path),
                Some("Stored configuration is invalid; built-in defaults are active.".into()),
            ),
        },
        Err(_) => (
            AppConfig::default(),
            None,
            Some("Application data directory is unavailable.".into()),
        ),
    }
}

fn status_label(status: &RpcStatus) -> (&'static str, egui::Color32) {
    match status {
        RpcStatus::Idle => ("○ NOT TESTED", egui::Color32::GRAY),
        RpcStatus::Loading => ("◌ CONNECTING", egui::Color32::YELLOW),
        RpcStatus::Connected => ("● CONNECTED", egui::Color32::from_rgb(80, 200, 130)),
        RpcStatus::NotConfigured => ("! RPC NOT CONFIGURED", egui::Color32::YELLOW),
        RpcStatus::ChainIdMismatch { .. } => {
            ("! CHAIN ID MISMATCH", egui::Color32::from_rgb(235, 95, 80))
        }
        RpcStatus::Error => ("! RPC ERROR", egui::Color32::from_rgb(235, 95, 80)),
    }
}
