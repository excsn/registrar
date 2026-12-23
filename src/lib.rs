//! # Registrar
//!
//! A unified client for domain registrar APIs.
//!
//! This crate provides a strongly-typed, asynchronous interface to interact with
//! various domain registrar APIs. Each registrar is enabled via a feature flag
//! to keep the crate lightweight.
//!
//! ## Currently Supported Registrars
//!
//! - `porkbun` (requires the "porkbun" feature)
//! - `name-com` (requires the "name-com" feature)
//!

use std::{fmt, time::Duration};
use thiserror::Error;

#[cfg(any(feature = "porkbun", feature = "name-com"))]
mod http;
#[cfg(any(feature = "porkbun", feature = "name-com"))]
mod redact;

/// An error a registrar's API answered with. `Display` shows the message.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ApiError {
  /// The HTTP status. Porkbun can report an error with status 200.
  pub status: u16,
  /// Porkbun's name for the error, such as "INVALID_DOMAIN". Name.com sends none.
  pub code: Option<String>,
  /// The message as the API sent it.
  pub message: String,
  /// How long to wait before trying again, when the API says so.
  pub retry_after: Option<Duration>,
}

impl fmt::Display for ApiError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(&self.message)
  }
}

/// A universal error type for all registrar operations.
///
/// This enum consolidates errors from the underlying HTTP client, JSON
/// serialization/deserialization, and specific API error messages
/// returned by the registrar.
#[derive(Error, Debug)]
pub enum Error {
  /// An error occurred during the HTTP request. This could be a network issue,
  /// a DNS problem, or an invalid certificate.
  #[error("HTTP request failed: {0}")]
  Http(#[from] fibre_http::Error),

  /// An error occurred while serializing a request to JSON or deserializing
  /// a response from JSON.
  #[error("Failed to parse JSON: {0}")]
  Json(#[from] serde_json::Error),

  /// The registrar's API answered with an error.
  #[error("API Error: {0}")]
  Api(ApiError),

  /// A call inside `porkbun::Porkbun::dry_run` has no dry run, so it was not sent. Holds its path.
  #[cfg(feature = "porkbun")]
  #[error("No dry run available: {0}")]
  NoDryRun(String),
}

/// A specialized `Result` type for registrar operations.
///
/// This type alias simplifies function signatures throughout the crate
/// by using `registrar::Error` as the default error type.
pub type Result<T> = std::result::Result<T, Error>;

// Conditionally compile and expose the porkbun module.
// This block of code will only be included if the "porkbun" feature
// is enabled by the user of this crate.
#[cfg(feature = "porkbun")]
pub mod porkbun;

// This block of code will only be included if the "name-com" feature
// is enabled by the user of this crate.
#[cfg(feature = "name-com")]
pub mod name_com;