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
    output::row("Difficulty", format_difficulty(info.difficulty));
    output::row(
        "Verification progress",
        format!("{:.2}%", info.verification_progress * 100.0),
    );
    output::footer();

    Ok(())
}

/// Regtest difficulty is ~4.66e-10, which reads better in scientific
/// notation; anything of ordinary size prints as a plain number.
fn format_difficulty(difficulty: f64) -> String {
    if difficulty != 0.0 && difficulty.abs() < 0.001 {
        format!("{difficulty:.6e}")
    } else {
        format!("{difficulty}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiny_difficulty_uses_scientific_notation() {
        assert_eq!(format_difficulty(4.656542373906925e-10), "4.656542e-10");
    }

    #[test]
    fn ordinary_difficulty_prints_plainly() {
        assert_eq!(format_difficulty(1.0), "1");
    }
}
