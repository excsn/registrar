//! The Domain sub-client and its methods.

use self::types::*;
use super::{
  client::Porkbun,
  endpoints,
  domains::{
    on_off,
    types::{AutoRenewBody, AutoRenewResponse, Transfer},
  },
  types::{Agreed, DryRun, Empty, StatusResponse},
};
use crate::{Result, http::segment};
use std::net::IpAddr;

// Re-export the public types for this module to be used in `porkbun/mod.rs`
pub mod types;

/// Provides access to the Domain functionality of the Porkbun API.
///
/// Created via `Porkbun::domain("example.com")`.
pub struct Domain<'a> {
  client: &'a Porkbun,
  domain: &'a str,
}

impl<'a> Domain<'a> {
  // Constructor is internal to the `porkbun` module.
  pub(super) fn new(client: &'a Porkbun, domain: &'a str) -> Self {
    Self { client, domain }
  }

  /// Updates the nameservers for the domain.
  ///
  /// # Arguments
  /// * `nameservers` - A slice of nameserver hostnames (e.g., `&["ns1.example.com"]`).
  pub async fn update_nameservers(&self, nameservers: &[&str]) -> Result<StatusResponse> {
    let path = format!("{}{}", endpoints::DOMAIN_UPDATE_NS, segment(self.domain));
    let body = NameserverUpdateRequest {
      auth: self.client.auth.clone(),
      ns: nameservers,
    };
    self.client.send_write(&path, &body, true).await
  }

  /// Retrieves the authoritative nameservers for the domain.
  pub async fn get_nameservers(&self) -> Result<NameserverListResponse> {
    let path = format!("{}{}", endpoints::DOMAIN_GET_NS, segment(self.domain));
    self.client.post(&path, &self.client.auth).await
  }

  /// Retrieves all domains in your account.
  /// Note: The API returns domains in chunks of 1000. This method handles
  /// pagination internally to return a complete list.
  ///
  /// # Arguments
  /// * `include_labels` - If true, includes any labels assigned to domains.
  pub async fn list_all(&self, include_labels: bool) -> Result<Vec<DomainInfo>> {
    let mut all_domains = Vec::new();
    let mut start = 0;
    loop {
      let body = DomainListRequest {
        auth: self.client.auth.clone(),
        start: Some(start),
        include_labels: if include_labels { Some("yes".to_string()) } else { None },
      };
      let response: DomainListResponse = self.client.post(endpoints::DOMAIN_LIST_ALL, &body).await?;

      if response.domains.is_empty() {
        break;
      }
      start += response.domains.len() as u64;
      all_domains.extend(response.domains);
    }
    Ok(all_domains)
  }

  /// Adds a URL forwarding record.
  ///
  /// # Arguments
  /// * `options` - A reference to a `UrlForwardRecord` containing all configuration.
  pub async fn add_url_forward(&self, options: &UrlForwardRecord) -> Result<StatusResponse> {
    let path = format!("{}{}", endpoints::DOMAIN_ADD_URL_FORWARD, segment(self.domain));
    let body = UrlForwardCreateRequest {
      auth: self.client.auth.clone(),
      subdomain: if options.subdomain.is_empty() {
        None
      } else {
        Some(&options.subdomain)
      },
      location: &options.location,
      r#type: &options.r#type,
      redirect_type: options.redirect_type.as_deref(),
      include_path: &options.include_path,
      wildcard: &options.wildcard,
    };
    self.client.send_write(&path, &body, false).await
  }

  /// Retrieves all URL forwarding records for the domain.
  pub async fn get_url_forwarding(&self) -> Result<Vec<UrlForwardRecord>> {
    let path = format!("{}{}", endpoints::DOMAIN_GET_URL_FORWARDING, segment(self.domain));
    let response: UrlForwardListResponse = self.client.post(&path, &self.client.auth).await?;
    Ok(response.forwards)
  }

  /// Deletes a specific URL forwarding record by its ID.
  ///
  /// # Arguments
  /// * `record_id` - The numeric ID of the URL forward record to delete.
  pub async fn delete_url_forward(&self, record_id: u64) -> Result<StatusResponse> {
    let path = format!("{}{}/{}", endpoints::DOMAIN_DELETE_URL_FORWARD, segment(self.domain), record_id);
    self.client.write_only(&path, &Empty {}).await
  }

  /// Checks the availability of the domain.
  pub async fn check(&self) -> Result<DomainCheckResponse> {
    let path = format!("{}{}", endpoints::DOMAIN_CHECK, segment(self.domain));
    self.client.post(&path, &self.client.auth).await
  }

  /// Creates a glue record for a subdomain of the current domain.
  ///
  /// # Arguments
  /// * `subdomain` - The host part of the glue record (e.g., "ns1").
  /// * `ips` - A slice of IP addresses (v4 or v6) for the glue record.
  pub async fn create_glue_record(&self, subdomain: &str, ips: &[IpAddr]) -> Result<StatusResponse> {
    let path = format!("{}{}/{}", endpoints::DOMAIN_CREATE_GLUE, segment(self.domain), segment(subdomain));
    let body = GlueRecordRequest {
      auth: self.client.auth.clone(),
      ips: ips.to_vec(),
    };
    self.client.send_write(&path, &body, false).await
  }

  /// Updates an existing glue record, replacing its IP addresses.
  ///
  /// # Arguments
  /// * `subdomain` - The host part of the glue record to update.
  /// * `ips` - The new slice of IP addresses for the glue record.
  pub async fn update_glue_record(&self, subdomain: &str, ips: &[IpAddr]) -> Result<StatusResponse> {
    let path = format!("{}{}/{}", endpoints::DOMAIN_UPDATE_GLUE, segment(self.domain), segment(subdomain));
    let body = GlueRecordRequest {
      auth: self.client.auth.clone(),
      ips: ips.to_vec(),
    };
    self.client.send_write(&path, &body, false).await
  }

  /// Deletes a glue record.
  ///
  /// # Arguments
  /// * `subdomain` - The host part of the glue record to delete.
  pub async fn delete_glue_record(&self, subdomain: &str) -> Result<StatusResponse> {
    let path = format!("{}{}/{}", endpoints::DOMAIN_DELETE_GLUE, segment(self.domain), segment(subdomain));
    self.client.write_only(&path, &Empty {}).await
  }

  /// Retrieves all glue records for the domain.
  pub async fn get_glue_records(&self) -> Result<Vec<(String, GlueRecordIps)>> {
    let path = format!("{}{}", endpoints::DOMAIN_GET_GLUE, segment(self.domain));
    let response: GlueRecordListResponse = self.client.post(&path, &self.client.auth).await?;
    Ok(response.hosts)
  }

  /// Retrieves the details of the domain.
  pub async fn get(&self) -> Result<DomainInfo> {
    let query = [("includeLabels", "yes".to_string())];
    let response: DomainResponse = self.client.get(&format!("/domain/get/{}", segment(self.domain)), &query).await?;
    Ok(response.domain)
  }

  /// Registers the domain. This agrees to Porkbun's terms and spends money.
  pub async fn register(&self, options: &RegisterOptions<'_>) -> Result<DomainOrder> {
    self
      .client
      .write_agreed(&format!("/domain/create/{}", segment(self.domain)), options)
      .await
  }

  /// Checks what `register` would do and cost, without registering the domain.
  pub async fn preview_register(&self, options: &RegisterOptions<'_>) -> Result<OrderPreview> {
    let body = Agreed {
      agree_to_terms: "yes",
      body: options,
    };
    self.preview("create", &body).await
  }

  /// Renews the domain. This spends money.
  pub async fn renew(&self, options: &RenewOptions<'_>) -> Result<DomainOrder> {
    self
      .client
      .write(&format!("/domain/renew/{}", segment(self.domain)), options)
      .await
  }

  /// Checks what `renew` would do and cost, without renewing the domain.
  pub async fn preview_renew(&self, options: &RenewOptions<'_>) -> Result<OrderPreview> {
    self.preview("renew", options).await
  }

  /// Transfers the domain in from another registrar. This spends money.
  pub async fn transfer(&self, options: &TransferOptions<'_>) -> Result<DomainOrder> {
    self
      .client
      .write(&format!("/domain/transfer/{}", segment(self.domain)), options)
      .await
  }

  /// Checks what `transfer` would do and cost, without starting a transfer.
  pub async fn preview_transfer(&self, options: &TransferOptions<'_>) -> Result<OrderPreview> {
    self.preview("transfer", options).await
  }

  async fn preview<B: serde::Serialize>(&self, operation: &str, body: &B) -> Result<OrderPreview> {
    let body = DryRun { dry_run: true, body };
    self
      .client
      .post_authed(&format!("/domain/{operation}/{}", segment(self.domain)), &body)
      .await
  }

  /// Retrieves the state of the domain's transfer.
  pub async fn transfer_status(&self) -> Result<Transfer> {
    let response: TransferResponse = self
      .client
      .get(&format!("/domain/getTransfer/{}", segment(self.domain)), &[])
      .await?;
    Ok(response.transfer)
  }

  /// Retrieves the DNS setup of a held transfer.
  pub async fn transfer_setup(&self) -> Result<TransferSetup> {
    self
      .client
      .get(&format!("/domain/getTransferSetup/{}", segment(self.domain)), &[])
      .await
  }

  /// Creates an empty DNS zone for a held transfer. Fill it with `Dns::import`, then call `start_transfer`.
  pub async fn prepare_transfer(&self) -> Result<TransferPreparation> {
    self
      .client
      .write(&format!("/domain/prepareTransfer/{}", segment(self.domain)), &Empty {})
      .await
  }

  /// Starts a held transfer.
  ///
  /// # Arguments
  /// * `force` - Starts even when the zone has no records, which leaves the domain without DNS.
  pub async fn start_transfer(&self, force: bool) -> Result<StatusResponse> {
    self
      .client
      .write(&format!("/domain/startTransfer/{}", segment(self.domain)), &StartTransferBody { force })
      .await
  }

  /// Cancels the domain's transfer.
  pub async fn cancel_transfer(&self) -> Result<TransferCancellation> {
    self
      .client
      .write(&format!("/domain/cancelTransfer/{}", segment(self.domain)), &Empty {})
      .await
  }

  /// Replaces the auth code of the domain's transfer.
  pub async fn update_transfer_auth_code(&self, auth_code: &str) -> Result<TransferAuthCodeUpdate> {
    let path = format!("/domain/updateTransferAuthCode/{}", segment(self.domain));
    self.client.write(&path, &AuthCodeBody { auth_code }).await
  }

  /// Turns automatic renewal on or off.
  pub async fn set_auto_renew(&self, on: bool) -> Result<AutoRenewResponse> {
    let body = AutoRenewBody {
      status: on_off(on),
      domains: None,
    };
    self
      .client
      .write_only(&format!("/domain/updateAutoRenew/{}", segment(self.domain)), &body)
      .await
  }

  /// Retrieves the domain's contacts.
  pub async fn contacts(&self) -> Result<Contacts> {
    let response: ContactsResponse = self
      .client
      .get(&format!("/domain/getContacts/{}", segment(self.domain)), &[])
      .await?;
    Ok(response.contacts.unwrap_or_default())
  }

  /// Changes the domain's contacts.
  pub async fn update_contacts(&self, options: &UpdateContactsOptions<'_>) -> Result<UpdateContactsResponse> {
    self
      .client
      .write(&format!("/domain/updateContacts/{}", segment(self.domain)), options)
      .await
  }
}
