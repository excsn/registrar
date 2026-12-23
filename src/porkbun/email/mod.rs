//! The Email sub-client: forwards and mailboxes.

use self::types::*;
use super::{client::Porkbun, types::StatusResponse};
use crate::{Result, http::segment};

pub mod types;

/// Provides access to email for a specific domain.
///
/// Created via `Porkbun::email("example.com")`.
pub struct Email<'a> {
  client: &'a Porkbun,
  domain: &'a str,
}

impl<'a> Email<'a> {
  pub(super) fn new(client: &'a Porkbun, domain: &'a str) -> Self {
    Self { client, domain }
  }

  /// Retrieves the email forwards of the domain.
  pub async fn forwards(&self) -> Result<EmailForwardList> {
    self.client.get(&format!("/email/getForwards/{}", segment(self.domain)), &[]).await
  }

  /// Adds an email forward. It may replace the domain's MX records.
  pub async fn add_forward(&self, options: &EmailForwardOptions<'_>) -> Result<EmailForwardAdded> {
    self
      .client
      .write(&format!("/email/addForward/{}", segment(self.domain)), options)
      .await
  }

  /// Deletes an email forward.
  pub async fn delete_forward(&self, address: &str, forward_to: &str) -> Result<EmailForwardDeleted> {
    let body = DeleteForwardBody { address, forward_to };
    self
      .client
      .write_only(&format!("/email/deleteForward/{}", segment(self.domain)), &body)
      .await
  }

  /// Retrieves the mailboxes of the domain.
  pub async fn mailboxes(&self) -> Result<MailboxList> {
    self.client.get(&format!("/email/getMailboxes/{}", segment(self.domain)), &[]).await
  }

  /// Sets up a mailbox that has already been paid for.
  pub async fn setup_mailbox(&self, options: &MailboxSetupOptions<'_>) -> Result<MailboxResponse> {
    self
      .client
      .write(&format!("/email/setupMailbox/{}", segment(self.domain)), options)
      .await
  }

  /// Buys a mailbox and sets it up. This agrees to Porkbun's terms.
  pub async fn create_mailbox(&self, options: &MailboxCreateOptions<'_>) -> Result<MailboxResponse> {
    self
      .client
      .write_agreed(&format!("/email/createMailbox/{}", segment(self.domain)), options)
      .await
  }

  /// Renews a mailbox. This agrees to Porkbun's terms.
  pub async fn renew_mailbox(&self, options: &MailboxRenewOptions<'_>) -> Result<MailboxRenewal> {
    self
      .client
      .write_agreed(&format!("/email/renewMailbox/{}", segment(self.domain)), options)
      .await
  }

  /// Changes a mailbox password. `email_address` is the full address.
  pub async fn set_password(&self, email_address: &str, password: &str) -> Result<StatusResponse> {
    let body = SetPasswordBody {
      email_address,
      password,
    };
    self.client.write_only("/email/setPassword", &body).await
  }
}
