//! Contains all serde structs for the Name.com Core API URL Forwarding endpoints.

use crate::name_com::types::Page;
use serde::{Deserialize, Serialize};

/// Represents a single URL forwarding record.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UrlForwardingRecord {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub id: Option<i32>,
  pub domain_name: String,
  pub host: String,
  pub forwards_to: String,
  #[serde(rename = "type")]
  pub r#type: String, // "redirect", "masked", or "302"
  #[serde(skip_serializing_if = "Option::is_none")]
  pub title: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub meta: Option<String>,
}

/// The internal response for a paginated list of URL forwarding records.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListUrlForwardingResponse {
  #[serde(rename = "urlForwarding", default)]
  pub forwards: Vec<UrlForwardingRecord>,
  pub next_page: Option<i32>,
}

impl Page for ListUrlForwardingResponse {
  type Item = UrlForwardingRecord;
  fn into_parts(self) -> (Vec<UrlForwardingRecord>, Option<i32>) {
    (self.forwards, self.next_page)
  }
}

/// The request body used for creating a new URL forwarding record.
#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UrlForwardingCreatePayload<'a> {
  pub domain_name: &'a str,
  pub host: &'a str,
  pub forwards_to: &'a str,
  #[serde(rename = "type")]
  pub r#type: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub title: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub meta: Option<&'a str>,
}

/// The request body used for updating an existing URL forwarding record.
/// Note that `host` and `domainName` are not included as they are part of the URL path.
#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UrlForwardingUpdatePayload<'a> {
  pub forwards_to: &'a str,
  #[serde(rename = "type")]
  pub r#type: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub title: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub meta: Option<&'a str>,
}

/// The request body used for updating a URL forwarding record by its ID. Unset fields keep their value.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct UrlForwardingPatchPayload<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub host: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub forwards_to: Option<&'a str>,
  #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
  pub r#type: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub title: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub meta: Option<&'a str>,
}
