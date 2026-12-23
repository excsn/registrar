//! The Account sub-client for the Name.com Core API.

use self::types::{AccountBalance, CreateAccountPayload, CreateAccountRequest, CreateAccountResponse};
use super::{client::NameDotCom, endpoints};
use crate::Result;

pub mod types;

/// Provides access to the account itself.
///
/// Created via `NameDotCom::account()`.
pub struct AccountClient<'a> {
  client: &'a NameDotCom,
}

impl<'a> AccountClient<'a> {
  pub(super) fn new(client: &'a NameDotCom) -> Self {
    Self { client }
  }

  /// Retrieves the account credit balance in US dollars.
  pub async fn balance(&self) -> Result<f64> {
    let response: AccountBalance = self.client.get(endpoints::CORE_V1_ACCOUNT_BALANCE).await?;
    Ok(response.balance)
  }

  /// Creates a sub-account under a reseller account.
  ///
  /// # Arguments
  /// * `account` - The new account's details.
  /// * `accept_tos` - Whether the customer accepts the name.com terms of service.
  /// * `accept_api_tos` - Whether the customer accepts the name.com API terms of service.
  pub async fn create(
    &self,
    account: &CreateAccountPayload<'_>,
    accept_tos: bool,
    accept_api_tos: bool,
  ) -> Result<CreateAccountResponse> {
    let body = CreateAccountRequest {
      account,
      tos: accept_tos,
      api_tos: accept_api_tos,
    };
    self.client.post(endpoints::CORE_V1_ACCOUNTS, body).await
  }
}
