//! The Notifications (webhook) sub-client for the Name.com Core API.

use self::types::{
  ListSubscriptionsResponse, SubscribePayload, Subscription, SubscriptionResponse, SubscriptionUpdatePayload,
};
use super::{client::NameDotCom, endpoints};
use crate::Result;

pub mod types;

/// Provides access to webhook subscriptions.
///
/// Created via `NameDotCom::notifications()`.
pub struct NotificationsClient<'a> {
  client: &'a NameDotCom,
}

impl<'a> NotificationsClient<'a> {
  pub(super) fn new(client: &'a NameDotCom) -> Self {
    Self { client }
  }

  /// Retrieves every webhook subscription on the account.
  pub async fn list(&self) -> Result<Vec<Subscription>> {
    let response: ListSubscriptionsResponse = self.client.get(endpoints::CORE_V1_NOTIFICATIONS).await?;
    Ok(response.subscriptions)
  }

  /// Subscribes a URL to an event.
  ///
  /// # Arguments
  /// * `event_name` - Such as "domain.transfer.status_change". `WebhookEvent` lists them.
  /// * `url` - Where name.com sends the event.
  /// * `active` - Whether to start sending at once.
  pub async fn subscribe(&self, event_name: &str, url: &str, active: bool) -> Result<Subscription> {
    let body = SubscribePayload {
      event_name,
      url,
      active,
    };
    let response: SubscriptionResponse = self.client.post(endpoints::CORE_V1_NOTIFICATIONS, body).await?;
    Ok(response.subscription)
  }

  /// Changes a subscription's URL or whether it is active.
  pub async fn update(&self, id: i32, payload: SubscriptionUpdatePayload<'_>) -> Result<Subscription> {
    let path = format!("{}/{}", endpoints::CORE_V1_NOTIFICATIONS, id);
    let response: SubscriptionResponse = self.client.put(&path, payload).await?;
    Ok(response.subscription)
  }

  /// Deletes a subscription.
  pub async fn delete(&self, id: i32) -> Result<()> {
    let path = format!("{}/{}", endpoints::CORE_V1_NOTIFICATIONS, id);
    self.client.delete(&path).await
  }
}
