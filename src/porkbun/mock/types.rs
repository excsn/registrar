//! Contains all serde structs for the Porkbun mock server.

use serde::Deserialize;

/// An endpoint of the mock server.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MockEndpoint {
  pub method: String,
  pub path: String,
  pub summary: Option<String>,
  pub mock_url: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct MockDirectory {
  #[serde(default)]
  pub endpoints: Vec<MockEndpoint>,
}
