use std::str::FromStr;
 #[cfg(feature = "ssr")]
use borsh::{BorshDeserialize, BorshSerialize};
use leptos::{prelude::ServerFnError, *};
#[cfg(feature = "ssr")]
use solana_sdk::message::{AccountMeta, Instruction};
#[cfg(feature = "ssr")]
use solana_sdk::{
    pubkey::Pubkey,
    transaction::Transaction,
};
//  #[cfg(feature = "ssr")]
//  use solana_system_interface::instruction as system_instruction;   
 #[cfg(feature = "ssr")]
 use solana_client::nonblocking::rpc_client::RpcClient;

 #[cfg(feature = "ssr")]
use solana_system_interface::program::ID as SYSTEM_PROGRAM_ID;

#[cfg(feature = "ssr")]
use bincode::serialize;


#[cfg(feature = "ssr")]
use crate::PROGRAM_ID;
#[cfg(feature = "ssr")]
use crate::SEED;


// --- 1. State Definition ---
 #[cfg(feature = "ssr")]
#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct BankAccount {
    pub authority: Pubkey,
    pub balance: u64,
}

// --- 2. Instruction Definition ---
 #[cfg(feature = "ssr")]
#[derive(BorshSerialize, BorshDeserialize)]
pub enum BankInstruction {
    Initialize,
    Deposit { lamports: u64 },
    Withdraw { lamports: u64 },
}

#[server(BuildInitializeBankAccount, "/api")]
pub async fn build_initialize_tx(
    params: String
) -> Result<Vec<u8>, ServerFnError> {

    let program_id = Pubkey::from_str_const(PROGRAM_ID);

    println!("received wallet pubkey: {:?}", params);

    let payer_pubkey = Pubkey::from_str(&params)
            .map_err(|_| ServerFnError::<ServerFnError>::Args("Invalid pubkey".into())).unwrap();

//    let rpc = RpcClient::new("https://api.devnet.solana.com".to_string());
    let rpc = RpcClient::new("http://localhost:8899".to_string());


    let (bank_account_pda, _bump) = Pubkey::find_program_address(   // Mark #
            &[SEED, payer_pubkey.as_ref()],
            &program_id,
        ); 

    println!(" PDA bank account initialization...");   // Mark #

    let init_instruction_data =
        borsh::to_vec(&BankInstruction::Initialize ) // Mark #
        .expect("Failed to serialize instruction");

    let initialize_instruction = Instruction::new_with_bytes( 
            program_id,
            &init_instruction_data,
            vec![
                    AccountMeta::new(bank_account_pda, false),  // Mark #
                    AccountMeta::new(payer_pubkey, true),
                    AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
                ],
    );

   
    let blockhash = rpc.get_latest_blockhash().await.expect("Failed to get blockhash");

    // Create a new unsigned transaction
    let mut transaction = Transaction::new_with_payer(&[initialize_instruction], Some(&payer_pubkey));
    transaction.message.recent_blockhash = blockhash;

    // Simulate transaction to ensure it will succeed and calculate cost
    let simulation_result = rpc.simulate_transaction(&transaction).await;

    match simulation_result {
        Ok(simulation) => {
                println!("Simulated transaction: \n{:#?}", simulation);

                println!(
                    "Estimated compute units: \n{:#?}",
                    simulation.value.units_consumed
                );

                let tx_cost = rpc.get_fee_for_message(transaction.message()).await?;
                println!("Estimated transaction cost: {} lamports", tx_cost);

        },
        Err(err) => { 
                return Err(ServerFnError::ServerError(format!("Transaction simulation failed {}",err).to_string()));
        },
    }
    // Serialize the transaction into bytes 

    //let tx_bytes = transaction.message.serialize();
    let tx_bytes = serialize(&transaction).expect("Serialization failed");
    Ok(tx_bytes)

}


        // /   
        // /   T E S T   D E P O S I T
        // / 


#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct DepositOperation {
   pub payer_pubkey_str: String,
   pub amount: u64,
}

 

/// Server function to build Solana unsigned instruction.
/// The DepositOperation struct passes the payer pubkey and the amount for the operation
#[server(BuildDepositTx, "/api")]
pub async fn build_deposit_tx(
    bank_transaction: DepositOperation,
) -> Result<Vec<u8>, ServerFnError> {


    let program_id = Pubkey::from_str_const(PROGRAM_ID);

    println!("received wallet pubkey: {:?}", bank_transaction.payer_pubkey_str);

    let payer_pubkey = Pubkey::from_str(&bank_transaction.payer_pubkey_str)
            .map_err(|_| ServerFnError::<ServerFnError>::Args("Invalid pubkey".into())).unwrap();

//  let rpc = RpcClient::new("https://api.devnet.solana.com".to_string());
    let rpc = RpcClient::new("http://localhost:8899".to_string());


    let (bank_account_pda, _bump) = Pubkey::find_program_address(
            &[SEED, payer_pubkey.as_ref()],
            &program_id,
        );

    println!(" PDA bank account deposit..."); // Mark #

    let deposit_instruction_data =
        borsh::to_vec(&BankInstruction::Deposit{lamports: bank_transaction.amount} )
        .expect("Failed to serialize instruction");

        // Preparing transaction
        // Deposit instruction
    let deposit_instruction = Instruction::new_with_bytes(
            program_id,
            &deposit_instruction_data,
            vec![
                    AccountMeta::new(bank_account_pda, false),  // pda cannot sign. Program will sign internally
                    AccountMeta::new(payer_pubkey, true),
                    AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
                ],
        );
 
   
    let blockhash = rpc.get_latest_blockhash().await.expect("Failed to get blockhash");

    // Create a new unsigned transaction
    let mut transaction = Transaction::new_with_payer(&[deposit_instruction], Some(&payer_pubkey));
    transaction.message.recent_blockhash = blockhash;

    // Simulate transaction to ensure it will succeed and calculate cost
    let simulation_result = rpc.simulate_transaction(&transaction).await;

    match simulation_result {
        Ok(simulation) => {
                println!("Simulated transaction: \n{:#?}", simulation);

                println!(
                    "Estimated compute units: \n{:#?}",
                    simulation.value.units_consumed
                );

                let tx_cost = rpc.get_fee_for_message(transaction.message()).await?;
                println!("Estimated transaction cost: {} lamports", tx_cost);

        },
        Err(err) => { 
                return Err(ServerFnError::ServerError(format!("Transaction simulation failed {}",err).to_string()));
        },
    }
    // Serialize the transaction into bytes 

    //let tx_bytes = transaction.message.serialize();
    let tx_bytes = serialize(&transaction).expect("Serialization failed");
    Ok(tx_bytes)   

}

        // /   
        // /   T E S T   W I T H D R A W
        // /        


#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct WithdrawOperation {
   pub payer_pubkey_str: String,
   pub amount: u64,
}
/// Server function to build Solana unsigned instruction.
/// The WithdrawOperation struct passes the payer pubkey and the amount for the operation
#[server(BuildWithdrawTx, "/api")]
pub async fn build_withdraw_tx(
    bank_transaction: WithdrawOperation,
) -> Result<Vec<u8>, ServerFnError> {


    let program_id = Pubkey::from_str_const(PROGRAM_ID);

    println!("received wallet pubkey: {:?}", bank_transaction.payer_pubkey_str);

    let payer_pubkey = Pubkey::from_str(&bank_transaction.payer_pubkey_str)
            .map_err(|_| ServerFnError::<ServerFnError>::Args("Invalid pubkey".into())).unwrap();

//  let rpc = RpcClient::new("https://api.devnet.solana.com".to_string());
    let rpc = RpcClient::new("http://localhost:8899".to_string());


    let (bank_account_pda, _bump) = Pubkey::find_program_address(
            &[SEED, payer_pubkey.as_ref()],
            &program_id,
        );

    println!(" PDA bank account withdraw..."); // Mark #

    let withdraw_instruction_data =
        borsh::to_vec(&BankInstruction::Withdraw{lamports: bank_transaction.amount} )
        .expect("Failed to serialize instruction");

        // Preparing transaction
        // Withdraw instruction
    let withdraw_instruction = Instruction::new_with_bytes(
            program_id,
            &withdraw_instruction_data,
            vec![
                    AccountMeta::new(bank_account_pda, false),  // pda cannot sign. Program will sign internally
                    AccountMeta::new(payer_pubkey, true),
                    AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
                ],
        );
  
    let blockhash = rpc.get_latest_blockhash().await.expect("Failed to get blockhash");

    // Create a new unsigned transaction
    let mut transaction = Transaction::new_with_payer(&[withdraw_instruction], Some(&payer_pubkey));
    transaction.message.recent_blockhash = blockhash;

    // Simulate transaction to ensure it will succeed and calculate cost
    let simulation_result = rpc.simulate_transaction(&transaction).await;

    match simulation_result {
        Ok(simulation) => {
                println!("Simulated transaction: \n{:#?}", simulation);

                println!(
                    "Estimated compute units: \n{:#?}",
                    simulation.value.units_consumed
                );

                let tx_cost = rpc.get_fee_for_message(transaction.message()).await?;
                println!("Estimated transaction cost: {} lamports", tx_cost);

        },
        Err(err) => { 
                return Err(ServerFnError::ServerError(format!("Transaction simulation failed {}",err).to_string()));
        },
    }
    // Serialize the transaction into bytes 

    //let tx_bytes = transaction.message.serialize();
    let tx_bytes = serialize(&transaction).expect("Serialization failed");
    Ok(tx_bytes)   
    
}


