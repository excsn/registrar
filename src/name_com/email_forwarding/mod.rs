//! The Email Forwarding sub-client for the Name.com Core API.

use self::types::{EmailForwarding, EmailForwardingCreatePayload, EmailForwardingUpdatePayload, ListEmailForwardingResponse};
use super::{client::NameDotCom, endpoints};
use crate::{Result, http::segment};

pub mod types;

/// Provides access to email forwarding for a specific domain.
///
/// Created via `NameDotCom::email_forwarding("example.org")`.
pub struct EmailForwardingClient<'a> {
  client: &'a NameDotCom,
  domain_name: &'a str,
}

impl<'a> EmailForwardingClient<'a> {
  pub(super) fn new(client: &'a NameDotCom, domain_name: &'a str) -> Self {
    Self { client, domain_name }
  }

  fn path(&self) -> String {
    format!(
      "{}/{}{}",
      endpoints::CORE_V1_DOMAINS_PREFIX,
      segment(self.domain_name),
      endpoints::CORE_V1_EMAIL_FORWARDING_SUFFIX
    )
  }

  /// Retrieves every email forwarding rule for the domain.
  /// This method handles pagination internally.
  pub async fn list(&self) -> Result<Vec<EmailForwarding>> {
    self.client.get_all::<ListEmailForwardingResponse>(&self.path(), &[]).await
  }

  /// Retrieves one rule.
  ///
  /// # Arguments
  /// * `email_box` - The part before the `@`, such as "info".
  pub async fn get(&self, email_box: &str) -> Result<EmailForwarding> {
    self.client.get(&format!("{}/{}", self.path(), segment(email_box))).await
  }

  /// Creates a rule. The first one on a domain may change its MX records.
  pub async fn create(&self, email_box: &str, email_to: &str) -> Result<EmailForwarding> {
    let body = EmailForwardingCreatePayload { email_box, email_to };
    self.client.post(&self.path(), body).await
  }

  /// Changes where a rule forwards to.
  pub async fn update(&self, email_box: &str, email_to: &str) -> Result<EmailForwarding> {
    let body = EmailForwardingUpdatePayload { email_to };
    self.client.put(&format!("{}/{}", self.path(), segment(email_box)), body).await
  }

  /// Deletes a rule.
  pub async fn delete(&self, email_box: &str) -> Result<()> {
    self.client.delete(&format!("{}/{}", self.path(), segment(email_box))).await
  }
}
