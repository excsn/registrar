//! Contains all serde structs for the Name.com Core API pricing endpoints.

use crate::{name_com::types::Page, redact::Redacted};
use serde::Deserialize;
use std::fmt;

/// The prices of one TLD in US dollars. A price is `None` when the TLD does not offer that order type.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TldPrice {
  pub tld: String,
  /// In years.
  pub duration: i32,
  pub registration_price: Option<f64>,
  pub registration_retail_price: Option<f64>,
  pub registration_original_price: Option<f64>,
  pub renewal_price: Option<f64>,
  pub renewal_retail_price: Option<f64>,
  pub renewal_original_price: Option<f64>,
  pub domain_restoration_price: Option<f64>,
  pub domain_restoration_retail_price: Option<f64>,
  pub domain_restoration_original_price: Option<f64>,
  pub transfer_in_price: Option<f64>,
  pub transfer_in_retail_price: Option<f64>,
  pub transfer_in_original_price: Option<f64>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListTldPricesResponse {
  #[serde(default)]
  pub pricing: Vec<TldPrice>,
  pub next_page: Option<i32>,
}

impl Page for ListTldPricesResponse {
  type Item = TldPrice;
  fn into_parts(self) -> (Vec<TldPrice>, Option<i32>) {
    (self.pricing, self.next_page)
  }
}

/// A temporary link to the premium domain list.
///
/// `Debug` hides the link, which grants access by itself.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PremiumDomainsDownload {
  pub download_url: String,
  pub expire_date: String,
}

impl fmt::Debug for PremiumDomainsDownload {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("PremiumDomainsDownload")
      .field("download_url", &Redacted)
      .field("expire_date", &self.expire_date)
      .finish()
  }
}
