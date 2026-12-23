//! Contains all serde structs for the Porkbun hosting endpoints.

use crate::{porkbun::types::{Payment, push_query}, redact::Redacted};
use crate::porkbun::lenient;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::HashMap, fmt};

/// A price that recurs, in US cents.
#[derive(Deserialize, Debug, Clone)]
pub struct HostingCost {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub amount: Option<i64>,
  pub formatted: Option<String>,
  pub interval: Option<String>,
}

/// A hosting plan on sale.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct HostingPlan {
  /// "secureStaticHosting", "cloudWordPress" or "managedLinks".
  pub product: Option<String>,
  pub plan: Option<String>,
  pub sku: String,
  pub interval: Option<String>,
  /// In US cents.
  #[serde(deserialize_with = "lenient::number")]
  pub price: i64,
  pub price_formatted: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub trial_days: Option<u32>,
  pub name: Option<String>,
  /// Porkbun does not document this field's shape.
  pub features: Option<Value>,
  pub product_name: Option<String>,
  pub display_name: Option<String>,
  pub best_for: Option<String>,
  #[serde(default)]
  pub features_text: Vec<String>,
}

#[derive(Deserialize)]
pub(crate) struct HostingPlansResponse {
  #[serde(default)]
  pub plans: Vec<HostingPlan>,
}

/// Options for buying a hosting plan.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct HostingCreateOptions<'a> {
  /// From `Porkbun::hosting_plans`.
  pub sku: &'a str,
  /// The plan's price in US cents, which must match.
  pub acknowledged_cost: i64,
  /// Allows Porkbun to switch the domain to its own nameservers.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub agree_to_nameserver_change: Option<bool>,
  /// Allows Porkbun to replace existing DNS records.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub confirm_dns_changes: Option<bool>,
  #[serde(flatten)]
  pub payment: Payment<'a>,
}

/// A plan that was bought.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PurchasedHosting {
  pub domain: Option<String>,
  pub product: Option<String>,
  pub plan: Option<String>,
  pub server: Option<String>,
  /// "ACTIVE" or "PENDING".
  pub status: Option<String>,
  pub trial: Option<bool>,
  pub trial_ends_at: Option<String>,
  pub auto_renew: Option<bool>,
  pub sku: Option<String>,
}

/// The response after buying a hosting plan.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct HostingPurchase {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub order_id: Option<i64>,
  pub hosting: Option<PurchasedHosting>,
  /// In US cents.
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub charged: Option<i64>,
  pub cost: Option<HostingCost>,
  pub message: Option<String>,
}

/// The certificate of a site.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SiteSsl {
  pub issued: Option<bool>,
  pub expires_at: Option<String>,
}

/// The storage a site uses.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SiteStorage {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub used_bytes: Option<u64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub quota_bytes: Option<u64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub percent_used: Option<f64>,
  pub note: Option<String>,
}

/// Whether search engines may index a site.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SearchVisibility {
  pub visible: Option<bool>,
  pub checked_at: Option<String>,
}

/// A background job of a site.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SiteOperation {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub id: Option<i64>,
  /// Such as "restore", "factory_reset" or "copy_site".
  pub r#type: Option<String>,
  pub target: Option<String>,
  /// "queued", "running", "done", "failed" or "waiting_for_plan".
  pub state: Option<String>,
  pub created_at: Option<String>,
  pub updated_at: Option<String>,
  pub error: Option<String>,
}

/// The state of a staging site.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StagingSummary {
  pub url: Option<String>,
  pub status: Option<String>,
  pub operation: Option<String>,
  pub operation_state: Option<String>,
}

/// The settings of a live WordPress site.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WordPressSite {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub site_id: Option<i64>,
  pub php_version: Option<String>,
  pub available_php_versions: Option<Vec<String>>,
  pub word_press_version: Option<String>,
  pub ssl: Option<SiteSsl>,
  pub storage: Option<SiteStorage>,
  pub search_visibility: Option<SearchVisibility>,
  pub staging: Option<StagingSummary>,
  pub operations: Option<Vec<SiteOperation>>,
}

/// The WordPress part of a domain's hosting.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WordPressHosting {
  pub rest_url: Option<String>,
  pub admin_url: Option<String>,
  pub site: Option<WordPressSite>,
}

/// The hosting of a domain.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct HostingInfo {
  pub domain: Option<String>,
  pub product: Option<String>,
  pub status: Option<String>,
  pub plan: Option<String>,
  pub server: Option<String>,
  pub is_trial: Option<bool>,
  pub auto_renew: Option<bool>,
  pub expire_date: Option<String>,
  pub pending_retire: Option<bool>,
  /// Porkbun does not document this field's shape.
  pub cost: Option<Value>,
  pub wordpress: Option<WordPressHosting>,
}

#[derive(Deserialize)]
pub(crate) struct HostingInfoResponse {
  pub hosting: Option<HostingInfo>,
}

#[derive(Serialize)]
pub(crate) struct ConfirmBody<'a> {
  pub confirm: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HostingAutoRenewBody {
  pub auto_renew: bool,
}

/// The response after changing automatic renewal.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct HostingAutoRenew {
  pub domain: Option<String>,
  pub product: Option<String>,
  pub auto_renew: Option<bool>,
  pub is_trial: Option<bool>,
  pub expire_date: Option<String>,
  pub cost: Option<HostingCost>,
  pub message: Option<String>,
}

/// A file to upload. Create one with `DeployFile::text` or `DeployFile::base64`.
#[derive(Serialize, Debug, Clone, Default)]
pub struct DeployFile<'a> {
  pub path: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub text: Option<&'a str>,
  /// Encoded as base64.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub content: Option<&'a str>,
}

impl<'a> DeployFile<'a> {
  /// A text file.
  pub fn text(path: &'a str, text: &'a str) -> Self {
    Self {
      path,
      text: Some(text),
      content: None,
    }
  }

  /// Any other file, encoded as base64.
  pub fn base64(path: &'a str, content: &'a str) -> Self {
    Self {
      path,
      text: None,
      content: Some(content),
    }
  }
}

#[derive(Serialize)]
pub(crate) struct DeployBody<'a> {
  pub files: &'a [DeployFile<'a>],
}

/// A file that was left out.
#[derive(Deserialize, Debug, Clone)]
pub struct SkippedFile {
  pub path: Option<String>,
  pub reason: Option<String>,
}

/// The response after uploading files.
#[derive(Deserialize, Debug, Clone)]
pub struct DeployResponse {
  #[serde(default)]
  pub deployed: Vec<String>,
  #[serde(default)]
  pub skipped: Vec<SkippedFile>,
}

#[derive(Serialize)]
pub(crate) struct OptionalPathBody<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub path: Option<&'a str>,
}

#[derive(Deserialize)]
pub(crate) struct FileNamesResponse {
  #[serde(default)]
  pub files: Vec<String>,
}

#[derive(Serialize)]
pub(crate) struct PathsBody<'a> {
  pub paths: &'a [&'a str],
}

/// A file of a static site.
#[derive(Deserialize, Debug, Clone)]
pub struct SiteFile {
  pub path: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub size: Option<u64>,
  /// Set for a text file.
  pub text: Option<String>,
  /// Set for any other file, encoded as base64.
  pub content: Option<String>,
  /// Why the file could not be read.
  pub error: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct SiteFilesResponse {
  #[serde(default)]
  pub files: Vec<SiteFile>,
}

#[derive(Serialize)]
pub(crate) struct DeleteFileBody<'a> {
  pub path: &'a str,
  pub recursive: bool,
}

/// The response after deleting a file or directory.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DeletedFile {
  pub deleted: Option<String>,
  /// Whether the path was already gone.
  pub already_absent: Option<bool>,
}

#[derive(Serialize)]
pub(crate) struct PathBody<'a> {
  pub path: &'a str,
}

/// The response after creating a directory.
#[derive(Deserialize, Debug, Clone)]
pub struct CreatedDir {
  pub created: Option<String>,
}

/// A call to the WordPress REST API.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct WpRequestOptions<'a> {
  /// "GET", "POST", "PUT", "PATCH" or "DELETE".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub method: Option<&'a str>,
  /// Such as "/wp/v2/pages".
  pub path: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub query: Option<Value>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub body: Option<Value>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub embed: Option<bool>,
  /// Needs `acknowledge_full_access`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub as_administrator: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub acknowledge_full_access: Option<bool>,
}

/// The answer of the WordPress REST API.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WpResponse {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub http_status: Option<u16>,
  /// The WordPress user the call ran as.
  pub acts_as: Option<String>,
  /// WordPress's own JSON.
  pub data: Option<Value>,
  /// Set for a list.
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub total: Option<u64>,
  /// Set for a list.
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub total_pages: Option<u64>,
  pub message: Option<String>,
}

/// Options for adding a file to the media library. Set `url` or set `data` with `filename`.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct WpMediaOptions<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub url: Option<&'a str>,
  /// Encoded as base64.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub data: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub filename: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub title: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub alt_text: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub caption: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub post_id: Option<i64>,
  /// Needs `acknowledge_full_access`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub as_administrator: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub acknowledge_full_access: Option<bool>,
}

/// A file in the media library.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WpMedia {
  #[serde(deserialize_with = "lenient::number")]
  pub id: i64,
  pub url: Option<String>,
  pub mime_type: Option<String>,
  pub title: Option<String>,
  pub alt_text: Option<String>,
}

/// The response after adding a file to the media library.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WpMediaResponse {
  pub media: WpMedia,
  pub acts_as: Option<String>,
  pub message: Option<String>,
}

/// Options for creating WordPress credentials.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct WpCredentialOptions<'a> {
  /// "editor" or "administrator", which needs `acknowledge_full_access`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub role: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub acknowledge_full_access: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub name: Option<&'a str>,
}

/// New WordPress credentials. The password cannot be read again.
///
/// `Debug` hides the password and the authorization header.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WpCredentials {
  pub username: String,
  pub application_password: String,
  pub role: Option<String>,
  pub name: Option<String>,
  pub rest_url: Option<String>,
  /// The value of an HTTP `Authorization` header.
  pub authorization: Option<String>,
  /// Names the password for `Hosting::delete_wp_credentials`.
  pub uuid: Option<String>,
}

impl fmt::Debug for WpCredentials {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("WpCredentials")
      .field("username", &self.username)
      .field("application_password", &Redacted)
      .field("role", &self.role)
      .field("name", &self.name)
      .field("rest_url", &self.rest_url)
      .field("authorization", &self.authorization.as_ref().map(|_| Redacted))
      .field("uuid", &self.uuid)
      .finish()
  }
}

#[derive(Deserialize)]
pub(crate) struct WpCredentialsResponse {
  pub credentials: WpCredentials,
}

/// A WordPress application password, without the password itself.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WpCredentialInfo {
  pub uuid: Option<String>,
  pub wp_user: Option<String>,
  pub name: Option<String>,
  /// The fields Porkbun does not document.
  #[serde(flatten)]
  pub details: HashMap<String, Value>,
}

#[derive(Deserialize)]
pub(crate) struct WpCredentialListResponse {
  #[serde(default)]
  pub credentials: Vec<WpCredentialInfo>,
}

/// Options for revoking WordPress credentials. Set `uuid` or `all`.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct WpRevokeOptions<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub uuid: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub all: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub wp_user: Option<&'a str>,
}

/// The response after revoking WordPress credentials.
#[derive(Deserialize, Debug, Clone)]
pub struct WpRevoked {
  pub revoked: Option<String>,
  pub message: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct VersionBody<'a> {
  pub version: &'a str,
}

#[derive(Serialize)]
pub(crate) struct VisibleBody {
  pub visible: bool,
}

/// The response after a change to a site.
#[derive(Deserialize, Debug, Clone)]
pub struct SiteChange {
  pub domain: Option<String>,
  /// Set when the change runs in the background.
  pub operation: Option<SiteOperation>,
  pub message: Option<String>,
}

/// Filters for listing backups.
#[derive(Debug, Clone, Default)]
pub struct BackupListOptions<'a> {
  pub staging: Option<bool>,
  pub limit: Option<u32>,
  /// "files" or "database".
  pub r#type: Option<&'a str>,
}

impl BackupListOptions<'_> {
  pub(crate) fn query(&self) -> Vec<(&'static str, String)> {
    let mut query = Vec::new();
    push_query(&mut query, "staging", self.staging);
    push_query(&mut query, "limit", self.limit);
    push_query(&mut query, "type", self.r#type);
    query
  }
}

/// A backup.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
  pub id: String,
  /// "files" or "database".
  pub r#type: Option<String>,
  pub on_demand: Option<bool>,
  pub created_at: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub bytes: Option<u64>,
}

/// The backups of a site, newest first.
#[derive(Deserialize, Debug, Clone)]
pub struct BackupList {
  /// "live" or "staging".
  pub target: Option<String>,
  #[serde(default)]
  pub backups: Vec<Backup>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub count: Option<u64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub total: Option<u64>,
  pub retention: Option<String>,
  pub message: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct StagingBody {
  pub staging: bool,
}

#[derive(Serialize)]
pub(crate) struct DeleteBackupBody<'a> {
  pub staging: bool,
  pub id: &'a str,
}

/// A files backup and a database backup, by `Backup::id`.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct BackupPair<'a> {
  pub fs_id: &'a str,
  pub db_id: &'a str,
}

#[derive(Serialize)]
pub(crate) struct RestoreBackupBody<'a> {
  pub staging: bool,
  #[serde(flatten)]
  pub backups: &'a BackupPair<'a>,
}

/// The backups a staging site was built from.
#[derive(Deserialize, Debug, Clone)]
pub struct StagingSource {
  pub files: Option<String>,
  pub database: Option<String>,
}

/// The password page of a staging site.
///
/// `Debug` hides the password.
#[derive(Deserialize, Clone)]
pub struct PasswordProtection {
  pub enabled: Option<bool>,
  pub password: Option<String>,
}

impl fmt::Debug for PasswordProtection {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("PasswordProtection")
      .field("enabled", &self.enabled)
      .field("password", &self.password.as_ref().map(|_| Redacted))
      .finish()
  }
}

/// What a staging site may send out.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OutboundGuard {
  pub guard_installed: Option<bool>,
  pub block_email: Option<bool>,
  pub block_api_requests: Option<bool>,
}

/// A staging site.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StagingSite {
  pub url: Option<String>,
  pub status: Option<String>,
  pub operation: Option<String>,
  pub operation_state: Option<String>,
  pub built_from_backup: Option<StagingSource>,
  pub password_protection: Option<PasswordProtection>,
  pub outbound: Option<OutboundGuard>,
  pub environment: Option<String>,
  pub ssl: Option<SiteSsl>,
  pub created_at: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct StagingResponse {
  pub staging: Option<StagingSite>,
}

/// Options for the password page of a staging site. Unset fields keep their value.
///
/// `Debug` hides the password.
#[derive(Serialize, Clone, Default)]
pub struct StagingGateOptions<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub enabled: Option<bool>,
  /// From 4 to 64 characters.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub password: Option<&'a str>,
}

impl fmt::Debug for StagingGateOptions<'_> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("StagingGateOptions")
      .field("enabled", &self.enabled)
      .field("password", &self.password.as_ref().map(|_| Redacted))
      .finish()
  }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StagingGateResponse {
  pub password_protection: PasswordProtection,
}

/// Options for what a staging site may send out. Unset fields keep their value.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct StagingGuardOptions {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub block_email: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub block_api_requests: Option<bool>,
}

#[derive(Serialize)]
pub(crate) struct EnvironmentBody<'a> {
  pub r#type: &'a str,
}

/// A file for a manifest to list.
#[derive(Serialize, Debug, Clone, Default)]
pub struct ManifestArtifact<'a> {
  pub path: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub name: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub r#type: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub format: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub schema: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub source: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub updated: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub id: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub description: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub ttl: Option<i64>,
}

/// Options for building a manifest. `entity`, `policy` and `endpoints` go into the manifest unchanged.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct ManifestOptions<'a> {
  pub artifacts: Vec<ManifestArtifact<'a>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub entity: Option<Value>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub policy: Option<Value>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub endpoints: Option<Vec<Value>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub notes: Option<&'a str>,
  /// Writes a pointer to the manifest into each file.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub mark_artifacts: Option<bool>,
}

/// How to sign a manifest.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ManifestSigning {
  pub alg: Option<String>,
  pub key_type: Option<String>,
  pub fingerprint: Option<String>,
  pub valid_to: Option<String>,
}

/// A manifest that has to be signed.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UnsignedManifest {
  pub domain: Option<String>,
  pub ans_name: Option<String>,
  /// Names the manifest for `Hosting::publish_manifest`. Valid for 30 minutes.
  pub manifest_id: String,
  pub manifest: Option<Value>,
  pub manifest_path: Option<String>,
  /// The bytes to sign.
  pub signing_input: String,
  pub sign_with: Option<ManifestSigning>,
  pub how_to_sign: Option<String>,
  pub note: Option<String>,
  #[serde(default)]
  pub marked_artifacts: Vec<String>,
  #[serde(default)]
  pub unmarked_artifacts: Vec<SkippedFile>,
}

/// Options for publishing a signed manifest.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct ManifestPublishOptions<'a> {
  /// The ES256 signature as 64 bytes of r and s in base64url, not DER.
  pub signature: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub manifest_id: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub artifacts: Option<Vec<ManifestArtifact<'a>>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub entity: Option<Value>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub policy: Option<Value>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub endpoints: Option<Vec<Value>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub notes: Option<&'a str>,
}

/// The response after publishing a manifest.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PublishedManifest {
  pub domain: Option<String>,
  pub ans_name: Option<String>,
  pub manifest_url: Option<String>,
  pub verify_url: Option<String>,
  /// Porkbun does not document the shape of an entry.
  #[serde(default)]
  pub collections: Vec<Value>,
  pub note: Option<String>,
  pub manifest_sha256: Option<String>,
}
