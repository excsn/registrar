#![cfg(feature = "name-com")]

mod support;

use registrar::{Error, name_com::NameDotCom};
use support::FakeServer;

fn client(server: &FakeServer) -> NameDotCom {
  NameDotCom::with_host(server.url.clone(), "user".to_string(), "token".to_string())
}

#[tokio::test]
async fn hello_sends_basic_auth_and_reads_the_response() {
  let server = FakeServer::start(&[(
    200,
    r#"{"motd":"hi","serverName":"s1","serverTime":"now","username":"user"}"#,
  )]);
  let hello = client(&server).hello().await.unwrap();
  assert_eq!(hello.server_name, "s1");

  let requests = server.requests();
  assert_eq!((requests[0].method.as_str(), requests[0].path.as_str()), ("GET", "/core/v1/hello"));
  assert_eq!(requests[0].header("authorization"), Some("Basic dXNlcjp0b2tlbg=="));
}

#[tokio::test]
async fn delete_accepts_an_empty_204() {
  let server = FakeServer::start(&[(204, "")]);
  client(&server).dns("example.com").delete_record(7).await.unwrap();
  let requests = server.requests();
  assert_eq!(
    (requests[0].method.as_str(), requests[0].path.as_str()),
    ("DELETE", "/core/v1/domains/example.com/records/7")
  );
}

#[tokio::test]
async fn api_error_message_is_read_with_text_null_or_missing_details() {
  for body in [
    r#"{"message":"Not Found","details":"no such domain"}"#,
    r#"{"message":"Not Found","details":null}"#,
    r#"{"message":"Not Found"}"#,
  ] {
    let server = FakeServer::start(&[(404, body)]);
    match client(&server).hello().await {
      Err(Error::Api(message)) => assert!(message.starts_with("Not Found"), "{message}"),
      other => panic!("expected an API error, got {other:?}"),
    }
  }
}

fn examples(operation: &str) -> Vec<String> {
  let all: serde_json::Value = serde_json::from_str(include_str!("fixtures/name_com.json")).unwrap();
  let found = all[operation].as_array().unwrap_or_else(|| panic!("no fixture for {operation}"));
  found.iter().map(|example| example.to_string()).collect()
}

/// Sends the call once per example response and checks the request line and, when given, the JSON body.
macro_rules! operation {
  ($name:ident, $operation:literal, $method:literal $path:literal, $body:expr, |$client:ident| $call:expr) => {
    #[tokio::test]
    async fn $name() {
      let expected: Option<serde_json::Value> = $body;
      for example in examples($operation) {
        let server = FakeServer::start(&[(200, &example)]);
        let $client = client(&server);
        if let Err(e) = $call.await {
          panic!("{} failed on {example}: {e}", $operation);
        }
        let request = server.requests().remove(0);
        assert_eq!((request.method.as_str(), request.path.as_str()), ($method, $path));
        assert!(request.header("authorization").is_some());
        if let Some(expected) = &expected {
          assert_eq!(&request.json(), expected);
        }
      }
    }
  };
}

use registrar::name_com::{
  account::types::CreateAccountPayload,
  dns::types::{DnsRecordPayload, DnssecCreatePayload},
  domain::types::{
    Contact, Contacts, CreateDomainRequest, DomainClaimsAcceptance, DomainCreatePayload, ListDomainsOptions,
    PurchasePayload, SearchPayload, UpdateDomainPayload,
  },
  notifications::types::{SubscriptionUpdatePayload, WebhookEvent, WebhookPayload},
  orders::types::ListOrdersOptions,
  transfers::types::{CreateTransferPayload, InternalTransferPayload},
  url_forwarding::types::{UrlForwardingCreatePayload, UrlForwardingPatchPayload, UrlForwardingUpdatePayload},
  vanity_ns::types::{VanityNsCreatePayload, VanityNsUpdatePayload},
};
use serde_json::json;

fn contacts() -> Contacts {
  Contacts {
    registrant: Some(Contact {
      first_name: Some("Ada".to_string()),
      is_verified: Some(true),
      verification_id: Some(9),
      ..Default::default()
    }),
    ..Default::default()
  }
}

fn dns_payload() -> DnsRecordPayload<'static> {
  DnsRecordPayload {
    host: Some("www"),
    r#type: "A",
    answer: "192.0.2.1",
    ttl: 300,
    priority: None,
  }
}

operation!(balance, "CheckAccountBalance", "GET" "/core/v1/accountinfo/balance", None, |c| c.account().balance());
operation!(create_account, "CreateAccount", "POST" "/core/v1/accounts",
  Some(json!({"account": {"accountName": "sub", "password": "pw", "contacts": {"registrant": {"firstName": "Ada"}}}, "tos": true, "apiTos": true})),
  |c| async move {
    let contacts = contacts();
    let account = CreateAccountPayload { account_name: Some("sub"), password: Some("pw"), auto_renew: None, contacts: Some(&contacts) };
    c.account().create(&account, true, true).await
  });
operation!(create_domain, "CreateDomain", "POST" "/core/v1/domains",
  Some(json!({"domain": {"domainName": "example.com"}})),
  |c| async move { c.domains().create("example.com").await });
operation!(get_domain, "GetDomain", "GET" "/core/v1/domains/example.com", None, |c| async move { c.domains().domain("example.com").get().await });
operation!(update_domain, "UpdateDomain", "PATCH" "/core/v1/domains/example.com", Some(json!({"locked": true})),
  |c| async move { c.domains().domain("example.com").update(UpdateDomainPayload { locked: Some(true), ..Default::default() }).await });
operation!(auth_code, "GetAuthCodeForDomain", "GET" "/core/v1/domains/example.com:getAuthCode", None,
  |c| async move { c.domains().domain("example.com").get_auth_code().await });
operation!(domain_pricing, "GetPricingForDomain", "GET" "/core/v1/domains/example.com:getPricing?years=2", None,
  |c| async move { c.domains().domain("example.com").pricing(Some(2)).await });
operation!(purchase_privacy, "PurchasePrivacy", "POST" "/core/v1/domains/example.com:purchasePrivacy", Some(json!({"years": 1})),
  |c| async move { c.domains().domain("example.com").purchase_privacy(&PurchasePayload { years: Some(1), purchase_price: None }, None).await });
operation!(renew_domain, "RenewDomain", "POST" "/core/v1/domains/example.com:renew", Some(json!({"purchasePrice": 12.5, "years": 2})),
  |c| async move { c.domains().domain("example.com").renew(&PurchasePayload { years: Some(2), purchase_price: Some(12.5) }).await });
operation!(set_contacts, "SetContacts", "POST" "/core/v1/domains/example.com:setContacts",
  Some(json!({"contacts": {"registrant": {"firstName": "Ada"}}})),
  |c| async move { c.domains().domain("example.com").set_contacts(&contacts()).await });
operation!(set_nameservers, "SetNameservers", "POST" "/core/v1/domains/example.com:setNameservers", Some(json!({"nameservers": ["ns1.example.net"]})),
  |c| async move { c.domains().domain("example.com").set_nameservers(&["ns1.example.net"]).await });
operation!(check_availability, "CheckAvailability", "POST" "/core/v1/domains:checkAvailability", Some(json!({"domainNames": ["example.com"]})),
  |c| async move { c.domains().check_availability(&["example.com"]).await });
operation!(search, "Search", "POST" "/core/v1/domains:search", Some(json!({"keyword": "fox", "tldFilter": ["com"]})),
  |c| async move { c.domains().search(&SearchPayload { keyword: "fox", tld_filter: Some(vec!["com"]), ..Default::default() }).await });
operation!(zone_check, "ZoneCheck", "POST" "/core/v1/zonecheck", Some(json!({"domainNames": ["example.com"]})),
  |c| async move { c.domains().zone_check(&["example.com"]).await });

operation!(create_record, "CreateRecord", "POST" "/core/v1/domains/example.com/records",
  Some(json!({"host": "www", "type": "A", "answer": "192.0.2.1", "ttl": 300})),
  |c| async move { c.dns("example.com").create_record(dns_payload()).await });
operation!(get_record, "GetRecord", "GET" "/core/v1/domains/example.com/records/7", None, |c| async move { c.dns("example.com").get_record(7).await });
operation!(update_record, "UpdateRecord", "PUT" "/core/v1/domains/example.com/records/7", None,
  |c| async move { c.dns("example.com").update_record(7, dns_payload()).await });
operation!(list_dnssec, "ListDNSSECs", "GET" "/core/v1/domains/example.com/dnssec", None, |c| async move { c.dns("example.com").list_dnssec().await });
operation!(get_dnssec, "GetDNSSEC", "GET" "/core/v1/domains/example.com/dnssec/ABCD", None, |c| async move { c.dns("example.com").get_dnssec("ABCD").await });
operation!(create_dnssec, "CreateDNSSEC", "POST" "/core/v1/domains/example.com/dnssec",
  Some(json!({"digest": "ABCD", "digestType": 2, "keyTag": 30909, "algorithm": 8})),
  |c| async move { c.dns("example.com").create_dnssec(DnssecCreatePayload { digest: "ABCD", digest_type: 2, key_tag: 30909, algorithm: 8 }).await });

operation!(get_email_forwarding, "GetEmailForwarding", "GET" "/core/v1/domains/example.com/email/forwarding/info", None,
  |c| async move { c.email_forwarding("example.com").get("info").await });
operation!(create_email_forwarding, "CreateEmailForwarding", "POST" "/core/v1/domains/example.com/email/forwarding",
  Some(json!({"emailBox": "info", "emailTo": "a@example.net"})),
  |c| async move { c.email_forwarding("example.com").create("info", "a@example.net").await });
operation!(update_email_forwarding, "UpdateEmailForwarding", "PUT" "/core/v1/domains/example.com/email/forwarding/info",
  Some(json!({"emailTo": "a@example.net"})),
  |c| async move { c.email_forwarding("example.com").update("info", "a@example.net").await });

operation!(create_url_forwarding, "CreateURLForwarding", "POST" "/core/v1/domains/example.com/url/forwarding", None,
  |c| async move { c.url_forwarding("example.com").create(UrlForwardingCreatePayload { domain_name: "example.com", host: "www.example.com", forwards_to: "https://example.net", r#type: "redirect", title: None, meta: None }).await });
operation!(get_url_forwarding, "GetURLForwarding", "GET" "/core/v1/domains/example.com/url/forwarding/www.example.com", None,
  |c| async move { c.url_forwarding("example.com").get("www.example.com").await });
operation!(update_url_forwarding, "UpdateURLForwarding", "PUT" "/core/v1/domains/example.com/url/forwarding/www.example.com", None,
  |c| async move { c.url_forwarding("example.com").update("www.example.com", UrlForwardingUpdatePayload { forwards_to: "https://example.net", r#type: "redirect", title: None, meta: None }).await });
operation!(get_url_forwarding_by_id, "GetURLForwardingById", "GET" "/core/v1/urlforwarding/example.com/5", None,
  |c| async move { c.url_forwarding("example.com").get_by_id(5).await });
operation!(update_url_forwarding_by_id, "UpdateURLForwardingById", "PATCH" "/core/v1/urlforwarding/example.com/5", Some(json!({"type": "302"})),
  |c| async move { c.url_forwarding("example.com").update_by_id(5, UrlForwardingPatchPayload { r#type: Some("302"), ..Default::default() }).await });

operation!(get_vanity_ns, "GetVanityNameserver", "GET" "/core/v1/domains/example.com/vanity_nameservers/ns1.example.com", None,
  |c| async move { c.vanity_ns("example.com").get("ns1.example.com").await });
operation!(create_vanity_ns, "CreateVanityNameserver", "POST" "/core/v1/domains/example.com/vanity_nameservers",
  Some(json!({"hostname": "ns1.example.com", "ips": ["192.0.2.1"]})),
  |c| async move { c.vanity_ns("example.com").create(VanityNsCreatePayload { hostname: "ns1.example.com", ips: vec!["192.0.2.1"] }).await });
operation!(update_vanity_ns, "UpdateVanityNameserver", "PUT" "/core/v1/domains/example.com/vanity_nameservers/ns1.example.com",
  Some(json!({"ips": ["192.0.2.1"]})),
  |c| async move { c.vanity_ns("example.com").update("ns1.example.com", VanityNsUpdatePayload { ips: vec!["192.0.2.1"] }).await });

operation!(list_subscriptions, "GetSubscribedNotifications", "GET" "/core/v1/notifications", None, |c| async move { c.notifications().list().await });
operation!(subscribe, "SubscribeToNotification", "POST" "/core/v1/notifications",
  Some(json!({"eventName": "domain.expiration", "url": "https://example.net/hook", "active": true})),
  |c| async move { c.notifications().subscribe("domain.expiration", "https://example.net/hook", true).await });
operation!(modify_subscription, "ModifySubscription", "PUT" "/core/v1/notifications/3", Some(json!({"active": false})),
  |c| async move { c.notifications().update(3, SubscriptionUpdatePayload { active: Some(false), url: None }).await });

operation!(get_order, "GetOrder", "GET" "/core/v1/orders/11", None, |c| async move { c.orders().get(11).await });
operation!(refund, "ProcessRefund", "POST" "/core/v1/refund", Some(json!({"orderId": 11, "orderItemIds": [1, 2]})),
  |c| async move { c.orders().refund(11, &[1, 2], None).await });

operation!(create_transfer, "CreateTransfer", "POST" "/core/v1/transfers",
  Some(json!({"domainName": "example.com", "authCode": "epp"})),
  |c| async move { c.transfers().create(&CreateTransferPayload { domain_name: "example.com", auth_code: "epp", ..Default::default() }).await });
operation!(get_transfer, "GetTransfer", "GET" "/core/v1/transfers/example.com", None, |c| async move { c.transfers().get("example.com").await });
operation!(cancel_transfer, "CancelTransfer", "POST" "/core/v1/transfers/example.com:cancel", Some(json!({})), |c| async move { c.transfers().cancel("example.com").await });
operation!(cancel_outbound_transfer, "CancelOutboundTransfer", "POST" "/core/v1/transfers/external/out/example.com:cancel", Some(json!({})),
  |c| async move { c.transfers().cancel_outbound("example.com").await });
operation!(internal_transfer, "CreateInternalTransferIn", "POST" "/core/v1/transfers/internal/in",
  Some(json!({"domainName": "example.com", "authCode": "epp"})),
  |c| async move { c.transfers().create_internal(&InternalTransferPayload { domain_name: "example.com", auth_code: "epp", contacts: None }).await });
operation!(transfer_eligibility, "GetTransferEligibility", "GET" "/core/v1/transfers/eligibility/example.com", None,
  |c| async move { c.transfers().eligibility("example.com").await });

operation!(tld_requirements, "GetRequirement", "GET" "/core/v1/domaininfo/requirements/fr", None, |c| async move { c.domain_info().requirements("fr").await });
operation!(tld_requirements_schema, "GetTldRequirementsV2", "GET" "/core/v1/domaininfo/requirementsV2/fr", None,
  |c| async move { c.domain_info().requirements_schema("fr").await });
operation!(domain_claims, "CheckDomainClaims", "POST" "/core/v1/domaininfo/claims/example.page", Some(json!({"purchaseType": "registration"})),
  |c| async move { c.domain_info().claims("example.page", Some("registration")).await });
operation!(premium_domains, "PremiumDomainLists", "GET" "/core/v1/premiumdomainslist", None, |c| async move { c.pricing().premium_domains().await });
operation!(resend_verification, "ResendContactVerificationEmail", "POST" "/core/v1/contacts/verify/4:resend", Some(json!({})),
  |c| async move { c.contact_verification().resend_email(4, None).await });

/// Serves the example as the only page and checks that the list holds what the example holds.
macro_rules! listing {
  ($name:ident, $operation:literal, $key:literal, $path:literal, |$client:ident| $call:expr) => {
    #[tokio::test]
    async fn $name() {
      for example in examples($operation) {
        let mut page: serde_json::Value = serde_json::from_str(&example).unwrap();
        page["nextPage"] = serde_json::Value::Null;
        let count = page[$key].as_array().unwrap().len();
        assert!(count > 0);
        let server = FakeServer::start(&[(200, &page.to_string())]);
        let $client = client(&server);
        assert_eq!($call.await.unwrap().len(), count);
        let request = server.requests().remove(0);
        assert_eq!((request.method.as_str(), request.path.as_str()), ("GET", $path));
      }
    }
  };
}

listing!(list_domains, "ListDomains", "domains", "/core/v1/domains?page=1", |c| c.domains().list());
listing!(list_records, "ListRecords", "records", "/core/v1/domains/example.com/records?page=1", |c| c.dns("example.com").list_records());
listing!(list_email_forwardings, "ListEmailForwardings", "emailForwarding", "/core/v1/domains/example.com/email/forwarding?page=1", |c| c.email_forwarding("example.com").list());
listing!(list_url_forwardings, "ListURLForwardings", "urlForwarding", "/core/v1/domains/example.com/url/forwarding?page=1", |c| c.url_forwarding("example.com").list());
listing!(list_url_forwardings_by_domain, "ListURLForwardingsByDomain", "urlForwarding", "/core/v1/urlforwarding/example.com?page=1", |c| c.url_forwarding("example.com").list_by_domain());
listing!(list_vanity_ns, "ListVanityNameservers", "vanityNameservers", "/core/v1/domains/example.com/vanity_nameservers?page=1", |c| c.vanity_ns("example.com").list());
listing!(list_orders, "ListOrders", "orders", "/core/v1/orders?orderStatus=success&page=1",
  |c| c.orders().list(&ListOrdersOptions { order_status: Some("success"), ..Default::default() }));
listing!(list_transfers, "ListTransfers", "transfers", "/core/v1/transfers?page=1", |c| c.transfers().list());
listing!(list_tld_prices, "TldPriceList", "pricing", "/core/v1/tldpricing?tlds=com&tlds=net&duration=1&page=1", |c| c.pricing().tlds(&["com", "net"], Some(1)));
listing!(list_unverified_contacts, "UnverifiedContactsList", "unverifiedContacts", "/core/v1/contacts/unverified?page=1", |c| c.contact_verification().list_unverified());

#[tokio::test]
async fn list_follows_next_page_and_keeps_filters() {
  let server = FakeServer::start(&[
    (200, r#"{"transfers":[{"domainName":"a.com","status":"pending"}],"nextPage":2}"#),
    (200, r#"{"transfers":[{"domainName":"b.com","status":"pending"}]}"#),
  ]);
  let names: Vec<_> = client(&server).transfers().list().await.unwrap().into_iter().map(|t| t.domain_name).collect();
  assert_eq!(names, ["a.com", "b.com"]);
  assert_eq!(server.requests()[1].path, "/core/v1/transfers?page=2");

  let server = FakeServer::start(&[(200, r#"{"domains":[],"nextPage":2}"#), (200, r#"{"domains":[]}"#)]);
  let options = ListDomainsOptions { locked: Some(true), tld: Some("com"), ..Default::default() };
  client(&server).domains().list_with(&options).await.unwrap();
  assert_eq!(server.requests()[1].path, "/core/v1/domains?tld=com&locked=true&page=2");
}

#[tokio::test]
async fn deletes_and_contact_verification_accept_204() {
  let server = FakeServer::start(&[(204, ""); 6]);
  let c = client(&server);
  c.dns("example.com").delete_dnssec("ABCD").await.unwrap();
  c.email_forwarding("example.com").delete("info").await.unwrap();
  c.url_forwarding("example.com").delete_by_id(5).await.unwrap();
  c.vanity_ns("example.com").delete("ns1.example.com").await.unwrap();
  c.notifications().delete(3).await.unwrap();
  c.contact_verification().verify(4, Some("key-1")).await.unwrap();
  let requests = server.requests();
  let lines: Vec<_> = requests.iter().map(|r| format!("{} {}", r.method, r.path)).collect();
  assert_eq!(
    lines,
    [
      "DELETE /core/v1/domains/example.com/dnssec/ABCD",
      "DELETE /core/v1/domains/example.com/email/forwarding/info",
      "DELETE /core/v1/urlforwarding/example.com/5",
      "DELETE /core/v1/domains/example.com/vanity_nameservers/ns1.example.com",
      "DELETE /core/v1/notifications/3",
      "POST /core/v1/contacts/verify/4",
    ]
  );
  assert_eq!(requests[5].header("x-idempotency-key"), Some("key-1"));
}

#[tokio::test]
async fn create_with_sends_every_option_and_the_idempotency_key() {
  let server = FakeServer::start(&[(200, &examples("CreateDomain")[0])]);
  let request = CreateDomainRequest {
    domain: DomainCreatePayload {
      domain_name: "example.page",
      contacts: Some(contacts()),
      ..Default::default()
    },
    purchase_price: Some(99.5),
    purchase_type: Some("registration"),
    tld_requirements: Some([("field", "value")].into()),
    claims: Some(DomainClaimsAcceptance { claim_id: "c1", not_before: "a", not_after: "b" }),
    years: Some(2),
    promo_code: Some("PROMO"),
  };
  client(&server).domains().create_with(&request, Some("key-1")).await.unwrap();
  let sent = server.requests().remove(0);
  assert_eq!(sent.header("x-idempotency-key"), Some("key-1"));
  assert_eq!(
    sent.json(),
    json!({
      "domain": {"domainName": "example.page", "contacts": {"registrant": {"firstName": "Ada"}}},
      "purchasePrice": 99.5,
      "purchaseType": "registration",
      "tldRequirements": {"field": "value"},
      "claims": {"claimId": "c1", "notBefore": "a", "notAfter": "b"},
      "years": 2,
      "promoCode": "PROMO"
    })
  );
}

#[test]
fn every_documented_webhook_payload_parses() {
  let all: serde_json::Value = serde_json::from_str(include_str!("fixtures/name_com.json")).unwrap();
  let mut parsed = 0;
  for (name, bodies) in all.as_object().unwrap().iter().filter(|(name, _)| name.starts_with("webhook:")) {
    for body in bodies.as_array().unwrap() {
      if let Err(e) = serde_json::from_value::<WebhookPayload>(body.clone()) {
        panic!("{name} does not parse: {e}\n{body}");
      }
      parsed += 1;
    }
  }
  assert_eq!(parsed, 20);

  let body = r#"{"eventId":"e1","eventName":"domain.expiration","domainName":"a.com","expirationDate":"2026-08-15T00:00:00Z"}"#;
  let payload: WebhookPayload = serde_json::from_str(body).unwrap();
  assert!(matches!(payload.event, WebhookEvent::DomainExpiration { domain_name, .. } if domain_name == "a.com"));
}
