//! The Hosting sub-client: static sites, WordPress and signed manifests.

use self::types::*;
use super::{
  client::Porkbun,
  types::{Empty, StatusResponse, push_query},
};
use crate::{Result, http::segment};

pub mod types;

/// Provides access to the hosting of a specific domain.
///
/// Created via `Porkbun::hosting("example.com")`.
pub struct Hosting<'a> {
  client: &'a Porkbun,
  domain: &'a str,
}

impl<'a> Hosting<'a> {
  pub(super) fn new(client: &'a Porkbun, domain: &'a str) -> Self {
    Self { client, domain }
  }

  fn path(&self, operation: &str) -> String {
    format!("/hosting/{operation}/{}", segment(self.domain))
  }

  // --- Plan ---

  /// Retrieves the hosting of the domain or `None` when it has none.
  pub async fn get(&self) -> Result<Option<HostingInfo>> {
    let response: HostingInfoResponse = self.client.get(&self.path("get"), &[]).await?;
    Ok(response.hosting)
  }

  /// Buys a plan. This agrees to Porkbun's terms. A domain's first plan of a product starts as a free trial that renews at the plan price.
  pub async fn create(&self, options: &HostingCreateOptions<'_>) -> Result<HostingPurchase> {
    self.client.write_agreed(&self.path("create"), options).await
  }

  /// Cancels the plan now and takes the site down.
  pub async fn cancel(&self) -> Result<StatusResponse> {
    let body = ConfirmBody { confirm: self.domain };
    self.client.write(&self.path("delete"), &body).await
  }

  /// Turns automatic renewal on or off.
  pub async fn set_auto_renew(&self, on: bool) -> Result<HostingAutoRenew> {
    let body = HostingAutoRenewBody { auto_renew: on };
    self.client.write(&self.path("updateAutoRenew"), &body).await
  }

  // --- Static sites ---

  /// Uploads files to a static site, at most 10 MB in one call.
  pub async fn deploy(&self, files: &[DeployFile<'_>]) -> Result<DeployResponse> {
    self.client.write_only(&self.path("deploy"), &DeployBody { files }).await
  }

  /// Retrieves the names in a directory of a static site.
  ///
  /// # Arguments
  /// * `path` - The directory or `None` for the top one.
  pub async fn files(&self, path: Option<&str>) -> Result<Vec<String>> {
    let body = OptionalPathBody { path };
    let response: FileNamesResponse = self.client.post_authed(&self.path("files"), &body).await?;
    Ok(response.files)
  }

  /// Reads at most 20 files of a static site.
  pub async fn read_files(&self, paths: &[&str]) -> Result<Vec<SiteFile>> {
    let body = PathsBody { paths };
    let response: SiteFilesResponse = self.client.post_authed(&self.path("getFile"), &body).await?;
    Ok(response.files)
  }

  /// Deletes a file or directory of a static site.
  ///
  /// # Arguments
  /// * `recursive` - Also deletes the files in a directory.
  pub async fn delete_file(&self, path: &str, recursive: bool) -> Result<DeletedFile> {
    let body = DeleteFileBody { path, recursive };
    self.client.write_only(&self.path("deleteFile"), &body).await
  }

  /// Creates a directory in a static site.
  pub async fn make_dir(&self, path: &str) -> Result<CreatedDir> {
    self.client.write_only(&self.path("makeDir"), &PathBody { path }).await
  }

  // --- WordPress ---

  /// Calls the site's WordPress REST API.
  pub async fn wp_request(&self, options: &WpRequestOptions<'_>) -> Result<WpResponse> {
    self.client.write(&self.path("wpRequest"), options).await
  }

  /// Adds a file to the WordPress media library, at most about 10 MB.
  pub async fn wp_upload_media(&self, options: &WpMediaOptions<'_>) -> Result<WpMediaResponse> {
    self.client.write(&self.path("wpUploadMedia"), options).await
  }

  /// Creates a WordPress application password.
  pub async fn create_wp_credentials(&self, options: &WpCredentialOptions<'_>) -> Result<WpCredentials> {
    let path = self.path("createWpCredentials");
    let response: WpCredentialsResponse = self.client.write(&path, options).await?;
    Ok(response.credentials)
  }

  /// Retrieves the application passwords of the site, without the passwords themselves.
  ///
  /// # Arguments
  /// * `wp_user` - One WordPress user. `None` covers `porkbun-agent` and every administrator.
  pub async fn wp_credentials(&self, wp_user: Option<&str>) -> Result<Vec<WpCredentialInfo>> {
    let mut query = Vec::new();
    push_query(&mut query, "wpUser", wp_user);
    let response: WpCredentialListResponse = self.client.get(&self.path("getWpCredentials"), &query).await?;
    Ok(response.credentials)
  }

  /// Revokes WordPress application passwords.
  pub async fn delete_wp_credentials(&self, options: &WpRevokeOptions<'_>) -> Result<WpRevoked> {
    self.client.write(&self.path("deleteWpCredentials"), options).await
  }

  /// Sets the PHP version to one of `WordPressSite::available_php_versions`.
  pub async fn set_php_version(&self, version: &str) -> Result<SiteChange> {
    self.client.write(&self.path("setPhpVersion"), &VersionBody { version }).await
  }

  /// Sets the WordPress version.
  ///
  /// # Arguments
  /// * `version` - "latest" or "previous".
  pub async fn set_wordpress_version(&self, version: &str) -> Result<SiteChange> {
    let path = self.path("setWordPressVersion");
    self.client.write(&path, &VersionBody { version }).await
  }

  /// Restarts issuing the WordPress site's certificate.
  pub async fn reissue_ssl(&self) -> Result<SiteChange> {
    self.client.write(&self.path("reissueSsl"), &Empty {}).await
  }

  /// Allows search engines to index the WordPress site or asks them not to.
  pub async fn set_search_visibility(&self, visible: bool) -> Result<SiteChange> {
    let path = self.path("setSearchVisibility");
    self.client.write(&path, &VisibleBody { visible }).await
  }

  // --- WordPress backups ---

  /// Retrieves the backups.
  pub async fn backups(&self, options: &BackupListOptions<'_>) -> Result<BackupList> {
    self.client.get(&self.path("backups"), &options.query()).await
  }

  /// Starts a backup of the files and the database. Only one such backup of each type can exist.
  ///
  /// # Arguments
  /// * `staging` - Uses the staging site instead of the live one.
  pub async fn create_backup(&self, staging: bool) -> Result<SiteChange> {
    self.client.write(&self.path("createBackup"), &StagingBody { staging }).await
  }

  /// Deletes a backup made with `create_backup`.
  ///
  /// # Arguments
  /// * `staging` - Uses the staging site instead of the live one.
  pub async fn delete_backup(&self, id: &str, staging: bool) -> Result<SiteChange> {
    let body = DeleteBackupBody { staging, id };
    self.client.write(&self.path("deleteBackup"), &body).await
  }

  /// Replaces the site's files and database with a backup. Later changes are lost.
  ///
  /// # Arguments
  /// * `staging` - Uses the staging site instead of the live one.
  pub async fn restore_backup(&self, backups: &BackupPair<'_>, staging: bool) -> Result<SiteChange> {
    let body = RestoreBackupBody { staging, backups };
    self.client.write(&self.path("restoreBackup"), &body).await
  }

  // --- WordPress staging ---

  /// Retrieves the staging site or `None` when there is none.
  pub async fn staging(&self) -> Result<Option<StagingSite>> {
    let response: StagingResponse = self.client.get(&self.path("getStaging"), &[]).await?;
    Ok(response.staging)
  }

  /// Creates a staging site, from the live site when `backups` is `None`. Follow it with `staging`.
  pub async fn create_staging(&self, backups: Option<&BackupPair<'_>>) -> Result<Option<StagingSite>> {
    let response: StagingResponse = self.write_backups("createStaging", backups).await?;
    Ok(response.staging)
  }

  /// Replaces the staging site, from the live site when `backups` is `None`. Changes made on it are lost.
  pub async fn reset_staging(&self, backups: Option<&BackupPair<'_>>) -> Result<SiteChange> {
    self.write_backups("resetStaging", backups).await
  }

  async fn write_backups<T: serde::de::DeserializeOwned>(
    &self,
    operation: &str,
    backups: Option<&BackupPair<'_>>,
  ) -> Result<T> {
    let path = self.path(operation);
    match backups {
      Some(backups) => self.client.write(&path, backups).await,
      None => self.client.write(&path, &Empty {}).await,
    }
  }

  /// Replaces the live site's files and database with the staging site's.
  pub async fn publish_staging(&self) -> Result<SiteChange> {
    self.client.write(&self.path("publishStaging"), &Empty {}).await
  }

  /// Deletes the staging site and its backups.
  pub async fn delete_staging(&self) -> Result<SiteChange> {
    self.client.write(&self.path("deleteStaging"), &Empty {}).await
  }

  /// Changes the password page of the staging site and returns its current state.
  pub async fn set_staging_gate(&self, options: &StagingGateOptions<'_>) -> Result<PasswordProtection> {
    let response: StagingGateResponse = self.client.write(&self.path("setStagingGate"), options).await?;
    Ok(response.password_protection)
  }

  /// Changes what the staging site may send out.
  pub async fn set_staging_guard(&self, options: &StagingGuardOptions) -> Result<SiteChange> {
    self.client.write(&self.path("setStagingGuard"), options).await
  }

  /// Sets the environment type WordPress plugins see on the staging site.
  ///
  /// # Arguments
  /// * `environment` - "staging" or "production".
  pub async fn set_staging_environment(&self, environment: &str) -> Result<SiteChange> {
    let body = EnvironmentBody { r#type: environment };
    self.client.write(&self.path("setStagingEnvironment"), &body).await
  }

  // --- Manifests ---

  /// Builds a manifest of published files for the domain's agent to sign. Porkbun marks this as experimental.
  pub async fn build_manifest(&self, options: &ManifestOptions<'_>) -> Result<UnsignedManifest> {
    self.client.write_only(&self.path("manifest"), options).await
  }

  /// Publishes a manifest from `build_manifest` with its signature.
  pub async fn publish_manifest(&self, options: &ManifestPublishOptions<'_>) -> Result<PublishedManifest> {
    self.client.write(&self.path("publishManifest"), options).await
  }
}
