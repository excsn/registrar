mod common;

use registrar::name_com::{
  dns::types::DnsRecordPayload, url_forwarding::types::UrlForwardingCreatePayload,
  vanity_ns::types::VanityNsCreatePayload,
};
use uuid::Uuid;

#[tokio::test]
async fn hello_succeeds() {
  let client = common::namecom_dev_client();
  let result = client.hello().await;
  assert!(
    result.is_ok(),
    "Name.com dev environment 'hello' failed: {:?}",
    result.err()
  );
  let response = result.unwrap();
  println!(
    "Name.com 'hello' successful. Server: {}",
    response.server_name
  );
}

// Helper to ensure the test domain exists in the sandbox.
async fn ensure_domain_exists(client: &registrar::name_com::NameDotCom, domain_name: &str) {
  println!(
    "[Prerequisite] Ensuring domain '{}' exists in dev environment...",
    domain_name
  );
  if let Err(create_error) = client.domains().create(domain_name).await {
    if let Err(get_error) = client.domains().domain(domain_name).get().await {
      panic!(
        "Test domain '{}' could not be registered ({:?}) and is not in this account ({:?}). Set name_com.domain to an unused name such as registrar-test-<random>.net.",
        domain_name, create_error, get_error
      );
    }
  }
}

#[tokio::test]
async fn can_create_and_get_dns_record() {
  // --- SETUP ---
  let client = common::namecom_dev_client();
  let config = common::get_config().name_com;
  let domain_name = &config.domain;
  ensure_domain_exists(&client, domain_name).await;

  let dns_client = client.dns(domain_name);
  let unique_value = Uuid::new_v4().to_string();
  let record_host = "integration-test-dns";

  let payload = DnsRecordPayload {
    host: Some(record_host),
    r#type: "TXT",
    answer: &unique_value,
    ttl: 300,
    priority: None,
  };

  let new_record = dns_client
    .create_record(payload)
    .await
    .expect("SETUP FAILED: Could not create DNS record.");
  let new_record_id = new_record.id;
  println!("[Setup] Created Name.com DNS record with ID: {}", new_record_id);

  // The guard's lifetime is tied to the test scope.
  let _guard = common::NameComDnsRecordGuard::new(new_record_id, domain_name, &client);

  // --- EXECUTE & ASSERT ---
  let record = dns_client
    .get_record(new_record_id)
    .await
    .expect("Failed to retrieve DNS record by ID.");

  assert_eq!(record.id, new_record_id);
  assert_eq!(record.answer, unique_value);
  println!("[Test] Verification successful for DNS record.");
}

#[tokio::test]
async fn can_create_and_get_url_forward() {
  // --- SETUP ---
  let client = common::namecom_dev_client();
  let config = common::get_config().name_com;
  let domain_name = &config.domain;
  ensure_domain_exists(&client, domain_name).await;

  let fwd_client = client.url_forwarding(domain_name);
  let subdomain = format!("test-fwd-{}", Uuid::new_v4().to_string()[..8].to_string());
  let payload = UrlForwardingCreatePayload {
    domain_name,
    host: &subdomain,
    forwards_to: "https://name.com",
    r#type: "redirect",
    title: None,
    meta: None,
  };

  let new_forward = fwd_client
    .create(payload)
    .await
    .expect("SETUP FAILED: Could not create URL forward.");
  println!("[Setup] Created URL Forward for host: {}", new_forward.host);

  // The guard's lifetime is tied to the test scope.
  let _guard = common::NameComUrlForwardGuard::new(subdomain.clone(), domain_name, &client);

  // --- EXECUTE & ASSERT ---
  let retrieved_forward = fwd_client
    .get(&subdomain)
    .await
    .expect("Failed to retrieve URL Forward by host.");
  assert_eq!(retrieved_forward.host, subdomain);
  assert_eq!(retrieved_forward.forwards_to, "https://name.com");
  println!("[Test] Verification successful for URL forward.");
}

#[tokio::test]
async fn can_create_and_get_vanity_nameserver() {
  // --- SETUP ---
  let client = common::namecom_dev_client();
  let config = common::get_config().name_com;
  let domain_name = &config.domain;
  ensure_domain_exists(&client, domain_name).await;

  let vns_client = client.vanity_ns(domain_name);
  let subdomain = format!("ns1-test-{}", Uuid::new_v4().to_string()[..8].to_string());
  let full_hostname = format!("{}.{}", subdomain, domain_name);
  let ips = vec!["1.2.3.4", "5.6.7.8"];

  let payload = VanityNsCreatePayload {
    hostname: &subdomain,
    ips: ips.clone(),
  };

  let new_vns = vns_client
    .create(payload)
    .await
    .expect("SETUP FAILED: Could not create Vanity NS.");
  println!("[Setup] Created Vanity NS for hostname: {}", new_vns.hostname);

  // The guard's lifetime is tied to the test scope.
  let _guard = common::NameComVanityNsGuard::new(full_hostname.clone(), domain_name, &client);

  // --- EXECUTE & ASSERT ---
  let retrieved_vns = vns_client
    .get(&full_hostname)
    .await
    .expect("Failed to retrieve Vanity NS by hostname.");
  assert_eq!(retrieved_vns.hostname, full_hostname);
  assert_eq!(retrieved_vns.ips, ips);
  println!("[Test] Verification successful for Vanity NS.");
}

#[tokio::test]
async fn can_check_domain_availability() {
  // --- SETUP ---
  let client = common::namecom_dev_client();
  let domain_name = format!("registrar-test-{}.com", &Uuid::new_v4().to_string()[..8]);

  // --- EXECUTE & ASSERT ---
  let results = client
    .domains()
    .check_availability(&[&domain_name])
    .await
    .expect("Failed to check domain availability.");
  assert_eq!(results.len(), 1);
  assert_eq!(results[0].domain_name, domain_name);
  println!("[Test] Verification successful for domain availability check.");
}

#[tokio::test]
#[should_panic(expected = "is not in this account")]
async fn ensure_domain_exists_panics_for_domain_outside_account() {
  let client = common::namecom_dev_client();
  ensure_domain_exists(&client, "google.com").await;
}

#[test]
fn random_token_in_domain_is_replaced() {
  assert_eq!(
    common::expand_random_token("registrar-test-<random>.net", "a1b2c3d4"),
    "registrar-test-a1b2c3d4.net"
  );
  assert_eq!(common::expand_random_token("fixed.net", "a1b2c3d4"), "fixed.net");
}

#[test]
fn configured_domain_is_stable_within_a_run() {
  assert_eq!(common::get_config().name_com.domain, common::get_config().name_com.domain);
}

/// Records a failed call and goes on, so one run shows every call the sandbox refuses.
macro_rules! call {
  ($failed:ident, $name:literal, $call:expr) => {
    match $call.await {
      Ok(value) => {
        println!("[Test] {} ok", $name);
        Some(value)
      }
      Err(error) => {
        $failed.push(format!("{}: {error:?}", $name));
        None
      }
    }
  };
}

#[tokio::test]
async fn account_wide_calls_are_read() {
  use registrar::name_com::{domain::types::SearchPayload, orders::types::ListOrdersOptions};
  let client = common::namecom_dev_client();
  let mut failed = Vec::new();

  call!(failed, "domains.list", client.domains().list());
  let search = SearchPayload { keyword: "registrar", timeout: None, tld_filter: Some(vec!["com", "net"]), purchase_type: None };
  call!(failed, "domains.search", client.domains().search(&search));
  call!(failed, "domains.zone_check", client.domains().zone_check(&["example.com"]));
  call!(failed, "account.balance", client.account().balance());
  call!(failed, "contact_verification.list_unverified", client.contact_verification().list_unverified());
  call!(failed, "domain_info.requirements", client.domain_info().requirements("us"));
  call!(failed, "domain_info.requirements_schema", client.domain_info().requirements_schema("us"));
  call!(failed, "domain_info.claims", client.domain_info().claims("example.com", None));
  call!(failed, "notifications.list", client.notifications().list());
  call!(failed, "pricing.tlds", client.pricing().tlds(&["com", "net"], None));
  match client.pricing().premium_domains().await {
    Err(registrar::Error::Api(error)) if error.status == 403 => println!("[Test] pricing.premium_domains SKIPPED: this account may not call it"),
    Err(error) => failed.push(format!("pricing.premium_domains: {error:?}")),
    Ok(_) => println!("[Test] pricing.premium_domains ok"),
  }
  call!(failed, "transfers.list", client.transfers().list());
  let orders = call!(failed, "orders.list", client.orders().list(&ListOrdersOptions::default()));
  if let Some(id) = orders.and_then(|orders| orders.first().and_then(|order| order.id)) {
    call!(failed, "orders.get", client.orders().get(id));
  }
  assert!(failed.is_empty(), "{failed:#?}");
}

#[tokio::test]
async fn one_domain_can_be_managed() {
  use registrar::name_com::{
    domain::types::{PurchasePayload, UpdateDomainPayload},
    url_forwarding::types::UrlForwardingPatchPayload,
  };
  let client = common::namecom_dev_client();
  let domain_name = format!("registrar-test-{}.net", &Uuid::new_v4().to_string()[..8]);
  client.domains().create(&domain_name).await.expect("SETUP FAILED: Could not register the domain.");
  let domains = client.domains();
  let domain = domains.domain(&domain_name);
  let mut failed = Vec::new();

  call!(failed, "domain.pricing", domain.pricing(Some(1)));
  call!(failed, "domain.update", domain.update(UpdateDomainPayload { autorenew_enabled: Some(false), locked: None, privacy_enabled: None }));
  call!(failed, "domain.set_nameservers", domain.set_nameservers(&["ns1.name.com", "ns2.name.com"]));
  call!(failed, "domain.renew", domain.renew(&PurchasePayload { years: Some(1), ..Default::default() }));
  if let Some(details) = call!(failed, "domain.get", domain.get()) {
    call!(failed, "domain.set_contacts", domain.set_contacts(&details.contacts));
  }
  call!(failed, "transfers.eligibility", client.transfers().eligibility(&domain_name));

  let email = client.email_forwarding(&domain_name);
  call!(failed, "email.create", email.create("info", "first@example.com"));
  if let Some(rule) = call!(failed, "email.update", email.update("info", "second@example.com")) {
    assert_eq!(rule.email_to, "second@example.com");
  }
  call!(failed, "email.get", email.get("info"));
  call!(failed, "email.list", email.list());
  call!(failed, "email.delete", email.delete("info"));

  let forwards = client.url_forwarding(&domain_name);
  let payload = UrlForwardingCreatePayload {
    domain_name: &domain_name,
    host: "go",
    forwards_to: "https://example.com",
    r#type: "redirect",
    title: None,
    meta: None,
  };
  call!(failed, "url.create", forwards.create(payload));
  if let Some(id) = call!(failed, "url.list_by_domain", forwards.list_by_domain()).and_then(|list| list.first().and_then(|record| record.id)) {
    let patch = UrlForwardingPatchPayload { forwards_to: Some("https://example.org"), ..Default::default() };
    call!(failed, "url.get_by_id", forwards.get_by_id(id));
    call!(failed, "url.update_by_id", forwards.update_by_id(id, patch));
    call!(failed, "url.delete_by_id", forwards.delete_by_id(id));
  } else {
    failed.push("url.list_by_domain: no record with an ID".to_string());
  }

  let dns = client.dns(&domain_name);
  call!(failed, "dns.list_records", dns.list_records());
  call!(failed, "dns.list_dnssec", dns.list_dnssec());
  assert!(failed.is_empty(), "{failed:#?}");
}

#[tokio::test]
async fn webhook_subscription_can_be_changed_and_deleted() {
  use registrar::name_com::notifications::types::SubscriptionUpdatePayload;
  let client = common::namecom_dev_client();
  let notifications = client.notifications();
  let url = format!("https://example.com/{}", Uuid::new_v4());
  let subscription = notifications.subscribe("domain.transfer.status_change", &url, false).await.expect("Failed to subscribe.");
  let updated = notifications.update(subscription.id, SubscriptionUpdatePayload { active: Some(false), url: None }).await;
  let deleted = notifications.delete(subscription.id).await;
  assert_eq!(updated.expect("Failed to update.").url, url);
  deleted.expect("Failed to delete.");
}

#[tokio::test]
async fn registration_with_an_idempotency_key_can_be_repeated_and_refunded() {
  use registrar::name_com::domain::types::{CreateDomainRequest, DomainCreatePayload, PurchasePayload};
  let client = common::namecom_dev_client();
  let domains = client.domains();
  let key = Uuid::new_v4().to_string();
  let domain_name = format!("registrar-test-{}.net", &key[..8]);
  let request = CreateDomainRequest {
    domain: DomainCreatePayload { domain_name: &domain_name, privacy_enabled: Some(false), ..Default::default() },
    ..Default::default()
  };
  let first = domains.create_with(&request, Some(&key)).await.expect("Failed to register.");
  let second = domains.create_with(&request, Some(&key)).await.expect("Failed to repeat the registration.");
  assert_eq!(first.order, second.order);

  let mut failed = Vec::new();
  call!(failed, "domain.purchase_privacy", domains.domain(&domain_name).purchase_privacy(&PurchasePayload { years: Some(1), ..Default::default() }, None));
  let order = client.orders().get(first.order).await.expect("Failed to read the order.");
  let items: Vec<i32> = order.order_items.iter().map(|item| item.id).collect();
  if let Some(refund) = call!(failed, "orders.refund", client.orders().refund(first.order, &items, None)) {
    println!("[Test] refund results: {:?}", refund.results);
  }
  assert!(failed.is_empty(), "{failed:#?}");
}

/// For calls a sandbox may turn down: an answer from the API passes, a response the crate cannot read does not.
macro_rules! answered {
  ($failed:ident, $name:literal, $call:expr) => {{
    match $call.await {
      Ok(_) => println!("[Test] {} ok", $name),
      Err(registrar::Error::Api(error)) => println!("[Test] {} REFUSED {} {:?}: {error}", $name, error.status, error.code),
      Err(error) => $failed.push(format!("{}: {error:?}", $name)),
    }
  }};
}

#[tokio::test]
async fn remaining_domain_calls_work() {
  use registrar::name_com::{
    dns::types::DnssecCreatePayload, transfers::types::CreateTransferPayload,
    url_forwarding::types::UrlForwardingUpdatePayload, vanity_ns::types::VanityNsUpdatePayload,
  };
  let client = common::namecom_dev_client();
  let domain_name = format!("registrar-test-{}.net", &Uuid::new_v4().to_string()[..8]);
  client.domains().create(&domain_name).await.expect("SETUP FAILED: Could not register the domain.");
  let mut failed = Vec::new();

  let dns = client.dns(&domain_name);
  let record = |answer| DnsRecordPayload { host: Some("www"), r#type: "A", answer, ttl: 300, priority: None };
  if let Some(created) = call!(failed, "dns.create_record", dns.create_record(record("192.0.2.1"))) {
    if let Some(updated) = call!(failed, "dns.update_record", dns.update_record(created.id, record("192.0.2.2"))) {
      assert_eq!(updated.answer, "192.0.2.2");
    }
    call!(failed, "dns.delete_record", dns.delete_record(created.id));
  }

  let digest = "AB".repeat(32);
  let ds = DnssecCreatePayload { digest: &digest, digest_type: 2, key_tag: 12345, algorithm: 13 };
  if call!(failed, "dns.create_dnssec", dns.create_dnssec(ds)).is_some() {
    call!(failed, "dns.get_dnssec", dns.get_dnssec(&digest));
    call!(failed, "dns.delete_dnssec", dns.delete_dnssec(&digest));
  }

  let forwards = client.url_forwarding(&domain_name);
  let host = "old";
  let payload = UrlForwardingCreatePayload { domain_name: &domain_name, host, forwards_to: "https://example.com", r#type: "redirect", title: None, meta: None };
  call!(failed, "url.create", forwards.create(payload));
  call!(failed, "url.list", forwards.list());
  let update = UrlForwardingUpdatePayload { forwards_to: "https://example.org", r#type: "redirect", title: None, meta: None };
  if let Some(updated) = call!(failed, "url.update", forwards.update(host, update)) {
    assert_eq!(updated.forwards_to, "https://example.org");
  }
  call!(failed, "url.delete", forwards.delete(host));

  let nameservers = client.vanity_ns(&domain_name);
  let hostname = format!("ns1.{domain_name}");
  call!(failed, "vanity.create", nameservers.create(VanityNsCreatePayload { hostname: "ns1", ips: vec!["1.2.3.4"] }));
  if let Some(updated) = call!(failed, "vanity.update", nameservers.update(&hostname, VanityNsUpdatePayload { ips: vec!["5.6.7.8"] })) {
    assert_eq!(updated.ips, ["5.6.7.8"]);
  }
  call!(failed, "vanity.list", nameservers.list());
  call!(failed, "vanity.delete", nameservers.delete(&hostname));

  let transfers = client.transfers();
  answered!(failed, "domain.get_auth_code", client.domains().domain(&domain_name).get_auth_code());
  answered!(failed, "transfers.create", transfers.create(&CreateTransferPayload { domain_name: "example.com", auth_code: "not-a-code", ..Default::default() }));
  answered!(failed, "transfers.get", transfers.get("example.com"));
  answered!(failed, "transfers.cancel", transfers.cancel("example.com"));
  answered!(failed, "transfers.cancel_outbound", transfers.cancel_outbound(&domain_name));
  assert!(failed.is_empty(), "{failed:#?}");
}
