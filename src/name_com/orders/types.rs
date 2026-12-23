//! Contains all serde structs for the Name.com Core API Order endpoints.

use crate::name_com::types::{Page, push_query};
use serde::{Deserialize, Serialize};

/// Filters for listing orders. The default matches every order.
#[derive(Debug, Clone, Default)]
pub struct ListOrdersOptions<'a> {
  /// "asc" or "desc".
  pub dir: Option<&'a str>,
  pub domain_name: Option<&'a str>,
  pub tld: Option<&'a str>,
  pub create_date_start: Option<&'a str>,
  pub create_date_end: Option<&'a str>,
  pub r#type: Option<&'a str>,
  /// "success", "failed", "initialized", "review" or "started".
  pub order_status: Option<&'a str>,
}

impl ListOrdersOptions<'_> {
  pub(crate) fn query(&self) -> Vec<(&'static str, String)> {
    let mut query = Vec::new();
    push_query(&mut query, "dir", self.dir);
    push_query(&mut query, "domainName", self.domain_name);
    push_query(&mut query, "tld", self.tld);
    push_query(&mut query, "createDateStart", self.create_date_start);
    push_query(&mut query, "createDateEnd", self.create_date_end);
    push_query(&mut query, "type", self.r#type);
    push_query(&mut query, "orderStatus", self.order_status);
    query
  }
}

/// One item of an order.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OrderItem {
  pub id: i32,
  pub name: Option<String>,
  pub tld: Option<String>,
  #[serde(rename = "type")]
  pub r#type: String,
  pub status: String,
  pub quantity: i32,
  pub duration: i32,
  /// The unit of `duration`, such as "year".
  pub interval: Option<String>,
  pub price: f64,
  pub price_non_usd: Option<f64>,
  pub original_price: Option<f64>,
  pub tax_amount: Option<f64>,
  pub is_refundable: bool,
}

/// Represents an order.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Order {
  pub id: Option<i32>,
  pub create_date: Option<String>,
  pub status: Option<String>,
  pub registrar: Option<String>,
  pub currency: Option<String>,
  pub currency_rate: Option<f64>,
  pub auth_amount: Option<f64>,
  pub final_amount: Option<f64>,
  pub total_capture: Option<f64>,
  pub total_refund: Option<f64>,
  #[serde(default)]
  pub order_items: Vec<OrderItem>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListOrdersResponse {
  #[serde(default)]
  pub orders: Vec<Order>,
  pub next_page: Option<i32>,
}

impl Page for ListOrdersResponse {
  type Item = Order;
  fn into_parts(self) -> (Vec<Order>, Option<i32>) {
    (self.orders, self.next_page)
  }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RefundRequest<'a> {
  pub order_id: i32,
  pub order_item_ids: &'a [i32],
}

/// The outcome for one refunded item.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RefundItemResult {
  pub order_id: i32,
  pub order_item_id: i32,
  /// "refunded", "failed", "initialized" or "canceled".
  pub order_item_status: String,
  pub refund_amount: f64,
  pub message: Option<String>,
}

/// The outcome of a refund request.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RefundResponse {
  pub results: Vec<RefundItemResult>,
  pub total_refund_amount: f64,
}
