mod common;

use std::str::FromStr;
use std::{net::IpAddr, time::Duration};

use registrar::porkbun::{dns::types::DnsRecordCreateOptions, domain::types::UrlForwardRecord};
use uuid::Uuid;

#[tokio::test]
async fn ping_succeeds() {
  let _turn = common::PORKBUN_TURN.lock().await;
  let client = common::porkbun_client();
  let result = client.ping().await;
  assert!(result.is_ok(), "Porkbun ping failed: {:?}", result.err());
  println!("Porkbun ping successful. Your IP is: {}", result.unwrap().your_ip);
}

#[tokio::test]
async fn can_create_and_get_dns_record() {
  // --- SETUP ---
  let _turn = common::PORKBUN_TURN.lock().await;
  let client = common::porkbun_client();
  let domain_name = common::porkbun_domain().await;
  let dns_client = client.dns(domain_name);
  let unique_value = Uuid::new_v4().to_string();
  let record_name = Some("integration-test-dns");

  let options = DnsRecordCreateOptions {
    name: record_name,
    r#type: "TXT",
    content: &unique_value,
    ttl: Some("300"),
    prio: None,
    ..Default::default()
  };

  let create_result = dns_client
    .create_record(options)
    .await
    .expect("SETUP FAILED: Could not create DNS record.");
  let new_record_id = create_result.id;
  println!("[Setup] Created Porkbun DNS record with ID: {}", new_record_id);

  // The guard's lifetime is tied to the test scope.
  let guard = common::PorkbunDnsRecordGuard::new(new_record_id, domain_name, &client);

  // --- EXECUTE & ASSERT ---
  let retrieved_record = dns_client
    .retrieve_record_by_id(new_record_id)
    .await
    .expect("Failed to retrieve DNS record by ID.")
    .expect("Expected to find record by ID, but it was not found.");

  assert_eq!(retrieved_record.id, new_record_id.to_string());
  assert_eq!(retrieved_record.content, unique_value);
  println!("[Test] Verification successful for DNS record.");
  guard.clean().await;
}

#[tokio::test]
async fn can_create_and_get_url_forward() {
  // --- SETUP ---
  let _turn = common::PORKBUN_TURN.lock().await;
  let client = common::porkbun_client();
  let domain_name = common::porkbun_domain().await;
  let domain_client = client.domain(domain_name);
  let unique_subdomain = format!("test-fwd-{}", Uuid::new_v4().to_string()[..8].to_string());

  let options = UrlForwardRecord {
    id: "0".to_string(),
    subdomain: unique_subdomain.clone(),
    location: "https://google.com".to_string(),
    r#type: "temporary".to_string(),
    include_path: "yes".to_string(),
    wildcard: "no".to_string(),
    redirect_type: None,
  };

  domain_client
    .add_url_forward(&options)
    .await
    .expect("SETUP FAILED: Could not create URL forward.");
  println!("[Setup] Created URL forward for subdomain: {}", unique_subdomain);

  // --- EXECUTE & ASSERT ---
  let forwards = domain_client
    .get_url_forwarding()
    .await
    .expect("Failed to retrieve URL forwards.");
  let record = forwards
    .into_iter()
    .find(|rec| rec.subdomain == unique_subdomain)
    .expect("Could not find the newly created URL forward record.");

  assert_eq!(record.location, "https://google.com");
  println!("[Test] Verification successful for URL forward with ID: {}", record.id);

  // The guard's lifetime is tied to the test scope.
  let record_id = record.id.parse::<u64>().expect("Failed to parse record ID");
  common::PorkbunUrlForwardGuard::new(record_id, domain_name, &client).clean().await;
}

#[tokio::test]
async fn can_create_and_get_glue_record() {
  // --- SETUP ---
  let _turn = common::PORKBUN_TURN.lock().await;
  let client = common::porkbun_client();
  let domain_name = common::porkbun_domain().await;
  let domain_client = client.domain(domain_name);
  let subdomain = format!("ns-drop-{}", Uuid::new_v4().to_string()[..8].to_string());
  let full_hostname = format!("{}.{}", subdomain, domain_name);
  let ips = vec![
    IpAddr::from_str("1.1.1.1").unwrap(),
    IpAddr::from_str("2001:4860:4860::8888").unwrap(),
  ];

  domain_client
    .create_glue_record(&subdomain, &ips)
    .await
    .expect("SETUP FAILED: Could not create glue record.");
  println!("[Setup] Creating Porkbun glue record: {}", subdomain);

  // The guard is created AFTER the resource exists.
  let _guard = common::PorkbunGlueRecordGuard::new(subdomain, domain_name, &client);

  // --- EXECUTE & ASSERT ---
  println!("[Test] Verifying glue record {} exists...", _guard.subdomain);
  tokio::time::sleep(Duration::from_secs(3)).await;

  let all_records = domain_client
    .get_glue_records()
    .await
    .expect("Failed to get glue records");
  let maybe_record = all_records
    .into_iter()
    .find(|(hostname, _)| hostname.eq_ignore_ascii_case(&full_hostname));

  assert!(maybe_record.is_some(), "Could not find the newly created glue record.");
  println!("[Test] Verification successful for glue record.");
}

/// Records a failed call and goes on, so one run shows every call the sandbox refuses.
macro_rules! call {
  ($failed:ident, $name:literal, $call:expr) => {{
    tokio::time::sleep(Duration::from_millis(400)).await;
    match $call.await {
      Ok(value) => {
        println!("[Test] {} ok", $name);
        Some(value)
      }
      Err(registrar::Error::Api(error)) if error.code.as_deref() == Some("SANDBOX_UNSUPPORTED") => {
        println!("[Test] {} SKIPPED: {error}", $name);
        None
      }
      Err(error) => {
        println!("[Test] {} FAILED: {error:?}", $name);
        $failed.push(format!("{}: {error:?}", $name));
        None
      }
    }
  }};
}

#[tokio::test]
async fn account_wide_calls_are_read() {
  use registrar::porkbun::{account::types::ListInvoicesOptions, domains::types::ListDomainsOptions};
  let _turn = common::PORKBUN_TURN.lock().await;
  let client = common::porkbun_client();
  let mut failed = Vec::new();
  call!(failed, "ip", client.ip());
  call!(failed, "get_pricing", client.get_pricing());
  call!(failed, "get_pricing_for", client.get_pricing_for(&["com", "net"]));
  call!(failed, "domains.list", client.domains().list(&ListDomainsOptions::default()));
  call!(failed, "domains.transfers", client.domains().transfers());
  call!(failed, "domains.registration_requirements", client.domains().registration_requirements("us"));
  call!(failed, "account.balance", client.account().balance());
  call!(failed, "account.api_settings", client.account().api_settings());
  call!(failed, "account.auto_topup", client.account().auto_topup());
  call!(failed, "account.invoices", client.account().invoices(&ListInvoicesOptions::default()));
  call!(failed, "api_keys.shares", client.api_keys().shares());
  call!(failed, "market.listings", client.market().listings(&Default::default()));
  assert!(failed.is_empty(), "{failed:#?}");
}

#[tokio::test]
async fn one_domain_can_be_managed() {
  use registrar::porkbun::domain::types::{Contact, RenewOptions, UpdateContactsOptions};
  let _turn = common::PORKBUN_TURN.lock().await;
  let client = common::porkbun_client();
  let name = common::porkbun_domain().await;
  let domain = client.domain(name);
  let mut failed = Vec::new();
  call!(failed, "domain.get", domain.get());
  call!(failed, "domain.get_nameservers", domain.get_nameservers());
  call!(failed, "domain.set_auto_renew", domain.set_auto_renew(false));
  call!(failed, "domains.set_auto_renew", client.domains().set_auto_renew(&[name], false));
  call!(failed, "domain.contacts", domain.contacts());
  let contact = Contact {
    first_name: Some("Ada".to_string()),
    last_name: Some("Test".to_string()),
    address1: Some("1600 Pennsylvania Ave NW".to_string()),
    city: Some("Washington".to_string()),
    state: Some("DC".to_string()),
    postal_code: Some("20500".to_string()),
    country: Some("US".to_string()),
    phone: Some("2025550100".to_string()),
    phone_country_code: Some("1".to_string()),
    email: Some("ada@example.com".to_string()),
    ..Default::default()
  };
  let options = UpdateContactsOptions { contact: Some(contact), address_validation_choice: Some("use_as_entered"), ..Default::default() };
  call!(failed, "domain.update_contacts", domain.update_contacts(&options));
  if let Some(contacts) = call!(failed, "domain.contacts after the update", domain.contacts()) {
    assert_eq!(contacts.registrant.and_then(|contact| contact.first_name).as_deref(), Some("Ada"));
  }
  let pricing = client.get_pricing_for(&["com"]).await.expect("Failed to read the price.");
  let cost = common::cents(&pricing.pricing["com"].renewal);
  let options = RenewOptions { cost, ..Default::default() };
  call!(failed, "domain.preview_renew", domain.preview_renew(&options));
  let keyed = client.with_idempotency_key(Uuid::new_v4().to_string());
  let first = call!(failed, "domain.renew", keyed.domain(name).renew(&options));
  let second = call!(failed, "domain.renew repeated", keyed.domain(name).renew(&options));
  if let (Some(first), Some(second)) = (first, second) {
    assert_eq!(format!("{:?}", first.order_id), format!("{:?}", second.order_id));
  }
  call!(failed, "domain.update_nameservers", domain.update_nameservers(&["ns1.example.net", "ns2.example.net"]));
  assert!(failed.is_empty(), "{failed:#?}");
}

#[tokio::test]
async fn dns_can_be_changed() {
  use registrar::porkbun::dns::types::{DnsRecordBulkEditOptions, DnsRecordEditOptions, DnssecRecord, ZoneRecord};
  let _turn = common::PORKBUN_TURN.lock().await;
  let client = common::porkbun_client();
  let name = common::porkbun_domain().await;
  let dns = client.dns(name);
  let mut failed = Vec::new();
  let options = |content| DnsRecordCreateOptions { name: Some("bulk"), r#type: "A", content, ..Default::default() };

  let preview = call!(failed, "dry_run", client.dry_run(|c| async move { c.dns(name).create_record(options("192.0.2.9")).await }));
  println!("[Test] dry run would succeed: {:?}", preview.and_then(|preview| preview.would_succeed));
  assert!(dns.retrieve_records_by_name_type("A", "bulk").await.unwrap().is_empty(), "the dry run created a record");

  if let Some(record) = call!(failed, "dns.create_record", dns.create_record(options("192.0.2.1"))) {
    call!(failed, "dns.edit_record_by_id", dns.edit_record_by_id(record.id, DnsRecordEditOptions { name: Some("bulk"), r#type: Some("A"), content: Some("192.0.2.2"), ..Default::default() }));
  }
  call!(failed, "dns.edit_records_by_name_type", dns.edit_records_by_name_type("A", "bulk", &DnsRecordBulkEditOptions { content: "192.0.2.3", ttl: None, prio: None, notes: None }));
  if let Some(records) = call!(failed, "dns.retrieve_records_by_name_type", dns.retrieve_records_by_name_type("A", "bulk")) {
    assert_eq!(records.iter().map(|record| record.content.as_str()).collect::<Vec<_>>(), ["192.0.2.3"]);
  }
  call!(failed, "dns.delete_records_by_name_type", dns.delete_records_by_name_type("A", "bulk"));
  let zone = [ZoneRecord { name: format!("imported.{name}"), r#type: "A".to_string(), content: "192.0.2.4".to_string(), ttl: Some(600), prio: None }];
  call!(failed, "dns.import", dns.import(Some(&zone)));
  call!(failed, "dns.retrieve_all_records", dns.retrieve_all_records());
  call!(failed, "dns.preflight", dns.preflight(None));
  if let Some(point) = call!(failed, "dns.history", dns.history()).and_then(|points| points.first().map(|point| point.id)) {
    call!(failed, "dns.diff", dns.diff(point));
  }
  let ds = DnssecRecord {
    key_tag: "12345".to_string(),
    alg: "13".to_string(),
    digest_type: "2".to_string(),
    digest: "ab".repeat(32),
    max_sig_life: None,
    key_data_flags: None,
    key_data_protocol: None,
    key_data_algo: None,
    key_data_pub_key: None,
  };
  call!(failed, "dns.create_dnssec_record", dns.create_dnssec_record(&ds));
  call!(failed, "dns.get_dnssec_records", dns.get_dnssec_records());
  call!(failed, "dns.delete_dnssec_record", dns.delete_dnssec_record("12345"));
  assert!(failed.is_empty(), "{failed:#?}");
}

#[tokio::test]
async fn webhook_can_be_changed_and_deleted() {
  use registrar::porkbun::webhooks::types::{DeliveryOptions, WebhookUpdateOptions};
  let _turn = common::PORKBUN_TURN.lock().await;
  let client = common::porkbun_client();
  let webhooks = client.webhooks();
  let mut failed = Vec::new();
  call!(failed, "webhooks.event_types", webhooks.event_types());
  let url = format!("https://example.com/{}", Uuid::new_v4());
  let endpoint = webhooks.create(&url, Some(&["domain.renewed"])).await.expect("Failed to create the webhook.");
  call!(failed, "webhooks.get", webhooks.get(endpoint.id));
  call!(failed, "webhooks.list", webhooks.list());
  call!(failed, "webhooks.update", webhooks.update(&WebhookUpdateOptions { id: endpoint.id, status: Some("DISABLED"), ..Default::default() }));
  call!(failed, "webhooks.rotate_secret", webhooks.rotate_secret(endpoint.id));
  call!(failed, "webhooks.deliveries", webhooks.deliveries(&DeliveryOptions::default()));
  call!(failed, "webhooks.delete", webhooks.delete(endpoint.id));
  assert!(failed.is_empty(), "{failed:#?}");
}
