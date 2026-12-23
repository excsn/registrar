//! Contains all serde structs for the Name.com Core API Domain endpoints.

use crate::{
  name_com::types::{Page, push_query},
  redact::Redacted,
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fmt};

pub use crate::name_com::types::{Contact, Contacts};

/// Represents a single domain in a Name.com account.
/// This is used as a response payload from most domain endpoints.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Domain {
  pub domain_name: String,
  pub create_date: String,
  pub expire_date: String,
  pub autorenew_enabled: bool,
  pub locked: bool,
  pub privacy_enabled: bool,
  #[serde(default)]
  pub contacts: Contacts,
  #[serde(default)]
  pub nameservers: Vec<String>,
  pub renewal_price: Option<f64>,
  /// The locks in force, such as "TransferLock".
  #[serde(default)]
  pub locks: Vec<String>,
  pub transfer_lock_expires_at: Option<String>,
}

/// Filters for listing domains. The default matches every domain.
///
/// Dates are `YYYY-MM-DD`.
#[derive(Debug, Clone, Default)]
pub struct ListDomainsOptions<'a> {
  pub sort: Option<&'a str>,
  /// "asc" or "desc".
  pub dir: Option<&'a str>,
  pub domain_name: Option<&'a str>,
  pub tld: Option<&'a str>,
  pub locked: Option<bool>,
  pub create_date: Option<&'a str>,
  pub create_date_start: Option<&'a str>,
  pub create_date_end: Option<&'a str>,
  pub expire_date: Option<&'a str>,
  pub expire_date_start: Option<&'a str>,
  pub expire_date_end: Option<&'a str>,
  pub privacy_enabled: Option<bool>,
  pub is_premium: Option<bool>,
  pub autorenew_enabled: Option<bool>,
  pub order_id: Option<i32>,
  pub include_renewal_price: Option<bool>,
}

impl ListDomainsOptions<'_> {
  pub(crate) fn query(&self) -> Vec<(&'static str, String)> {
    let mut query = Vec::new();
    push_query(&mut query, "sort", self.sort);
    push_query(&mut query, "dir", self.dir);
    push_query(&mut query, "domainName", self.domain_name);
    push_query(&mut query, "tld", self.tld);
    push_query(&mut query, "locked", self.locked);
    push_query(&mut query, "createDate", self.create_date);
    push_query(&mut query, "createDateStart", self.create_date_start);
    push_query(&mut query, "createDateEnd", self.create_date_end);
    push_query(&mut query, "expireDate", self.expire_date);
    push_query(&mut query, "expireDateStart", self.expire_date_start);
    push_query(&mut query, "expireDateEnd", self.expire_date_end);
    push_query(&mut query, "privacyEnabled", self.privacy_enabled);
    push_query(&mut query, "isPremium", self.is_premium);
    push_query(&mut query, "autorenewEnabled", self.autorenew_enabled);
    push_query(&mut query, "orderId", self.order_id);
    push_query(&mut query, "includeRenewalPrice", self.include_renewal_price);
    query
  }
}

/// Represents the response from a ListDomains request.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListDomainsResponse {
  #[serde(default)]
  pub domains: Vec<Domain>,
  pub next_page: Option<i32>,
}

impl Page for ListDomainsResponse {
  type Item = Domain;
  fn into_parts(self) -> (Vec<Domain>, Option<i32>) {
    (self.domains, self.next_page)
  }
}

/// The domain to register.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct DomainCreatePayload<'a> {
  pub domain_name: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub autorenew_enabled: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub locked: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub privacy_enabled: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub nameservers: Option<Vec<&'a str>>,
  /// The account's default contacts are used when this is `None`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub contacts: Option<Contacts>,
}

/// A trademark claim the customer has accepted, from `DomainInfoClient::claims`.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct DomainClaimsAcceptance<'a> {
  pub claim_id: &'a str,
  pub not_before: &'a str,
  pub not_after: &'a str,
}

/// The request body for registering a domain.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct CreateDomainRequest<'a> {
  pub domain: DomainCreatePayload<'a>,
  /// Required for a premium domain.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub purchase_price: Option<f64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub purchase_type: Option<&'a str>,
  /// The fields named by `DomainInfoClient::requirements`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub tld_requirements: Option<HashMap<&'a str, &'a str>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub claims: Option<DomainClaimsAcceptance<'a>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub years: Option<i32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub promo_code: Option<&'a str>,
}

/// The response after successfully creating a domain.
#[derive(Deserialize, Debug, Clone)]
pub struct CreateDomainResponse {
  pub domain: Domain,
  pub order: i32,
  #[serde(rename = "totalPaid")]
  pub total_paid: f64,
}

/// Request body for updating a domain's lock/autorenew/privacy status.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDomainPayload {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub autorenew_enabled: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub locked: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub privacy_enabled: Option<bool>,
}

/// Request body for setting nameservers for a domain.
#[derive(Serialize, Debug, Clone)]
pub(crate) struct SetNameserversRequest {
  pub nameservers: Vec<String>,
}

/// Response for a GetAuthCode request.
///
/// `Debug` hides the code.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GetAuthCodeResponse {
  pub auth_code: String,
}

impl fmt::Debug for GetAuthCodeResponse {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("GetAuthCodeResponse")
      .field("auth_code", &Redacted)
      .finish()
  }
}

/// Request body for checking the availability of one or more domain names.
#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CheckAvailabilityRequest<'a> {
  pub domain_names: Vec<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub purchase_type: Option<&'a str>,
}

/// The result of an availability check for a single domain.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AvailabilityResult {
  pub domain_name: String,
  #[serde(default)]
  pub purchasable: bool,
  #[serde(default)]
  pub premium: bool,
  #[serde(default)]
  pub purchase_price: f64,
  #[serde(default)]
  pub purchase_type: String,
  #[serde(default)]
  pub renewal_price: f64,
  #[serde(default)]
  pub sld: String,
  #[serde(default)]
  pub tld: String,
  /// Why the domain cannot be bought.
  pub reason: Option<String>,
}

/// The response from a domain availability check.
#[derive(Deserialize, Debug, Clone)]
pub struct CheckAvailabilityResponse {
  #[serde(default)]
  pub results: Vec<AvailabilityResult>,
}


/// The request body for searching domain suggestions.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct SearchPayload<'a> {
  pub keyword: &'a str,
  /// How long the search may take, in milliseconds.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub timeout: Option<i32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub tld_filter: Option<Vec<&'a str>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub purchase_type: Option<&'a str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ZoneCheckRequest<'a> {
  pub domain_names: &'a [&'a str],
}

/// The result of a zone check for a single domain.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ZoneCheckResult {
  pub domain_name: String,
  /// `None` when the zone file cannot tell.
  pub available: Option<bool>,
}

/// The response from a zone check.
#[derive(Deserialize, Debug, Clone)]
pub struct ZoneCheckResponse {
  pub results: Vec<ZoneCheckResult>,
  pub total: i32,
  /// How many invalid names were left out.
  pub removed: Option<i32>,
}

/// A domain's prices in US dollars.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DomainPricing {
  pub premium: bool,
  pub purchase_price: Option<f64>,
  pub renewal_price: Option<f64>,
  pub transfer_price: Option<f64>,
}

/// The request body for buying a renewal or WHOIS privacy.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct PurchasePayload {
  /// Required when renewing a premium domain.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub purchase_price: Option<f64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub years: Option<i32>,
}

/// The response after buying a renewal or WHOIS privacy.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseResponse {
  pub domain: Option<Domain>,
  pub order: Option<i32>,
  pub total_paid: Option<f64>,
}

#[derive(Serialize)]
pub(crate) struct SetContactsRequest<'a> {
  pub contacts: &'a Contacts,
}
