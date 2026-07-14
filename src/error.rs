use thiserror::Error;

/// Every error the application can surface to the user.
///
/// Each variant carries a human-readable message and, where it helps,
/// a hint about the most likely fix. `main` prints these and exits
/// with a non-zero status — the application never panics on bad input,
/// bad credentials or an unreachable node.
#[derive(Debug, Error)]
pub enum AppError {
    /// The node could not be reached at all (node not running, wrong URL or port).
    #[error(
        "could not connect to Bitcoin Core at {url} ({reason})\n  \
         hint: is the node running? Check that the RPC URL and port match \
         the node's Connect tab in Polar."
    )]
    Connection { url: String, reason: String },

    /// The node rejected the RPC username/password (HTTP 401).
    #[error(
        "authentication failed: the node rejected the RPC username or password\n  \
         hint: copy the credentials from the node's Connect tab in Polar."
    )]
    InvalidCredentials,

    /// The node answered with a JSON-RPC error object
    /// (unknown method, bad parameters, missing wallet, ...).
    #[error("{0}")]
    Rpc(RpcError),

    /// The node answered, but not with valid JSON-RPC.
    #[error("unexpected response from the node: {0}")]
    InvalidResponse(String),
}

impl From<RpcError> for AppError {
    fn from(err: RpcError) -> Self {
        AppError::Rpc(err)
    }
}

/// A JSON-RPC error object as returned by Bitcoin Core, e.g.
/// `{"code": -18, "message": "Requested wallet does not exist or is not loaded"}`.
#[derive(Debug, serde::Deserialize)]
pub struct RpcError {
    pub code: i64,
    pub message: String,
}

impl RpcError {
    /// Extra guidance for the error codes users are most likely to hit.
    /// Codes are defined in Bitcoin Core's `src/rpc/protocol.h`.
    fn hint(&self) -> Option<&'static str> {
        match self.code {
            -32601 => Some("this RPC method does not exist — check the spelling (try `rpc help`)"),
            -18 => Some("no wallet with that name is loaded — create one or pass --wallet <name>"),
            -19 => Some("several wallets are loaded — tell the CLI which one with --wallet <name>"),
            -1 | -3 | -5 | -8 => {
                Some("check the number, order and types of the arguments (try `rpc help <method>`)")
            }
            _ => None,
        }
    }
}

impl std::fmt::Display for RpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RPC error {}: {}", self.code, self.message)?;
        if let Some(hint) = self.hint() {
            write!(f, "\n  hint: {hint}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_method_gets_a_hint() {
        let err = RpcError {
            code: -32601,
            message: "Method not found".into(),
        };
        let shown = err.to_string();
        assert!(shown.contains("RPC error -32601"));
        assert!(shown.contains("hint:"));
    }

    #[test]
    fn unrecognised_codes_have_no_hint() {
        let err = RpcError {
            code: -999,
            message: "something odd".into(),
        };
        assert!(!err.to_string().contains("hint:"));
    }
}
