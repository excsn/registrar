//! Contains all serde structs for the Name.com Core API Email Forwarding endpoints.

use crate::name_com::types::Page;
use serde::{Deserialize, Serialize};

/// Represents a single email forwarding rule.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EmailForwarding {
  pub domain_name: String,
  /// The part before the `@`.
  pub email_box: String,
  pub email_to: String,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListEmailForwardingResponse {
  #[serde(default)]
  pub email_forwarding: Vec<EmailForwarding>,
  pub next_page: Option<i32>,
}

impl Page for ListEmailForwardingResponse {
  type Item = EmailForwarding;
  fn into_parts(self) -> (Vec<EmailForwarding>, Option<i32>) {
    (self.email_forwarding, self.next_page)
  }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmailForwardingCreatePayload<'a> {
  pub email_box: &'a str,
  pub email_to: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmailForwardingUpdatePayload<'a> {
  pub email_to: &'a str,
}
