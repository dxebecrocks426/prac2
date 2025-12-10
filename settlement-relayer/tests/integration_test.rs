mod test_utils;

use anyhow::{Context, Result};
use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_program,
    transaction::Transaction,
};
use test_utils::*;

/// Setup function to ensure program is deployed before tests run
/// This is called at the start of each test to ensure the program is available
async fn setup_test_environment() -> Result<(RpcClient, Pubkey)> {
    // Read config to get RPC URL and program ID
    let config = read_test_config()?;
    let program_id = config
        .program_id
        .parse()
        .context("Failed to parse program_id from config.json")?;

    // Create RPC client
    let rpc_client =
        RpcClient::new_with_commitment(config.rpc_url.clone(), CommitmentConfig::confirmed());

    // Ensure program is deployed
    ensure_program_deployed(&rpc_client, &program_id).await?;

    Ok((rpc_client, program_id))
}

#[tokio::test(flavor = "multi_thread")]
async fn test_initialize_vault() -> Result<()> {
    println!("\n🧪 Testing vault initialization...");

    // Setup test environment (ensures program is deployed)
    let (rpc_client, program_id) = setup_test_environment().await?;

    // Create and fund authority
    let authority = Keypair::new();
    fund_account_simple(&rpc_client, &authority.pubkey(), 10_000_000_000).await?;

    // Symbol for the trading pair
    let symbol = "BTC-USDT-PERP".to_string();

    // Derive vault PDA with bump seed
    // Seeds: [b"vault", authority.key().as_ref()]
    let (vault_pda, vault_bump) = Pubkey::find_program_address(
        &[b"vault", authority.pubkey().as_ref()],
        &program_id,
    );

    println!("✓ Vault PDA: {}", vault_pda);
    println!("✓ Vault bump: {}", vault_bump);

    // Build initialize_vault instruction
    let initialize_vault_ix = build_initialize_vault_instruction(
        &program_id,
        &vault_pda,
        &authority.pubkey(),
        &symbol,
        vault_bump,
    )?;

    // Send transaction - Anchor runtime handles PDA signing automatically
    // Key: vault PDA must be writable but NOT a signer
    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut transaction = Transaction::new_with_payer(&[initialize_vault_ix], Some(&authority.pubkey()));
    transaction.sign(&[&authority], recent_blockhash);
    
    let signature = rpc_client.send_and_confirm_transaction(&transaction)?;
    println!("✓ Vault initialized, tx: {}", signature);

    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Verify vault account exists and has correct data
    let vault_account = rpc_client.get_account(&vault_pda)?;
    assert!(
        !vault_account.data.is_empty(),
        "Vault account should have data"
    );
    println!(
        "✓ Vault account created with {} bytes of data",
        vault_account.data.len()
    );

    println!("✅ Vault initialization test passed!");
    Ok(())
}

// Helper functions to build program instructions

fn build_initialize_vault_instruction(
    program_id: &Pubkey,
    vault: &Pubkey,
    authority: &Pubkey,
    symbol: &str,
    _vault_bump: u8,
) -> Result<solana_sdk::instruction::Instruction> {
    // Discriminator: sha256("global:initialize_vault")[0..8]
    // Computed: [48, 191, 163, 44, 71, 129, 63, 164]
    let discriminator: [u8; 8] = [48, 191, 163, 44, 71, 129, 63, 164];

    // Account order: vault (PDA, writable, NOT signer), authority (signer, writable), system_program (readonly)
    // For init with PDA, vault must be writable but NOT a signer - program signs it via seeds
    let accounts = vec![
        solana_sdk::instruction::AccountMeta::new(*vault, false), // PDA, writable but NOT signer
        solana_sdk::instruction::AccountMeta::new(*authority, true), // Signer, writable
        solana_sdk::instruction::AccountMeta::new_readonly(system_program::ID, false), // System program
    ];

    let mut data = discriminator.to_vec();
    // Add symbol string: 4 bytes length (u32) + string bytes
    let symbol_bytes = symbol.as_bytes();
    data.extend_from_slice(&(symbol_bytes.len() as u32).to_le_bytes());
    data.extend_from_slice(symbol_bytes);

    Ok(solana_sdk::instruction::Instruction {
        program_id: *program_id,
        accounts,
        data,
    })
}

