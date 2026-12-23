//! The Market sub-client: the Porkbun marketplace, the aftermarket and expired closeouts.

use self::types::*;
use super::client::Porkbun;
use crate::{Result, http::segment};

pub mod types;

/// Provides access to domains for sale. Aftermarket and closeout prices are in US cents.
///
/// Created via `Porkbun::market()`.
pub struct Market<'a> {
  client: &'a Porkbun,
}

impl<'a> Market<'a> {
  pub(super) fn new(client: &'a Porkbun) -> Self {
    Self { client }
  }

  /// Retrieves one page of Porkbun marketplace listings.
  pub async fn listings(&self, options: &ListingOptions<'_>) -> Result<ListingResponse> {
    self.client.post_authed("/marketplace/getAll", options).await
  }

  /// Searches the aftermarket.
  pub async fn aftermarket(&self, options: &AftermarketOptions<'_>) -> Result<AftermarketResponse> {
    self.client.get("/aftermarket/search", &options.query()).await
  }

  /// Searches expired domains on closeout.
  pub async fn closeouts(&self, options: &CloseoutOptions<'_>) -> Result<CloseoutResponse> {
    self.client.get("/closeout/search", &options.query()).await
  }

  /// Retrieves the closeout of one domain or `None` when it is not on closeout.
  pub async fn closeout(&self, domain: &str) -> Result<Option<Closeout>> {
    let response: CloseoutLookup = self.client.get(&format!("/closeout/get/{}", segment(domain)), &[]).await?;
    Ok(response.closeout)
  }

  /// Buys a domain on closeout.
  pub async fn buy_closeout(&self, domain: &str, options: &CloseoutBuyOptions<'_>) -> Result<CloseoutPurchase> {
    self
      .client
      .write(&format!("/closeout/buy/{}", segment(domain)), options)
      .await
  }
}
