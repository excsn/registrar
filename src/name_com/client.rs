//! The primary Name.com client and its core methods, including authentication and HTTP helpers.

use super::{
  account::AccountClient,
  contact_verification::ContactVerificationClient,
  dns::DnsClient,
  domain::DomainsClient,
  domain_info::DomainInfoClient,
  email_forwarding::EmailForwardingClient,
  endpoints,
  notifications::NotificationsClient,
  orders::OrdersClient,
  pricing::PricingClient,
  transfers::TransfersClient,
  types::{ErrorResponse, Hello, Page},
  url_forwarding::UrlForwardingClient,
  vanity_ns::VanityNameserverClient,
};
use crate::{ApiError, Error, Result, http, redact::Redacted};
use fibre_http::{Async, AsyncBody, AsyncClient as HttpClient, RequestBuilder, Response};
use serde::{Serialize, de::DeserializeOwned};
use std::{fmt, time::Duration};

/// The primary client for interacting with the Name.com Core V1 API.
///
/// It holds the authentication credentials and an HTTP client, and provides
/// access to the various API functional groups via sub-clients.
///
/// `Debug` hides the username and the token.
#[derive(Clone)]
pub struct NameDotCom {
  http_client: HttpClient,
  timeout: Duration,
  host: String,
  username: String,
  token: String,
}

impl fmt::Debug for NameDotCom {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("NameDotCom")
      .field("host", &self.host)
      .field("username", &Redacted)
      .field("token", &Redacted)
      .field("timeout", &self.timeout)
      .finish_non_exhaustive()
  }
}

impl NameDotCom {
  /// The production API host.
  pub const PRODUCTION_HOST: &'static str = "https://api.name.com";
  /// The development/testing API host.
  pub const DEVELOPMENT_HOST: &'static str = "https://api.dev.name.com";

  /// Creates a new Name.com client for the production environment.
  pub fn new(username: String, token: String) -> Self {
    Self::with_host(Self::PRODUCTION_HOST.to_string(), username, token)
  }

  pub fn new_dev(username: String, token: String) -> Self {
    Self::with_host(Self::DEVELOPMENT_HOST.to_string(), username, token)
  }

  /// Creates a new Name.com client for a custom environment (e.g., development).
  pub fn with_host(host: String, username: String, token: String) -> Self {
    Self {
      host,
      username,
      token,
      http_client: http::client(),
      timeout: http::DEFAULT_TIMEOUT,
    }
  }

  /// A simple endpoint to test connectivity to the Name.com API server.
  pub async fn hello(&self) -> Result<Hello> {
    self.get(endpoints::HELLO).await
  }

  /// Returns a client that gives up on a call after `timeout`, response included. The default is 2 minutes.
  ///
  /// A write that times out may still have been carried out.
  pub fn with_timeout(&self, timeout: Duration) -> Self {
    Self {
      timeout,
      ..self.clone()
    }
  }

  // --- Sub-Client Constructors ---\
  pub fn domains<'a>(&'a self) -> DomainsClient<'a> {
    DomainsClient::new(self)
  }

  pub fn dns<'a>(&'a self, domain_name: &'a str) -> DnsClient<'a> {
    DnsClient::new(self, domain_name)
  }
  
  pub fn url_forwarding<'a>(&'a self, domain_name: &'a str) -> UrlForwardingClient<'a> {
    UrlForwardingClient::new(self, domain_name)
  }

  pub fn vanity_ns<'a>(&'a self, domain_name: &'a str) -> VanityNameserverClient<'a> {
    VanityNameserverClient::new(self, domain_name)
  }

  pub fn account<'a>(&'a self) -> AccountClient<'a> {
    AccountClient::new(self)
  }

  pub fn contact_verification<'a>(&'a self) -> ContactVerificationClient<'a> {
    ContactVerificationClient::new(self)
  }

  pub fn domain_info<'a>(&'a self) -> DomainInfoClient<'a> {
    DomainInfoClient::new(self)
  }

  pub fn email_forwarding<'a>(&'a self, domain_name: &'a str) -> EmailForwardingClient<'a> {
    EmailForwardingClient::new(self, domain_name)
  }

  pub fn notifications<'a>(&'a self) -> NotificationsClient<'a> {
    NotificationsClient::new(self)
  }

  pub fn orders<'a>(&'a self) -> OrdersClient<'a> {
    OrdersClient::new(self)
  }

  pub fn pricing<'a>(&'a self) -> PricingClient<'a> {
    PricingClient::new(self)
  }

  pub fn transfers<'a>(&'a self) -> TransfersClient<'a> {
    TransfersClient::new(self)
  }

  // --- Internal HTTP Helpers ---

  fn authorized(&self, request: RequestBuilder<Async>) -> RequestBuilder<Async> {
    request.basic_auth(&self.username, Some(&self.token)).timeout(self.timeout)
  }

  fn url(&self, path: &str) -> String {
    format!("{}{}", self.host, path)
  }

  pub(super) async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
    self.get_query(path, &[]).await
  }

  pub(super) async fn get_query<T: DeserializeOwned>(&self, path: &str, query: &[(&'static str, String)]) -> Result<T> {
    let mut request = self.authorized(self.http_client.get(self.url(path)));
    if !query.is_empty() {
      request = request.query(query);
    }
    Self::handle_response_with_body(request.send().await?).await
  }

  /// Reads every page of a list.
  pub(super) async fn get_all<P: Page + DeserializeOwned>(
    &self,
    path: &str,
    query: &[(&'static str, String)],
  ) -> Result<Vec<P::Item>> {
    let mut items = Vec::new();
    let mut page = 1;
    loop {
      let mut query = query.to_vec();
      query.push(("page", page.to_string()));
      let (found, next) = self.get_query::<P>(path, &query).await?.into_parts();
      items.extend(found);
      match next {
        Some(next) if next > page => page = next,
        _ => return Ok(items),
      }
    }
  }

  pub(super) async fn post<T: DeserializeOwned, B: Serialize>(&self, path: &str, body: B) -> Result<T> {
    self.post_idempotent(path, body, None).await
  }

  pub(super) async fn post_idempotent<T: DeserializeOwned, B: Serialize>(
    &self,
    path: &str,
    body: B,
    idempotency_key: Option<&str>,
  ) -> Result<T> {
    let response = self.send_post(path, body, idempotency_key).await?;
    Self::handle_response_with_body(response).await
  }

  pub(super) async fn post_no_content<B: Serialize>(
    &self,
    path: &str,
    body: B,
    idempotency_key: Option<&str>,
  ) -> Result<()> {
    let response = self.send_post(path, body, idempotency_key).await?;
    Self::handle_empty_response(response).await
  }

  async fn send_post<B: Serialize>(
    &self,
    path: &str,
    body: B,
    idempotency_key: Option<&str>,
  ) -> Result<Response<AsyncBody>> {
    let mut request = self.authorized(self.http_client.post(self.url(path))).json(&body);
    if let Some(key) = idempotency_key {
      request = request.header("X-Idempotency-Key", key);
    }
    Ok(request.send().await?)
  }

  pub(super) async fn put<T: DeserializeOwned, B: Serialize>(&self, path: &str, body: B) -> Result<T> {
    let request = self.authorized(self.http_client.put(self.url(path))).json(&body);
    Self::handle_response_with_body(request.send().await?).await
  }

  pub(super) async fn patch<T: DeserializeOwned, B: Serialize>(&self, path: &str, body: B) -> Result<T> {
    let request = self.authorized(self.http_client.patch(self.url(path))).json(&body);
    Self::handle_response_with_body(request.send().await?).await
  }

  pub(super) async fn delete(&self, path: &str) -> Result<()> {
    let request = self.authorized(self.http_client.delete(self.url(path)));
    Self::handle_empty_response(request.send().await?).await
  }

  // --- Private Response Handlers ---

  /// A centralized function to handle API responses that are expected to have a JSON body.
  async fn handle_response_with_body<T: DeserializeOwned>(response: Response<AsyncBody>) -> Result<T> {
    match response.status().as_u16() {
      200 | 201 => response.json().await.map_err(Error::Http),
      _ => Err(Self::build_api_error(response).await),
    }
  }

  /// A centralized function to handle API responses that are successful with no body (204).
  async fn handle_empty_response(response: Response<AsyncBody>) -> Result<()> {
    match response.status().as_u16() {
      204 => Ok(()),
      _ => Err(Self::build_api_error(response).await),
    }
  }

  /// Helper to build an `Error::Api` from an error response body.
  async fn build_api_error(response: Response<AsyncBody>) -> Error {
    let status = response.status().as_u16();
    let retry_after = http::retry_after(&response);
    let text = response.text().await.unwrap_or_else(|e| e.to_string());
    let message = match serde_json::from_str::<ErrorResponse>(&text) {
      Ok(error) => error.message,
      Err(_) => text,
    };
    Error::Api(ApiError {
      status,
      code: None,
      message,
      retry_after,
    })
  }
}
