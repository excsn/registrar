// src/name_com/domain/mod.rs

//! The Domain sub-client and its methods for the Name.com Core API.

use self::types::{
  AvailabilityResult, CheckAvailabilityRequest, CheckAvailabilityResponse, Contacts, CreateDomainRequest,
  CreateDomainResponse, Domain, DomainCreatePayload, DomainPricing, GetAuthCodeResponse, ListDomainsOptions,
  ListDomainsResponse, PurchasePayload, PurchaseResponse, SearchPayload, SetContactsRequest, SetNameserversRequest,
  UpdateDomainPayload, ZoneCheckRequest, ZoneCheckResponse,
};
use super::{client::NameDotCom, endpoints};
use crate::{Result, http::segment};

// Re-export the public types for this module.
pub mod types;

/// Provides access to domain-related functionality not specific to one domain.
pub struct DomainsClient<'a> {
  client: &'a NameDotCom,
}

impl<'a> DomainsClient<'a> {
  pub(super) fn new(client: &'a NameDotCom) -> Self {
    Self { client }
  }

  /// Retrieves a list of all domains in your account.
  pub async fn list(&self) -> Result<Vec<Domain>> {
    self.list_with(&ListDomainsOptions::default()).await
  }

  /// Retrieves every domain that matches `options`.
  /// This method handles pagination internally.
  pub async fn list_with(&self, options: &ListDomainsOptions<'_>) -> Result<Vec<Domain>> {
    self
      .client
      .get_all::<ListDomainsResponse>(endpoints::CORE_V1_DOMAINS_PREFIX, &options.query())
      .await
  }

  /// Checks the availability of a list of domain names.
  pub async fn check_availability(&self, domain_names: &[&str]) -> Result<Vec<AvailabilityResult>> {
    self.check_availability_for(domain_names, None).await
  }

  /// Checks the availability of at most 50 domain names for one purchase type, such as "registration" or "backorder".
  pub async fn check_availability_for(
    &self,
    domain_names: &[&str],
    purchase_type: Option<&str>,
  ) -> Result<Vec<AvailabilityResult>> {
    let path = format!(
      "{}{}",
      endpoints::CORE_V1_DOMAINS_PREFIX,
      endpoints::CORE_V1_ACTION_CHECK_AVAILABILITY
    );
    let body = CheckAvailabilityRequest {
      domain_names: domain_names.iter().map(|s| s.to_string()).collect(),
      purchase_type,
    };
    let response: CheckAvailabilityResponse = self.client.post(&path, body).await?;
    Ok(response.results)
  }

  /// Searches for domain suggestions from a keyword.
  pub async fn search(&self, payload: &SearchPayload<'_>) -> Result<Vec<AvailabilityResult>> {
    let path = format!("{}{}", endpoints::CORE_V1_DOMAINS_PREFIX, endpoints::CORE_V1_ACTION_SEARCH);
    let response: CheckAvailabilityResponse = self.client.post(&path, payload).await?;
    Ok(response.results)
  }

  /// Checks names against cached zone files. It is faster than `check_availability` and less certain.
  pub async fn zone_check(&self, domain_names: &[&str]) -> Result<ZoneCheckResponse> {
    self
      .client
      .post(endpoints::CORE_V1_ZONE_CHECK, ZoneCheckRequest { domain_names })
      .await
  }

  /// Registers a new domain.
  /// NOTE: In the dev environment, this only simulates the registration.
  pub async fn create(&self, domain_name: &str) -> Result<CreateDomainResponse> {
    let request = CreateDomainRequest {
      domain: DomainCreatePayload {
        domain_name,
        ..Default::default()
      },
      ..Default::default()
    };
    self.create_with(&request, None).await
  }

  /// Registers a new domain with contacts, a term, TLD requirements or a premium price.
  ///
  /// # Arguments
  /// * `idempotency_key` - A unique string. A retry with the same key does not buy the domain twice.
  pub async fn create_with(
    &self,
    request: &CreateDomainRequest<'_>,
    idempotency_key: Option<&str>,
  ) -> Result<CreateDomainResponse> {
    self
      .client
      .post_idempotent(endpoints::CORE_V1_DOMAINS_PREFIX, request, idempotency_key)
      .await
  }

  /// Returns a client for operating on a single, specific domain.
  pub fn domain(&self, domain_name: &'a str) -> DomainClient<'a> {
    DomainClient {
      client: self.client,
      domain_name,
    }
  }
}

/// Provides access to functionality for a specific domain.
pub struct DomainClient<'a> {
  client: &'a NameDotCom,
  domain_name: &'a str,
}

impl<'a> DomainClient<'a> {
  fn action(&self, action: &str) -> String {
    format!("{}/{}{}", endpoints::CORE_V1_DOMAINS_PREFIX, segment(self.domain_name), action)
  }

  /// Retrieves the prices of the domain for a term of `years`.
  pub async fn pricing(&self, years: Option<i32>) -> Result<DomainPricing> {
    let query: Vec<_> = years.iter().map(|years| ("years", years.to_string())).collect();
    self
      .client
      .get_query(&self.action(endpoints::CORE_V1_ACTION_GET_PRICING), &query)
      .await
  }

  /// Renews the domain.
  pub async fn renew(&self, payload: &PurchasePayload) -> Result<PurchaseResponse> {
    self
      .client
      .post(&self.action(endpoints::CORE_V1_ACTION_RENEW), payload)
      .await
  }

  /// Buys or renews WHOIS privacy.
  pub async fn purchase_privacy(
    &self,
    payload: &PurchasePayload,
    idempotency_key: Option<&str>,
  ) -> Result<PurchaseResponse> {
    let path = self.action(endpoints::CORE_V1_ACTION_PURCHASE_PRIVACY);
    self.client.post_idempotent(&path, payload, idempotency_key).await
  }

  /// Replaces the domain's contacts.
  pub async fn set_contacts(&self, contacts: &Contacts) -> Result<Domain> {
    let path = self.action(endpoints::CORE_V1_ACTION_SET_CONTACTS);
    self.client.post(&path, SetContactsRequest { contacts }).await
  }

  /// Retrieves the details for this specific domain.
  pub async fn get(&self) -> Result<Domain> {
    let path = format!("{}/{}", endpoints::CORE_V1_DOMAINS_PREFIX, segment(self.domain_name));
    self.client.get(&path).await
  }

  /// Updates the autorenew, privacy, or lock status for the domain.
  pub async fn update(&self, payload: UpdateDomainPayload) -> Result<Domain> {
    let path = format!("{}/{}", endpoints::CORE_V1_DOMAINS_PREFIX, segment(self.domain_name));
    self.client.patch(&path, payload).await
  }

  /// Retrieves the transfer authorization code (EPP code) for a domain.
  pub async fn get_auth_code(&self) -> Result<String> {
    let path = format!(
      "{}/{}{}",
      endpoints::CORE_V1_DOMAINS_PREFIX,
      segment(self.domain_name),
      endpoints::CORE_V1_ACTION_GET_AUTH_CODE
    );
    let response: GetAuthCodeResponse = self.client.get(&path).await?;
    Ok(response.auth_code)
  }

  /// Sets the nameservers for the domain.
  pub async fn set_nameservers(&self, nameservers: &[&str]) -> Result<Domain> {
    let path = format!(
      "{}/{}{}",
      endpoints::CORE_V1_DOMAINS_PREFIX,
      segment(self.domain_name),
      endpoints::CORE_V1_ACTION_SET_NAMESERVERS
    );
    let body = SetNameserversRequest {
      nameservers: nameservers.iter().map(|s| s.to_string()).collect(),
    };
    self.client.post(&path, body).await
  }
}
