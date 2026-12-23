//! Contains top-level and shared data structures for the Porkbun API.

use super::lenient;
use crate::redact::Redacted;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fmt};

/// Authentication credentials required for most API calls.
///
/// `Debug` hides both keys.
#[derive(Serialize, Clone)]
pub struct Auth {
  pub secretapikey: String,
  pub apikey: String,
}

impl fmt::Debug for Auth {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Auth")
      .field("secretapikey", &Redacted)
      .field("apikey", &Redacted)
      .finish()
  }
}

/// A generic response indicating the status of an operation.
/// Used by many endpoints that don't return additional data upon success.
#[derive(Deserialize, Debug, Clone)]
pub struct StatusResponse {
  pub status: String,
  #[serde(default)]
  pub message: Option<String>,
  /// The machine-readable error code.
  #[serde(default)]
  pub code: Option<String>,
  #[serde(default)]
  pub warnings: Vec<String>,
}

/// The response for a successful ping request.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PingResponse {
  pub status: String,
  #[serde(rename = "yourIp")]
  pub your_ip: String,
  pub credentials_valid: Option<bool>,
  /// The account name.
  pub account: Option<String>,
  /// What the API key may do.
  #[serde(default)]
  pub scopes: Vec<String>,
  /// The domains the API key is limited to.
  #[serde(default)]
  pub domains: Vec<String>,
}

/// The caller's address as Porkbun sees it.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct IpResponse {
  pub your_ip: String,
  pub x_forwarded_for: Option<String>,
}

/// A discount on a TLD.
#[derive(Deserialize, Debug, Clone)]
pub struct Coupon {
  pub code: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub max_per_user: Option<i64>,
  /// "yes" or "no".
  pub first_year_only: Option<String>,
  /// `amount` is in US dollars when this is "amount".
  #[serde(rename = "type")]
  pub r#type: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub amount: Option<f64>,
}

/// How a purchase is paid for. The default uses the account credit.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Payment<'a> {
  /// "usdc" or "card".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub pay_with: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub usdc_checkout_id: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub card_payment_id: Option<&'a str>,
}

#[derive(Serialize)]
pub(crate) struct Empty {}

/// The outcome every response may carry.
#[derive(Deserialize)]
pub(crate) struct Envelope {
  pub status: Option<String>,
  pub message: Option<String>,
}

/// The machine-readable name of an error, such as "INVALID_DOMAIN".
#[derive(Deserialize)]
pub(crate) struct ErrorCode {
  pub code: Option<String>,
}

/// A request body with the credentials beside its own fields.
#[derive(Serialize)]
pub(crate) struct Authed<'a, B: Serialize + ?Sized> {
  #[serde(flatten)]
  pub auth: &'a Auth,
  #[serde(flatten)]
  pub body: &'a B,
}

/// A purchase that accepts Porkbun's terms.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Agreed<'a, B: Serialize + ?Sized> {
  pub agree_to_terms: &'static str,
  #[serde(flatten)]
  pub body: &'a B,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DryRun<'a, B: Serialize + ?Sized> {
  pub dry_run: bool,
  #[serde(flatten)]
  pub body: &'a B,
}

/// What a write would do. Porkbun documents only the fields of domain orders, so the rest are in `details`.
///
/// `Debug` names the fields in `details` without their values.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DryRunPreview {
  pub would_succeed: Option<bool>,
  pub message: Option<String>,
  #[serde(flatten)]
  pub details: HashMap<String, serde_json::Value>,
}

impl fmt::Debug for DryRunPreview {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("DryRunPreview")
      .field("would_succeed", &self.would_succeed)
      .field("message", &self.message)
      .field("details", &self.details.keys())
      .finish()
  }
}

pub(crate) fn push_query<T: ToString>(query: &mut Vec<(&'static str, String)>, name: &'static str, value: Option<T>) {
  if let Some(value) = value {
    query.push((name, value.to_string()));
  }
}

/// Represents the TLD pricing information.
#[derive(Deserialize, Debug, Clone)]
pub struct TldPricing {
  pub registration: String,
  pub renewal: String,
  pub transfer: String,
  #[serde(default, rename = "specialType")]
  pub special_type: Option<String>,
  /// Keyed by order type, such as "registration".
  #[serde(default, deserialize_with = "lenient::map")]
  pub coupons: HashMap<String, Coupon>,
}

/// The response containing pricing for all supported TLDs.
/// The `pricing` field is a map where keys are the TLD (e.g., "com").
#[derive(Deserialize, Debug, Clone)]
pub struct PricingResponse {
  pub status: String,
  pub pricing: HashMap<String, TldPricing>,
  /// The requested TLDs Porkbun does not sell.
  #[serde(default)]
  pub unsupported: Vec<String>,
}