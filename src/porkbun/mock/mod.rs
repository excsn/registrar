//! The Mock sub-client. Porkbun's mock server answers with example responses and changes nothing.

use self::types::*;
use super::{client::Porkbun, types::push_query};
use crate::{Result, http::segment};
use serde_json::Value;

pub mod types;

/// Provides access to the mock server, which needs no credentials.
///
/// Created via `Porkbun::mock()`.
pub struct Mock<'a> {
  client: &'a Porkbun,
}

impl<'a> Mock<'a> {
  pub(super) fn new(client: &'a Porkbun) -> Self {
    Self { client }
  }

  /// Retrieves every endpoint the mock server knows.
  pub async fn endpoints(&self) -> Result<Vec<MockEndpoint>> {
    let response: MockDirectory = self.client.get_public("/mock", &[]).await?;
    Ok(response.endpoints)
  }

  /// Retrieves the example response of an endpoint.
  ///
  /// # Arguments
  /// * `path` - The endpoint's path, such as "/dns/create/example.com".
  /// * `error` - Asks for the endpoint's error response, which is returned as an `Error`.
  pub async fn response(&self, path: &str, error: bool) -> Result<Value> {
    let mut query = Vec::new();
    push_query(&mut query, "status", error.then_some("error"));
    let segments: Vec<_> = path.trim_start_matches('/').split('/').map(segment).collect();
    let path = segments.join("/");
    self.client.get_public(&format!("/mock/{path}"), &query).await
  }
}
