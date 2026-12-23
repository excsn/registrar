//! Contains all serde structs for the Porkbun email endpoints. Amounts are in US cents.

use crate::{porkbun::types::Payment, redact::Redacted};
use crate::porkbun::lenient;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;

/// An email forward.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EmailForward {
  pub address: String,
  pub forward_to: String,
  pub created: Option<String>,
}

/// How many of a limited thing are in use.
#[derive(Deserialize, Debug, Clone)]
pub struct Usage {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub used: Option<u64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub max: Option<u64>,
}

/// The email forwards of a domain.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EmailForwardList {
  pub domain: Option<String>,
  #[serde(default)]
  pub forwards: Vec<EmailForward>,
  pub limits: Option<Usage>,
  /// Whether the domain's MX records point at Porkbun.
  pub dns_configured: Option<bool>,
}

/// Options for adding an email forward.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct EmailForwardOptions<'a> {
  pub address: &'a str,
  pub forward_to: &'a str,
  /// Allows Porkbun to replace existing MX records.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub confirm_dns_changes: Option<bool>,
}

/// An MX record that was removed.
#[derive(Deserialize, Debug, Clone)]
pub struct RemovedMxRecord {
  pub id: Option<String>,
  pub content: Option<String>,
  pub prio: Option<String>,
}

/// What adding a forward changed in DNS.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EmailDnsChanges {
  #[serde(default)]
  pub mx_records_removed: Vec<RemovedMxRecord>,
  /// "set", "merge", "unchanged" or "unchanged_over_limits".
  pub spf: Option<String>,
  pub spf_before: Option<String>,
  pub spf_after: Option<String>,
}

/// The response after adding a forward.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EmailForwardAdded {
  pub address: Option<String>,
  pub forward_to: Option<String>,
  pub dns_changes: Option<EmailDnsChanges>,
  pub limits: Option<Usage>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DeleteForwardBody<'a> {
  pub address: &'a str,
  pub forward_to: &'a str,
}

/// The response after deleting a forward.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EmailForwardDeleted {
  pub address: Option<String>,
  pub forward_to: Option<String>,
  pub dns_records_removed: Option<bool>,
}

/// A mailbox.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Mailbox {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub id: Option<i64>,
  /// `None` until the mailbox is set up.
  pub address: Option<String>,
  /// "PENDINGSETUP", "ACTIVE", "SUSPENDED" or "PAUSED".
  pub status: Option<String>,
  pub trial: Option<bool>,
  pub expires: Option<String>,
  pub quota: Option<String>,
  pub auto_renews: Option<bool>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub renewal_price: Option<i64>,
}

/// A recurring price.
#[derive(Deserialize, Debug, Clone)]
pub struct RecurringPrice {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub amount: Option<i64>,
  pub formatted: Option<String>,
  pub interval: Option<String>,
}

/// The mailboxes of a domain.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MailboxList {
  #[serde(default)]
  pub mailboxes: Vec<Mailbox>,
  pub price: Option<RecurringPrice>,
  /// IMAP and SMTP settings. Porkbun does not document their shape.
  pub client_settings: Option<Value>,
}

/// Options for setting up a paid mailbox.
///
/// `Debug` hides the password.
#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct MailboxSetupOptions<'a> {
  pub address: &'a str,
  /// Porkbun makes one up when this is `None`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub password: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub mailbox_id: Option<i64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub confirm_dns_changes: Option<bool>,
}

impl fmt::Debug for MailboxSetupOptions<'_> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("MailboxSetupOptions")
      .field("address", &self.address)
      .field("password", &self.password.map(|_| Redacted))
      .field("mailbox_id", &self.mailbox_id)
      .field("confirm_dns_changes", &self.confirm_dns_changes)
      .finish()
  }
}

/// Options for buying a mailbox.
///
/// `Debug` hides the password.
#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct MailboxCreateOptions<'a> {
  pub address: &'a str,
  /// Porkbun makes one up when this is `None`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub password: Option<&'a str>,
  /// The expected price, which must match.
  pub cost: i64,
  #[serde(flatten)]
  pub payment: Payment<'a>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub confirm_dns_changes: Option<bool>,
}

impl fmt::Debug for MailboxCreateOptions<'_> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("MailboxCreateOptions")
      .field("address", &self.address)
      .field("password", &self.password.map(|_| Redacted))
      .field("cost", &self.cost)
      .field("payment", &self.payment)
      .field("confirm_dns_changes", &self.confirm_dns_changes)
      .finish()
  }
}

/// Options for renewing a mailbox, named by its ID or its address.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct MailboxRenewOptions<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub mailbox_id: Option<i64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub address: Option<&'a str>,
  /// The expected price, which must match.
  pub cost: i64,
  #[serde(flatten)]
  pub payment: Payment<'a>,
}

/// The response after setting up or buying a mailbox.
///
/// `Debug` hides the password.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MailboxResponse {
  pub domain: Option<String>,
  pub mailbox: Option<Mailbox>,
  pub password: Option<String>,
  pub password_generated: Option<bool>,
  /// Porkbun does not document this field's shape.
  pub dns_changes: Option<Value>,
  /// IMAP and SMTP settings. Porkbun does not document their shape.
  pub client_settings: Option<Value>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub order_id: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub charged: Option<i64>,
  pub message: Option<String>,
}

impl fmt::Debug for MailboxResponse {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("MailboxResponse")
      .field("domain", &self.domain)
      .field("mailbox", &self.mailbox)
      .field("password", &self.password.as_ref().map(|_| Redacted))
      .field("password_generated", &self.password_generated)
      .field("order_id", &self.order_id)
      .field("charged", &self.charged)
      .field("message", &self.message)
      .finish_non_exhaustive()
  }
}

/// The response after renewing a mailbox.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MailboxRenewal {
  pub mailbox: Option<Mailbox>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub order_id: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub charged: Option<i64>,
  pub message: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetPasswordBody<'a> {
  pub email_address: &'a str,
  pub password: &'a str,
}
