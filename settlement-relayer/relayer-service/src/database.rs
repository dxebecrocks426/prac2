use sqlx::{PgPool, Pool, Postgres};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct Trade {
    pub id: String,
    pub user_id: String,
    pub symbol: String,
    pub side: String, // "LONG" | "SHORT"
    pub quantity: f64,
    pub price: f64,
    pub timestamp: i64,
    pub status: String, // "PENDING" | "SETTLED" | "FAILED"
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct SettlementBatch {
    pub id: Uuid,
    pub batch_id: String,
    pub merkle_root: String,
    pub trade_count: i32,
    pub status: String, // "PENDING" | "CONFIRMED" | "FAILED"
    pub tx_signature: Option<String>,
    pub created_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
}

pub struct Database {
    pool: Arc<Pool<Postgres>>,
}

impl Database {
    pub async fn new() -> anyhow::Result<Arc<Self>> {
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost/godark_settlement".to_string());
        
        let pool = PgPool::connect(&database_url).await?;
        
        Ok(Arc::new(Self {
            pool: Arc::new(pool),
        }))
    }

    pub async fn save_pending_trade(&self, trade: &Trade) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO pending_trades (id, user_id, symbol, side, quantity, price, timestamp, status, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
            trade.id,
            trade.user_id,
            trade.symbol,
            trade.side,
            trade.quantity,
            trade.price,
            trade.timestamp,
            trade.status,
            trade.created_at
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn mark_trade_settled(&self, trade_id: &str) -> sqlx::Result<()> {
        sqlx::query!(
            "UPDATE pending_trades SET status = 'SETTLED' WHERE id = $1",
            trade_id
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn save_settlement_batch(&self, batch: &SettlementBatch) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO settlement_batches (id, batch_id, merkle_root, trade_count, status, tx_signature, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
            batch.id,
            batch.batch_id,
            batch.merkle_root,
            batch.trade_count,
            batch.status,
            batch.tx_signature,
            batch.created_at
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn update_batch_status(
        &self,
        batch_id: &str,
        status: &str,
        tx_signature: Option<&str>,
    ) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            UPDATE settlement_batches
            SET status = $1, tx_signature = $2, confirmed_at = CASE WHEN $1 = 'CONFIRMED' THEN NOW() ELSE confirmed_at END
            WHERE batch_id = $3
            "#,
            status,
            tx_signature,
            batch_id
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }
}

