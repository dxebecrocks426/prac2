use crate::database::{Database, Trade};
use crate::error::Result;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::{interval, Duration};
use tracing::{info, error, debug};

#[derive(Clone)]
pub struct BatchAccumulator {
    pending_trades: Arc<Mutex<Vec<Trade>>>,
    db: Arc<Database>,
    batch_window_ms: u64,
    max_batch_size: usize,
}

pub struct BatchAccumulator {
    pending_trades: Arc<Mutex<Vec<Trade>>>,
    db: Arc<Database>,
    batch_window_ms: u64,
    max_batch_size: usize,
}

impl BatchAccumulator {
    pub fn new(
        pending_trades: Arc<Mutex<Vec<Trade>>>,
        db: Arc<Database>,
    ) -> Arc<Self> {
        Arc::new(Self {
            pending_trades,
            db,
            batch_window_ms: 1000, // 1 second
            max_batch_size: 50,
        })
    }

    pub async fn start(self: Arc<Self>) {
        info!("Starting batch accumulator with {}ms window", self.batch_window_ms);
        
        let mut interval = interval(Duration::from_millis(self.batch_window_ms));
        
        loop {
            interval.tick().await;
            
            if let Err(e) = self.settle_batch().await {
                error!("Error settling batch: {}", e);
            }
        }
    }

    pub async fn add_trade(&self, trade: Trade) -> Result<()> {
        // Store trade in database first (persistence)
        self.db.save_pending_trade(&trade).await?;
        
        // Add to pending batch
        let mut pending = self.pending_trades.lock().await;
        pending.push(trade);
        
        let current_size = pending.len();
        debug!("Added trade. Pending batch size: {}", current_size);
        
        // Trigger immediate settlement if batch is full
        if current_size >= self.max_batch_size {
            drop(pending); // Release lock before settling
            info!("Batch size limit reached ({}), triggering immediate settlement", self.max_batch_size);
            self.settle_batch().await?;
        }
        
        Ok(())
    }

    async fn settle_batch(&self) -> Result<()> {
        // Extract trades from pending queue
        let trades_to_settle = {
            let mut pending = self.pending_trades.lock().await;
            if pending.is_empty() {
                return Ok(());
            }
            
            let trades = pending.drain(..).collect::<Vec<_>>();
            trades
        };
        
        if trades_to_settle.is_empty() {
            return Ok(());
        }
        
        info!("Settling batch with {} trades", trades_to_settle.len());
        
        // TODO: Integrate with net position calculator, merkle tree builder,
        // transaction builder, and settlement monitor
        // This will be implemented in subsequent steps
        
        // For now, mark trades as settled in database
        for trade in &trades_to_settle {
            self.db.mark_trade_settled(&trade.id).await?;
        }
        
        info!("Batch settlement completed");
        Ok(())
    }
}

