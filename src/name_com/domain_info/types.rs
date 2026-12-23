//! Contains all serde structs for the Name.com Core API Domain Info endpoints.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// What a TLD supports.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TldInfo {
  pub tld: String,
  pub cc_tld: bool,
  pub supports_transfer_lock: bool,
  pub supports_dnssec: bool,
  pub supports_premium: bool,
  pub supports_privacy: bool,
  pub supports_internal_transfer: bool,
  pub requires_pre_delegation: bool,
  /// In days.
  pub expiration_grace_period: i32,
  #[serde(default)]
  pub allowed_registration_years: Vec<i32>,
  #[serde(default)]
  pub idn_languages: HashMap<String, String>,
  pub hsts: bool,
  pub min_domain_length: i32,
  pub min_idn_domain_length: Option<i32>,
  pub registry_operator: String,
  /// The purchase types that need a claims check first.
  #[serde(default)]
  pub claims_check_required: Vec<String>,
  pub require_idn_sld: bool,
}

/// Whether a field is mandatory. The API sends a boolean or text.
#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(untagged)]
pub enum Required {
  Always(bool),
  Text(String),
}

/// One choice of an "enum" field.
#[derive(Deserialize, Debug, Clone)]
pub struct RequirementFieldOption {
  pub value: String,
  pub label: Option<String>,
  /// Further fields that apply when this option is chosen.
  pub fields: Option<HashMap<String, RequirementField>>,
}

/// The choices of an "enum" field.
#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum RequirementOptions {
  Detailed(Vec<RequirementFieldOption>),
  Values(Vec<String>),
}

/// One field a registration must or may supply.
#[derive(Deserialize, Debug, Clone)]
pub struct RequirementField {
  pub description: Option<String>,
  /// "string", "notice", "acknowledgement", "enum" or "boolean".
  #[serde(rename = "type")]
  pub r#type: String,
  pub required: Required,
  pub label: Option<String>,
  /// The rule the value must meet, such as "valid_email".
  pub validation: Option<String>,
  pub options: Option<RequirementOptions>,
  pub required_when: Option<String>,
  pub fields: Option<HashMap<String, RequirementField>>,
  /// The exact value to submit for an "acknowledgement".
  pub value: Option<String>,
}

/// A named group of requirement fields.
#[derive(Deserialize, Debug, Clone)]
pub struct RequirementGroup {
  pub description: Option<String>,
  #[serde(default)]
  pub fields: HashMap<String, RequirementField>,
}

/// Everything a TLD requires to register a domain.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TldRequirements {
  pub tld_info: TldInfo,
  /// Keyed by contact role, such as "registrant".
  pub contacts: RequirementGroup,
  /// Keyed by the names `CreateDomainRequest::tld_requirements` takes.
  pub requirements: RequirementGroup,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DomainClaimsRequest<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub purchase_type: Option<&'a str>,
}

/// A trademark a domain may infringe on.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TrademarkClaim {
  pub trademark: String,
  pub holder: String,
  pub jurisdiction: Option<String>,
  pub registration_number: Option<String>,
  pub description: Option<String>,
  pub notice_html: Option<String>,
  pub confidence: Option<f64>,
}

/// The result of a claims check.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DomainClaims {
  pub domain: String,
  #[serde(default)]
  pub claims: Vec<TrademarkClaim>,
  #[serde(default)]
  pub claims_process_active: bool,
  pub claim_id: Option<String>,
  pub not_before: Option<String>,
  pub not_after: Option<String>,
  /// The notice the customer must accept.
  pub claims_notice: Option<String>,
}
