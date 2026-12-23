//! Contains all serde structs for the Name.com Core API Contact Verification endpoints.

use crate::name_com::types::Page;
use serde::Deserialize;

/// A contact that has not been verified yet.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UnverifiedContact {
  pub verification_id: i64,
  pub create_date: String,
  /// The deadline, after which the contact's domains may be suspended.
  pub verify_by: String,
  pub email: String,
  #[serde(default)]
  pub domains: Vec<String>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListUnverifiedContactsResponse {
  #[serde(default)]
  pub unverified_contacts: Vec<UnverifiedContact>,
  pub next_page: Option<i32>,
}

impl Page for ListUnverifiedContactsResponse {
  type Item = UnverifiedContact;
  fn into_parts(self) -> (Vec<UnverifiedContact>, Option<i32>) {
    (self.unverified_contacts, self.next_page)
  }
}

/// The outcome of asking for another verification email.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ContactVerificationResend {
  pub sent: bool,
  pub verification_id: i64,
  /// The earliest time another email may be requested.
  pub next_eligible_at: String,
}
