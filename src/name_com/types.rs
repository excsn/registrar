//! Contains top-level and shared data structures for the Name.com API.

use serde::{Deserialize, Serialize};

/// A standard error response from the Name.com API.
///
/// This is used internally to parse error messages when API calls fail,
/// and the message is then wrapped in our crate's `Error::Api`.
#[derive(Deserialize, Debug, Clone)]
pub(crate) struct ErrorResponse {
  pub message: String,
}

/// The response for a successful "hello" command.
/// This confirms connectivity to the Name.com API service.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Hello {
  #[serde(default)] // Good practice in case they ever omit it
  pub motd: String,
  pub server_name: String,
  pub server_time: String,
  pub username: String,
}

/// A contact of a domain or an account.
///
/// When sent to the API, a contact replaces the stored one whole, so every field the TLD requires must be set.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Contact {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub first_name: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub last_name: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub company_name: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub address1: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub address2: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub city: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub state: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub zip: Option<String>,
  /// The ISO 3166-1 alpha-2 code.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub country: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub email: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub phone: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub fax: Option<String>,
  /// Set by the API and never sent.
  #[serde(skip_serializing)]
  pub is_verified: Option<bool>,
  /// Set by the API and never sent.
  #[serde(skip_serializing)]
  pub verification_id: Option<i64>,
}

/// The contacts of a domain or an account by role.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct Contacts {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub registrant: Option<Contact>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub admin: Option<Contact>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub tech: Option<Contact>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub billing: Option<Contact>,
}

#[derive(Serialize)]
pub(crate) struct Empty {}

/// One page of a paginated list.
pub(crate) trait Page {
  type Item;
  /// The items and the number of the next page, if there is one.
  fn into_parts(self) -> (Vec<Self::Item>, Option<i32>);
}

pub(crate) fn push_query<T: ToString>(query: &mut Vec<(&'static str, String)>, name: &'static str, value: Option<T>) {
  if let Some(value) = value {
    query.push((name, value.to_string()));
  }
}
