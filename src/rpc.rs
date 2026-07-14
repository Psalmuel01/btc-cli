use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::config::Config;
use crate::error::{AppError, RpcError};

/// A minimal async JSON-RPC client for Bitcoin Core.
///
/// Every call is an HTTP POST with basic auth and a body such as
/// `{"jsonrpc":"1.0","id":"btc-cli","method":"getblockcount","params":[]}`.
/// The response's `result` field is deserialized into the caller's type,
/// and its `error` field (if set) is surfaced as [`AppError::Rpc`].
pub struct RpcClient {
    http: reqwest::Client,
    node_url: String,
    wallet_url: String,
    user: String,
    password: String,
}

/// The envelope Bitcoin Core wraps every response in.
#[derive(serde::Deserialize)]
struct RpcResponse {
    result: Option<Value>,
    error: Option<RpcError>,
}

impl RpcClient {
    pub fn new(config: &Config) -> Self {
        let node_url = config.rpc_url.trim_end_matches('/').to_string();

        // Wallet calls go to /wallet/<name> so they keep working when the
        // node has several wallets loaded. With no wallet configured we use
        // the base URL, which Bitcoin Core accepts as long as exactly one
        // wallet is loaded.
        let wallet_url = match &config.wallet {
            Some(name) => format!("{node_url}/wallet/{name}"),
            None => node_url.clone(),
        };

        Self {
            http: reqwest::Client::new(),
            node_url,
            wallet_url,
            user: config.rpc_user.clone(),
            password: config.rpc_password.clone(),
        }
    }

    /// Call a node-level method, e.g. `getblockchaininfo`.
    pub async fn call<T: DeserializeOwned>(
        &self,
        method: &str,
        params: Vec<Value>,
    ) -> Result<T, AppError> {
        self.call_at(&self.node_url, method, params).await
    }

    /// Call a method on the configured wallet's endpoint, e.g. `getbalance`.
    pub async fn wallet_call<T: DeserializeOwned>(
        &self,
        method: &str,
        params: Vec<Value>,
    ) -> Result<T, AppError> {
        self.call_at(&self.wallet_url, method, params).await
    }

    async fn call_at<T: DeserializeOwned>(
        &self,
        url: &str,
        method: &str,
        params: Vec<Value>,
    ) -> Result<T, AppError> {
        let body = serde_json::json!({
            "jsonrpc": "1.0",
            "id": "btc-cli",
            "method": method,
            "params": params,
        });

        let response = self
            .http
            .post(url)
            .basic_auth(&self.user, Some(&self.password))
            .json(&body)
            .send()
            .await
            .map_err(|err| AppError::Connection {
                url: url.to_string(),
                reason: root_cause(&err),
            })?;

        if response.status() == reqwest::StatusCode::UNAUTHORIZED {
            return Err(AppError::InvalidCredentials);
        }

        // Bitcoin Core reports RPC failures with non-2xx statuses *and* a
        // JSON body describing the error, so parse the body before deciding.
        let text = response
            .text()
            .await
            .map_err(|err| AppError::InvalidResponse(err.to_string()))?;

        let envelope: RpcResponse = serde_json::from_str(&text)
            .map_err(|_| AppError::InvalidResponse(preview(&text)))?;

        if let Some(rpc_err) = envelope.error {
            return Err(rpc_err.into());
        }

        serde_json::from_value(envelope.result.unwrap_or(Value::Null))
            .map_err(|err| AppError::InvalidResponse(err.to_string()))
    }
}

/// Walk an error's source chain to its root cause, which for reqwest is the
/// readable part ("Connection refused" rather than "error sending request").
fn root_cause(err: &dyn std::error::Error) -> String {
    let mut cause: &dyn std::error::Error = err;
    while let Some(source) = cause.source() {
        cause = source;
    }
    cause.to_string()
}

/// First line of a non-JSON body, shortened for display.
fn preview(text: &str) -> String {
    let line = text.lines().next().unwrap_or("").trim();
    if line.is_empty() {
        "empty body".to_string()
    } else {
        line.chars().take(120).collect()
    }
}
