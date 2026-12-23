//! The primary Porkbun client and its core methods.

use super::{
  account::Account,
  agents::Agents,
  api_keys::ApiKeys,
  cloudflare::Cloudflare,
  dns::Dns,
  domain::Domain,
  domains::Domains,
  email::Email,
  endpoints,
  hosting::{
    Hosting,
    types::{HostingPlan, HostingPlansResponse},
  },
  link_in_bio::LinkInBio,
  market::Market,
  mock::Mock,
  sandbox::Sandbox,
  ssl::Ssl,
  types::{Agreed, Auth, Authed, DryRun, DryRunPreview, Empty, Envelope, ErrorCode, IpResponse, PingResponse, PricingResponse},
  webhooks::Webhooks,
};
use crate::{ApiError, Error, Result, http};
use fibre_http::{Async, AsyncClient as HttpClient, RequestBuilder};
use serde::{Serialize, de::DeserializeOwned};
use std::{
  fmt,
  sync::{Arc, OnceLock},
  time::Duration,
};

/// The primary client for interacting with the Porkbun v3 API.
///
/// It holds the authentication credentials and an HTTP client, and provides
/// access to the various API functional groups via sub-clients.
///
/// `Debug` hides both keys.
#[derive(Clone)]
pub struct Porkbun {
  http_client: HttpClient,
  timeout: Duration,
  base_url: String,
  // Authentication details, cloned into each request body.
  pub(super) auth: Auth,
  idempotency_key: Option<String>,
  // Set on the client `dry_run` hands out. Holds the preview of its first write.
  preview: Option<Arc<OnceLock<DryRunPreview>>>,
}

impl fmt::Debug for Porkbun {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Porkbun")
      .field("base_url", &self.base_url)
      .field("auth", &self.auth)
      .field("timeout", &self.timeout)
      .finish_non_exhaustive()
  }
}

impl Porkbun {
  /// Creates a new Porkbun client with the provided API and Secret keys.
  ///
  /// # Arguments
  /// * `apikey` - Your Porkbun API key.
  /// * `secretapikey` - Your Porkbun Secret API key.
  pub fn new(apikey: String, secretapikey: String) -> Self {
    Self::with_base_url(endpoints::BASE_URL.to_string(), apikey, secretapikey)
  }

  /// Creates a client for another API address, such as a test server.
  pub fn with_base_url(base_url: String, apikey: String, secretapikey: String) -> Self {
    Self {
      http_client: http::client(),
      timeout: http::DEFAULT_TIMEOUT,
      base_url,
      auth: Auth { apikey, secretapikey },
      idempotency_key: None,
      preview: None,
    }
  }

  /// Pings the Porkbun API to test credentials and returns your public IP address.
  ///
  /// A successful response (`Ok(...)`) confirms that your credentials are correct.
  pub async fn ping(&self) -> Result<PingResponse> {
    self.post(endpoints::PING, &self.auth).await
  }

  /// Retrieves the pricing for all TLDs.
  ///
  /// This endpoint does not require authentication.
  pub async fn get_pricing(&self) -> Result<PricingResponse> {
    self.post_unauthenticated(endpoints::PRICING_GET, &Empty {}).await
  }

  /// Retrieves the pricing for the given TLDs.
  ///
  /// This endpoint does not require authentication.
  pub async fn get_pricing_for(&self, tlds: &[&str]) -> Result<PricingResponse> {
    let body = std::collections::HashMap::from([("tlds", tlds)]);
    self.post_unauthenticated(endpoints::PRICING_GET, &body).await
  }

  /// Retrieves your public IP address without checking the credentials.
  pub async fn ip(&self) -> Result<IpResponse> {
    self.post_unauthenticated("/ip", &Empty {}).await
  }

  // --- Sub-Client Constructors ---

  /// Access domain-specific functionality.
  ///
  /// # Arguments
  /// * `domain` - The domain name to operate on (e.g., "example.com").
  pub fn domain<'a>(&'a self, domain: &'a str) -> Domain<'a> {
    Domain::new(self, domain)
  }

  /// Access DNS-specific functionality.
  ///
  /// # Arguments
  /// * `domain` - The domain name whose DNS records you want to manage.
  pub fn dns<'a>(&'a self, domain: &'a str) -> Dns<'a> {
    Dns::new(self, domain)
  }

  /// Access SSL-specific functionality.
  ///
  /// # Arguments
  /// * `domain` - The domain name whose SSL bundle you want to retrieve.
  pub fn ssl<'a>(&'a self, domain: &'a str) -> Ssl<'a> {
    Ssl::new(self, domain)
  }

  /// Access functionality that covers more than one domain.
  pub fn domains(&self) -> Domains<'_> {
    Domains::new(self)
  }

  /// Access email forwards and mailboxes.
  ///
  /// # Arguments
  /// * `domain` - The domain name whose email you want to manage.
  pub fn email<'a>(&'a self, domain: &'a str) -> Email<'a> {
    Email::new(self, domain)
  }

  /// Access the balance, funding, invoices and verification of the account.
  pub fn account(&self) -> Account<'_> {
    Account::new(self)
  }

  /// Access API key authorization, sharing and revoking.
  pub fn api_keys(&self) -> ApiKeys<'_> {
    ApiKeys::new(self)
  }

  /// Access domains for sale.
  pub fn market(&self) -> Market<'_> {
    Market::new(self)
  }

  /// Access outbound webhooks.
  pub fn webhooks(&self) -> Webhooks<'_> {
    Webhooks::new(self)
  }

  /// Access the sandbox account.
  pub fn sandbox(&self) -> Sandbox<'_> {
    Sandbox::new(self)
  }

  /// Access the hosting of a domain.
  ///
  /// # Arguments
  /// * `domain` - The domain name whose hosting you want to manage.
  pub fn hosting<'a>(&'a self, domain: &'a str) -> Hosting<'a> {
    Hosting::new(self, domain)
  }

  /// Retrieves the plans `Hosting::create` sells.
  pub async fn hosting_plans(&self) -> Result<Vec<HostingPlan>> {
    let response: HostingPlansResponse = self.get("/hosting/plans", &[]).await?;
    Ok(response.plans)
  }

  /// Access moves to Cloudflare and the zones there.
  pub fn cloudflare(&self) -> Cloudflare<'_> {
    Cloudflare::new(self)
  }

  /// Access the Link in Bio page of a domain.
  ///
  /// # Arguments
  /// * `domain` - The domain name whose page you want to manage.
  pub fn link_in_bio<'a>(&'a self, domain: &'a str) -> LinkInBio<'a> {
    LinkInBio::new(self, domain)
  }

  /// Access AI agent names (ANS).
  pub fn agents(&self) -> Agents<'_> {
    Agents::new(self)
  }

  /// Access the mock server.
  pub fn mock(&self) -> Mock<'_> {
    Mock::new(self)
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

  /// Returns a client that sends `key` with every write.
  ///
  /// Repeating a write with the same key within 24 hours returns the first response instead of doing it again.
  /// Use a new key for each write: the API rejects a key it has seen with a different body.
  pub fn with_idempotency_key(&self, key: impl Into<String>) -> Self {
    Self {
      idempotency_key: Some(key.into()),
      ..self.clone()
    }
  }

  /// Asks what a write would do without doing it.
  ///
  /// `call` gets a client whose first write is sent as a dry run. Use only that client inside `call`.
  /// A write that has no dry run is not sent and gives `Error::NoDryRun`.
  pub async fn dry_run<T, F, Fut>(&self, call: F) -> Result<DryRunPreview>
  where
    F: FnOnce(Self) -> Fut,
    Fut: Future<Output = Result<T>>,
  {
    let preview = Arc::new(OnceLock::new());
    let client = Self {
      preview: Some(preview.clone()),
      ..self.clone()
    };
    let result = call(client).await;
    match preview.get() {
      Some(preview) => Ok(preview.clone()),
      None => Err(result.err().unwrap_or_else(|| Error::NoDryRun("no write was made".to_string()))),
    }
  }

  // --- Internal HTTP Helpers ---

  /// A generic helper for making authenticated POST requests.
  ///
  /// It serializes the provided body, handles response status checking,
  /// and deserializes the JSON into the target type `T`.
  pub(super) async fn post<T, B>(&self, path: &str, body: &B) -> Result<T>
  where
    T: DeserializeOwned,
    B: Serialize,
  {
    let url = format!("{}{}", self.base_url, path);

    self.read(self.http_client.post(&url).json(body)).await
  }

  /// Sends a POST request with the credentials added to `body`.
  pub(super) async fn post_authed<T: DeserializeOwned, B: Serialize>(&self, path: &str, body: &B) -> Result<T> {
    let body = Authed { auth: &self.auth, body };
    self.post(path, &body).await
  }

  /// Sends a write that supports `dryRun`, with the credentials added to `body`.
  pub(super) async fn write<T: DeserializeOwned, B: Serialize>(&self, path: &str, body: &B) -> Result<T> {
    let body = Authed { auth: &self.auth, body };
    self.send_write(path, &body, true).await
  }

  /// Sends a write that does not support `dryRun`, with the credentials added to `body`.
  pub(super) async fn write_only<T: DeserializeOwned, B: Serialize>(&self, path: &str, body: &B) -> Result<T> {
    let body = Authed { auth: &self.auth, body };
    self.send_write(path, &body, false).await
  }

  /// `write` for a purchase, which accepts Porkbun's terms.
  pub(super) async fn write_agreed<T: DeserializeOwned, B: Serialize>(&self, path: &str, body: &B) -> Result<T> {
    let body = Agreed {
      agree_to_terms: "yes",
      body,
    };
    self.write(path, &body).await
  }

  /// Sends a write whose `body` is complete.
  pub(super) async fn send_write<T: DeserializeOwned, B: Serialize>(
    &self,
    path: &str,
    body: &B,
    has_dry_run: bool,
  ) -> Result<T> {
    let mut request = self.http_client.post(format!("{}{}", self.base_url, path));
    if let Some(key) = &self.idempotency_key {
      request = request.header("Idempotency-Key", key);
    }
    let Some(slot) = &self.preview else {
      return self.read(request.json(body)).await;
    };
    if has_dry_run && slot.get().is_none() {
      let mut preview: DryRunPreview = self.read(request.json(&DryRun { dry_run: true, body })).await?;
      preview.details.retain(|name, _| name != "status" && name != "dryRun");
      let _ = slot.set(preview);
    }
    Err(Error::NoDryRun(path.to_string()))
  }

  /// Sends a GET request with the credentials in its headers.
  pub(super) async fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&'static str, String)]) -> Result<T> {
    let mut request = self
      .http_client
      .get(format!("{}{}", self.base_url, path))
      .header("X-API-Key", &self.auth.apikey)
      .header("X-Secret-API-Key", &self.auth.secretapikey);
    if !query.is_empty() {
      request = request.query(query);
    }
    self.read(request).await
  }

  /// Sends a GET request without credentials.
  pub(super) async fn get_public<T: DeserializeOwned>(&self, path: &str, query: &[(&'static str, String)]) -> Result<T> {
    let mut request = self.http_client.get(format!("{}{}", self.base_url, path));
    if !query.is_empty() {
      request = request.query(query);
    }
    self.read(request).await
  }

  /// Sends a write without credentials.
  pub(super) async fn write_unauthenticated<T: DeserializeOwned, B: Serialize>(&self, path: &str, body: &B) -> Result<T> {
    self.send_write(path, body, false).await
  }

  /// Sends a POST request without credentials.
  pub(super) async fn post_unauthenticated<T: DeserializeOwned, B: Serialize>(&self, path: &str, body: &B) -> Result<T> {
    self.post(path, body).await
  }

  async fn read<T: DeserializeOwned>(&self, request: RequestBuilder<Async>) -> Result<T> {
    let response = request.timeout(self.timeout).send().await?;
    let status = response.status();
    let retry_after = http::retry_after(&response);
    let text = response.text().await?;

    let api_error = |message| {
      Error::Api(ApiError {
        status: status.as_u16(),
        code: serde_json::from_str::<ErrorCode>(&text).ok().and_then(|error| error.code),
        message,
        retry_after,
      })
    };

    if !status.is_success() {
      return Err(match serde_json::from_str::<Envelope>(&text) {
        Ok(Envelope { message: Some(message), .. }) => api_error(message),
        _ => Error::Http(fibre_http::Error::Status(status.as_u16())),
      });
    }

    let envelope: Envelope = serde_json::from_str(&text)?;
    if envelope.status.as_deref() == Some("ERROR") {
      return Err(api_error(
        envelope.message.unwrap_or_else(|| "Unknown API error".to_string()),
      ));
    }
    Ok(serde_json::from_str(&text)?)
  }
}
