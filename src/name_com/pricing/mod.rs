//! The Pricing sub-client for the Name.com Core API.

use self::types::{ListTldPricesResponse, PremiumDomainsDownload, TldPrice};
use super::{client::NameDotCom, endpoints};
use crate::Result;

pub mod types;

/// Provides access to TLD prices and the premium domain list.
///
/// Created via `NameDotCom::pricing()`.
pub struct PricingClient<'a> {
  client: &'a NameDotCom,
}

impl<'a> PricingClient<'a> {
  pub(super) fn new(client: &'a NameDotCom) -> Self {
    Self { client }
  }

  /// Retrieves prices in US dollars, for every supported TLD when `tlds` is empty.
  /// This method handles pagination internally.
  ///
  /// # Arguments
  /// * `tlds` - At most 25 TLDs, in ASCII form such as "xn--9dbq2a".
  /// * `duration` - The registration length in years.
  pub async fn tlds(&self, tlds: &[&str], duration: Option<i32>) -> Result<Vec<TldPrice>> {
    let mut query: Vec<(&'static str, String)> = tlds.iter().map(|tld| ("tlds", tld.to_string())).collect();
    if let Some(duration) = duration {
      query.push(("duration", duration.to_string()));
    }
    self
      .client
      .get_all::<ListTldPricesResponse>(endpoints::CORE_V1_TLD_PRICING, &query)
      .await
  }

  /// Retrieves a temporary link to the list of premium domains.
  pub async fn premium_domains(&self) -> Result<PremiumDomainsDownload> {
    self.client.get(endpoints::CORE_V1_PREMIUM_DOMAINS).await
  }
}
