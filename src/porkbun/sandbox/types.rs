//! Contains all serde structs for the Porkbun sandbox endpoints. Amounts are in US cents.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize)]
pub(crate) struct TopupBody {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub amount: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TriggerBody<'a> {
  pub event_type: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub domain: Option<&'a str>,
}

/// The response after a sandbox top-up.
#[derive(Deserialize, Debug, Clone)]
pub struct SandboxTopup {
  pub granted: Option<i64>,
  pub balance: Option<i64>,
  pub display: Option<String>,
}

/// The response after a sandbox reset.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SandboxReset {
  pub domains_cleared: Option<u64>,
  pub balance: Option<i64>,
  pub message: Option<String>,
}

/// The response after sending a sandbox event.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SandboxWebhook {
  pub event: Option<String>,
  /// The event's own data, whose shape depends on the event.
  pub data: Option<Value>,
  pub endpoints_registered: Option<u64>,
  pub message: Option<String>,
}
