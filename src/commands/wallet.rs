//! `wallet-info` and `balance` — typed views over `getwalletinfo`
//! and `getbalance`.

use serde::Deserialize;

use crate::error::AppError;
use crate::output;
use crate::rpc::RpcClient;

/// The subset of the `getwalletinfo` response this command displays.
#[derive(Debug, Deserialize)]
pub struct WalletInfo {
    #[serde(rename = "walletname")]
    pub wallet_name: String,
    pub balance: f64,
    pub unconfirmed_balance: f64,
    #[serde(rename = "txcount")]
    pub tx_count: u64,
}

pub async fn info(client: &RpcClient) -> Result<(), AppError> {
    let info: WalletInfo = client.wallet_call("getwalletinfo", vec![]).await?;

    // Bitcoin Core's default wallet has an empty string for a name.
    let name = if info.wallet_name.is_empty() {
        "(default)".to_string()
    } else {
        info.wallet_name.clone()
    };

    output::header("Wallet");
    output::row("Name", name);
    output::row("Balance", format!("{:.8} BTC", info.balance));
    output::row(
        "Unconfirmed",
        format!("{:.8} BTC", info.unconfirmed_balance),
    );
    output::row("Transactions", info.tx_count);
    output::footer();

    Ok(())
}

pub async fn balance(client: &RpcClient) -> Result<(), AppError> {
    let balance: f64 = client.wallet_call("getbalance", vec![]).await?;
    output::value(format!("{balance:.8} BTC"));
    Ok(())
}
