//! The Cloudflare sub-client: moving domains to the account holder's Cloudflare account and managing them there.

use self::types::*;
use super::{client::Porkbun, types::Empty};
use crate::{Result, http::segment};
use serde_json::Value;

pub mod types;

/// Provides access to Cloudflare. Responses are raw JSON because Porkbun does not document their fields.
///
/// Created via `Porkbun::cloudflare()`.
pub struct Cloudflare<'a> {
  client: &'a Porkbun,
}

impl<'a> Cloudflare<'a> {
  pub(super) fn new(client: &'a Porkbun) -> Self {
    Self { client }
  }

  async fn get(&self, path: String) -> Result<Value> {
    self.client.get(&path, &[]).await
  }

  /// Retrieves the state of the connection. When `connected` is false, the account holder opens `connectUrl` in a browser.
  pub async fn connection(&self) -> Result<Value> {
    self.get("/cloudflare/getConnection".to_string()).await
  }

  /// Retrieves every domain and whether it can move.
  pub async fn inventory(&self) -> Result<Value> {
    self.get("/cloudflare/inventory".to_string()).await
  }

  /// Retrieves every move the account has asked for.
  pub async fn queue(&self) -> Result<Value> {
    self.get("/cloudflare/getQueue".to_string()).await
  }

  /// Queues domains to move. Follow them with `queue` or `status`.
  pub async fn connect(&self, domains: &[&str]) -> Result<Value> {
    self.client.write("/cloudflare/connect", &ConnectBody { domains }).await
  }

  /// Removes the stored connection. Domains that have moved stay at Cloudflare.
  pub async fn disconnect(&self) -> Result<Value> {
    self.client.write("/cloudflare/disconnect", &Empty {}).await
  }

  /// Retrieves the move of one domain.
  pub async fn status(&self, domain: &str) -> Result<Value> {
    self.get(format!("/cloudflare/get/{}", segment(domain))).await
  }

  /// Retrieves the DNS records a move would copy and drop.
  pub async fn preview(&self, domain: &str) -> Result<Value> {
    self.get(format!("/cloudflare/preview/{}", segment(domain))).await
  }

  /// Queues a failed or skipped domain again.
  pub async fn retry(&self, domain: &str) -> Result<Value> {
    self.client.write(&format!("/cloudflare/retry/{}", segment(domain)), &Empty {}).await
  }

  /// Points a moved domain back at Porkbun's nameservers. The Cloudflare zone stays.
  pub async fn rollback(&self, domain: &str) -> Result<Value> {
    self.client.write(&format!("/cloudflare/rollback/{}", segment(domain)), &Empty {}).await
  }

  /// Turns the Cloudflare proxy on or off.
  ///
  /// # Arguments
  /// * `records` - The names to change, with "@" for the domain itself. `None` changes every record that can be proxied.
  pub async fn set_proxy(&self, domain: &str, enabled: bool, records: Option<&[&str]>) -> Result<Value> {
    let body = ProxyBody { enabled, records };
    self.client.write(&format!("/cloudflare/setProxy/{}", segment(domain)), &body).await
  }

  /// Retrieves the state of the zone at Cloudflare.
  pub async fn zone(&self, domain: &str) -> Result<Value> {
    self.get(format!("/cloudflare/getZone/{}", segment(domain))).await
  }

  /// Retrieves the zone settings `set_zone_settings` can change.
  pub async fn zone_settings(&self, domain: &str) -> Result<Value> {
    self.get(format!("/cloudflare/getZoneSettings/{}", segment(domain))).await
  }

  /// Changes zone settings.
  pub async fn set_zone_settings(&self, domain: &str, options: &ZoneSettingsOptions<'_>) -> Result<Value> {
    self
      .client
      .write(&format!("/cloudflare/setZoneSettings/{}", segment(domain)), options)
      .await
  }

  /// Retrieves the DNS records of the zone.
  pub async fn records(&self, domain: &str) -> Result<Value> {
    self.get(format!("/cloudflare/getRecords/{}", segment(domain))).await
  }

  /// Creates a DNS record in the zone. `options.type` is required.
  pub async fn create_record(&self, domain: &str, options: &CloudflareRecordOptions<'_>) -> Result<Value> {
    self
      .client
      .write(&format!("/cloudflare/createRecord/{}", segment(domain)), options)
      .await
  }

  /// Changes a DNS record in the zone. Unset fields keep their value.
  pub async fn edit_record(
    &self,
    domain: &str,
    record_id: &str,
    options: &CloudflareRecordOptions<'_>,
  ) -> Result<Value> {
    self
      .client
      .write(&format!("/cloudflare/editRecord/{}/{}", segment(domain), segment(record_id)), options)
      .await
  }

  /// Deletes a DNS record from the zone.
  pub async fn delete_record(&self, domain: &str, record_id: &str) -> Result<Value> {
    self
      .client
      .write(&format!("/cloudflare/deleteRecord/{}/{}", segment(domain), segment(record_id)), &Empty {})
      .await
  }
}
