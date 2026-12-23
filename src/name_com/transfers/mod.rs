//! The Transfers sub-client for the Name.com Core API.

use self::types::{
  CancelTransferOutResponse, CreateTransferPayload, CreateTransferResponse, InternalTransferPayload,
  ListTransfersResponse, Transfer, TransferEligibility,
};
use super::{client::NameDotCom, domain::types::Domain, endpoints, types::Empty};
use crate::{Result, http::segment};

pub mod types;

/// Provides access to domain transfers.
///
/// Created via `NameDotCom::transfers()`.
pub struct TransfersClient<'a> {
  client: &'a NameDotCom,
}

impl<'a> TransfersClient<'a> {
  pub(super) fn new(client: &'a NameDotCom) -> Self {
    Self { client }
  }

  /// Retrieves every transfer into the account.
  /// This method handles pagination internally.
  pub async fn list(&self) -> Result<Vec<Transfer>> {
    self
      .client
      .get_all::<ListTransfersResponse>(endpoints::CORE_V1_TRANSFERS, &[])
      .await
  }

  /// Retrieves the state of one transfer.
  pub async fn get(&self, domain_name: &str) -> Result<Transfer> {
    self.client.get(&format!("{}/{}", endpoints::CORE_V1_TRANSFERS, segment(domain_name))).await
  }

  /// Starts a transfer from another registrar.
  pub async fn create(&self, payload: &CreateTransferPayload<'_>) -> Result<CreateTransferResponse> {
    self.client.post(endpoints::CORE_V1_TRANSFERS, payload).await
  }

  /// Cancels a transfer from another registrar.
  pub async fn cancel(&self, domain_name: &str) -> Result<Transfer> {
    let path = format!(
      "{}/{}{}",
      endpoints::CORE_V1_TRANSFERS,
      segment(domain_name),
      endpoints::CORE_V1_ACTION_CANCEL
    );
    self.client.post(&path, Empty {}).await
  }

  /// Cancels a transfer to another registrar.
  pub async fn cancel_outbound(&self, domain_name: &str) -> Result<CancelTransferOutResponse> {
    let path = format!(
      "{}/{}{}",
      endpoints::CORE_V1_TRANSFERS_EXTERNAL_OUT_PREFIX,
      segment(domain_name),
      endpoints::CORE_V1_ACTION_CANCEL
    );
    self.client.post(&path, Empty {}).await
  }

  /// Moves a domain here from another name.com account.
  pub async fn create_internal(&self, payload: &InternalTransferPayload<'_>) -> Result<Domain> {
    self.client.post(endpoints::CORE_V1_TRANSFERS_INTERNAL_IN, payload).await
  }

  /// Checks whether a domain is at name.com and can be moved between name.com accounts.
  pub async fn eligibility(&self, domain_name: &str) -> Result<TransferEligibility> {
    let path = format!("{}/{}", endpoints::CORE_V1_TRANSFERS_ELIGIBILITY_PREFIX, segment(domain_name));
    self.client.get(&path).await
  }
}
