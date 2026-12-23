//! The Sandbox sub-client. Its endpoints only accept sandbox API keys.

use self::types::*;
use super::{client::Porkbun, types::Empty};
use crate::Result;

pub mod types;

/// Provides access to the sandbox account.
///
/// Created via `Porkbun::sandbox()`.
pub struct Sandbox<'a> {
  client: &'a Porkbun,
}

impl<'a> Sandbox<'a> {
  pub(super) fn new(client: &'a Porkbun) -> Self {
    Self { client }
  }

  /// Adds play money to the sandbox balance, in US cents.
  pub async fn topup(&self, amount: Option<i64>) -> Result<SandboxTopup> {
    self.client.write_only("/sandbox/topup", &TopupBody { amount }).await
  }

  /// Deletes every sandbox domain and resets the balance.
  pub async fn reset(&self) -> Result<SandboxReset> {
    self.client.write_only("/sandbox/reset", &Empty {}).await
  }

  /// Sends a made-up event to the sandbox webhooks.
  ///
  /// # Arguments
  /// * `event_type` - Such as "domain.registered".
  /// * `domain` - The domain the event names.
  pub async fn trigger_webhook(&self, event_type: &str, domain: Option<&str>) -> Result<SandboxWebhook> {
    let body = TriggerBody { event_type, domain };
    self.client.write_only("/sandbox/triggerWebhook", &body).await
  }
}
