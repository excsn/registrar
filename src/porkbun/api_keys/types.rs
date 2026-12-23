//! Contains all serde structs for the Porkbun API key endpoints.

use crate::redact::Redacted;
use crate::porkbun::lenient;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Options for asking a user for an API key.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyRequestOptions<'a> {
  /// The app name the user sees.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub name: Option<&'a str>,
  /// The PKCE challenge.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub code_challenge: Option<&'a str>,
  /// "S256".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub code_challenge_method: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sandbox: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub return_url: Option<&'a str>,
  /// Any of "read", "dns", "domains", "email", "hosting", "purchase", "funding" and "account".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub scopes: Option<Vec<&'a str>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub domains: Option<Vec<&'a str>>,
}

/// A started request for an API key.
///
/// `Debug` hides the token and the URL that carries it.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyRequest {
  pub request_token: String,
  pub auth_url: Option<String>,
  pub expiration: Option<String>,
  pub delivery_mode: Option<String>,
  pub message: Option<String>,
  #[serde(default)]
  pub domains: Vec<String>,
}

impl fmt::Debug for ApiKeyRequest {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("ApiKeyRequest")
      .field("request_token", &Redacted)
      .field("auth_url", &Redacted)
      .field("expiration", &self.expiration)
      .field("delivery_mode", &self.delivery_mode)
      .field("message", &self.message)
      .field("domains", &self.domains)
      .finish()
  }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RetrieveBody<'a> {
  pub request_token: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub code_verifier: Option<&'a str>,
}

/// The state of a requested API key.
///
/// `Debug` hides both keys.
#[derive(Deserialize, Clone)]
pub struct ApiKeyGrant {
  /// "SUCCESS" or "PENDING".
  pub status: String,
  pub apikey: Option<String>,
  pub secretapikey: Option<String>,
  pub message: Option<String>,
  #[serde(default)]
  pub scopes: Vec<String>,
  #[serde(default)]
  pub domains: Vec<String>,
}

impl fmt::Debug for ApiKeyGrant {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("ApiKeyGrant")
      .field("status", &self.status)
      .field("apikey", &self.apikey.as_ref().map(|_| Redacted))
      .field("secretapikey", &self.secretapikey.as_ref().map(|_| Redacted))
      .field("message", &self.message)
      .field("scopes", &self.scopes)
      .field("domains", &self.domains)
      .finish()
  }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClaimBody<'a> {
  pub share_token: &'a str,
}

/// A key claimed from a share.
///
/// `Debug` hides both keys.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyClaim {
  pub apikey: String,
  pub secretapikey: String,
  pub domain: Option<String>,
  pub permissions: Option<String>,
  pub message: Option<String>,
  pub access_until: Option<String>,
}

impl fmt::Debug for ApiKeyClaim {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("ApiKeyClaim")
      .field("apikey", &Redacted)
      .field("secretapikey", &Redacted)
      .field("domain", &self.domain)
      .field("permissions", &self.permissions)
      .field("message", &self.message)
      .field("access_until", &self.access_until)
      .finish()
  }
}

#[derive(Serialize)]
pub(crate) struct RevokeBody {
  pub confirm: &'static str,
}

/// The key that was revoked.
#[derive(Deserialize, Debug, Clone)]
pub struct ApiKeyRevocation {
  pub message: Option<String>,
}

/// Options for sharing a domain.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyShareOptions<'a> {
  pub domain: &'a str,
  pub shared_with: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub claim_hours: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub access_hours: Option<u32>,
}

/// The response after sharing a domain.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyShareResponse {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub share_id: Option<i64>,
  pub domain: Option<String>,
  pub shared_with: Option<String>,
  /// Where the account owner approves the share.
  pub approve_url: Option<String>,
  pub expires: Option<String>,
  pub message: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub access_hours: Option<u32>,
}

/// A share of one domain.
///
/// `Debug` hides the share code and the links that carry it.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyShare {
  #[serde(deserialize_with = "lenient::number")]
  pub id: i64,
  pub domain: Option<String>,
  pub shared_with: Option<String>,
  pub permissions: Option<String>,
  /// "PENDING", "ACTIVE", "CLAIMED", "REVOKED" or "EXPIRED".
  pub status: Option<String>,
  pub created: Option<String>,
  pub expires: Option<String>,
  pub approved: Option<String>,
  pub claimed: Option<String>,
  pub claimed_via: Option<String>,
  pub share_url: Option<String>,
  pub qr_code_url: Option<String>,
  pub share_code: Option<String>,
  pub handoff_prompt: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub access_hours: Option<u32>,
  pub access_until: Option<String>,
}

impl fmt::Debug for ApiKeyShare {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("ApiKeyShare")
      .field("id", &self.id)
      .field("domain", &self.domain)
      .field("shared_with", &self.shared_with)
      .field("permissions", &self.permissions)
      .field("status", &self.status)
      .field("expires", &self.expires)
      .field("access_until", &self.access_until)
      .finish_non_exhaustive()
  }
}

#[derive(Deserialize)]
pub(crate) struct ListSharesResponse {
  #[serde(default)]
  pub shares: Vec<ApiKeyShare>,
}

#[derive(Serialize)]
pub(crate) struct RevokeShareBody {
  pub id: i64,
}
