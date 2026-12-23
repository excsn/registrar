//! Contains all serde structs for the Porkbun endpoints that cover more than one domain.

use crate::porkbun::{domain::types::DomainAvailability, lenient};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// Filters for listing domains. The default matches every domain.
///
/// Dates are `YYYY-MM-DD`.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct ListDomainsOptions<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub start: Option<u64>,
  /// "yes" or "no".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub include_labels: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub domain: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub name_contains: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub expiring_within_days: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub added_after: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub added_before: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub created_after: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub created_before: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub expires_after: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub expires_before: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub tlds: Option<Vec<&'a str>>,
  /// "yes" or "no".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub auto_renew: Option<&'a str>,
  /// "yes" or "no".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub api_access: Option<&'a str>,
  /// "domain", "tld", "create_date", "added_date" or "expire_date".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sort_name: Option<&'a str>,
  /// "asc" or "desc".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sort_direction: Option<&'a str>,
}

#[derive(Serialize)]
pub(crate) struct DomainsBody<'a> {
  pub domains: &'a [&'a str],
}

/// The result of checking several domains.
#[derive(Deserialize, Debug, Clone)]
pub struct BulkCheckResponse {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub checked: Option<u64>,
  /// Keyed by domain name.
  #[serde(default, deserialize_with = "lenient::map")]
  pub domains: HashMap<String, DomainAvailability>,
  /// Domains whose registry did not answer.
  #[serde(default)]
  pub unresolved: Vec<String>,
  /// Rejected names. Porkbun does not document the shape of an entry.
  #[serde(default)]
  pub invalid: Vec<Value>,
}

#[derive(Serialize)]
pub(crate) struct AutoRenewBody<'a> {
  pub status: &'static str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub domains: Option<&'a [&'a str]>,
}

/// The outcome for one domain.
#[derive(Deserialize, Debug, Clone)]
pub struct AutoRenewResult {
  pub status: String,
  pub message: Option<String>,
}

/// The response after changing automatic renewal.
#[derive(Deserialize, Debug, Clone)]
pub struct AutoRenewResponse {
  /// Keyed by domain name.
  #[serde(default, deserialize_with = "lenient::map")]
  pub results: HashMap<String, AutoRenewResult>,
}

/// A transfer into the account.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Transfer {
  pub domain: String,
  /// Such as "PENDINGTRANSFER" or "DONE".
  pub status: String,
  pub status_description: Option<String>,
  pub transfer_date: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub order_id: Option<i64>,
}

#[derive(Deserialize)]
pub(crate) struct TransferListResponse {
  #[serde(default)]
  pub transfers: Vec<Transfer>,
}

/// What a TLD requires to register a domain.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RegistrationRequirements {
  pub tld: Option<String>,
  pub api_registerable: Option<bool>,
  pub not_api_registerable_reason: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub registration_duration_years: Option<u32>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub max_registration_years: Option<u32>,
  pub whois_privacy_supported: Option<bool>,
  pub requires_validated_address: Option<bool>,
  pub registrant_only: Option<bool>,
  /// A JSON Schema for the registration request.
  pub request_schema: Option<Value>,
  /// The registry's own fields, which differ by TLD.
  pub registry_requirements: Option<Value>,
}
