//! Contains all serde structs for the Porkbun webhook endpoints.

use crate::{porkbun::types::push_query, redact::Redacted};
use crate::porkbun::lenient;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EventTypesResponse {
  #[serde(default)]
  pub event_types: Vec<String>,
}

/// A webhook endpoint.
///
/// `Debug` hides the signing secret.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WebhookEndpoint {
  #[serde(deserialize_with = "lenient::number")]
  pub id: i64,
  pub url: String,
  pub secret: Option<String>,
  #[serde(default)]
  pub events: Vec<String>,
  /// "ACTIVE" or "DISABLED".
  pub status: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub consecutive_failures: Option<u32>,
  pub last_success_date: Option<String>,
  pub last_failure_date: Option<String>,
  pub last_error: Option<String>,
  pub create_date: Option<String>,
}

impl fmt::Debug for WebhookEndpoint {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("WebhookEndpoint")
      .field("id", &self.id)
      .field("url", &self.url)
      .field("secret", &self.secret.as_ref().map(|_| Redacted))
      .field("events", &self.events)
      .field("status", &self.status)
      .field("consecutive_failures", &self.consecutive_failures)
      .field("last_error", &self.last_error)
      .finish_non_exhaustive()
  }
}

#[derive(Deserialize)]
pub(crate) struct EndpointResponse {
  pub endpoint: WebhookEndpoint,
}

#[derive(Deserialize)]
pub(crate) struct EndpointListResponse {
  #[serde(default)]
  pub endpoints: Vec<WebhookEndpoint>,
}

#[derive(Serialize)]
pub(crate) struct CreateBody<'a> {
  pub url: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub events: Option<&'a [&'a str]>,
}

#[derive(Serialize)]
pub(crate) struct IdBody {
  pub id: i64,
}

/// Options for changing a webhook endpoint. Unset fields keep their value.
#[derive(Serialize, Debug, Clone, Default)]
pub struct WebhookUpdateOptions<'a> {
  pub id: i64,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub url: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub events: Option<Vec<&'a str>>,
  /// "ACTIVE" or "DISABLED".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub status: Option<&'a str>,
}

/// The response after sending a test event.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WebhookTest {
  pub event_id: Option<String>,
  pub message: Option<String>,
}

/// Filters for listing deliveries.
#[derive(Debug, Clone, Default)]
pub struct DeliveryOptions<'a> {
  pub endpoint_id: Option<i64>,
  /// "PENDING", "PROCESSING", "DELIVERED" or "FAILED".
  pub status: Option<&'a str>,
  pub start: Option<u64>,
  pub limit: Option<u64>,
}

impl DeliveryOptions<'_> {
  pub(crate) fn query(&self) -> Vec<(&'static str, String)> {
    let mut query = Vec::new();
    push_query(&mut query, "endpointId", self.endpoint_id);
    push_query(&mut query, "status", self.status);
    push_query(&mut query, "start", self.start);
    push_query(&mut query, "limit", self.limit);
    query
  }
}

/// One attempt to deliver an event.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WebhookDelivery {
  #[serde(deserialize_with = "lenient::number")]
  pub id: i64,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub endpoint_id: Option<i64>,
  pub event_type: Option<String>,
  pub event_id: Option<String>,
  pub status: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub attempts: Option<u32>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub max_attempts: Option<u32>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub http_status: Option<u16>,
  pub last_error: Option<String>,
  pub next_attempt_at: Option<String>,
  pub create_date: Option<String>,
  pub delivered_date: Option<String>,
  /// The body that was sent, whose shape depends on the event.
  pub payload: Option<Value>,
}

#[derive(Deserialize)]
pub(crate) struct DeliveryResponse {
  pub delivery: WebhookDelivery,
}

/// One page of deliveries.
#[derive(Deserialize, Debug, Clone)]
pub struct DeliveryListResponse {
  #[serde(default)]
  pub deliveries: Vec<WebhookDelivery>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub total: Option<u64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub start: Option<u64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub limit: Option<u64>,
}
