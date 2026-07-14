mod cli;
mod commands;
mod config;
mod error;
mod output;
mod rpc;

use clap::Parser;
use colored::Colorize;

use cli::{Cli, Command};
use error::AppError;
use rpc::RpcClient;

#[tokio::main]
async fn main() {
    // Pick up credentials from a local `.env` file, if one exists.
    dotenvy::dotenv().ok();

    let cli = Cli::parse();

    if let Err(err) = run(cli).await {
        eprintln!("{} {err}", "error:".red().bold());
        std::process::exit(1);
    }
}

async fn run(cli: Cli) -> Result<(), AppError> {
    let client = RpcClient::new(&cli.config);

    match cli.command {
        Command::BlockchainInfo => commands::blockchain::info(&client).await,
        Command::WalletInfo => commands::wallet::info(&client).await,
        Command::Balance => commands::wallet::balance(&client).await,
        Command::NewAddress {
            label,
            address_type,
        } => commands::address::new_address(&client, label, address_type).await,
        Command::Rpc { method, params } => commands::rpc::call(&client, &method, &params).await,
    }
}
