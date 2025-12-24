pub mod app;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use app::*;
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
}


pub const SEED: &[u8] = b"bank";
pub const SOLANA_LOCALNET: &str = "http://localhost:8899";
pub const PROGRAM_ID: &str = "6ziG3po76fbyndBXeHcwwx1PVV94nPnTBWgbZFQf6wJT";

use leptos::logging;
use solana_pubkey::Pubkey ;


/// Checks whether the counter PDA account exists on-chain.
///
/// Returns:
/// - Ok(true)  -> account exists (initialized)
/// - Ok(false) -> account does not exist (not initialized)
/// - Err(_)    -> RPC error

use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct RpcRequest<'a> {
    jsonrpc: &'static str,
    id: u32,
    method: &'a str,
    params: serde_json::Value,
}

#[derive(Deserialize)]
struct RpcResponse<T> {
    result: Option<T>,
    error: Option<RpcError>,
}

#[derive(Deserialize)]
struct RpcError {
    #[allow(dead_code)]
    code: i64,
    message: String,
}

#[derive(Deserialize)]
struct AccountInfoResult {
    value: Option<serde_json::Value>,
}


use gloo_net::http::Request;

async fn account_exists(
    rpc_url: &str,
    account: &Pubkey,
) -> Result<bool, String> {
    let request = RpcRequest {
        jsonrpc: "2.0",
        id: 1,
        method: "getAccountInfo",
        params: serde_json::json!([
            account.to_string(),
            { "encoding": "base64" }
        ]),
    };

    logging::log!("URL: \n {}", rpc_url);
    let response = Request::post(rpc_url)
        .header("Content-Type", "application/json")
        .json(&request)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let rpc: RpcResponse<AccountInfoResult> = response
        .json()
        .await
        .map_err(|e| e.to_string())?;

    if let Some(err) = rpc.error {
        return Err(err.message);
    }

    Ok(rpc
        .result
        .and_then(|r| r.value)
        .is_some())
}

/// Derives a per-user counter PDA (WASM-safe)

pub fn derive_counter_pda(
    payer_pubkey: &Pubkey,
    program_id: &Pubkey,
) -> Pubkey {
    let seeds = &[
        SEED,
        payer_pubkey.as_ref(),
    ];

    let (pda, _bump) = find_program_address(seeds, program_id);
    pda
}


use sha2::{Digest, Sha256};

const PDA_MARKER: &[u8] = b"ProgramDerivedAddress";

pub fn find_program_address(
    seeds: &[&[u8]],
    program_id: &Pubkey,
) -> (Pubkey, u8) {
    for bump_seed in (0u8..=255).rev() {
        let mut hasher = Sha256::new();

        for seed in seeds {
            hasher.update(seed);
        }

        hasher.update(&[bump_seed]);
        hasher.update(program_id.as_ref());
        hasher.update(PDA_MARKER);

        let hash = hasher.finalize();

        if let Ok(pubkey) = Pubkey::try_from(hash.as_slice()) {
            return (pubkey, bump_seed);
        }
    }

    panic!("Unable to find a viable program address");
}


pub async fn check_account_exist(account_pubkey: Pubkey) -> Result<bool, String> {
    
        let program_id = Pubkey::from_str_const(PROGRAM_ID);
        // let wallet_pubkey = match get_pubkey_from_wallet().await {
        //     Ok(pubkey) => pubkey,
        //     Err(e) => return Err(e),
        // };
        let counter_pda = derive_counter_pda(&account_pubkey, &program_id);

        match account_exists(SOLANA_LOCALNET, &counter_pda).await {
            Ok(true) => {
                logging::log!("account exists");
                Ok(true)
                
            }
            Ok(false) => {
                logging::log!("account does not exist");
                Ok(false)
                
            }
            Err(err) => {
                logging::error!("RPC error: {}", err);
                return Err(err);
                
            }
        }
}
