use clap::Args;

/// Connection settings for the Bitcoin Core JSON-RPC interface.
///
/// Every field can be supplied as a command-line flag or an environment
/// variable (flags take precedence). A `.env` file in the working directory
/// is loaded at startup, so credentials never have to be hardcoded.
#[derive(Args, Debug, Clone)]
pub struct Config {
    /// Bitcoin Core RPC endpoint
    #[arg(
        long,
        env = "BITCOIN_RPC_URL",
        default_value = "http://127.0.0.1:18443",
        value_name = "URL"
    )]
    pub rpc_url: String,

    /// RPC username (in Polar: node -> Connect tab)
    #[arg(long, env = "BITCOIN_RPC_USER", value_name = "USER")]
    pub rpc_user: String,

    /// RPC password (in Polar: node -> Connect tab)
    #[arg(
        long,
        env = "BITCOIN_RPC_PASSWORD",
        hide_env_values = true,
        value_name = "PASSWORD"
    )]
    pub rpc_password: String,

    /// Wallet to use for wallet commands (optional when the node
    /// has exactly one wallet loaded)
    #[arg(long, env = "BITCOIN_RPC_WALLET", value_name = "NAME")]
    pub wallet: Option<String>,
}
