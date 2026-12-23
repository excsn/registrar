//! The API Keys sub-client: app authorization, sharing and revoking.

use self::types::{
  ApiKeyClaim, ApiKeyGrant, ApiKeyRequest, ApiKeyRequestOptions, ApiKeyRevocation, ApiKeyShare, ApiKeyShareOptions,
  ApiKeyShareResponse, ClaimBody, ListSharesResponse, RetrieveBody, RevokeBody, RevokeShareBody,
};
use super::{client::Porkbun, types::StatusResponse};
use crate::Result;

pub mod types;

/// Provides access to API key management.
///
/// Created via `Porkbun::api_keys()`.
pub struct ApiKeys<'a> {
  client: &'a Porkbun,
}

impl<'a> ApiKeys<'a> {
  pub(super) fn new(client: &'a Porkbun) -> Self {
    Self { client }
  }

  /// Asks a Porkbun user to grant this app an API key. Send the user to `auth_url`, then call `retrieve`.
  /// This endpoint does not use the client's keys.
  pub async fn request(&self, options: &ApiKeyRequestOptions<'_>) -> Result<ApiKeyRequest> {
    self.client.write_unauthenticated("/apikey/request", options).await
  }

  /// Fetches the key of a granted request. `status` is "PENDING" until the user approves.
  /// This endpoint does not use the client's keys.
  pub async fn retrieve(&self, request_token: &str, code_verifier: Option<&str>) -> Result<ApiKeyGrant> {
    let body = RetrieveBody {
      request_token,
      code_verifier,
    };
    self.client.write_unauthenticated("/apikey/retrieve", &body).await
  }

  /// Exchanges a share token for the key it grants.
  /// This endpoint does not use the client's keys.
  pub async fn claim(&self, share_token: &str) -> Result<ApiKeyClaim> {
    self.client.write_unauthenticated("/apikey/claim", &ClaimBody { share_token }).await
  }

  /// Revokes the client's own API key. The client cannot make authenticated calls afterwards.
  pub async fn revoke(&self) -> Result<ApiKeyRevocation> {
    self.client.write("/apikey/revoke", &RevokeBody { confirm: "revoke" }).await
  }

  /// Offers another person access to one domain.
  pub async fn share(&self, options: &ApiKeyShareOptions<'_>) -> Result<ApiKeyShareResponse> {
    self.client.write("/apikey/share", options).await
  }

  /// Retrieves every share made with this account.
  pub async fn shares(&self) -> Result<Vec<ApiKeyShare>> {
    let response: ListSharesResponse = self.client.get("/apikey/shares", &[]).await?;
    Ok(response.shares)
  }

  /// Withdraws a share.
  pub async fn revoke_share(&self, id: i64) -> Result<StatusResponse> {
    self.client.write("/apikey/revokeShare", &RevokeShareBody { id }).await
  }
}
