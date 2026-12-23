//! Contains all serde structs for the Name.com Core API Account endpoints.

use crate::{name_com::types::Contacts, redact::Redacted};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Deserialize, Debug, Clone)]
pub(crate) struct AccountBalance {
  pub balance: f64,
}

/// The details of an account to create.
///
/// `Debug` hides the password.
#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct CreateAccountPayload<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub account_name: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub password: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub auto_renew: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub contacts: Option<&'a Contacts>,
}

impl fmt::Debug for CreateAccountPayload<'_> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("CreateAccountPayload")
      .field("account_name", &self.account_name)
      .field("password", &self.password.map(|_| Redacted))
      .field("auto_renew", &self.auto_renew)
      .field("contacts", &self.contacts)
      .finish()
  }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateAccountRequest<'a> {
  pub account: &'a CreateAccountPayload<'a>,
  pub tos: bool,
  pub api_tos: bool,
}

/// The new account and the API token made for it.
///
/// `Debug` hides the token.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CreateAccountResponse {
  pub account_name: String,
  pub api_token: String,
  pub api_token_name: String,
}

impl fmt::Debug for CreateAccountResponse {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("CreateAccountResponse")
      .field("account_name", &self.account_name)
      .field("api_token", &Redacted)
      .field("api_token_name", &self.api_token_name)
      .finish()
  }
}
