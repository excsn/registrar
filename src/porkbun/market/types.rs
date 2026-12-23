//! Contains all serde structs for the Porkbun marketplace, aftermarket and closeout endpoints.

use crate::porkbun::types::{Payment, push_query};
use crate::porkbun::lenient;
use serde::{Deserialize, Serialize};

/// Filters for marketplace listings.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct ListingOptions<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub start: Option<u64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub limit: Option<u64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub query: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub tlds: Option<Vec<&'a str>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sld_length_min: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sld_length_max: Option<u32>,
  /// "domain", "tld", "price" or "sld_length".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sort_name: Option<&'a str>,
  /// "asc" or "desc".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sort_direction: Option<&'a str>,
}

/// A marketplace listing.
#[derive(Deserialize, Debug, Clone)]
pub struct Listing {
  pub domain: String,
  pub tld: Option<String>,
  pub create_date: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub sld_length: Option<u32>,
  /// In US dollars.
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub price: Option<f64>,
}

/// One page of marketplace listings.
#[derive(Deserialize, Debug, Clone)]
pub struct ListingResponse {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub count: Option<u64>,
  pub filtered: Option<bool>,
  #[serde(default)]
  pub domains: Vec<Listing>,
}

/// Filters for the aftermarket.
#[derive(Debug, Clone, Default)]
pub struct AftermarketOptions<'a> {
  pub query: &'a str,
  pub tld: Option<&'a str>,
  /// "buy_now", "make_offer" or "auction".
  pub sale_type: Option<&'a str>,
  pub price_min: Option<i64>,
  pub price_max: Option<i64>,
  pub limit: Option<u64>,
}

impl AftermarketOptions<'_> {
  pub(crate) fn query(&self) -> Vec<(&'static str, String)> {
    let mut query = vec![("query", self.query.to_string())];
    push_query(&mut query, "tld", self.tld);
    push_query(&mut query, "saleType", self.sale_type);
    push_query(&mut query, "priceMin", self.price_min);
    push_query(&mut query, "priceMax", self.price_max);
    push_query(&mut query, "limit", self.limit);
    query
  }
}

/// An aftermarket listing.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AftermarketListing {
  pub domain: String,
  pub tld: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub price: Option<i64>,
  pub price_display: Option<String>,
  /// "buy_now_price", "minimum_offer" or "current_bid".
  pub price_meaning: Option<String>,
  pub sale_type: Option<String>,
  pub source: Option<String>,
  pub fast_transfer: Option<bool>,
  pub buy_url: Option<String>,
}

/// The result of an aftermarket search.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AftermarketResponse {
  pub exact_match: Option<AftermarketListing>,
  #[serde(default)]
  pub listings: Vec<AftermarketListing>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub count: Option<u64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub total: Option<u64>,
  #[serde(default)]
  pub sources_unavailable: Vec<String>,
  pub note: Option<String>,
}

/// Filters for closeouts.
#[derive(Debug, Clone, Default)]
pub struct CloseoutOptions<'a> {
  pub query: Option<&'a str>,
  pub tld: Option<&'a str>,
  pub name_length: Option<u32>,
  pub age_min: Option<u32>,
  pub age_max: Option<u32>,
  pub price_min: Option<i64>,
  pub price_max: Option<i64>,
  pub sort_name: Option<&'a str>,
  pub sort_direction: Option<&'a str>,
  pub start: Option<u64>,
  pub limit: Option<u64>,
}

impl CloseoutOptions<'_> {
  pub(crate) fn query(&self) -> Vec<(&'static str, String)> {
    let mut query = Vec::new();
    push_query(&mut query, "query", self.query);
    push_query(&mut query, "tld", self.tld);
    push_query(&mut query, "nameLength", self.name_length);
    push_query(&mut query, "ageMin", self.age_min);
    push_query(&mut query, "ageMax", self.age_max);
    push_query(&mut query, "priceMin", self.price_min);
    push_query(&mut query, "priceMax", self.price_max);
    push_query(&mut query, "sortName", self.sort_name);
    push_query(&mut query, "sortDirection", self.sort_direction);
    push_query(&mut query, "start", self.start);
    push_query(&mut query, "limit", self.limit);
    query
  }
}

/// An expired domain on closeout.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Closeout {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub closeout_id: Option<i64>,
  pub domain: String,
  pub tld: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub price: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub provider_renewal_price: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub renewal_price: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub total_price: Option<i64>,
  pub local_domain: Option<bool>,
  /// In years.
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub age: Option<i64>,
  pub registration_date: Option<String>,
  pub end_time: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub name_length: Option<u32>,
  pub is_idn: Option<bool>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub estibot_appraisal: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub monthly_visitors: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub inbound_links: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub expired_revenue: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub other_tld_count: Option<i64>,
}

/// One page of closeouts.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CloseoutResponse {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub count: Option<u64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub total_available: Option<u64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub start: Option<u64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub limit: Option<u64>,
  #[serde(default)]
  pub closeouts: Vec<Closeout>,
}

#[derive(Deserialize)]
pub(crate) struct CloseoutLookup {
  pub closeout: Option<Closeout>,
}

/// Options for buying a closeout.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct CloseoutBuyOptions<'a> {
  /// The expected total price, which must match.
  pub cost: i64,
  #[serde(flatten)]
  pub payment: Payment<'a>,
}

/// The response after buying a closeout.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CloseoutPurchase {
  pub domain: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub order_id: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub closeout_id: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub closeout_price: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub renewal_price: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub total_price: Option<i64>,
  pub message: Option<String>,
}
