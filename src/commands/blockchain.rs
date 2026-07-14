//! `blockchain-info` — a typed view over `getblockchaininfo`.

use serde::Deserialize;

use crate::error::AppError;
use crate::output;
use crate::rpc::RpcClient;

/// The subset of the `getblockchaininfo` response this command displays.
/// Unknown fields in the node's answer are simply ignored by serde.
#[derive(Debug, Deserialize)]
pub struct BlockchainInfo {
    pub chain: String,
    pub blocks: u64,
    pub headers: u64,
    pub difficulty: f64,
    #[serde(rename = "verificationprogress")]
    pub verification_progress: f64,
}

pub async fn info(client: &RpcClient) -> Result<(), AppError> {
    let info: BlockchainInfo = client.call("getblockchaininfo", vec![]).await?;

    output::header("Blockchain");
    output::row("Chain", &info.chain);
    output::row("Blocks", info.blocks);
    output::row("Headers", info.headers);
    output::row("Difficulty", info.difficulty);
    output::row(
        "Verification progress",
        format!("{:.2}%", info.verification_progress * 100.0),
    );
    output::footer();

    Ok(())
}
