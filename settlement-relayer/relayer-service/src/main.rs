mod batch_accumulator;
mod net_position;
mod merkle_tree;
mod transaction_builder;
mod settlement_monitor;
mod database;
mod api;
mod error;

use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, error};
use crate::database::Trade;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("relayer_service=debug,info")
        .init();

    info!("Starting Settlement Relayer Service");

    // Initialize database
    let db = database::Database::new().await?;
    info!("Database initialized");

    // Initialize components
    let pending_trades: Arc<Mutex<Vec<Trade>>> = Arc::new(Mutex::new(Vec::new()));
    let batch_accumulator = batch_accumulator::BatchAccumulator::new(
        pending_trades.clone(),
        db.clone(),
    );

    let net_position_calc = net_position::NetPositionCalculator::new();
    let merkle_builder = merkle_tree::MerkleTreeBuilder::new();
    let tx_builder = transaction_builder::TransactionBuilder::new().await?;
    let monitor = settlement_monitor::SettlementMonitor::new(db.clone());

    // Start batch accumulator
    let accumulator_handle = {
        let accumulator = batch_accumulator.clone();
        tokio::spawn(async move {
            accumulator.start().await;
        })
    };

    // Start API server
    let api_handle = tokio::spawn(async move {
        api::start_server(pending_trades).await;
    });

    info!("Settlement Relayer Service started");

    // Wait for shutdown signal
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            info!("Shutdown signal received");
        }
        _ = accumulator_handle => {
            error!("Batch accumulator stopped unexpectedly");
        }
        _ = api_handle => {
            error!("API server stopped unexpectedly");
        }
    }

    info!("Shutting down Settlement Relayer Service");
    Ok(())
}

