use clap::{Parser, Subcommand};

use crate::config::Config;

/// A command-line client for a Bitcoin Core node's JSON-RPC interface.
#[derive(Parser)]
#[command(name = "btc-cli", version, about)]
pub struct Cli {
    #[command(flatten)]
    pub config: Config,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Show the chain, block count, headers, difficulty and sync progress
    BlockchainInfo,

    /// Show the wallet's name, balances and transaction count
    WalletInfo,

    /// Print the wallet's confirmed balance in BTC
    Balance,

    /// Generate and print a new receiving address
    NewAddress {
        /// Attach a label to the new address
        #[arg(long)]
        label: Option<String>,

        /// Address type: legacy, p2sh-segwit, bech32 or bech32m
        #[arg(long = "type", value_name = "TYPE")]
        address_type: Option<String>,
    },

    /// Call any Bitcoin Core RPC method, e.g. `rpc getblockhash 200`
    Rpc {
        /// RPC method name, e.g. getblockcount
        method: String,

        /// Method arguments; numbers, booleans and JSON are auto-detected
        #[arg(allow_hyphen_values = true)]
        params: Vec<String>,
    },
}
