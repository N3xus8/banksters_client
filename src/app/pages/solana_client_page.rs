use leptos::html;
use leptos::{server::ServerAction, logging, prelude::*};
use leptos::ev::SubmitEvent;
use wallet_adapter::{ed25519_dalek::Signature, *};
use wasm_bindgen_futures::spawn_local;
use crate::check_account_exist;
use crate::app::server_functions::solana_transaction::{BuildDepositTx, BuildInitializeBankAccount, BuildWithdrawTx, DepositOperation, WithdrawOperation};

use solana_pubkey::Pubkey; 


#[component]
pub fn InitializeAccountButton() -> impl IntoView {

    /* -----------------------------------------------------------
     * ACTION 0: Check if PDA account exist on page load
     * ---------------------------------------------------------*/


    let ran_once = RwSignal::new(false);
    

    let (account_state, set_account_state) = signal(false);
    let (wallet_pubkey_str, set_wallet_pubkey_str) = signal(String::new());

    let connect_wallet = move |_| {

        let mut adapter =  match WalletAdapter::init() {
                        Ok(wallet) => wallet ,
                        Err(err) => {
                            logging::error!("Failed to init wallet adapter: {:?}", err);
                            return
                        },
                    };

        spawn_local(async move {


            if !adapter.is_connected().await {  

                match adapter.connect_by_name("Phantom").await {
                            Ok(_) => {logging::log!("connected to Phantom")},
                            Err(err) => {
                                logging::error!("could not connect: {}", err);
                                return
                            },
                    };
                }

            let wallet_pubkey_bytes = match adapter
                    .connection_info()
                    .await
                    .connected_account()
                    {
                        Ok(account) => account.public_key(),
                        Err(err) => {
                            logging::error!("No connected account: {}",err);
                            return 
                        }
                    };

            let wallet_pubkey= Pubkey::new_from_array(wallet_pubkey_bytes);

            set_wallet_pubkey_str.set(wallet_pubkey.to_string());

            match check_account_exist(wallet_pubkey).await {
                    Ok(result)  =>  {
                        set_account_state.set(result);
                        //set_account_pubkey.set(result);
                        return
                            //check_account_exist().await.map_err(|e| e.to_string())); 
                        },
                    Err(_) => {           
                            logging::error!("error failed to connect to rpc");
                            set_account_state.set(false);
                            return
                    }
                    
                    }
                   
        });
    };

    /* -----------------------------------------------------------
     * ACTION 1: Build transaction on the server
     * ---------------------------------------------------------*/
    let build_tx = ServerAction::<BuildInitializeBankAccount>::new();

    /* -----------------------------------------------------------
     * ACTION 2: Sign + send transaction with wallet
     * ---------------------------------------------------------*/

    let send_tx = Action::<Vec<u8>, Result<Signature, WalletError>>::new_unsync(|tx_bytes: &Vec<u8>| { //Action::new_unsync front-end cause by wallet which is not send (RcCell)
        let tx_bytes = tx_bytes.clone();

        async move {
                let mut adapter =   WalletAdapter::init() 
                                    .map_err(|e| {
                                        logging::error!("Failed to init wallet adapter: {:?}", e);
                                        e})?;

                if !adapter.is_connected().await {
                    match adapter.connect_by_name("Phantom").await {
                            Ok(_) => {logging::log!("connected to Phantom")},
                            Err(_err) => {logging::error!("could not connect:")},
                    };
                }

                adapter
                    .sign_and_send_transaction(
                        &tx_bytes,
                        //Cluster::DevNet,
                        Cluster::LocalNet,
                        SendOptions::default(),
                    )
                    .await

        }
    });

    /* -----------------------------------------------------------
     * EFFECT: chain build → send
     * ---------------------------------------------------------*/

    Effect::new(move  |_| {
        if let Some(Ok(tx_bytes)) = build_tx.value().get()  {
            send_tx.dispatch(tx_bytes);
        }
    });

    /* -----------------------------------------------------------
     * CLICK HANDLER
     * ---------------------------------------------------------*/
    let on_click = move |_| {
        // Prevent double-dispatch
        if build_tx.pending().get() || send_tx.pending().get() {
            return;
        }

        if account_state.get() {

            logging::log!("account already initialized");
            return

        } else {

            logging::debug_warn!("no account found. Initializing ...");
            let pubkey_str = wallet_pubkey_str.get();
            if !pubkey_str.is_empty() {            
                logging::log!("wallet pubkey: {pubkey_str:}");
                build_tx.dispatch(BuildInitializeBankAccount { params: pubkey_str });
            } else {
                logging::error!("error not a valid pubkey. check your wallet");
                return
            }
        }

    }; 

    /* -----------------------------------------------------------
     * VIEW
     * ---------------------------------------------------------*/

    view! {
        <div>

            <Show 
                when=move || !account_state.get()              
                fallback= move || 
                    view! {
                        <button disabled=true>
                            "Bank account initialized"
                            {move || {

                                let p = wallet_pubkey_str.get();
                                if p.len() >8 {     
                                format!("({}…{})", &p[..4], &p[p.to_string().len()-4..])
                                } else {
                                    p.to_string()
                                }
                                        
                            }}
                        </button>
                    }
            >  
                        <div>
                        <button on:click=connect_wallet>
                            "Connect Phantom"
                        </button> 
                        </div>
                        <button
                        on:click=on_click
                        disabled=move || build_tx.pending().get() || send_tx.pending().get()
                        >

                        {move || {
                            if build_tx.pending().get() {
                                "Building transaction..."
                            } else if send_tx.pending().get() {
                                "Signing & sending..."
                            } else {
                                "Initialize Account"
                            }
                        }}
                        </button>

            </Show>
            
        

            /* -------------------------------------------------------
             * Show transaction result (success)
             * -----------------------------------------------------*/
                        
            <Show
                when=move || matches!(send_tx.value().get(), Some(Ok(_)))
            >
                {move || {
                    let sig = match send_tx.value().get() {
                        Some(Ok(sig)) => sig,
                        _ => unreachable!("Show rendered but no Ok result"),
                    };

                    view! {
                        <p class="success">
                            "Transaction sent: " {sig.to_string()}
                        </p>
                    }
                }}
            </Show>

            /* -------------------------------------------------------
             * Show transaction result (Failed)
             * -----------------------------------------------------*/

            <Show
                when=move || matches!(send_tx.value().get(), Some(Err(_)))
            >
                {move || {
                    let err = send_tx
                        .value()
                        .get()
                        .and_then(|v| v.err());

                    view! {
                        <p class="error">
                            "Transaction failed: "
                            {err.map(|e| format!("{:?}", e)).unwrap_or_default()}
                        </p>
                    }
                }}
            </Show>            
           
        </div>
    }
}
    


#[component]
pub fn DepositForm() -> impl IntoView {

    let (deposit_amount, set_deposit_amount) = signal(String::new());
    let input_element: NodeRef<html::Input> = NodeRef::new();

    /* -----------------------------------------------------------
     * ACTION 1: Build transaction on the server
     * ---------------------------------------------------------*/
    let build_tx = ServerAction::<BuildDepositTx>::new();

    /* -----------------------------------------------------------
     * ACTION 2: Sign + send transaction with wallet
     * ---------------------------------------------------------*/

    let send_tx = Action::<Vec<u8>, Result<Signature, WalletError>>::new_unsync(|tx_bytes: &Vec<u8>| { //Action::new_unsync front-end cause by wallet which is not send (RcCell)
        let tx_bytes = tx_bytes.clone();

        async move {
                let mut adapter =   WalletAdapter::init() 
                                    .map_err(|e| {
                                        logging::error!("Failed to init wallet adapter: {:?}", e);
                                        e})?;

                if !adapter.is_connected().await {
                    match adapter.connect_by_name("Phantom").await {
                            Ok(_) => {logging::log!("connected to Phantom")},
                            Err(_err) => {logging::error!("could not connect:")},
                    };
                }

                adapter
                    .sign_and_send_transaction(
                        &tx_bytes,
                        //Cluster::DevNet,
                        Cluster::LocalNet,                                               
                        SendOptions::default(),
                    )
                    .await

        }
    }); 

    /* -----------------------------------------------------------
     * EFFECT: chain build → send
     * ---------------------------------------------------------*/

    Effect::new(move  |_| {
        if let Some(Ok(tx_bytes)) = build_tx.value().get()  {
            send_tx.dispatch(tx_bytes);
        }
    });


    /* -----------------------------------------------------------
     * CLICK HANDLER
     * ---------------------------------------------------------*/
    let on_submit = move |ev: SubmitEvent| {

        // stop the page from reloading!
        ev.prevent_default();

        // Prevent double-dispatch
        if build_tx.pending().get() || send_tx.pending().get() {
            return;
        }

        let value = input_element
            .get()
            .expect("<input> should be mounted")
           .value();
        set_deposit_amount.set(value.clone());
        
        let amount = match value.trim().parse::<u64>() {
                    Ok(val) => val,
                    Err(e) => {
                        logging::error!("Failed to parse: {}", e);
                        return
                    },
                };
        
        spawn_local(async move {

        let mut adapter =  match WalletAdapter::init() {
                    Ok(wallet) => wallet ,
                    Err(err) => {
                        logging::error!("Failed to init wallet adapter: {:?}", err);
                        return; // <-- returns ()
                    },
                };

        if !adapter.is_connected().await {  
                match adapter.connect_by_name("Phantom").await {
                        Ok(_) => {logging::log!("connected to Phantom")},
                        Err(_err) => {logging::error!("could not connect:")},
                };
            }

        let wallet_pubkey_bytes = match adapter
                .connection_info()
                .await
                .connected_account()
                {
                    Ok(account) => account.public_key(),
                    Err(err) => {
                        logging::error!("No connected account: {}",err);
                        return;
                    }
                };

        let wallet_pubkey_str =
                Pubkey::new_from_array(wallet_pubkey_bytes).to_string();
        
        logging::debug_log!("wallet pubkey: {:?}", wallet_pubkey_str);

        // here, we'll extract the amount from the input

        build_tx.dispatch(BuildDepositTx { 
            bank_transaction:  
            DepositOperation { 
                payer_pubkey_str: wallet_pubkey_str,
                amount: amount,
            }} );


        });
    };

    /* -----------------------------------------------------------
     * VIEW
     * ---------------------------------------------------------*/
    view! {
        <div>

            <form on:submit=on_submit>
                <input type="text"
                    value=deposit_amount
                    node_ref=input_element
                />

                <input 
                    type="submit"
                    id="submit"
                    disabled=move || build_tx.pending().get() || send_tx.pending().get() 
                    value="Deposit Sol"
                />
                
            </form>
            {move || {
                if build_tx.pending().get() {
                    "Building transaction..."
                } else if send_tx.pending().get() {
                    "Signing & sending..."
                } else {
                    "Deposit Sol"
                }
            }}
            <p> "your deposit mount is: " {deposit_amount}</p>
                     

            
            /* -------------------------------------------------------
             * Show transaction result (success)
             * -----------------------------------------------------*/
                        
            <Show
                when=move || matches!(send_tx.value().get(), Some(Ok(_)))
            >
                {move || {
                    let sig = match send_tx.value().get() {
                        Some(Ok(sig)) => sig,
                        _ => unreachable!("Show rendered but no Ok result"),
                    };

                    view! {
                        <p class="success">
                            "Transaction sent: " {sig.to_string()}
                        </p>
                    }
                }}
            </Show>

            /* -------------------------------------------------------
             * Show transaction result (Failed)
             * -----------------------------------------------------*/

            <Show
                when=move || matches!(send_tx.value().get(), Some(Err(_)))
            >
                {move || {
                    let err = send_tx
                        .value()
                        .get()
                        .and_then(|v| v.err());

                    view! {
                        <p class="error">
                            "Transaction failed: "
                            {err.map(|e| format!("{:?}", e)).unwrap_or_default()}
                        </p>
                    }
                }}
            </Show>            
            
        </div>
    }
}

#[component]
pub fn WithdrawForm() -> impl IntoView {

    let (withdraw_amount, set_withdraw_amount) = signal(String::new());
    let input_element: NodeRef<html::Input> = NodeRef::new();

    /* -----------------------------------------------------------
     * ACTION 1: Build transaction on the server
     * ---------------------------------------------------------*/
    let build_tx = ServerAction::<BuildWithdrawTx>::new();

    /* -----------------------------------------------------------
     * ACTION 2: Sign + send transaction with wallet
     * ---------------------------------------------------------*/

    let send_tx = Action::<Vec<u8>, Result<Signature, WalletError>>::new_unsync(|tx_bytes: &Vec<u8>| { //Action::new_unsync front-end cause by wallet which is not send (RcCell)
        let tx_bytes = tx_bytes.clone();

        async move {
                let mut adapter =   WalletAdapter::init() 
                                    .map_err(|e| {
                                        logging::error!("Failed to init wallet adapter: {:?}", e);
                                        e})?;

                if !adapter.is_connected().await {
                    match adapter.connect_by_name("Phantom").await {
                            Ok(_) => {logging::log!("connected to Phantom")},
                            Err(_err) => {logging::error!("could not connect:")},
                    };
                }

                adapter
                    .sign_and_send_transaction(
                        &tx_bytes,
                        //Cluster::DevNet,
                        Cluster::LocalNet,                                               
                        SendOptions::default(),
                    )
                    .await

        }
    }); 

    /* -----------------------------------------------------------
     * EFFECT: chain build → send
     * ---------------------------------------------------------*/

    Effect::new(move  |_| {
        if let Some(Ok(tx_bytes)) = build_tx.value().get()  {
            send_tx.dispatch(tx_bytes);
        }
    });


    /* -----------------------------------------------------------
     * CLICK HANDLER
     * ---------------------------------------------------------*/
    let on_submit = move |ev: SubmitEvent| {

        // stop the page from reloading!
        ev.prevent_default();

        // Prevent double-dispatch
        if build_tx.pending().get() || send_tx.pending().get() {
            return;
        }

        let value = input_element
            .get()
            .expect("<input> should be mounted")
           .value();
        set_withdraw_amount.set(value.clone());
        
        let amount = match value.trim().parse::<u64>() {
                    Ok(val) => val,
                    Err(e) => {
                        logging::error!("Failed to parse: {}", e);
                        return
                    },
                };
        
        spawn_local(async move {

        let mut adapter =  match WalletAdapter::init() {
                    Ok(wallet) => wallet ,
                    Err(err) => {
                        logging::error!("Failed to init wallet adapter: {:?}", err);
                        return; // <-- returns ()
                    },
                };

        if !adapter.is_connected().await {  
                match adapter.connect_by_name("Phantom").await {
                        Ok(_) => {logging::log!("connected to Phantom")},
                        Err(_err) => {logging::error!("could not connect:")},
                };
            }

        let wallet_pubkey_bytes = match adapter
                .connection_info()
                .await
                .connected_account()
                {
                    Ok(account) => account.public_key(),
                    Err(err) => {
                        logging::error!("No connected account: {}",err);
                        return;
                    }
                };

        let wallet_pubkey_str =
                Pubkey::new_from_array(wallet_pubkey_bytes).to_string();
        
        logging::debug_log!("wallet pubkey: {:?}", wallet_pubkey_str);

        // here, we'll extract the amount from the input

        build_tx.dispatch(BuildWithdrawTx { 
            bank_transaction:  
            WithdrawOperation { 
                payer_pubkey_str: wallet_pubkey_str,
                amount: amount,
            }} );


        });
    };


    /* -----------------------------------------------------------
     * VIEW
     * ---------------------------------------------------------*/
    view! {
        <div>

            <form on:submit=on_submit>
                <input type="text"
                    value=withdraw_amount
                    node_ref=input_element
                />

                <input 
                    type="submit"
                    id="submit"
                    disabled=move || build_tx.pending().get() || send_tx.pending().get() 
                    value="Withdraw Sol"
                />
                
            </form>
            {move || {
                if build_tx.pending().get() {
                    "Building transaction..."
                } else if send_tx.pending().get() {
                    "Signing & sending..."
                } else {
                    "Withdraw Sol"
                }
            }}
            <p> "your withdraw mount is: " {withdraw_amount}</p>
                     

            
            /* -------------------------------------------------------
             * Show transaction result (success)
             * -----------------------------------------------------*/
                        
            <Show
                when=move || matches!(send_tx.value().get(), Some(Ok(_)))
            >
                {move || {
                    let sig = match send_tx.value().get() {
                        Some(Ok(sig)) => sig,
                        _ => unreachable!("Show rendered but no Ok result"),
                    };

                    view! {
                        <p class="success">
                            "Transaction sent: " {sig.to_string()}
                        </p>
                    }
                }}
            </Show>

            /* -------------------------------------------------------
             * Show transaction result (Failed)
             * -----------------------------------------------------*/

            <Show
                when=move || matches!(send_tx.value().get(), Some(Err(_)))
            >
                {move || {
                    let err = send_tx
                        .value()
                        .get()
                        .and_then(|v| v.err());

                    view! {
                        <p class="error">
                            "Transaction failed: "
                            {err.map(|e| format!("{:?}", e)).unwrap_or_default()}
                        </p>
                    }
                }}
            </Show>            
            
        </div>
    }

    
}
