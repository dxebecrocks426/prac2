use solana_sdk::{
    instruction::Instruction,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    transaction::Transaction,
    system_program,
};
use solana_client::rpc_client::RpcClient;
use crate::error::{Result, SettlementError};
use tracing::{info, error, warn};

pub struct TransactionBuilder {
    rpc_client: RpcClient,
    program_id: Pubkey,
    relayer_keypair: Keypair,
}

impl TransactionBuilder {
    pub async fn new() -> Result<Self> {
        let rpc_url = std::env::var("SOLANA_RPC_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8899".to_string());
        
        let rpc_client = RpcClient::new(rpc_url);
        
        // Load relayer keypair from environment or generate new one for testing
        let relayer_keypair = Self::load_keypair()?;
        
        // Program ID (will be set after deployment)
        let program_id = Pubkey::default(); // TODO: Set actual program ID
        
        Ok(Self {
            rpc_client,
            program_id,
            relayer_keypair,
        })
    }

    pub async fn build_settlement_transaction(
        &self,
        merkle_root: [u8; 32],
        trade_count: u16,
        nonce: u64,
    ) -> Result<Transaction> {
        // Build instruction to call process_settlement_batch
        let instruction = Instruction {
            program_id: self.program_id,
            accounts: vec![], // TODO: Add required accounts
            data: vec![], // TODO: Serialize instruction data
        };
        
        // Get recent blockhash
        let recent_blockhash = self.rpc_client
            .get_latest_blockhash()
            .map_err(|e| SettlementError::SolanaRpc(e.to_string()))?;
        
        // Create transaction
        let mut transaction = Transaction::new_with_payer(
            &[instruction],
            Some(&self.relayer_keypair.pubkey()),
        );
        
        transaction.sign(&[&self.relayer_keypair], recent_blockhash);
        
        Ok(transaction)
    }

    pub async fn send_and_confirm(&self, transaction: Transaction) -> Result<String> {
        info!("Sending settlement transaction");
        
        // Send transaction
        let signature = self.rpc_client
            .send_and_confirm_transaction(&transaction)
            .map_err(|e| {
                error!("Transaction failed: {}", e);
                SettlementError::TransactionFailed(e.to_string())
            })?;
        
        info!("Transaction confirmed: {}", signature);
        Ok(signature.to_string())
    }

    pub async fn send_with_retry(
        &self,
        transaction: Transaction,
        max_retries: u32,
    ) -> Result<String> {
        let mut last_error = None;
        
        for attempt in 1..=max_retries {
            match self.send_and_confirm(transaction.clone()).await {
                Ok(signature) => return Ok(signature),
                Err(e) => {
                    warn!("Attempt {} failed: {}", attempt, e);
                    last_error = Some(e);
                    
                    if attempt < max_retries {
                        // Exponential backoff
                        let delay_ms = 1000 * (2_u64.pow(attempt - 1));
                        tokio::time::sleep(tokio::time::Duration::from_millis(delay_ms)).await;
                    }
                }
            }
        }
        
        Err(last_error.unwrap_or_else(|| {
            SettlementError::TransactionFailed("Max retries exceeded".to_string())
        }))
    }

    fn load_keypair() -> Result<Keypair> {
        // Try to load from environment variable (base58 encoded)
        if let Ok(keypair_str) = std::env::var("RELAYER_KEYPAIR") {
            // Parse base58 keypair
            // TODO: Implement keypair parsing
            return Err(SettlementError::SolanaRpc("Keypair parsing not implemented".to_string()));
        }
        
        // Generate new keypair for testing (should not be used in production)
        warn!("No RELAYER_KEYPAIR found, generating new keypair (testing only)");
        Ok(Keypair::new())
    }
}

