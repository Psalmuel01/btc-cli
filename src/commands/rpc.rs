//! `rpc` — call any Bitcoin Core RPC method with arbitrary arguments.

use serde_json::Value;

use crate::error::AppError;
use crate::output;
use crate::rpc::RpcClient;

pub async fn call(client: &RpcClient, method: &str, args: &[String]) -> Result<(), AppError> {
    let params: Vec<Value> = args.iter().map(|arg| parse_param(arg)).collect();

    // Route through the wallet endpoint: wallet methods need it, and
    // node-level methods are accepted there too.
    let result: Value = client.wallet_call(method, params).await?;

    match result {
        // Bare strings (a block hash, an address) print without quotes.
        Value::String(text) => output::value(text),
        other => println!(
            "{}",
            serde_json::to_string_pretty(&other).unwrap_or_else(|_| other.to_string())
        ),
    }

    Ok(())
}

/// Interpret a raw CLI argument as JSON when possible, otherwise as a string.
///
/// `200` becomes a number, `true` a boolean, `[1,2]` an array — while a
/// block hash or address (invalid JSON) stays a plain string. This mirrors
/// how `bitcoin-cli` treats its arguments.
fn parse_param(arg: &str) -> Value {
    serde_json::from_str(arg).unwrap_or_else(|_| Value::String(arg.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_become_json_numbers() {
        assert_eq!(parse_param("200"), Value::from(200));
        assert_eq!(parse_param("0.5"), Value::from(0.5));
    }

    #[test]
    fn booleans_become_json_booleans() {
        assert_eq!(parse_param("true"), Value::from(true));
        assert_eq!(parse_param("false"), Value::from(false));
    }

    #[test]
    fn hashes_and_words_stay_strings() {
        let hash = "3ba3edfd7a7b12b27ac72c3e67768f617fc81bc3888a51323a9fb8aa4b1e5e4a";
        assert_eq!(parse_param(hash), Value::from(hash));
        assert_eq!(parse_param("help"), Value::from("help"));
    }

    #[test]
    fn json_arrays_and_objects_pass_through() {
        assert_eq!(parse_param("[1,2]"), serde_json::json!([1, 2]));
        assert_eq!(parse_param(r#"{"a":1}"#), serde_json::json!({"a": 1}));
    }
}
