//! The Domain Info sub-client for the Name.com Core API.

use self::types::{DomainClaims, DomainClaimsRequest, TldRequirements};
use super::{client::NameDotCom, endpoints};
use crate::{Result, http::segment};

pub mod types;

/// Provides access to TLD registration requirements and trademark claims.
///
/// Created via `NameDotCom::domain_info()`.
pub struct DomainInfoClient<'a> {
  client: &'a NameDotCom,
}

impl<'a> DomainInfoClient<'a> {
  pub(super) fn new(client: &'a NameDotCom) -> Self {
    Self { client }
  }

  /// Retrieves what a TLD supports and what it requires to register a domain.
  pub async fn requirements(&self, tld: &str) -> Result<TldRequirements> {
    let path = format!("{}/{}", endpoints::CORE_V1_TLD_REQUIREMENTS_PREFIX, segment(tld));
    self.client.get(&path).await
  }

  /// Retrieves a TLD's registration requirements as a JSON Schema (Draft 7) document.
  pub async fn requirements_schema(&self, tld: &str) -> Result<serde_json::Value> {
    let path = format!("{}/{}", endpoints::CORE_V1_TLD_REQUIREMENTS_V2_PREFIX, segment(tld));
    self.client.get(&path).await
  }

  /// Checks a domain for trademark claims.
  ///
  /// # Arguments
  /// * `domain_name` - The domain to check.
  /// * `purchase_type` - "registration", "landrush_eap", "landrush_auction_a" or "landrush_reserve_a".
  pub async fn claims(&self, domain_name: &str, purchase_type: Option<&str>) -> Result<DomainClaims> {
    let path = format!("{}/{}", endpoints::CORE_V1_DOMAIN_CLAIMS_PREFIX, segment(domain_name));
    self.client.post(&path, DomainClaimsRequest { purchase_type }).await
  }
}
