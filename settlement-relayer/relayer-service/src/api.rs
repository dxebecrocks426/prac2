use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use crate::database::Trade;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct TradeRequest {
    pub user_id: String,
    pub symbol: String,
    pub side: String, // "LONG" | "SHORT"
    pub quantity: f64,
    pub price: f64,
    pub timestamp: i64,
}

#[derive(Serialize)]
pub struct TradeResponse {
    pub trade_id: String,
    pub status: String,
}

#[derive(Serialize)]
pub struct SettlementStatusResponse {
    pub batch_id: String,
    pub status: String,
    pub tx_signature: Option<String>,
    pub trade_count: u32,
    pub created_at: String,
}

pub async fn start_server(pending_trades: Arc<Mutex<Vec<Trade>>>) {
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/trades", post(accept_trade))
        .route("/settlement/status/:batch_id", get(get_settlement_status))
        .with_state(pending_trades);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> StatusCode {
    StatusCode::OK
}

async fn accept_trade(
    State(pending_trades): State<Arc<Mutex<Vec<Trade>>>>,
    Json(payload): Json<TradeRequest>,
) -> Result<Json<TradeResponse>, StatusCode> {
    let trade = Trade {
        id: Uuid::new_v4().to_string(),
        user_id: payload.user_id,
        symbol: payload.symbol,
        side: payload.side,
        quantity: payload.quantity,
        price: payload.price,
        timestamp: payload.timestamp,
        status: "PENDING".to_string(),
        created_at: chrono::Utc::now(),
    };

    // Add to pending trades
    let mut trades = pending_trades.lock().await;
    trades.push(trade.clone());

    Ok(Json(TradeResponse {
        trade_id: trade.id,
        status: "queued".to_string(),
    }))
}

async fn get_settlement_status(
    axum::extract::Path(batch_id): axum::extract::Path<String>,
) -> Result<Json<SettlementStatusResponse>, StatusCode> {
    // TODO: Query database for batch status
    Ok(Json(SettlementStatusResponse {
        batch_id,
        status: "PENDING".to_string(),
        tx_signature: None,
        trade_count: 0,
        created_at: chrono::Utc::now().to_rfc3339(),
    }))
}

