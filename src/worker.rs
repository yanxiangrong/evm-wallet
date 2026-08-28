use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};

use alloy::{
    primitives::Address,
    providers::{Provider, ProviderBuilder},
};

use crate::{
    model::{
        chain::ChainConfig,
        network::{NetworkSnapshot, RpcStatus, chain_ids_match},
    },
    util::redact::redact_url,
};

const RPC_TIMEOUT: Duration = Duration::from_secs(12);

pub enum WalletCommand {
    Refresh {
        request_id: u64,
        chain: ChainConfig,
        address: Address,
    },
}

pub enum WalletEvent {
    NetworkUpdated {
        request_id: u64,
        snapshot: NetworkSnapshot,
    },
}

pub struct WorkerChannels {
    pub command_tx: Sender<WalletCommand>,
    pub event_rx: Receiver<WalletEvent>,
}

pub fn spawn(ctx: egui::Context) -> WorkerChannels {
    let (command_tx, command_rx) = mpsc::channel();
    let (event_tx, event_rx) = mpsc::channel();

    thread::Builder::new()
        .name("wallet-worker".into())
        .spawn(move || run_worker(command_rx, event_tx, ctx))
        .expect("wallet worker thread should start");

    WorkerChannels {
        command_tx,
        event_rx,
    }
}

fn run_worker(
    command_rx: Receiver<WalletCommand>,
    event_tx: Sender<WalletEvent>,
    ctx: egui::Context,
) {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(_) => return,
    };

    while let Ok(command) = command_rx.recv() {
        match command {
            WalletCommand::Refresh {
                request_id,
                chain,
                address,
            } => {
                let snapshot = runtime.block_on(fetch_network_snapshot(&chain, address));
                if event_tx
                    .send(WalletEvent::NetworkUpdated {
                        request_id,
                        snapshot,
                    })
                    .is_err()
                {
                    break;
                }
                ctx.request_repaint();
            }
        }
    }
}

pub async fn fetch_network_snapshot(chain: &ChainConfig, address: Address) -> NetworkSnapshot {
    if chain.rpc_url.trim().is_empty() {
        return NetworkSnapshot {
            status: RpcStatus::NotConfigured,
            message: Some("RPC URL is not configured for this network.".into()),
            ..Default::default()
        };
    }

    let url = match chain.rpc_url.parse::<url::Url>() {
        Ok(url) if matches!(url.scheme(), "http" | "https") => url,
        _ => {
            return error_snapshot("RPC URL must be a valid HTTP(S) URL.");
        }
    };
    let provider = ProviderBuilder::new().connect_http(url);
    let started = Instant::now();
    let actual_chain_id = match tokio::time::timeout(RPC_TIMEOUT, provider.get_chain_id()).await {
        Ok(Ok(chain_id)) => chain_id,
        Ok(Err(_)) => return rpc_failure(chain),
        Err(_) => return error_snapshot("RPC request timed out."),
    };
    let latency_ms = started.elapsed().as_millis();

    if let Err(mismatch) = chain_ids_match(chain.chain_id, actual_chain_id) {
        return NetworkSnapshot {
            status: RpcStatus::ChainIdMismatch {
                expected: mismatch.expected,
                actual: mismatch.actual,
            },
            actual_chain_id: Some(actual_chain_id),
            latency_ms: Some(latency_ms),
            native_balance: None,
            message: Some("RPC chain ID does not match the selected network.".into()),
        };
    }

    match tokio::time::timeout(RPC_TIMEOUT, provider.get_balance(address)).await {
        Ok(Ok(balance)) => NetworkSnapshot {
            status: RpcStatus::Connected,
            actual_chain_id: Some(actual_chain_id),
            latency_ms: Some(latency_ms),
            native_balance: Some(balance),
            message: None,
        },
        Ok(Err(_)) => rpc_failure(chain),
        Err(_) => error_snapshot("Balance request timed out."),
    }
}

fn rpc_failure(chain: &ChainConfig) -> NetworkSnapshot {
    NetworkSnapshot {
        status: RpcStatus::Error,
        message: Some(format!(
            "RPC request failed for {}.",
            redact_url(&chain.rpc_url)
        )),
        ..Default::default()
    }
}

fn error_snapshot(message: &str) -> NetworkSnapshot {
    NetworkSnapshot {
        status: RpcStatus::Error,
        message: Some(message.into()),
        ..Default::default()
    }
}
