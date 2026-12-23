//! The Dns sub-client and its methods.

use self::types::{
  DnsRecord, DnsRecordCreateRequest, DnsRecordCreateResponse, DnsRecordEditRequest, DnsRecordListResponse,
  DnssecCreateRequest, DnssecRecord, DnssecRecordListResponse,
};
use super::{
  client::Porkbun,
  endpoints,
  types::{Empty, StatusResponse},
};
use crate::{http::segment, porkbun::dns::types::{DnsRecordCreateOptions, DnsRecordEditOptions}, Result};

// Re-export the public types for this module to be used in `porkbun/mod.rs`
pub mod types;

/// Provides access to the DNS functionality of the Porkbun API.
///
/// Created via `Porkbun::dns("example.com")`.
pub struct Dns<'a> {
  client: &'a Porkbun,
  domain: &'a str,
}

impl<'a> Dns<'a> {
  // Constructor is internal to the `porkbun` module.
  pub(super) fn new(client: &'a Porkbun, domain: &'a str) -> Self {
    Self { client, domain }
  }

  /// Creates a new DNS record.
  ///
  /// # Arguments
  /// * `options` - A struct containing all configuration for the new record.
  pub async fn create_record(&self, options: DnsRecordCreateOptions<'_>) -> Result<DnsRecordCreateResponse> {
    let path = format!("{}{}", endpoints::DNS_CREATE, segment(self.domain));
    // Build the internal request struct using the user's options and the client's auth.
    let body = DnsRecordCreateRequest {
      auth: self.client.auth.clone(),
      name: options.name,
      r#type: options.r#type,
      content: options.content,
      ttl: options.ttl,
      prio: options.prio,
      notes: options.notes,
    };
    self.client.send_write(&path, &body, true).await
  }

  /// Edits a specific DNS record by its ID.
  ///
  /// # Arguments
  /// * `record_id` - The numeric ID of the DNS record to edit.
  /// * `options` - A struct containing the fields to change.
  pub async fn edit_record_by_id(&self, record_id: u64, options: DnsRecordEditOptions<'_>) -> Result<StatusResponse> {
    let path = format!("{}{}/{}", endpoints::DNS_EDIT_BY_ID, segment(self.domain), record_id);
    // Build the internal request struct using the user's options.
    let body = DnsRecordEditRequest {
      auth: self.client.auth.clone(),
      name: options.name,
      r#type: options.r#type,
      content: options.content,
      ttl: options.ttl,
      prio: options.prio,
      notes: options.notes,
    };
    self.client.send_write(&path, &body, true).await
  }

  /// Deletes a specific DNS record by its ID.
  ///
  /// # Arguments
  /// * `record_id` - The numeric ID of the record to delete.
  pub async fn delete_record_by_id(&self, record_id: u64) -> Result<StatusResponse> {
    let path = format!("{}{}/{}", endpoints::DNS_DELETE_BY_ID, segment(self.domain), record_id);
    self.client.write(&path, &Empty {}).await
  }

  /// Retrieves all DNS records for the domain.
  pub async fn retrieve_all_records(&self) -> Result<Vec<DnsRecord>> {
    let path = format!("{}{}", endpoints::DNS_RETRIEVE_BY_DOMAIN, segment(self.domain));
    let response: DnsRecordListResponse = self.client.post(&path, &self.client.auth).await?;
    Ok(response.records)
  }

  /// Retrieves a single DNS record by its ID.
  ///
  /// Returns `Ok(None)` if no record with the specified ID is found.
  ///
  /// # Arguments
  /// * `record_id` - The numeric ID of the record to retrieve.
  pub async fn retrieve_record_by_id(&self, record_id: u64) -> Result<Option<DnsRecord>> {
    let path = format!("{}{}/{}", endpoints::DNS_RETRIEVE_BY_DOMAIN, segment(self.domain), record_id);
    let response: DnsRecordListResponse = self.client.post(&path, &self.client.auth).await?;
    Ok(response.records.into_iter().next())
  }

  /// Retrieves all records that match a given name and type.
  ///
  /// # Arguments
  /// * `record_type` - The type of records to retrieve (e.g., "A", "CNAME").
  /// * `subdomain` - The subdomain to match. Use an empty string for the root domain.
  pub async fn retrieve_records_by_name_type(&self, record_type: &str, subdomain: &str) -> Result<Vec<DnsRecord>> {
    let path = self.name_type_path(endpoints::DNS_RETRIEVE_BY_NAME_TYPE, record_type, subdomain);
    let response: DnsRecordListResponse = self.client.post(&path, &self.client.auth).await?;
    Ok(response.records)
  }

  // --- DNSSEC Methods ---

  /// Creates a new DNSSEC record at the registry.
  ///
  /// # Arguments
  /// * `record` - A reference to a `DnssecRecord` struct with the new record's data.
  pub async fn create_dnssec_record(&self, record: &'a DnssecRecord) -> Result<StatusResponse> {
    let path = format!("{}{}", endpoints::DNSSEC_CREATE, segment(self.domain));
    let body = DnssecCreateRequest {
      auth: self.client.auth.clone(),
      record,
    };
    self.client.send_write(&path, &body, false).await
  }

  /// Retrieves all DNSSEC records for the domain from the registry.
  pub async fn get_dnssec_records(&self) -> Result<std::collections::HashMap<String, DnssecRecord>> {
    let path = format!("{}{}", endpoints::DNSSEC_GET, segment(self.domain));
    let response: DnssecRecordListResponse = self.client.post(&path, &self.client.auth).await?;
    Ok(response.records)
  }

  /// Deletes a DNSSEC record from the registry by its key tag.
  ///
  /// # Arguments
  /// * `key_tag` - The key tag of the record to delete.
  pub async fn delete_dnssec_record(&self, key_tag: &str) -> Result<StatusResponse> {
    let path = format!("{}{}/{}", endpoints::DNSSEC_DELETE, segment(self.domain), segment(key_tag));
    self.client.write_only(&path, &Empty {}).await
  }

  /// Edits every record of one type and subdomain.
  ///
  /// # Arguments
  /// * `subdomain` - The host part or `""` for the domain itself.
  pub async fn edit_records_by_name_type(
    &self,
    record_type: &str,
    subdomain: &str,
    options: &types::DnsRecordBulkEditOptions<'_>,
  ) -> Result<StatusResponse> {
    let path = self.name_type_path(endpoints::DNS_EDIT_BY_NAME_TYPE, record_type, subdomain);
    self.client.write(&path, options).await
  }

  /// Deletes every record of one type and subdomain.
  ///
  /// # Arguments
  /// * `subdomain` - The host part or `""` for the domain itself.
  pub async fn delete_records_by_name_type(&self, record_type: &str, subdomain: &str) -> Result<StatusResponse> {
    let path = self.name_type_path(endpoints::DNS_DELETE_BY_NAME_TYPE, record_type, subdomain);
    self.client.write(&path, &Empty {}).await
  }

  fn name_type_path(&self, prefix: &str, record_type: &str, subdomain: &str) -> String {
    let path = format!("{}{}/{}", prefix, segment(self.domain), segment(record_type));
    if subdomain.is_empty() {
      path
    } else {
      format!("{}/{}", path, segment(subdomain))
    }
  }

  /// Checks whether a DNS change is safe to make.
  ///
  /// # Arguments
  /// * `intent` - "general", "move-nameservers", "transfer-out" or "enable-dnssec".
  pub async fn preflight(&self, intent: Option<&str>) -> Result<types::DnsPreflight> {
    let query: Vec<_> = intent.iter().map(|intent| ("intent", intent.to_string())).collect();
    self.client.get(&format!("/dns/preflight/{}", segment(self.domain)), &query).await
  }

  /// Retrieves the saved states of the zone.
  pub async fn history(&self) -> Result<Vec<types::RestorePoint>> {
    let response: types::DnsHistoryResponse = self
      .client
      .get(&format!("/dns/history/{}", segment(self.domain)), &[])
      .await?;
    Ok(response.restore_points)
  }

  /// Compares the zone with a saved state.
  pub async fn diff(&self, snapshot_id: i64) -> Result<types::DnsDiff> {
    self
      .client
      .get(&format!("/dns/diff/{}/{}", segment(self.domain), snapshot_id), &[])
      .await
  }

  /// Restores a saved state of the zone.
  pub async fn restore(&self, options: &types::DnsRestoreOptions) -> Result<types::DnsRestoreResponse> {
    self
      .client
      .write(&format!("/dns/restore/{}", segment(self.domain)), options)
      .await
  }

  /// Looks up the records the domain publishes now. It cannot find every record.
  pub async fn scan(&self) -> Result<Vec<types::ZoneRecord>> {
    let response: types::DnsScanResponse = self.client.get(&format!("/dns/scan/{}", segment(self.domain)), &[]).await?;
    Ok(response.records)
  }

  /// Adds at most 500 records to the zone or the ones `scan` finds when `records` is `None`.
  /// Records the zone already has are skipped.
  pub async fn import(&self, records: Option<&[types::ZoneRecord]>) -> Result<types::DnsImportResponse> {
    self
      .client
      .write(&format!("/dns/import/{}", segment(self.domain)), &types::DnsImportBody { records })
      .await
  }
}
