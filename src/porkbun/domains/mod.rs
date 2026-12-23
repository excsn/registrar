//! The Domains sub-client, for calls that cover more than one domain.

use self::types::*;
use super::{
  client::Porkbun,
  domain::types::{DomainInfo, DomainListResponse},
};
use crate::{Result, http::segment};

pub mod types;

/// Provides access to calls that cover more than one domain.
///
/// Created via `Porkbun::domains()`.
pub struct Domains<'a> {
  client: &'a Porkbun,
}

impl<'a> Domains<'a> {
  pub(super) fn new(client: &'a Porkbun) -> Self {
    Self { client }
  }

  /// Retrieves every domain that matches `options`.
  /// This method handles pagination internally, from `options.start` on.
  pub async fn list(&self, options: &ListDomainsOptions<'_>) -> Result<Vec<DomainInfo>> {
    let mut options = options.clone();
    let mut start = options.start.unwrap_or(0);
    let mut domains = Vec::new();
    loop {
      options.start = Some(start);
      let response: DomainListResponse = self.client.post_authed("/domain/listAll", &options).await?;
      if response.domains.is_empty() {
        return Ok(domains);
      }
      start += response.domains.len() as u64;
      domains.extend(response.domains);
    }
  }

  /// Checks the availability of several domains in one call.
  pub async fn check(&self, domains: &[&str]) -> Result<BulkCheckResponse> {
    self.client.post_authed("/domain/checkDomain", &DomainsBody { domains }).await
  }

  /// Turns automatic renewal on or off for several domains.
  pub async fn set_auto_renew(&self, domains: &[&str], on: bool) -> Result<AutoRenewResponse> {
    let body = AutoRenewBody {
      status: on_off(on),
      domains: Some(domains),
    };
    self.client.write_only("/domain/updateAutoRenew", &body).await
  }

  /// Retrieves the active transfers into the account. Completed and canceled ones are left out.
  pub async fn transfers(&self) -> Result<Vec<Transfer>> {
    let response: TransferListResponse = self.client.get("/domain/listTransfers", &[]).await?;
    Ok(response.transfers)
  }

  /// Retrieves what a TLD requires to register a domain.
  pub async fn registration_requirements(&self, tld: &str) -> Result<RegistrationRequirements> {
    self
      .client
      .get(&format!("/domain/getRegistrationRequirements/{}", segment(tld)), &[])
      .await
  }
}

pub(super) fn on_off(on: bool) -> &'static str {
  if on { "on" } else { "off" }
}
