//! Contains all serde structs for the Porkbun DNS and DNSSEC API endpoints.

use crate::porkbun::lenient;
use serde::{Deserialize, Serialize};
use serde_json::Value;

// --- DNS Record Types ---

/// Represents a single DNS record returned by the API.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DnsRecord {
  #[serde(deserialize_with = "lenient::text")]
  pub id: String,
  pub name: String,
  #[serde(rename = "type")]
  pub r#type: String,
  pub content: String,
  #[serde(default, deserialize_with = "lenient::text")]
  pub ttl: String,
  /// Empty when the record has no priority.
  #[serde(default, deserialize_with = "lenient::text")]
  pub prio: String,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub notes: Option<String>,
}

/// The response from retrieving a list of DNS records.
#[derive(Deserialize, Debug, Clone)]
pub struct DnsRecordListResponse {
  pub status: String,
  /// "enabled" or "disabled".
  pub cloudflare: Option<String>,
  pub records: Vec<DnsRecord>,
}

/// The public-facing options for creating a new DNS record.
/// This struct is provided by the user to the `create_record` method.
#[derive(Debug, Clone, Default)]
pub struct DnsRecordCreateOptions<'a> {
  pub name: Option<&'a str>, // The subdomain
  pub r#type: &'a str,
  pub content: &'a str,
  pub ttl: Option<&'a str>,
  pub prio: Option<&'a str>,
  pub notes: Option<&'a str>,
}

/// Options for creating a new DNS record.
#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DnsRecordCreateRequest<'a> {
  #[serde(flatten)]
  pub auth: super::super::types::Auth,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub name: Option<&'a str>, // The subdomain
  #[serde(rename = "type")]
  pub r#type: &'a str,
  pub content: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub ttl: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub prio: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub notes: Option<&'a str>,
}

/// The response after successfully creating a DNS record.
#[derive(Deserialize, Debug, Clone)]
pub struct DnsRecordCreateResponse {
  pub status: String,
  #[serde(deserialize_with = "lenient::number")]
  pub id: u64,
  #[serde(default)]
  pub warnings: Vec<String>,
}

/// Options for editing a DNS record.
///
/// Use `DnsRecordEditOptions::default()` to create an empty set of options,
/// then set the fields you wish to change.
#[derive(Debug, Clone, Default)]
pub struct DnsRecordEditOptions<'a> {
  pub name: Option<&'a str>,
  pub r#type: Option<&'a str>,
  pub content: Option<&'a str>,
  pub ttl: Option<&'a str>,
  pub prio: Option<&'a str>,
  pub notes: Option<&'a str>,
}

/// Options for editing a DNS record by its ID.
/// All fields are optional except for auth.
#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DnsRecordEditRequest<'a> {
  #[serde(flatten)]
  pub auth: super::super::types::Auth,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub name: Option<&'a str>,
  #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
  pub r#type: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub content: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub ttl: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub prio: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub notes: Option<&'a str>,
}

/// Options for editing every record of one type and subdomain.
#[derive(Serialize, Debug, Clone, Default)]
pub struct DnsRecordBulkEditOptions<'a> {
  pub content: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub ttl: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub prio: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub notes: Option<&'a str>,
}

// --- DNSSEC Record Types ---

/// Represents a single DNSSEC record.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DnssecRecord {
  pub key_tag: String,
  pub alg: String,
  pub digest_type: String,
  pub digest: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub max_sig_life: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub key_data_flags: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub key_data_protocol: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub key_data_algo: Option<String>,
  #[serde(alias = "pubKey", skip_serializing_if = "Option::is_none")]
  pub key_data_pub_key: Option<String>,
}

/// Options for creating a DNSSEC record.
#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DnssecCreateRequest<'a> {
  #[serde(flatten)]
  pub auth: super::super::types::Auth,
  #[serde(flatten)]
  pub record: &'a DnssecRecord,
}

/// The response from retrieving a list of DNSSEC records.
/// The API returns a map where the key is the record's keyTag.
#[derive(Deserialize, Debug, Clone)]
pub struct DnssecRecordListResponse {
  pub status: String,
  #[serde(default, deserialize_with = "lenient::map")]
  pub records: std::collections::HashMap<String, DnssecRecord>,
}

// --- Zone History, Scan and Import Types ---

/// A DNS record as history, scans and imports hold it.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ZoneRecord {
  /// The full name, such as "www.example.com".
  pub name: String,
  #[serde(rename = "type")]
  pub r#type: String,
  pub content: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub ttl: Option<i64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub prio: Option<i64>,
}

/// One check of a preflight.
#[derive(Deserialize, Debug, Clone)]
pub struct PreflightCheck {
  pub id: Option<String>,
  /// "blocker", "warning" or "info".
  pub severity: Option<String>,
  pub ok: Option<bool>,
  pub title: Option<String>,
  pub detail: Option<String>,
  pub next_action: Option<String>,
}

/// Whether a DNS change is safe to make.
#[derive(Deserialize, Debug, Clone)]
pub struct DnsPreflight {
  pub intent: Option<String>,
  pub safe: bool,
  #[serde(default)]
  pub blockers: Vec<String>,
  #[serde(default)]
  pub warnings: Vec<String>,
  #[serde(default)]
  pub checks: Vec<PreflightCheck>,
}

/// A saved state of the zone.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RestorePoint {
  #[serde(deserialize_with = "lenient::number")]
  pub id: i64,
  pub taken_at: Option<String>,
  pub reason: Option<String>,
  pub source: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub record_count: Option<u64>,
  pub matches_live: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DnsHistoryResponse {
  #[serde(default)]
  pub restore_points: Vec<RestorePoint>,
}

/// How the zone differs from a saved state.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DnsDiff {
  pub snapshot: Option<RestorePoint>,
  /// Records the saved state has and the zone does not.
  #[serde(default)]
  pub missing: Vec<ZoneRecord>,
  /// Records the zone has and the saved state does not.
  #[serde(default)]
  pub extra: Vec<ZoneRecord>,
  pub in_sync: Option<bool>,
}

/// Options for restoring a saved state.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct DnsRestoreOptions {
  pub snapshot_id: i64,
  /// Deletes records the saved state does not have.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub prune: Option<bool>,
}

/// A record that could not be restored.
#[derive(Deserialize, Debug, Clone)]
pub struct RestoreFailure {
  pub name: Option<String>,
  #[serde(rename = "type")]
  pub r#type: Option<String>,
  pub reason: Option<String>,
}

/// The response after restoring a saved state.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DnsRestoreResponse {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub restored_from: Option<i64>,
  /// The restore point holding the zone as it was before.
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub previous_state_saved_as: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub restored: Option<u64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub removed: Option<u64>,
  #[serde(default)]
  pub failed: Vec<RestoreFailure>,
  #[serde(default)]
  pub warnings: Vec<String>,
}

#[derive(Deserialize)]
pub(crate) struct DnsScanResponse {
  #[serde(default)]
  pub records: Vec<ZoneRecord>,
}

#[derive(Serialize)]
pub(crate) struct DnsImportBody<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub records: Option<&'a [ZoneRecord]>,
}

/// The response after importing records.
#[derive(Deserialize, Debug, Clone)]
pub struct DnsImportResponse {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub created: Option<u64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub skipped: Option<u64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub failed: Option<u64>,
  /// Porkbun does not document the shape of an entry.
  #[serde(default)]
  pub failures: Vec<Value>,
  #[serde(default)]
  pub warnings: Vec<String>,
}
