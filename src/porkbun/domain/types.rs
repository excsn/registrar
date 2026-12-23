//! Contains all serde structs for the Porkbun Domain API endpoints.

use serde::{Deserialize, Serialize};
use crate::{
  porkbun::{lenient, types::Payment},
  redact::Redacted,
};
use serde_json::Value;
use std::{fmt, net::IpAddr};

// --- Nameserver Types ---

/// Request body for updating nameservers.
#[derive(Serialize, Debug, Clone)]
pub(crate) struct NameserverUpdateRequest<'a> {
  #[serde(flatten)]
  pub auth: super::super::types::Auth,
  pub ns: &'a [&'a str],
}

/// Response for a request to get nameservers.
#[derive(Deserialize, Debug, Clone)]
pub struct NameserverListResponse {
  pub status: String,
  pub ns: Vec<String>,
}

// --- Domain Listing Types ---

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DomainListRequest {
  #[serde(flatten)]
  pub auth: super::super::types::Auth,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub start: Option<u64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub include_labels: Option<String>, // "yes" or "no"
}

/// A label associated with a domain.
#[derive(Deserialize, Debug, Clone)]
pub struct Label {
  #[serde(deserialize_with = "lenient::text")]
  pub id: String,
  pub title: String,
  pub color: String,
}

/// Detailed information about a single domain in an account.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DomainInfo {
  pub domain: String,
  pub status: String,
  pub tld: String,
  pub create_date: String,
  pub expire_date: String,
  /// "1" or "0".
  #[serde(default, deserialize_with = "lenient::text")]
  pub security_lock: String,
  /// "1" or "0".
  #[serde(default, deserialize_with = "lenient::text")]
  pub whois_privacy: String,
  /// 1 or 0.
  #[serde(default, deserialize_with = "lenient::flag")]
  pub auto_renew: u8,
  /// 1 or 0.
  #[serde(default, deserialize_with = "lenient::flag")]
  pub not_local: u8,
  /// 1 or 0. API calls that change the domain need 1.
  #[serde(default, deserialize_with = "lenient::flag")]
  pub api_access: u8,
  pub added_date: Option<String>,
  #[serde(default)]
  pub labels: Vec<Label>,
}

/// The response containing a list of domains.
#[derive(Deserialize, Debug, Clone)]
pub struct DomainListResponse {
  pub status: String,
  pub domains: Vec<DomainInfo>,
}

// --- URL Forwarding Types ---

/// A URL forwarding record.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UrlForwardRecord {
  pub id: String,
  pub subdomain: String,
  pub location: String,
  /// "temporary", "permanent" or "masked".
  pub r#type: String,
  /// "301", "302", "307" or "masked". When set on a new forward it replaces `type`.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub redirect_type: Option<String>,
  pub include_path: String,
  pub wildcard: String,
}

/// The response containing a list of URL forwarding records.
#[derive(Deserialize, Debug, Clone)]
pub struct UrlForwardListResponse {
  pub status: String,
  pub forwards: Vec<UrlForwardRecord>,
}

/// Options for creating a new URL forwarding record.
#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UrlForwardCreateRequest<'a> {
  #[serde(flatten)]
  pub auth: super::super::types::Auth,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub subdomain: Option<&'a str>,
  pub location: &'a str,
  pub r#type: &'a str,       // "temporary" or "permanent"
  #[serde(skip_serializing_if = "Option::is_none")]
  pub redirect_type: Option<&'a str>,
  pub include_path: &'a str, // "yes" or "no"
  pub wildcard: &'a str,     // "yes" or "no"
}

// --- Domain Check Types ---

#[derive(Deserialize, Debug, Clone)]
pub struct PriceInfo {
  pub r#type: String,
  pub price: String,
  #[serde(rename = "regularPrice")]
  pub regular_price: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct AdditionalPricing {
  pub renewal: PriceInfo,
  pub transfer: PriceInfo,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DomainAvailability {
  pub avail: String, // "yes" or "no"
  pub r#type: String,
  pub price: String,
  pub first_year_promo: String, // "yes" or "no"
  pub regular_price: String,
  pub premium: String, // "yes" or "no"
  pub additional: AdditionalPricing,
  /// In years.
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub min_duration: Option<u32>,
  pub in_your_account: Option<bool>,
  pub note: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RateLimitInfo {
  #[serde(rename = "TTL", deserialize_with = "lenient::text")]
  pub ttl: String,
  #[serde(deserialize_with = "lenient::text")]
  pub limit: String,
  #[serde(deserialize_with = "lenient::number")]
  pub used: u64,
  pub natural_language: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct DomainCheckResponse {
  pub status: String,
  pub response: DomainAvailability,
  pub limits: RateLimitInfo,
}

// --- Glue Record Types ---

/// Request body for creating or updating a glue record.
#[derive(Serialize, Debug, Clone)]
pub(crate) struct GlueRecordRequest {
  #[serde(flatten)]
  pub auth: super::super::types::Auth,
  pub ips: Vec<IpAddr>,
}

/// Represents the v4 and v6 IPs for a glue record host.
#[derive(Deserialize, Debug, Clone)]
pub struct GlueRecordIps {
  #[serde(default)]
  pub v6: Vec<IpAddr>,
  #[serde(default)]
  pub v4: Vec<IpAddr>,
}

/// The response containing a list of glue records for a domain.
#[derive(Deserialize, Debug, Clone)]
pub struct GlueRecordListResponse {
  pub status: String,
  // The API returns an array of [hostname, ips_object] tuples.
  pub hosts: Vec<(String, GlueRecordIps)>,
}

// --- Registration, Renewal and Transfer Types ---

/// Options for registering a domain.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct RegisterOptions<'a> {
  /// The expected price in US cents, which must match.
  pub cost: i64,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub idn_language: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub whois_privacy: Option<bool>,
  #[serde(flatten)]
  pub payment: Payment<'a>,
}

/// Options for renewing a domain.
#[derive(Serialize, Debug, Clone, Default)]
pub struct RenewOptions<'a> {
  /// The expected price in US cents, which must match.
  pub cost: i64,
  #[serde(flatten)]
  pub payment: Payment<'a>,
}

/// Options for transferring a domain in.
///
/// `Debug` hides the auth code.
#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct TransferOptions<'a> {
  pub auth_code: &'a str,
  /// The expected price in US cents, which must match.
  pub cost: i64,
  /// Waits for `Domain::start_transfer`, so DNS can be set up first.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub hold_for_dns_setup: Option<bool>,
  #[serde(flatten)]
  pub payment: Payment<'a>,
}

impl fmt::Debug for TransferOptions<'_> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("TransferOptions")
      .field("auth_code", &Redacted)
      .field("cost", &self.cost)
      .field("hold_for_dns_setup", &self.hold_for_dns_setup)
      .field("payment", &self.payment)
      .finish()
  }
}

/// The response after registering, renewing or transferring a domain. Amounts are in US cents.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DomainOrder {
  pub domain: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub cost: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub order_id: Option<i64>,
  /// Set after a transfer.
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub transfer_id: Option<i64>,
  /// Set after a renewal.
  pub expiration_date: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub balance: Option<i64>,
  pub message: Option<String>,
  pub request_id: Option<String>,
}

/// What an order would do and cost, without placing it. Amounts are in US cents.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OrderPreview {
  pub would_succeed: bool,
  /// "registration", "renewal" or "transfer".
  pub operation: String,
  pub domain: String,
  pub tld: Option<String>,
  pub premium: Option<bool>,
  /// In years.
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub duration: Option<u32>,
  #[serde(deserialize_with = "lenient::number")]
  pub cost: i64,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub balance: Option<i64>,
  pub sufficient_funds: Option<bool>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub monthly_spend_limit: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub monthly_spend_so_far: Option<i64>,
  pub within_monthly_spend_limit: Option<bool>,
  pub message: Option<String>,
  pub request_id: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct DomainResponse {
  pub domain: DomainInfo,
}

#[derive(Deserialize)]
pub(crate) struct TransferResponse {
  pub transfer: crate::porkbun::domains::types::Transfer,
}

/// The DNS setup of a held transfer.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TransferSetup {
  pub domain: Option<String>,
  /// 1 or 0.
  #[serde(default, deserialize_with = "lenient::flag")]
  pub held: u8,
  /// 1 or 0.
  #[serde(default, deserialize_with = "lenient::flag")]
  pub zone_ready: u8,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub record_count: Option<u64>,
  /// 1 or 0.
  #[serde(default, deserialize_with = "lenient::flag")]
  pub dnssec: u8,
  #[serde(default)]
  pub porkbun_nameservers: Vec<String>,
  /// Porkbun does not document this field's shape.
  pub transfer: Option<Value>,
  /// Porkbun does not document this field's shape.
  pub delegation: Option<Value>,
  /// Porkbun does not document this field's shape.
  pub next_step: Option<Value>,
}

/// The response after preparing DNS for a transfer.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TransferPreparation {
  pub domain: Option<String>,
  pub zone_ready: Option<bool>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub record_count: Option<u64>,
  pub message: Option<String>,
  #[serde(default)]
  pub porkbun_nameservers: Vec<String>,
}

#[derive(Serialize)]
pub(crate) struct StartTransferBody {
  pub force: bool,
}

/// The response after cancelling a transfer.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TransferCancellation {
  pub cancelled: Option<bool>,
  pub previous_status: Option<String>,
  pub transfer_status: Option<String>,
  pub withdrawn_at_registry: Option<bool>,
  pub refunded: Option<bool>,
  /// In US cents.
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub refund_amount: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub order_id: Option<i64>,
  pub message: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AuthCodeBody<'a> {
  pub auth_code: &'a str,
}

/// The response after changing the auth code of a transfer.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TransferAuthCodeUpdate {
  pub auth_code_valid: Option<bool>,
  pub previous_status: Option<String>,
  pub transfer_status: Option<String>,
  pub message: Option<String>,
}

// --- Contact Types ---

/// A contact of a domain.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Contact {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub first_name: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub last_name: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub organization: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub address1: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub address2: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub address3: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub city: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub state: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub postal_code: Option<String>,
  /// The ISO 3166-1 alpha-2 code.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub country: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub phone: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub phone_country_code: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub fax: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub email: Option<String>,
}

/// The contacts of a domain by role.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct Contacts {
  #[serde(default, deserialize_with = "lenient::object", skip_serializing_if = "Option::is_none")]
  pub registrant: Option<Contact>,
  #[serde(default, deserialize_with = "lenient::object", skip_serializing_if = "Option::is_none")]
  pub admin: Option<Contact>,
  #[serde(default, deserialize_with = "lenient::object", skip_serializing_if = "Option::is_none")]
  pub tech: Option<Contact>,
  #[serde(default, deserialize_with = "lenient::object", skip_serializing_if = "Option::is_none")]
  pub billing: Option<Contact>,
}

#[derive(Deserialize)]
pub(crate) struct ContactsResponse {
  #[serde(default, deserialize_with = "lenient::object")]
  pub contacts: Option<Contacts>,
}

/// Options for changing the contacts of a domain. Set `contacts` or `contact`.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpdateContactsOptions<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub contacts: Option<Contacts>,
  /// One contact for every role.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub contact: Option<Contact>,
  /// "accept_suggestion" or "use_as_entered".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub address_validation_choice: Option<&'a str>,
}

/// The response after changing contacts.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UpdateContactsResponse {
  pub message: Option<String>,
  pub registrant_changed: Option<bool>,
}
