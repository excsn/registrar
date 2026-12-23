//! The UrlForwarding sub-client and its methods for the Name.com Core API.

use self::types::{
  ListUrlForwardingResponse, UrlForwardingCreatePayload, UrlForwardingPatchPayload, UrlForwardingRecord,
  UrlForwardingUpdatePayload,
};
use super::{client::NameDotCom, endpoints};
use crate::Result;

// Re-export the public types for this module.
pub mod types;

/// Provides access to URL Forwarding functionality for a specific domain.
///
/// Created via `NameCom::url_forwarding("example.org")`.
pub struct UrlForwardingClient<'a> {
  client: &'a NameDotCom,
  domain_name: &'a str,
}

impl<'a> UrlForwardingClient<'a> {
  /// Constructor is internal to the `name_com` module.
  pub(super) fn new(client: &'a NameDotCom, domain_name: &'a str) -> Self {
    Self { client, domain_name }
  }

  /// Retrieves a list of all URL forwarding records for the domain.
  /// This method handles pagination internally.
  pub async fn list(&self) -> Result<Vec<UrlForwardingRecord>> {
    let mut all_records = Vec::new();
    let mut page = 1;
    loop {
      let path = format!(
        "{}/{}{}?page={}",
        endpoints::CORE_V1_DOMAINS_PREFIX,
        self.domain_name,
        endpoints::CORE_V1_URL_FORWARDING_SUFFIX,
        page
      );
      let response: ListUrlForwardingResponse = self.client.get(&path).await?;

      all_records.extend(response.forwards);

      if response.next_page.is_none() {
        break;
      }
      page = response.next_page.unwrap();
    }
    Ok(all_records)
  }

  /// Retrieves a single URL forwarding record by its host.
  ///
  /// # Arguments
  /// * `host` - The full hostname for the forwarding rule (e.g., "www.example.org").
  pub async fn get(&self, host: &str) -> Result<UrlForwardingRecord> {
    let path = format!(
      "{}/{}{}/{}",
      endpoints::CORE_V1_DOMAINS_PREFIX,
      self.domain_name,
      endpoints::CORE_V1_URL_FORWARDING_SUFFIX,
      host
    );
    self.client.get(&path).await
  }

  /// Creates a new URL forwarding record.
  pub async fn create(&self, payload: UrlForwardingCreatePayload<'_>) -> Result<UrlForwardingRecord> {
    let path = format!(
      "{}/{}{}",
      endpoints::CORE_V1_DOMAINS_PREFIX,
      self.domain_name,
      endpoints::CORE_V1_URL_FORWARDING_SUFFIX
    );
    self.client.post(&path, payload).await
  }

  /// Updates an existing URL forwarding record.
  ///
  /// # Arguments
  /// * `host` - The full hostname of the rule to update (e.g., "www.example.org").
  /// * `payload` - A struct with the new forwarding details.
  pub async fn update(&self, host: &str, payload: UrlForwardingUpdatePayload<'_>) -> Result<UrlForwardingRecord> {
    let path = format!(
      "{}/{}{}/{}",
      endpoints::CORE_V1_DOMAINS_PREFIX,
      self.domain_name,
      endpoints::CORE_V1_URL_FORWARDING_SUFFIX,
      host
    );
    self.client.put(&path, payload).await
  }

  /// Deletes a URL forwarding record by its host.
  ///
  /// # Arguments
  /// * `host` - The full hostname of the rule to delete (e.g., "www.example.org").
  pub async fn delete(&self, host: &str) -> Result<()> {
    let path = format!(
      "{}/{}{}/{}",
      endpoints::CORE_V1_DOMAINS_PREFIX,
      self.domain_name,
      endpoints::CORE_V1_URL_FORWARDING_SUFFIX,
      host
    );
    self.client.delete(&path).await
  }

  fn by_id_path(&self, id: i32) -> String {
    format!(
      "{}/{}/{}",
      endpoints::CORE_V1_URL_FORWARDING_BY_DOMAIN_PREFIX,
      self.domain_name,
      id
    )
  }

  /// Retrieves every record with its ID, from the endpoint that replaces the one `list` uses.
  /// This method handles pagination internally.
  pub async fn list_by_domain(&self) -> Result<Vec<UrlForwardingRecord>> {
    let path = format!(
      "{}/{}",
      endpoints::CORE_V1_URL_FORWARDING_BY_DOMAIN_PREFIX,
      self.domain_name
    );
    self.client.get_all::<ListUrlForwardingResponse>(&path, &[]).await
  }

  /// Retrieves a record by its ID.
  pub async fn get_by_id(&self, id: i32) -> Result<UrlForwardingRecord> {
    self.client.get(&self.by_id_path(id)).await
  }

  /// Updates a record by its ID.
  pub async fn update_by_id(&self, id: i32, payload: UrlForwardingPatchPayload<'_>) -> Result<UrlForwardingRecord> {
    self.client.patch(&self.by_id_path(id), payload).await
  }

  /// Deletes a record by its ID.
  pub async fn delete_by_id(&self, id: i32) -> Result<()> {
    self.client.delete(&self.by_id_path(id)).await
  }
}
