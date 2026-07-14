//! `new-address` — generate a receiving address via `getnewaddress`.

use serde_json::Value;

use crate::error::AppError;
use crate::output;
use crate::rpc::RpcClient;

pub async fn new_address(
    client: &RpcClient,
    label: Option<String>,
    address_type: Option<String>,
) -> Result<(), AppError> {
    let params = build_params(label, address_type);
    let address: String = client.wallet_call("getnewaddress", params).await?;
    output::value(address);
    Ok(())
}

/// `getnewaddress` takes positional parameters `[label, address_type]`,
/// so passing a type requires a label placeholder ("" = no label).
fn build_params(label: Option<String>, address_type: Option<String>) -> Vec<Value> {
    match (label, address_type) {
        (None, None) => vec![],
        (Some(label), None) => vec![label.into()],
        (label, Some(kind)) => vec![label.unwrap_or_default().into(), kind.into()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_options_means_no_params() {
        assert!(build_params(None, None).is_empty());
    }

    #[test]
    fn label_only() {
        assert_eq!(
            build_params(Some("tips".into()), None),
            vec![Value::from("tips")]
        );
    }

    #[test]
    fn type_without_label_inserts_placeholder() {
        assert_eq!(
            build_params(None, Some("bech32m".into())),
            vec![Value::from(""), Value::from("bech32m")]
        );
    }

    #[test]
    fn label_and_type_keep_their_order() {
        assert_eq!(
            build_params(Some("tips".into()), Some("legacy".into())),
            vec![Value::from("tips"), Value::from("legacy")]
        );
    }
}
