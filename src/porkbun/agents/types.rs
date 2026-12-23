//! Contains all serde structs for the Porkbun agent naming (ANS) endpoints.

use crate::porkbun::lenient;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What an agent can do.
#[derive(Serialize, Debug, Clone)]
#[serde(untagged)]
pub enum AgentCapability<'a> {
  Name(&'a str),
  Tagged { name: &'a str, tags: Vec<&'a str> },
}

impl<'a> From<&'a str> for AgentCapability<'a> {
  fn from(name: &'a str) -> Self {
    Self::Name(name)
  }
}

/// Options for registering an agent.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct AgentRegistration<'a> {
  pub endpoint_url: &'a str,
  /// The certificate request for the agent's identity key.
  #[serde(rename = "identityCsrPEM")]
  pub identity_csr_pem: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub version: Option<&'a str>,
  /// "MCP", "A2A" or "HTTP-API".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub protocol: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub display_name: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub description: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub capabilities: Option<Vec<AgentCapability<'a>>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub meta_data_url: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub transports: Option<Vec<&'a str>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub agent_host: Option<&'a str>,
  #[serde(rename = "serverCertificatePEM")]
  #[serde(skip_serializing_if = "Option::is_none")]
  pub server_certificate_pem: Option<&'a str>,
}

/// A DNS record the registry looks for.
#[derive(Deserialize, Debug, Clone)]
pub struct AgentDnsResult {
  pub name: Option<String>,
  pub r#type: Option<String>,
  pub value: Option<String>,
  pub published: Option<bool>,
  pub message: Option<String>,
}

/// The response after registering or advancing an agent.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AgentProgress {
  /// "PENDING_VALIDATION", "PENDING_DNS", "PENDING_CERTS", "ACTIVE" or "REVOKED".
  pub agent_status: Option<String>,
  pub agent_id: Option<String>,
  pub ans_name: Option<String>,
  #[serde(default)]
  pub dns_results: Vec<AgentDnsResult>,
}

/// A registered agent.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Agent {
  pub agent_id: String,
  /// Such as "ans://v1.0.0.agent.example.com".
  pub ans_name: Option<String>,
  pub host: Option<String>,
  pub version: Option<String>,
  /// "PENDING_VALIDATION", "PENDING_DNS", "PENDING_CERTS", "ACTIVE", "REVOKED" or "LEGACY".
  pub status: Option<String>,
  pub cert_expires: Option<String>,
  pub created_at: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct AgentListResponse {
  #[serde(default)]
  pub agents: Vec<Agent>,
}

#[derive(Deserialize)]
pub(crate) struct AgentResponse {
  pub agent: Agent,
}

/// What a check could prove. Each field is "pass", "fail" or "unknown".
#[derive(Deserialize, Debug, Clone)]
pub struct AgentProofs {
  pub identity: Option<String>,
  pub liveness: Option<String>,
  pub possession: Option<String>,
}

/// The transparency log a check read.
#[derive(Deserialize, Debug, Clone)]
pub struct AgentLog {
  pub host: Option<String>,
  pub registry: Option<String>,
}

/// One step of a check.
#[derive(Deserialize, Debug, Clone)]
pub struct AgentCheckStep {
  pub id: Option<String>,
  pub label: Option<String>,
  /// "pass", "fail", "skip" or "unreachable".
  pub result: Option<String>,
  /// "verdict" or "evidence".
  pub severity: Option<String>,
  pub detail: Option<String>,
}

/// The result of checking an agent.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AgentCheck {
  /// "PASS", "FAIL" or "INCONCLUSIVE".
  pub verdict: String,
  pub proofs: Option<AgentProofs>,
  pub log: Option<AgentLog>,
  #[serde(default)]
  pub checks: Vec<AgentCheckStep>,
  #[serde(default)]
  pub warnings: Vec<String>,
  pub dnssec_offer: Option<String>,
}

/// Options for revoking an agent.
#[derive(Serialize, Debug, Clone, Default)]
pub struct AgentRevocation<'a> {
  /// "CESSATION_OF_OPERATION", "KEY_COMPROMISE", "AFFILIATION_CHANGED", "SUPERSEDED" or "PRIVILEGE_WITHDRAWN".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub reason: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub comments: Option<&'a str>,
}

#[derive(Serialize)]
pub(crate) struct RevokeBody<'a> {
  pub confirm: &'static str,
  #[serde(flatten)]
  pub options: &'a AgentRevocation<'a>,
}

/// The response after revoking an agent.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AgentRevoked {
  pub agent_status: Option<String>,
  /// DNS records that have to be deleted by hand.
  #[serde(default)]
  pub manual_dns_cleanup: Vec<String>,
  pub already_revoked: Option<bool>,
}

/// The response after turning on DNSSEC.
#[derive(Deserialize, Debug, Clone)]
pub struct AgentDnssec {
  pub domain: Option<String>,
  pub message: Option<String>,
}

/// Filters for searching the agent directory.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct AgentSearchOptions<'a> {
  pub query: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub tags: Option<Vec<&'a str>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub capabilities: Option<Vec<&'a str>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub page_size: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub page_token: Option<&'a str>,
}

/// An agent in the directory. Its publisher wrote the text.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AgentSearchResult {
  pub ans_name: Option<String>,
  pub display_name: Option<String>,
  pub description: Option<String>,
  pub version: Option<String>,
  pub r#type: Option<String>,
  pub agent_url: Option<String>,
  /// Porkbun does not document the shape of an entry.
  #[serde(default)]
  pub capabilities: Vec<Value>,
  #[serde(default)]
  pub tags: Vec<String>,
  pub updated_at: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub score: Option<i64>,
}

/// One page of search results.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AgentSearchResponse {
  #[serde(default)]
  pub results: Vec<AgentSearchResult>,
  pub page_token: Option<String>,
}

/// An endpoint an agent publishes in DNS.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AgentEndpoint {
  /// "ANS_TXT" or "ANS_DNSAID".
  pub profile: Option<String>,
  pub protocol: Option<String>,
  pub url: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub port: Option<u16>,
  pub metadata_url: Option<String>,
}

/// A certificate in the transparency log.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LoggedCertificate {
  pub fingerprint: Option<String>,
  pub not_after: Option<String>,
  pub r#type: Option<String>,
}

/// The result of checking a host from public data.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct HostCheck {
  pub host: Option<String>,
  /// "PASS", "FAIL" or "INCONCLUSIVE".
  pub verdict: String,
  pub proofs: Option<AgentProofs>,
  pub log: Option<AgentLog>,
  pub ans_name: Option<String>,
  pub agent_id: Option<String>,
  pub agent_status: Option<String>,
  pub agent_url: Option<String>,
  #[serde(default)]
  pub endpoints: Vec<AgentEndpoint>,
  pub expires_at: Option<String>,
  #[serde(default)]
  pub identity_certs: Vec<LoggedCertificate>,
  #[serde(default)]
  pub checks: Vec<AgentCheckStep>,
  #[serde(default)]
  pub warnings: Vec<String>,
  pub checked_at: Option<String>,
  pub cached: Option<bool>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RotateBody<'a> {
  #[serde(rename = "identityCsrPEM")]
  pub identity_csr_pem: &'a str,
}

/// An identity certificate of an agent.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct IdentityCertificate {
  pub fingerprint: Option<String>,
  #[serde(rename = "certificatePEM")]
  pub certificate_pem: Option<String>,
  #[serde(rename = "chainPEM")]
  pub chain_pem: Option<String>,
  /// The certificate as base64 DER, for a JWS header.
  pub x5c: Option<String>,
  pub key_type: Option<String>,
  pub signs_with: Option<String>,
  pub valid_from: Option<String>,
  pub valid_to: Option<String>,
  pub serial_number: Option<String>,
  pub issuer: Option<String>,
  pub newest: Option<bool>,
}

/// The identity certificates of an agent, newest first.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AgentCertificates {
  pub agent_id: Option<String>,
  pub ans_name: Option<String>,
  /// Set after a rotation.
  pub csr_status: Option<String>,
  pub identity_root_url: Option<String>,
  #[serde(default)]
  pub identity_certificates: Vec<IdentityCertificate>,
  pub note: Option<String>,
}

/// Who signed a manifest.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ManifestSigner {
  pub ans_name: Option<String>,
  pub fingerprint: Option<String>,
}

/// The agent a manifest names.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ManifestAgent {
  pub host: Option<String>,
  pub ans_name: Option<String>,
  pub agent_id: Option<String>,
}

/// One file a manifest lists.
#[derive(Deserialize, Debug, Clone)]
pub struct ArtifactCheck {
  pub name: Option<String>,
  pub href: Option<String>,
  pub expected: Option<String>,
  pub actual: Option<String>,
  /// "pass", "fail" or "skip".
  pub result: Option<String>,
  pub detail: Option<String>,
}

/// The result of checking a manifest.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ManifestCheck {
  pub authentic: bool,
  pub inconclusive: Option<bool>,
  pub manifest_sha256: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub manifest_bytes: Option<u64>,
  pub artifacts_ok: Option<bool>,
  pub pending_publish: Option<bool>,
  pub superseded: Option<bool>,
  pub signed_by: Option<ManifestSigner>,
  pub agent: Option<ManifestAgent>,
  pub agent_live: Option<bool>,
  pub agent_status: Option<String>,
  /// "PASS", "FAIL" or "INCONCLUSIVE".
  pub agent_verdict: Option<String>,
  #[serde(default)]
  pub checks: Vec<AgentCheckStep>,
  #[serde(default)]
  pub artifacts: Vec<ArtifactCheck>,
  #[serde(default)]
  pub warnings: Vec<String>,
  pub checked_at: Option<String>,
  pub cached: Option<bool>,
}

/// The result of checking who published a file.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactProvenance {
  pub url: Option<String>,
  /// "verified", "altered", "unclaimed", "none" or "inconclusive".
  pub provenance: String,
  /// "marker", "link-header", "link-tag" or "well-known".
  pub discovered_via: Option<String>,
  pub manifest_url: Option<String>,
  pub sha256: Option<String>,
  pub expected_sha256: Option<String>,
  /// Porkbun does not document this field's shape.
  pub signed_by: Option<Value>,
  /// Porkbun does not document this field's shape.
  pub manifest_signed_by: Option<Value>,
  pub identical_to: Option<String>,
  pub superseded: Option<bool>,
  pub pending_publish: Option<bool>,
  /// Porkbun does not document this field's shape.
  pub agent: Option<Value>,
  /// Porkbun does not document this field's shape.
  pub manifest: Option<Value>,
  #[serde(default)]
  pub warnings: Vec<String>,
  pub checked_at: Option<String>,
  pub cached: Option<bool>,
}
