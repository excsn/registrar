//! The Orders sub-client for the Name.com Core API.

use self::types::{ListOrdersOptions, ListOrdersResponse, Order, RefundRequest, RefundResponse};
use super::{client::NameDotCom, endpoints};
use crate::Result;

pub mod types;

/// Provides access to orders and refunds.
///
/// Created via `NameDotCom::orders()`.
pub struct OrdersClient<'a> {
  client: &'a NameDotCom,
}

impl<'a> OrdersClient<'a> {
  pub(super) fn new(client: &'a NameDotCom) -> Self {
    Self { client }
  }

  /// Retrieves every order that matches `options`.
  /// This method handles pagination internally.
  pub async fn list(&self, options: &ListOrdersOptions<'_>) -> Result<Vec<Order>> {
    self
      .client
      .get_all::<ListOrdersResponse>(endpoints::CORE_V1_ORDERS, &options.query())
      .await
  }

  /// Retrieves one order.
  pub async fn get(&self, order_id: i32) -> Result<Order> {
    self.client.get(&format!("{}/{}", endpoints::CORE_V1_ORDERS, order_id)).await
  }

  /// Deletes the domains or products of the given order items and refunds them.
  /// Only items still in their Add Grace Period are eligible.
  pub async fn refund(
    &self,
    order_id: i32,
    order_item_ids: &[i32],
    idempotency_key: Option<&str>,
  ) -> Result<RefundResponse> {
    let body = RefundRequest {
      order_id,
      order_item_ids,
    };
    self
      .client
      .post_idempotent(endpoints::CORE_V1_REFUND, body, idempotency_key)
      .await
  }
}
