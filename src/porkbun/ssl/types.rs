//! Contains all serde structs for the Porkbun SSL API endpoints.

use crate::redact::Redacted;
use serde::Deserialize;
use std::fmt;

/// The response containing the SSL certificate bundle for a domain.
///
/// Each field contains the respective part of the bundle in PEM format.
/// `Debug` hides the private key.
#[derive(Deserialize, Clone)]
pub struct SslBundleResponse {
  pub status: String,
  // Field names match the API response exactly.
  pub certificatechain: String,
  pub privatekey: String,
  pub publickey: String,
}

impl fmt::Debug for SslBundleResponse {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("SslBundleResponse")
      .field("status", &self.status)
      .field("certificatechain", &self.certificatechain)
      .field("privatekey", &Redacted)
      .field("publickey", &self.publickey)
      .finish()
  }
}
