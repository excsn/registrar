//! Contains all serde structs for the Name.com Core API Transfer endpoints.

use crate::{
  name_com::types::{Contacts, Page},
  redact::Redacted,
};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Represents a transfer into the account.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Transfer {
  pub domain_name: String,
  /// Such as "pending_transfer", "completed" or "failed".
  pub status: String,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListTransfersResponse {
  #[serde(default)]
  pub transfers: Vec<Transfer>,
  pub next_page: Option<i32>,
}

impl Page for ListTransfersResponse {
  type Item = Transfer;
  fn into_parts(self) -> (Vec<Transfer>, Option<i32>) {
    (self.transfers, self.next_page)
  }
}

/// The request body used for transferring a domain from another registrar.
///
/// `Debug` hides the auth code.
#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct CreateTransferPayload<'a> {
  pub domain_name: &'a str,
  pub auth_code: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub privacy_enabled: Option<bool>,
  /// Required for a premium domain.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub purchase_price: Option<f64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub contacts: Option<&'a Contacts>,
}

impl fmt::Debug for CreateTransferPayload<'_> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("CreateTransferPayload")
      .field("domain_name", &self.domain_name)
      .field("auth_code", &Redacted)
      .field("privacy_enabled", &self.privacy_enabled)
      .field("purchase_price", &self.purchase_price)
      .field("contacts", &self.contacts)
      .finish()
  }
}

/// Registry statuses that may stop a transfer.
#[derive(Deserialize, Debug, Clone)]
pub struct TransferWarnings {
  pub message: Option<String>,
  #[serde(default)]
  pub statuses: Vec<String>,
}

/// The response after starting a transfer.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CreateTransferResponse {
  pub order: i32,
  pub total_paid: f64,
  pub transfer: Transfer,
  pub warnings: Option<TransferWarnings>,
}

/// The response after cancelling a transfer to another registrar.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CancelTransferOutResponse {
  pub domain_name: String,
  pub status: String,
}

/// The request body used for moving a domain from another name.com account.
///
/// `Debug` hides the auth code.
#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct InternalTransferPayload<'a> {
  pub domain_name: &'a str,
  pub auth_code: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub contacts: Option<&'a Contacts>,
}

impl fmt::Debug for InternalTransferPayload<'_> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("InternalTransferPayload")
      .field("domain_name", &self.domain_name)
      .field("auth_code", &Redacted)
      .field("contacts", &self.contacts)
      .finish()
  }
}

/// Whether a domain can be moved between name.com accounts.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TransferEligibility {
  pub domain_name: String,
  /// Whether the domain is registered at name.com.
  pub at_name: bool,
  pub supports_internal_transfer: bool,
}
