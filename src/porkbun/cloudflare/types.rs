//! Contains all serde structs for the Porkbun Cloudflare endpoints.

use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
pub(crate) struct ConnectBody<'a> {
  pub domains: &'a [&'a str],
}

#[derive(Serialize)]
pub(crate) struct ProxyBody<'a> {
  pub enabled: bool,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub records: Option<&'a [&'a str]>,
}

/// Options for changing zone settings. Unset fields keep their value.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct ZoneSettingsOptions<'a> {
  /// "off", "flexible", "full" or "strict".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub ssl: Option<&'a str>,
  /// "on" or "off".
  #[serde(rename = "always_use_https")]
  #[serde(skip_serializing_if = "Option::is_none")]
  pub always_use_https: Option<&'a str>,
  /// "on" or "off".
  #[serde(rename = "automatic_https_rewrites")]
  #[serde(skip_serializing_if = "Option::is_none")]
  pub automatic_https_rewrites: Option<&'a str>,
  /// "1.0", "1.1", "1.2" or "1.3".
  #[serde(rename = "min_tls_version")]
  #[serde(skip_serializing_if = "Option::is_none")]
  pub min_tls_version: Option<&'a str>,
  /// "on" or "off".
  #[serde(rename = "development_mode")]
  #[serde(skip_serializing_if = "Option::is_none")]
  pub development_mode: Option<&'a str>,
  /// "aggressive", "basic" or "simplified".
  #[serde(rename = "cache_level")]
  #[serde(skip_serializing_if = "Option::is_none")]
  pub cache_level: Option<&'a str>,
}

/// Options for creating or changing a DNS record at Cloudflare.
#[derive(Serialize, Debug, Clone, Default)]
pub struct CloudflareRecordOptions<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub r#type: Option<&'a str>,
  /// The full name, a bare label or "@" for the domain itself.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub name: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub content: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub ttl: Option<i64>,
  /// Required for an MX record.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub priority: Option<i64>,
  /// Only for A, AAAA and CNAME records.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub proxied: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub comment: Option<&'a str>,
  /// The parts of a structured record such as SRV or CAA, in Cloudflare's own format.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub data: Option<Value>,
}
