//! The Webhooks sub-client.

use self::types::*;
use super::{client::Porkbun, types::StatusResponse};
use crate::Result;

pub mod types;

/// Provides access to outbound webhooks.
///
/// Created via `Porkbun::webhooks()`.
pub struct Webhooks<'a> {
  client: &'a Porkbun,
}

impl<'a> Webhooks<'a> {
  pub(super) fn new(client: &'a Porkbun) -> Self {
    Self { client }
  }

  /// Retrieves the event types a webhook can receive.
  pub async fn event_types(&self) -> Result<Vec<String>> {
    let response: EventTypesResponse = self.client.get("/webhook/eventTypes", &[]).await?;
    Ok(response.event_types)
  }

  /// Retrieves every webhook endpoint.
  pub async fn list(&self) -> Result<Vec<WebhookEndpoint>> {
    let response: EndpointListResponse = self.client.get("/webhook/list", &[]).await?;
    Ok(response.endpoints)
  }

  /// Retrieves one webhook endpoint.
  pub async fn get(&self, id: i64) -> Result<WebhookEndpoint> {
    let response: EndpointResponse = self.client.get(&format!("/webhook/get/{id}"), &[]).await?;
    Ok(response.endpoint)
  }

  /// Creates a webhook endpoint, which receives every event when `events` is `None`.
  pub async fn create(&self, url: &str, events: Option<&[&str]>) -> Result<WebhookEndpoint> {
    let body = CreateBody { url, events };
    let response: EndpointResponse = self.client.write("/webhook/create", &body).await?;
    Ok(response.endpoint)
  }

  /// Changes a webhook endpoint.
  pub async fn update(&self, options: &WebhookUpdateOptions<'_>) -> Result<WebhookEndpoint> {
    let response: EndpointResponse = self.client.write("/webhook/update", options).await?;
    Ok(response.endpoint)
  }

  /// Replaces the secret that signs an endpoint's deliveries.
  pub async fn rotate_secret(&self, id: i64) -> Result<WebhookEndpoint> {
    let response: EndpointResponse = self.client.write("/webhook/rotateSecret", &IdBody { id }).await?;
    Ok(response.endpoint)
  }

  /// Sends a test event to an endpoint.
  pub async fn test(&self, id: i64) -> Result<WebhookTest> {
    self.client.write("/webhook/test", &IdBody { id }).await
  }

  /// Deletes a webhook endpoint.
  pub async fn delete(&self, id: i64) -> Result<StatusResponse> {
    self.client.write("/webhook/delete", &IdBody { id }).await
  }

  /// Retrieves one page of deliveries.
  pub async fn deliveries(&self, options: &DeliveryOptions<'_>) -> Result<DeliveryListResponse> {
    self.client.get("/webhook/deliveries", &options.query()).await
  }

  /// Retrieves one delivery.
  pub async fn delivery(&self, id: i64) -> Result<WebhookDelivery> {
    let response: DeliveryResponse = self.client.get(&format!("/webhook/delivery/{id}"), &[]).await?;
    Ok(response.delivery)
  }

  /// Sends a delivery again.
  pub async fn resend(&self, delivery_id: i64) -> Result<WebhookDelivery> {
    let response: DeliveryResponse = self
      .client
      .write("/webhook/resend", &IdBody { id: delivery_id })
      .await?;
    Ok(response.delivery)
  }
}
