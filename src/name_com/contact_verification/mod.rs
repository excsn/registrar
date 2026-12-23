//! The Contact Verification sub-client for the Name.com Core API.

use self::types::{ContactVerificationResend, ListUnverifiedContactsResponse, UnverifiedContact};
use super::{client::NameDotCom, endpoints, types::Empty};
use crate::Result;

pub mod types;

/// Provides access to ICANN contact verification.
///
/// Created via `NameDotCom::contact_verification()`.
pub struct ContactVerificationClient<'a> {
  client: &'a NameDotCom,
}

impl<'a> ContactVerificationClient<'a> {
  pub(super) fn new(client: &'a NameDotCom) -> Self {
    Self { client }
  }

  /// Retrieves every contact waiting for verification.
  /// This method handles pagination internally.
  pub async fn list_unverified(&self) -> Result<Vec<UnverifiedContact>> {
    self
      .client
      .get_all::<ListUnverifiedContactsResponse>(endpoints::CORE_V1_CONTACTS_UNVERIFIED, &[])
      .await
  }

  /// Marks a contact as verified. Only approved reseller accounts may call this.
  pub async fn verify(&self, verification_id: i64, idempotency_key: Option<&str>) -> Result<()> {
    let path = format!("{}/{}", endpoints::CORE_V1_CONTACTS_VERIFY_PREFIX, verification_id);
    self.client.post_no_content(&path, Empty {}, idempotency_key).await
  }

  /// Sends the verification email again.
  pub async fn resend_email(
    &self,
    verification_id: i64,
    idempotency_key: Option<&str>,
  ) -> Result<ContactVerificationResend> {
    let path = format!(
      "{}/{}{}",
      endpoints::CORE_V1_CONTACTS_VERIFY_PREFIX,
      verification_id,
      endpoints::CORE_V1_ACTION_RESEND
    );
    self.client.post_idempotent(&path, Empty {}, idempotency_key).await
  }
}
