#![cfg(feature = "porkbun")]

mod support;

use registrar::{Error, porkbun::Porkbun};
use support::FakeServer;

fn client(server: &FakeServer) -> Porkbun {
  Porkbun::with_base_url(server.url.clone(), "pk1_fake".to_string(), "sk1_fake".to_string())
}

fn examples(operation: &str) -> Vec<String> {
  let all: serde_json::Value = serde_json::from_str(include_str!("fixtures/porkbun.json")).unwrap();
  let found = all[operation].as_array().unwrap_or_else(|| panic!("no fixture for {operation}"));
  found.iter().map(|example| example.to_string()).collect()
}

/// Porkbun sends some numbers as text where its documentation shows a number.
fn numbers_as_text(value: &mut serde_json::Value) {
  match value {
    serde_json::Value::Number(number) => *value = serde_json::Value::String(number.to_string()),
    serde_json::Value::Array(items) => items.iter_mut().for_each(numbers_as_text),
    serde_json::Value::Object(fields) => fields.values_mut().for_each(numbers_as_text),
    _ => {}
  }
}

fn examples_with_text_numbers(operation: &str) -> Vec<String> {
  let mut all = examples(operation);
  for example in examples(operation) {
    let mut value = serde_json::from_str(&example).unwrap();
    numbers_as_text(&mut value);
    all.push(value.to_string());
  }
  all
}

/// Sends the call once per example response and once with its numbers as text, then checks the request line, the credentials and, when given, the rest of the JSON body.
macro_rules! operation {
  ($name:ident, $operation:literal, $method:literal $path:literal, $body:expr, |$client:ident| $call:expr) => {
    #[tokio::test]
    async fn $name() {
      let expected: Option<serde_json::Value> = $body;
      for example in examples_with_text_numbers($operation) {
        let server = FakeServer::start(&[(200, &example)]);
        let $client = client(&server);
        if let Err(e) = $call.await {
          panic!("{} failed on {example}: {e}", $operation);
        }
        let request = server.requests().remove(0);
        assert_eq!((request.method.as_str(), request.path.as_str()), ($method, $path));
        if $method == "GET" {
          assert_eq!(request.header("x-api-key"), Some("pk1_fake"));
          assert_eq!(request.header("x-secret-api-key"), Some("sk1_fake"));
        } else {
          let mut sent = request.json();
          let fields = sent.as_object_mut().unwrap();
          assert_eq!(fields.remove("apikey").unwrap(), "pk1_fake");
          assert_eq!(fields.remove("secretapikey").unwrap(), "sk1_fake");
          if let Some(expected) = &expected {
            assert_eq!(&sent, expected);
          }
        }
      }
    }
  };
}

operation!(ping, "ping", "POST" "/ping", None, |c| c.ping());
operation!(get_nameservers, "domainGetNs", "POST" "/domain/getNs/example.com", None, |c| async move { c.domain("example.com").get_nameservers().await });
operation!(update_nameservers, "domainUpdateNs", "POST" "/domain/updateNs/example.com", None, |c| async move { c.domain("example.com").update_nameservers(&["ns1.example.net"]).await });
operation!(check_domain, "domainCheckDomain", "POST" "/domain/checkDomain/example.com", None, |c| async move { c.domain("example.com").check().await });
operation!(get_glue, "domainGetGlue", "POST" "/domain/getGlue/example.com", None, |c| async move { c.domain("example.com").get_glue_records().await });
operation!(get_url_forwarding, "domainGetUrlForwarding", "POST" "/domain/getUrlForwarding/example.com", None, |c| async move { c.domain("example.com").get_url_forwarding().await });
operation!(retrieve_records, "dnsRetrieve", "POST" "/dns/retrieve/example.com", None, |c| async move { c.dns("example.com").retrieve_all_records().await });
operation!(get_dnssec, "dnsGetDnssecRecords", "POST" "/dns/getDnssecRecords/example.com", None, |c| async move { c.dns("example.com").get_dnssec_records().await });
operation!(ssl_bundle, "sslRetrieve", "POST" "/ssl/retrieve/example.com", None, |c| async move { c.ssl("example.com").retrieve_bundle().await });

#[tokio::test]
async fn list_all_reads_until_an_empty_page() {
  let page = &examples("listDomains")[0];
  let server = FakeServer::start(&[(200, page), (200, r#"{"status":"SUCCESS","domains":[]}"#)]);
  let domains = client(&server).domain("").list_all(true).await.unwrap();
  assert!(!domains.is_empty());
  assert_eq!(server.requests()[1].json()["start"], domains.len());
}

#[tokio::test]
async fn record_with_null_prio_is_read() {
  let body = r#"{"status":"SUCCESS","records":[{"id":"1","name":"a.com","type":"A","content":"192.0.2.1","ttl":"600","prio":null,"notes":null}]}"#;
  let server = FakeServer::start(&[(200, body)]);
  assert_eq!(client(&server).dns("a.com").retrieve_all_records().await.unwrap().len(), 1);
}

#[tokio::test]
async fn message_of_a_4xx_response_is_kept() {
  let server = FakeServer::start(&[(400, r#"{"status":"ERROR","message":"Invalid domain.","code":"INVALID_DOMAIN"}"#)]);
  match client(&server).ping().await {
    Err(Error::Api(error)) => assert_eq!(error.message, "Invalid domain."),
    other => panic!("expected an API error, got {other:?}"),
  }
}

use registrar::porkbun::{
  account::types::{AutoTopupOptions, InviteOptions, ListInvoicesOptions, TopupOptions},
  api_keys::types::{ApiKeyRequestOptions, ApiKeyShareOptions},
  dns::types::{DnsRecordBulkEditOptions, DnsRecordCreateOptions, DnsRecordEditOptions, DnsRestoreOptions, ZoneRecord},
  domain::types::{Contact, Contacts, RegisterOptions, RenewOptions, TransferOptions, UpdateContactsOptions},
  domains::types::ListDomainsOptions,
  email::types::{EmailForwardOptions, MailboxCreateOptions, MailboxRenewOptions, MailboxSetupOptions},
  market::types::{AftermarketOptions, CloseoutBuyOptions, CloseoutOptions, ListingOptions},
  types::Payment,
  webhooks::types::{DeliveryOptions, WebhookUpdateOptions},
};
use serde_json::json;

operation!(create_record, "dnsCreate", "POST" "/dns/create/example.com", Some(json!({"type": "A", "content": "192.0.2.1", "notes": "n"})),
  |c| async move { c.dns("example.com").create_record(DnsRecordCreateOptions { r#type: "A", content: "192.0.2.1", notes: Some("n"), ..Default::default() }).await });
operation!(edit_record, "dnsEdit", "POST" "/dns/edit/example.com/7", Some(json!({"content": "192.0.2.2"})),
  |c| async move { c.dns("example.com").edit_record_by_id(7, DnsRecordEditOptions { content: Some("192.0.2.2"), ..Default::default() }).await });
operation!(edit_records_by_name_type, "dnsEditByNameType", "POST" "/dns/editByNameType/example.com/A/www", Some(json!({"content": "192.0.2.2"})),
  |c| async move { c.dns("example.com").edit_records_by_name_type("A", "www", &DnsRecordBulkEditOptions { content: "192.0.2.2", ..Default::default() }).await });
operation!(delete_records_by_name_type, "dnsDeleteByNameType", "POST" "/dns/deleteByNameType/example.com/A", None,
  |c| async move { c.dns("example.com").delete_records_by_name_type("A", "").await });
operation!(preflight, "dnsPreflight", "GET" "/dns/preflight/example.com?intent=transfer-out", None, |c| async move { c.dns("example.com").preflight(Some("transfer-out")).await });
operation!(history, "dnsHistory", "GET" "/dns/history/example.com", None, |c| async move { c.dns("example.com").history().await });
operation!(diff, "dnsDiff", "GET" "/dns/diff/example.com/4", None, |c| async move { c.dns("example.com").diff(4).await });
operation!(restore, "dnsRestore", "POST" "/dns/restore/example.com", Some(json!({"snapshotId": 4, "prune": true})),
  |c| async move { c.dns("example.com").restore(&DnsRestoreOptions { snapshot_id: 4, prune: Some(true) }).await });
operation!(scan, "dnsScan", "GET" "/dns/scan/example.com", None, |c| async move { c.dns("example.com").scan().await });
operation!(import, "dnsImport", "POST" "/dns/import/example.com", Some(json!({"records": [{"name": "a.example.com", "type": "A", "content": "192.0.2.1"}]})),
  |c| async move {
    let records = [ZoneRecord { name: "a.example.com".into(), r#type: "A".into(), content: "192.0.2.1".into(), ttl: None, prio: None }];
    c.dns("example.com").import(Some(&records)).await
  });

fn order(operation: &str, preview: bool) -> String {
  examples(operation).into_iter().find(|body| body.contains("wouldSucceed") == preview).unwrap_or_else(|| {
    if preview {
      json!({"status": "SUCCESS", "dryRun": true, "wouldSucceed": true, "operation": "registration", "domain": "example.com", "cost": 973}).to_string()
    } else {
      panic!("no order example for {operation}")
    }
  })
}

#[tokio::test]
async fn orders_and_previews_differ_only_in_dry_run() {
  let server = FakeServer::start(&[
    (200, &order("domainCreate", false)),
    (200, &order("domainCreate", true)),
    (200, &order("domainRenew", false)),
    (200, &order("domainRenew", true)),
    (200, &order("transferDomain", false)),
    (200, &order("transferDomain", true)),
  ]);
  let c = client(&server);
  let domain = c.domain("example.com");
  let register = RegisterOptions { cost: 973, whois_privacy: Some(true), payment: Payment { pay_with: Some("card"), ..Default::default() }, ..Default::default() };
  domain.register(&register).await.unwrap();
  domain.preview_register(&register).await.unwrap();
  let renew = RenewOptions { cost: 973, ..Default::default() };
  domain.renew(&renew).await.unwrap();
  domain.preview_renew(&renew).await.unwrap();
  let transfer = TransferOptions { auth_code: "epp", cost: 973, ..Default::default() };
  domain.transfer(&transfer).await.unwrap();
  domain.preview_transfer(&transfer).await.unwrap();

  let sent = server.requests();
  let keys = json!({"apikey": "pk1_fake", "secretapikey": "sk1_fake"});
  let bodies = [
    ("/domain/create/example.com", json!({"cost": 973, "agreeToTerms": "yes", "whoisPrivacy": true, "payWith": "card"})),
    ("/domain/renew/example.com", json!({"cost": 973})),
    ("/domain/transfer/example.com", json!({"cost": 973, "authCode": "epp"})),
  ];
  for (i, (path, body)) in bodies.into_iter().enumerate() {
    let mut expected = body;
    expected.as_object_mut().unwrap().extend(keys.as_object().unwrap().clone());
    assert_eq!((sent[2 * i].path.as_str(), sent[2 * i].json()), (path, expected.clone()));
    expected["dryRun"] = json!(true);
    assert_eq!((sent[2 * i + 1].path.as_str(), sent[2 * i + 1].json()), (path, expected));
  }
}

operation!(get_domain, "getDomain", "GET" "/domain/get/example.com?includeLabels=yes", None, |c| async move { c.domain("example.com").get().await });
operation!(transfer_setup, "domainGetTransferSetup", "GET" "/domain/getTransferSetup/example.com", None, |c| async move { c.domain("example.com").transfer_setup().await });
operation!(prepare_transfer, "domainPrepareTransfer", "POST" "/domain/prepareTransfer/example.com", Some(json!({})), |c| async move { c.domain("example.com").prepare_transfer().await });
operation!(start_transfer, "domainStartTransfer", "POST" "/domain/startTransfer/example.com", Some(json!({"force": true})), |c| async move { c.domain("example.com").start_transfer(true).await });
operation!(cancel_transfer, "domainCancelTransfer", "POST" "/domain/cancelTransfer/example.com", Some(json!({})), |c| async move { c.domain("example.com").cancel_transfer().await });
operation!(update_auth_code, "domainUpdateTransferAuthCode", "POST" "/domain/updateTransferAuthCode/example.com", Some(json!({"authCode": "epp"})),
  |c| async move { c.domain("example.com").update_transfer_auth_code("epp").await });
operation!(transfer_status, "getTransferGet", "GET" "/domain/getTransfer/example.com", None, |c| async move { c.domain("example.com").transfer_status().await });
operation!(domain_auto_renew, "domainUpdateAutoRenew", "POST" "/domain/updateAutoRenew/example.com", Some(json!({"status": "off"})),
  |c| async move { c.domain("example.com").set_auto_renew(false).await });
operation!(contacts, "domainGetContacts", "GET" "/domain/getContacts/example.com", None, |c| async move { c.domain("example.com").contacts().await });
operation!(update_contacts, "domainUpdateContacts", "POST" "/domain/updateContacts/example.com", Some(json!({"contacts": {"registrant": {"firstName": "Ada"}}})),
  |c| async move {
    let contacts = Contacts { registrant: Some(Contact { first_name: Some("Ada".into()), ..Default::default() }), ..Default::default() };
    c.domain("example.com").update_contacts(&UpdateContactsOptions { contacts: Some(contacts), ..Default::default() }).await
  });

operation!(bulk_check, "domainCheckDomainBulk", "POST" "/domain/checkDomain", Some(json!({"domains": ["a.com", "b.com"]})), |c| async move { c.domains().check(&["a.com", "b.com"]).await });
operation!(bulk_auto_renew, "domainUpdateAutoRenew", "POST" "/domain/updateAutoRenew", Some(json!({"status": "on", "domains": ["a.com"]})),
  |c| async move { c.domains().set_auto_renew(&["a.com"], true).await });
operation!(transfers, "listTransfersGet", "GET" "/domain/listTransfers", None, |c| async move { c.domains().transfers().await });
operation!(requirements, "domainGetRegistrationRequirements", "GET" "/domain/getRegistrationRequirements/us", None, |c| async move { c.domains().registration_requirements("us").await });

#[tokio::test]
async fn filtered_list_keeps_filters_on_every_page() {
  let page = &examples("listDomains")[0];
  let server = FakeServer::start(&[(200, page), (200, r#"{"status":"SUCCESS","domains":[]}"#)]);
  let options = ListDomainsOptions { tlds: Some(vec!["com"]), ..Default::default() };
  let domains = client(&server).domains().list(&options).await.unwrap();
  let last = server.requests()[1].json();
  assert_eq!((&last["tlds"], &last["start"]), (&json!(["com"]), &json!(domains.len())));
}

operation!(email_forwards, "emailGetForwards", "GET" "/email/getForwards/example.com", None, |c| async move { c.email("example.com").forwards().await });
operation!(add_forward, "emailAddForward", "POST" "/email/addForward/example.com", Some(json!({"address": "info", "forwardTo": "a@example.net"})),
  |c| async move { c.email("example.com").add_forward(&EmailForwardOptions { address: "info", forward_to: "a@example.net", ..Default::default() }).await });
operation!(delete_forward, "emailDeleteForward", "POST" "/email/deleteForward/example.com", Some(json!({"address": "info", "forwardTo": "a@example.net"})),
  |c| async move { c.email("example.com").delete_forward("info", "a@example.net").await });
operation!(mailboxes, "emailGetMailboxes", "GET" "/email/getMailboxes/example.com", None, |c| async move { c.email("example.com").mailboxes().await });
operation!(setup_mailbox, "emailSetupMailbox", "POST" "/email/setupMailbox/example.com", Some(json!({"address": "info", "password": "pw"})),
  |c| async move { c.email("example.com").setup_mailbox(&MailboxSetupOptions { address: "info", password: Some("pw"), ..Default::default() }).await });
operation!(create_mailbox, "emailCreateMailbox", "POST" "/email/createMailbox/example.com", Some(json!({"address": "info", "cost": 2400, "agreeToTerms": "yes"})),
  |c| async move { c.email("example.com").create_mailbox(&MailboxCreateOptions { address: "info", cost: 2400, ..Default::default() }).await });
operation!(renew_mailbox, "emailRenewMailbox", "POST" "/email/renewMailbox/example.com", Some(json!({"mailboxId": 3, "cost": 2400, "agreeToTerms": "yes"})),
  |c| async move { c.email("example.com").renew_mailbox(&MailboxRenewOptions { mailbox_id: Some(3), cost: 2400, ..Default::default() }).await });
operation!(set_mailbox_password, "emailSetPassword", "POST" "/email/setPassword", Some(json!({"emailAddress": "info@example.com", "password": "pw"})),
  |c| async move { c.email("example.com").set_password("info@example.com", "pw").await });

operation!(listings, "listMarketplaceListings", "POST" "/marketplace/getAll", Some(json!({"query": "fox"})),
  |c| async move { c.market().listings(&ListingOptions { query: Some("fox"), ..Default::default() }).await });
operation!(aftermarket, "aftermarketSearch", "GET" "/aftermarket/search?query=fox&saleType=auction", None,
  |c| async move { c.market().aftermarket(&AftermarketOptions { query: "fox", sale_type: Some("auction"), ..Default::default() }).await });
operation!(closeouts, "closeoutSearch", "GET" "/closeout/search?tld=com&priceMax=1000", None,
  |c| async move { c.market().closeouts(&CloseoutOptions { tld: Some("com"), price_max: Some(1000), ..Default::default() }).await });
operation!(closeout, "closeoutGet", "GET" "/closeout/get/example.com", None, |c| async move { c.market().closeout("example.com").await });
operation!(buy_closeout, "closeoutBuy", "POST" "/closeout/buy/example.com", Some(json!({"cost": 1500})),
  |c| async move { c.market().buy_closeout("example.com", &CloseoutBuyOptions { cost: 1500, ..Default::default() }).await });

operation!(balance, "getBalance", "GET" "/account/balance", None, |c| async move { c.account().balance().await });
operation!(api_settings, "getApiSettings", "GET" "/account/apiSettings", None, |c| async move { c.account().api_settings().await });
operation!(auto_topup, "getAutoTopup", "GET" "/account/autoTopup", None, |c| async move { c.account().auto_topup().await });
operation!(set_auto_topup, "setAutoTopup", "POST" "/account/autoTopup", Some(json!({"enabled": true, "threshold": 500})),
  |c| async move { c.account().set_auto_topup(&AutoTopupOptions { enabled: true, threshold: Some(500), ..Default::default() }).await });
operation!(topup, "topupAccountCredit", "POST" "/account/topup", Some(json!({"amount": 1000})),
  |c| async move { c.account().topup(&TopupOptions { amount: Some(1000) }).await });
operation!(topup_crypto, "topupCrypto", "POST" "/account/topupCrypto", Some(json!({"amount": 1000})), |c| async move { c.account().topup_crypto(&TopupOptions { amount: Some(1000) }).await });
operation!(topup_crypto_status, "topupCryptoStatus", "GET" "/account/topupCryptoStatus/co_1", None, |c| async move { c.account().topup_crypto_status("co_1").await });
operation!(topup_mpp, "topupMpp", "POST" "/account/topupMpp", Some(json!({"amount": 1000})), |c| async move { c.account().topup_mpp(&TopupOptions { amount: Some(1000) }).await });
operation!(invoices, "listInvoices", "GET" "/account/invoices?year=2026", None, |c| async move { c.account().invoices(&ListInvoicesOptions { year: Some(2026), ..Default::default() }).await });
operation!(invoice, "getInvoice", "GET" "/account/invoice/9", None, |c| async move { c.account().invoice(9).await });
operation!(invoice_pdf, "getInvoicePdf", "GET" "/account/invoicePdf/9", None, |c| async move { c.account().invoice_pdf(9).await });
operation!(invite, "createAccountInvite", "POST" "/account/invite", Some(json!({"email": "a@example.net"})),
  |c| async move { c.account().invite(&InviteOptions { email: Some("a@example.net"), return_url: None }).await });
operation!(invite_status, "getAccountInviteStatus", "GET" "/account/inviteStatus?token=t1", None, |c| async move { c.account().invite_status("t1").await });
operation!(send_phone_code, "accountVerifyPhoneSend", "POST" "/account/verifyPhone/send", Some(json!({"channel": "sms"})), |c| async move { c.account().send_phone_code(Some("sms")).await });
operation!(confirm_phone, "accountVerifyPhoneConfirm", "POST" "/account/verifyPhone/confirm", Some(json!({"code": "123"})), |c| async move { c.account().confirm_phone("123").await });
operation!(send_email_code, "accountVerifyEmailSend", "POST" "/account/verifyEmail/send", Some(json!({})), |c| async move { c.account().send_email_code().await });
operation!(confirm_email, "accountVerifyEmailConfirm", "POST" "/account/verifyEmail/confirm", Some(json!({"code": "123"})), |c| async move { c.account().confirm_email("123").await });

operation!(webhook_event_types, "webhookEventTypes", "GET" "/webhook/eventTypes", None, |c| async move { c.webhooks().event_types().await });
operation!(webhook_list, "webhookList", "GET" "/webhook/list", None, |c| async move { c.webhooks().list().await });
operation!(webhook_get, "webhookGet", "GET" "/webhook/get/3", None, |c| async move { c.webhooks().get(3).await });
operation!(webhook_create, "webhookCreate", "POST" "/webhook/create", Some(json!({"url": "https://example.net", "events": ["domain.renewed"]})),
  |c| async move { c.webhooks().create("https://example.net", Some(&["domain.renewed"])).await });
operation!(webhook_update, "webhookUpdate", "POST" "/webhook/update", Some(json!({"id": 3, "status": "DISABLED"})),
  |c| async move { c.webhooks().update(&WebhookUpdateOptions { id: 3, status: Some("DISABLED"), ..Default::default() }).await });
operation!(webhook_rotate, "webhookRotateSecret", "POST" "/webhook/rotateSecret", Some(json!({"id": 3})), |c| async move { c.webhooks().rotate_secret(3).await });
operation!(webhook_test, "webhookTest", "POST" "/webhook/test", Some(json!({"id": 3})), |c| async move { c.webhooks().test(3).await });
operation!(webhook_delete, "webhookDelete", "POST" "/webhook/delete", Some(json!({"id": 3})), |c| async move { c.webhooks().delete(3).await });
operation!(webhook_deliveries, "webhookDeliveries", "GET" "/webhook/deliveries?endpointId=3&status=FAILED", None,
  |c| async move { c.webhooks().deliveries(&DeliveryOptions { endpoint_id: Some(3), status: Some("FAILED"), ..Default::default() }).await });
operation!(webhook_delivery, "webhookDelivery", "GET" "/webhook/delivery/8", None, |c| async move { c.webhooks().delivery(8).await });
operation!(webhook_resend, "webhookResend", "POST" "/webhook/resend", Some(json!({"id": 8})), |c| async move { c.webhooks().resend(8).await });

operation!(sandbox_topup, "sandboxTopup", "POST" "/sandbox/topup", Some(json!({"amount": 5000})), |c| async move { c.sandbox().topup(Some(5000)).await });
operation!(sandbox_reset, "sandboxReset", "POST" "/sandbox/reset", Some(json!({})), |c| async move { c.sandbox().reset().await });
operation!(sandbox_webhook, "sandboxTriggerWebhook", "POST" "/sandbox/triggerWebhook", Some(json!({"eventType": "domain.renewed"})),
  |c| async move { c.sandbox().trigger_webhook("domain.renewed", None).await });

operation!(revoke_key, "apikeyRevoke", "POST" "/apikey/revoke", Some(json!({"confirm": "revoke"})), |c| async move { c.api_keys().revoke().await });
operation!(share_key, "apikeyShare", "POST" "/apikey/share", Some(json!({"domain": "a.com", "sharedWith": "a@example.net"})),
  |c| async move { c.api_keys().share(&ApiKeyShareOptions { domain: "a.com", shared_with: "a@example.net", ..Default::default() }).await });
operation!(key_shares, "apikeySharesGet", "GET" "/apikey/shares", None, |c| async move { c.api_keys().shares().await });
operation!(revoke_share, "apikeyRevokeShare", "POST" "/apikey/revokeShare", Some(json!({"id": 2})), |c| async move { c.api_keys().revoke_share(2).await });

#[tokio::test]
async fn unauthenticated_calls_send_no_keys() {
  let server = FakeServer::start(&[
    (200, &examples("apikeyRequest")[0]),
    (200, &examples("apikeyRetrieve")[0]),
    (200, &examples("apikeyClaim")[0]),
    (200, &examples("getPricing")[0]),
    (200, &examples("ipPost")[0]),
  ]);
  let c = client(&server);
  c.api_keys().request(&ApiKeyRequestOptions { name: Some("app"), ..Default::default() }).await.unwrap();
  c.api_keys().retrieve("t1", None).await.unwrap();
  c.api_keys().claim("s1").await.unwrap();
  c.get_pricing_for(&["com"]).await.unwrap();
  c.ip().await.unwrap();
  let requests = server.requests();
  let paths: Vec<_> = requests.iter().map(|r| r.path.as_str()).collect();
  assert_eq!(paths, ["/apikey/request", "/apikey/retrieve", "/apikey/claim", "/pricing/get", "/ip"]);
  for request in &requests {
    let sent = format!("{request:?}");
    assert!(!sent.contains("pk1_fake") && !sent.contains("sk1_fake"), "{sent}");
  }
}

#[tokio::test]
async fn empty_php_maps_are_read() {
  let body = r#"{"status":"SUCCESS","pricing":{"com":{"registration":"9","renewal":"9","transfer":"9","coupons":[]}}}"#;
  let server = FakeServer::start(&[(200, body), (200, r#"{"status":"SUCCESS","records":[]}"#)]);
  let c = client(&server);
  assert!(c.get_pricing().await.unwrap().pricing["com"].coupons.is_empty());
  assert!(c.dns("a.com").get_dnssec_records().await.unwrap().is_empty());
}

use registrar::porkbun::{
  agents::types::{AgentRegistration, AgentRevocation, AgentSearchOptions},
  cloudflare::types::{CloudflareRecordOptions, ZoneSettingsOptions},
  hosting::types::{
    BackupListOptions, BackupPair, DeployFile, HostingCreateOptions, ManifestArtifact, ManifestOptions, ManifestPublishOptions, StagingGateOptions,
    StagingGuardOptions, WpCredentialOptions, WpMediaOptions, WpRequestOptions, WpRevokeOptions,
  },
  link_in_bio::types::{AppearanceOptions, LinkOptions, LinkProtectionOptions, PageSettingsOptions, ProfileOptions},
};

macro_rules! hosting {
  ($name:ident, $operation:literal, $path:literal, $body:expr, |$h:ident| $call:expr) => {
    operation!($name, $operation, "POST" $path, Some($body), |c| async move { let $h = c.hosting("example.com"); $call.await });
  };
}

operation!(hosting_plans, "hostingPlans", "GET" "/hosting/plans", None, |c| async move { c.hosting_plans().await });
operation!(hosting_get, "hostingGet", "GET" "/hosting/get/example.com", None, |c| async move { c.hosting("example.com").get().await });
operation!(hosting_backups, "hostingBackupsGet", "GET" "/hosting/backups/example.com?staging=true&type=files", None,
  |c| async move { c.hosting("example.com").backups(&BackupListOptions { staging: Some(true), r#type: Some("files"), ..Default::default() }).await });
operation!(hosting_staging, "hostingGetStagingGet", "GET" "/hosting/getStaging/example.com", None, |c| async move { c.hosting("example.com").staging().await });
operation!(wp_credentials, "hostingGetWpCredentials", "GET" "/hosting/getWpCredentials/example.com?wpUser=ada", None, |c| async move { c.hosting("example.com").wp_credentials(Some("ada")).await });
hosting!(hosting_create, "hostingCreate", "/hosting/create/example.com", json!({"sku": "S", "acknowledgedCost": 500, "agreeToTerms": "yes", "payWith": "card"}),
  |h| h.create(&HostingCreateOptions { sku: "S", acknowledged_cost: 500, payment: Payment { pay_with: Some("card"), ..Default::default() }, ..Default::default() }));
hosting!(hosting_cancel, "hostingDelete", "/hosting/delete/example.com", json!({"confirm": "example.com"}), |h| h.cancel());
hosting!(hosting_auto_renew, "hostingUpdateAutoRenew", "/hosting/updateAutoRenew/example.com", json!({"autoRenew": false}), |h| h.set_auto_renew(false));
hosting!(hosting_deploy, "hostingDeploy", "/hosting/deploy/example.com", json!({"files": [{"path": "a.txt", "text": "hi"}, {"path": "b.png", "content": "AA=="}]}),
  |h| h.deploy(&[DeployFile::text("a.txt", "hi"), DeployFile::base64("b.png", "AA==")]));
hosting!(hosting_files, "hostingFiles", "/hosting/files/example.com", json!({"path": "img"}), |h| h.files(Some("img")));
hosting!(hosting_read, "hostingGetFile", "/hosting/getFile/example.com", json!({"paths": ["a.txt"]}), |h| h.read_files(&["a.txt"]));
hosting!(hosting_delete_file, "hostingDeleteFile", "/hosting/deleteFile/example.com", json!({"path": "img", "recursive": true}), |h| h.delete_file("img", true));
hosting!(hosting_make_dir, "hostingMakeDir", "/hosting/makeDir/example.com", json!({"path": "img"}), |h| h.make_dir("img"));
hosting!(wp_request, "hostingWpRequest", "/hosting/wpRequest/example.com", json!({"method": "POST", "path": "/wp/v2/pages/1", "body": {"title": "T"}}),
  |h| h.wp_request(&WpRequestOptions { method: Some("POST"), path: "/wp/v2/pages/1", body: Some(json!({"title": "T"})), ..Default::default() }));
hosting!(wp_media, "hostingWpUploadMedia", "/hosting/wpUploadMedia/example.com", json!({"url": "https://example.net/a.png", "altText": "A"}),
  |h| h.wp_upload_media(&WpMediaOptions { url: Some("https://example.net/a.png"), alt_text: Some("A"), ..Default::default() }));
hosting!(wp_create_credentials, "hostingCreateWpCredentials", "/hosting/createWpCredentials/example.com", json!({"role": "editor"}),
  |h| h.create_wp_credentials(&WpCredentialOptions { role: Some("editor"), ..Default::default() }));
hosting!(wp_revoke_credentials, "hostingDeleteWpCredentials", "/hosting/deleteWpCredentials/example.com", json!({"uuid": "u"}),
  |h| h.delete_wp_credentials(&WpRevokeOptions { uuid: Some("u"), ..Default::default() }));
hosting!(php_version, "hostingSetPhpVersion", "/hosting/setPhpVersion/example.com", json!({"version": "8.4"}), |h| h.set_php_version("8.4"));
hosting!(wp_version, "hostingSetWordPressVersion", "/hosting/setWordPressVersion/example.com", json!({"version": "latest"}), |h| h.set_wordpress_version("latest"));
hosting!(reissue_ssl, "hostingReissueSsl", "/hosting/reissueSsl/example.com", json!({}), |h| h.reissue_ssl());
hosting!(search_visibility, "hostingSetSearchVisibility", "/hosting/setSearchVisibility/example.com", json!({"visible": false}), |h| h.set_search_visibility(false));
hosting!(create_backup, "hostingCreateBackup", "/hosting/createBackup/example.com", json!({"staging": false}), |h| h.create_backup(false));
hosting!(delete_backup, "hostingDeleteBackup", "/hosting/deleteBackup/example.com", json!({"staging": true, "id": "b1"}), |h| h.delete_backup("b1", true));
hosting!(restore_backup, "hostingRestoreBackup", "/hosting/restoreBackup/example.com", json!({"staging": false, "fsId": "f", "dbId": "d"}),
  |h| h.restore_backup(&BackupPair { fs_id: "f", db_id: "d" }, false));
hosting!(create_staging, "hostingCreateStaging", "/hosting/createStaging/example.com", json!({}), |h| h.create_staging(None));
hosting!(reset_staging, "hostingResetStaging", "/hosting/resetStaging/example.com", json!({"fsId": "f", "dbId": "d"}), |h| h.reset_staging(Some(&BackupPair { fs_id: "f", db_id: "d" })));
hosting!(publish_staging, "hostingPublishStaging", "/hosting/publishStaging/example.com", json!({}), |h| h.publish_staging());
hosting!(delete_staging, "hostingDeleteStaging", "/hosting/deleteStaging/example.com", json!({}), |h| h.delete_staging());
hosting!(staging_gate, "hostingSetStagingGate", "/hosting/setStagingGate/example.com", json!({"enabled": true, "password": "pw"}),
  |h| h.set_staging_gate(&StagingGateOptions { enabled: Some(true), password: Some("pw") }));
hosting!(staging_guard, "hostingSetStagingGuard", "/hosting/setStagingGuard/example.com", json!({"blockEmail": true}),
  |h| h.set_staging_guard(&StagingGuardOptions { block_email: Some(true), ..Default::default() }));
hosting!(staging_environment, "hostingSetStagingEnvironment", "/hosting/setStagingEnvironment/example.com", json!({"type": "production"}), |h| h.set_staging_environment("production"));
hosting!(build_manifest, "hostingManifest", "/hosting/manifest/example.com", json!({"artifacts": [{"path": "a.json"}], "markArtifacts": true}),
  |h| h.build_manifest(&ManifestOptions { artifacts: vec![ManifestArtifact { path: "a.json", ..Default::default() }], mark_artifacts: Some(true), ..Default::default() }));
hosting!(publish_manifest, "hostingPublishManifest", "/hosting/publishManifest/example.com", json!({"signature": "s", "manifestId": "m"}),
  |h| h.publish_manifest(&ManifestPublishOptions { signature: "s", manifest_id: Some("m"), ..Default::default() }));

operation!(cf_connection, "cloudflareGetConnection", "GET" "/cloudflare/getConnection", None, |c| async move { c.cloudflare().connection().await });
operation!(cf_inventory, "cloudflareInventory", "GET" "/cloudflare/inventory", None, |c| async move { c.cloudflare().inventory().await });
operation!(cf_queue, "cloudflareGetQueue", "GET" "/cloudflare/getQueue", None, |c| async move { c.cloudflare().queue().await });
operation!(cf_connect, "cloudflareConnect", "POST" "/cloudflare/connect", Some(json!({"domains": ["a.com"]})), |c| async move { c.cloudflare().connect(&["a.com"]).await });
operation!(cf_disconnect, "cloudflareDisconnect", "POST" "/cloudflare/disconnect", Some(json!({})), |c| async move { c.cloudflare().disconnect().await });
operation!(cf_status, "cloudflareGet", "GET" "/cloudflare/get/a.com", None, |c| async move { c.cloudflare().status("a.com").await });
operation!(cf_preview, "cloudflarePreview", "GET" "/cloudflare/preview/a.com", None, |c| async move { c.cloudflare().preview("a.com").await });
operation!(cf_retry, "cloudflareRetry", "POST" "/cloudflare/retry/a.com", Some(json!({})), |c| async move { c.cloudflare().retry("a.com").await });
operation!(cf_rollback, "cloudflareRollback", "POST" "/cloudflare/rollback/a.com", Some(json!({})), |c| async move { c.cloudflare().rollback("a.com").await });
operation!(cf_proxy, "cloudflareSetProxy", "POST" "/cloudflare/setProxy/a.com", Some(json!({"enabled": true, "records": ["@"]})), |c| async move { c.cloudflare().set_proxy("a.com", true, Some(&["@"])).await });
operation!(cf_zone, "cloudflareGetZone", "GET" "/cloudflare/getZone/a.com", None, |c| async move { c.cloudflare().zone("a.com").await });
operation!(cf_zone_settings, "cloudflareGetZoneSettings", "GET" "/cloudflare/getZoneSettings/a.com", None, |c| async move { c.cloudflare().zone_settings("a.com").await });
operation!(cf_set_zone_settings, "cloudflareSetZoneSettings", "POST" "/cloudflare/setZoneSettings/a.com", Some(json!({"ssl": "full", "always_use_https": "on"})),
  |c| async move { c.cloudflare().set_zone_settings("a.com", &ZoneSettingsOptions { ssl: Some("full"), always_use_https: Some("on"), ..Default::default() }).await });
operation!(cf_records, "cloudflareGetRecords", "GET" "/cloudflare/getRecords/a.com", None, |c| async move { c.cloudflare().records("a.com").await });
operation!(cf_create_record, "cloudflareCreateRecord", "POST" "/cloudflare/createRecord/a.com", Some(json!({"type": "A", "name": "@", "content": "192.0.2.1"})),
  |c| async move { c.cloudflare().create_record("a.com", &CloudflareRecordOptions { r#type: Some("A"), name: Some("@"), content: Some("192.0.2.1"), ..Default::default() }).await });
operation!(cf_edit_record, "cloudflareEditRecord", "POST" "/cloudflare/editRecord/a.com/r1", Some(json!({"proxied": true})),
  |c| async move { c.cloudflare().edit_record("a.com", "r1", &CloudflareRecordOptions { proxied: Some(true), ..Default::default() }).await });
operation!(cf_delete_record, "cloudflareDeleteRecord", "POST" "/cloudflare/deleteRecord/a.com/r1", Some(json!({})), |c| async move { c.cloudflare().delete_record("a.com", "r1").await });

operation!(bio_get, "linkInBioGet", "GET" "/linkinbio/get/a.com", None, |c| async move { c.link_in_bio("a.com").get().await });
operation!(bio_create, "linkInBioCreate", "POST" "/linkinbio/create/a.com", Some(json!({"agreeToNameserverChange": true})), |c| async move { c.link_in_bio("a.com").create(true).await });
operation!(bio_profile, "linkInBioUpdateProfile", "POST" "/linkinbio/updateProfile/a.com", Some(json!({"title": "T", "avatar": null})),
  |c| async move { c.link_in_bio("a.com").update_profile(&ProfileOptions { title: Some("T"), avatar: Some(None), ..Default::default() }).await });
operation!(bio_add_link, "linkInBioAddLink", "POST" "/linkinbio/addLink/a.com", Some(json!({"title": "T", "url": "https://a.com", "protection": {"type": "code", "value": "1"}, "position": "top"})),
  |c| async move {
    let protection = LinkProtectionOptions { r#type: "code", value: Some("1"), explanation: None };
    c.link_in_bio("a.com").add_link(&LinkOptions { title: Some("T"), url: Some("https://a.com"), protection: Some(Some(protection)), ..Default::default() }, Some("top")).await
  });
operation!(bio_edit_link, "linkInBioEditLink", "POST" "/linkinbio/editLink/a.com", Some(json!({"id": 4, "animation": null, "enabled": false})),
  |c| async move { c.link_in_bio("a.com").edit_link(4, &LinkOptions { animation: Some(None), enabled: Some(false), ..Default::default() }).await });
operation!(bio_delete_link, "linkInBioDeleteLink", "POST" "/linkinbio/deleteLink/a.com", Some(json!({"id": 4})), |c| async move { c.link_in_bio("a.com").delete_link(4).await });
operation!(bio_reorder, "linkInBioReorderLinks", "POST" "/linkinbio/reorderLinks/a.com", Some(json!({"ids": [2, 1]})), |c| async move { c.link_in_bio("a.com").reorder_links(&[2, 1]).await });
operation!(bio_socials, "linkInBioUpdateSocials", "POST" "/linkinbio/updateSocials/a.com", Some(json!({"location": "top", "socials": {"email": null}})),
  |c| async move { c.link_in_bio("a.com").update_socials(Some("top"), &[("email", None)]).await });
operation!(bio_appearance, "linkInBioUpdateAppearance", "POST" "/linkinbio/updateAppearance/a.com", Some(json!({"preset": "ocean", "radius": null})),
  |c| async move { c.link_in_bio("a.com").update_appearance(&AppearanceOptions { preset: Some(Some("ocean")), radius: Some(None), ..Default::default() }).await });
operation!(bio_settings, "linkInBioUpdateSettings", "POST" "/linkinbio/updateSettings/a.com", Some(json!({"sensitiveContent": null, "analytics": {"utmSource": "x"}})),
  |c| async move { c.link_in_bio("a.com").update_settings(&PageSettingsOptions { sensitive_content: Some(None), analytics: Some([("utmSource", "x")].into()) }).await });

operation!(agent_register, "ansRegister", "POST" "/ans/register", Some(json!({"endpointUrl": "https://a.com/mcp", "identityCsrPEM": "csr", "capabilities": ["search"]})),
  |c| async move { c.agents().register(&AgentRegistration { endpoint_url: "https://a.com/mcp", identity_csr_pem: "csr", capabilities: Some(vec!["search".into()]), ..Default::default() }).await });
operation!(agent_advance, "ansAdvance", "POST" "/ans/advance/g1", Some(json!({})), |c| async move { c.agents().advance("g1").await });
operation!(agent_list, "ansListAllGet", "GET" "/ans/listAll", None, |c| async move { c.agents().list().await });
operation!(agent_get, "ansGetGet", "GET" "/ans/get/g1", None, |c| async move { c.agents().get("g1").await });
operation!(agent_check, "ansCheckGet", "GET" "/ans/check/g1", None, |c| async move { c.agents().check("g1").await });
operation!(agent_revoke, "ansRevoke", "POST" "/ans/revoke/g1", Some(json!({"confirm": "revoke", "reason": "SUPERSEDED"})),
  |c| async move { c.agents().revoke("g1", &AgentRevocation { reason: Some("SUPERSEDED"), comments: None }).await });
operation!(agent_dnssec, "ansEnableDnssec", "POST" "/ans/enableDnssec/g1", Some(json!({})), |c| async move { c.agents().enable_dnssec("g1").await });
operation!(agent_search, "ansSearch", "POST" "/ans/search", Some(json!({"query": "fox", "pageSize": 5})),
  |c| async move { c.agents().search(&AgentSearchOptions { query: "fox", page_size: Some(5), ..Default::default() }).await });
operation!(agent_rotate, "ansRotateIdentity", "POST" "/ans/rotateIdentity/g1", Some(json!({"identityCsrPEM": "csr"})), |c| async move { c.agents().rotate_identity("g1", "csr").await });
operation!(agent_certificates, "ansCertificates", "GET" "/ans/certificates/g1", None, |c| async move { c.agents().certificates("g1").await });

#[tokio::test]
async fn public_checks_and_mocks_send_no_keys() {
  let server = FakeServer::start(&[
    (200, &examples("ansVerifyHost")[0]),
    (200, &examples("ansVerifyManifest")[0]),
    (200, &examples("ansVerifyArtifact")[0]),
    (200, &examples("mockDirectory")[0]),
    (200, r#"{"status":"SUCCESS"}"#),
  ]);
  let c = client(&server);
  c.agents().verify_host("a.com", Some("1.0.0")).await.unwrap();
  c.agents().verify_manifest("https://a.com/m.json", false, true).await.unwrap();
  c.agents().verify_artifact("https://a.com/a.txt", false).await.unwrap();
  c.mock().endpoints().await.unwrap();
  c.mock().response("/domain/listAll", false).await.unwrap();
  let requests = server.requests();
  let paths: Vec<_> = requests.iter().map(|r| r.path.as_str()).collect();
  assert_eq!(paths, [
    "/ans/verifyHost/a.com?version=1.0.0",
    "/ans/verifyManifest?url=https%3A%2F%2Fa.com%2Fm.json&fresh=1",
    "/ans/verifyArtifact?url=https%3A%2F%2Fa.com%2Fa.txt",
    "/mock",
    "/mock/domain/listAll",
  ]);
  for request in &requests {
    let sent = format!("{request:?}");
    assert!(!sent.contains("pk1_fake") && !sent.contains("sk1_fake"), "{sent}");
  }
}

const PREVIEW: &str = r#"{"status":"SUCCESS","dryRun":true,"wouldSucceed":true,"message":"ok","dnsChanges":{"n":1}}"#;

#[tokio::test]
async fn dry_run_sends_the_same_call_and_returns_the_preview() {
  let server = FakeServer::start(&[(200, PREVIEW), (200, PREVIEW), (200, PREVIEW), (200, PREVIEW), (200, PREVIEW)]);
  let c = client(&server);
  let record = DnsRecordCreateOptions { r#type: "A", content: "192.0.2.1", ..Default::default() };
  let preview = c.dry_run(|c| async move { c.dns("a.com").create_record(record).await }).await.unwrap();
  assert_eq!((preview.would_succeed, preview.message.as_deref()), (Some(true), Some("ok")));
  assert_eq!(preview.details["dnsChanges"], json!({"n": 1}));
  c.dry_run(|c| async move { c.domain("a.com").update_nameservers(&["ns1.example.net"]).await }).await.unwrap();
  c.dry_run(|c| async move { c.hosting("a.com").cancel().await }).await.unwrap();
  c.dry_run(|c| async move { c.webhooks().delete(3).await }).await.unwrap();
  c.dry_run(|c| async move { c.dns("a.com").delete_record_by_id(7).await }).await.unwrap();
  let requests = server.requests();
  assert_eq!(requests.len(), 5);
  for request in requests {
    assert_eq!(request.json()["dryRun"], json!(true), "{}", request.path);
  }
}

#[tokio::test]
async fn dry_run_never_sends_a_write_that_cannot_be_rehearsed() {
  let server = FakeServer::start(&[]);
  let c = client(&server);
  let result = c.dry_run(|c| async move { c.email("a.com").set_password("i@a.com", "pw").await }).await;
  assert!(matches!(result, Err(Error::NoDryRun(_))), "{result:?}");
  let result = c.dry_run(|c| async move { c.domain("a.com").delete_url_forward(1).await }).await;
  assert!(matches!(result, Err(Error::NoDryRun(_))), "{result:?}");
  let result = c.dry_run(|c| async move { c.api_keys().claim("t").await }).await;
  assert!(matches!(result, Err(Error::NoDryRun(_))), "{result:?}");
  let result = c.dry_run(|_| async move { Ok(()) }).await;
  assert!(matches!(result, Err(Error::NoDryRun(_))), "{result:?}");
  assert!(server.requests().is_empty());
}

#[tokio::test]
async fn dry_run_returns_the_api_error() {
  let server = FakeServer::start(&[(400, r#"{"status":"ERROR","message":"no such record"}"#)]);
  let result = client(&server).dry_run(|c| async move { c.dns("a.com").delete_record_by_id(7).await }).await;
  assert!(matches!(&result, Err(Error::Api(e)) if e.message == "no such record"), "{result:?}");
}

#[tokio::test]
async fn idempotency_key_is_sent_on_writes_only() {
  let order = order("domainRenew", false);
  let empty = r#"{"status":"SUCCESS","domains":[]}"#;
  let server = FakeServer::start(&[(200, &order), (200, empty), (200, &order), (200, r#"{"status":"SUCCESS"}"#)]);
  let plain = client(&server);
  let keyed = plain.with_idempotency_key("k1");
  let renew = RenewOptions { cost: 1, ..Default::default() };
  keyed.domain("a.com").renew(&renew).await.unwrap();
  keyed.domains().list(&ListDomainsOptions::default()).await.unwrap();
  plain.domain("a.com").renew(&renew).await.unwrap();
  keyed.domain("a.com").update_nameservers(&["ns1.example.net"]).await.unwrap();
  let keys: Vec<_> = server.requests().iter().map(|r| r.header("idempotency-key").map(str::to_string)).collect();
  assert_eq!(keys, [Some("k1".to_string()), None, None, Some("k1".to_string())]);
}

fn forward() -> registrar::porkbun::domain::types::UrlForwardRecord {
  serde_json::from_value(json!({"id": "", "subdomain": "www", "location": "https://a.com", "type": "permanent", "redirectType": "307", "includePath": "no", "wildcard": "no"})).unwrap()
}

fn ds_record() -> registrar::porkbun::dns::types::DnssecRecord {
  serde_json::from_value(json!({"keyTag": "1", "alg": "13", "digestType": "2", "digest": "ab", "pubKey": "key"})).unwrap()
}

operation!(add_url_forward, "domainAddUrlForward", "POST" "/domain/addUrlForward/example.com",
  Some(json!({"subdomain": "www", "location": "https://a.com", "type": "permanent", "redirectType": "307", "includePath": "no", "wildcard": "no"})),
  |c| async move { c.domain("example.com").add_url_forward(&forward()).await });
operation!(delete_url_forward, "domainDeleteUrlForward", "POST" "/domain/deleteUrlForward/example.com/7", Some(json!({})), |c| async move { c.domain("example.com").delete_url_forward(7).await });
operation!(create_glue, "domainCreateGlue", "POST" "/domain/createGlue/example.com/ns1", Some(json!({"ips": ["192.0.2.1"]})),
  |c| async move { c.domain("example.com").create_glue_record("ns1", &["192.0.2.1".parse().unwrap()]).await });
operation!(update_glue, "domainUpdateGlue", "POST" "/domain/updateGlue/example.com/ns1", Some(json!({"ips": ["2001:db8::1"]})),
  |c| async move { c.domain("example.com").update_glue_record("ns1", &["2001:db8::1".parse().unwrap()]).await });
operation!(delete_glue, "domainDeleteGlue", "POST" "/domain/deleteGlue/example.com/ns1", Some(json!({})), |c| async move { c.domain("example.com").delete_glue_record("ns1").await });
operation!(delete_record, "dnsDelete", "POST" "/dns/delete/example.com/7", Some(json!({})), |c| async move { c.dns("example.com").delete_record_by_id(7).await });
operation!(retrieve_record, "dnsRetrieveById", "POST" "/dns/retrieve/example.com/7", Some(json!({})), |c| async move { c.dns("example.com").retrieve_record_by_id(7).await });
operation!(retrieve_by_name_type, "dnsRetrieveByNameType", "POST" "/dns/retrieveByNameType/example.com/A/www", Some(json!({})), |c| async move { c.dns("example.com").retrieve_records_by_name_type("A", "www").await });
operation!(create_dnssec, "dnsCreateDnssecRecord", "POST" "/dns/createDnssecRecord/example.com",
  Some(json!({"keyTag": "1", "alg": "13", "digestType": "2", "digest": "ab", "keyDataPubKey": "key"})),
  |c| async move { c.dns("example.com").create_dnssec_record(&ds_record()).await });
operation!(delete_dnssec, "dnsDeleteDnssecRecord", "POST" "/dns/deleteDnssecRecord/example.com/1", Some(json!({})), |c| async move { c.dns("example.com").delete_dnssec_record("1").await });

#[tokio::test]
async fn names_are_escaped_in_the_path() {
  for (name, sent) in [("#x", "%23x"), ("?x", "%3Fx"), ("a/b", "a%2Fb"), ("a b", "a%20b"), ("..", "%2E%2E"), ("*", "*"), ("_dmarc.www", "_dmarc.www")] {
    let server = FakeServer::start(&[(200, r#"{"status":"SUCCESS"}"#)]);
    client(&server).dns("a.com").delete_records_by_name_type("TXT", name).await.unwrap();
    assert_eq!(server.requests()[0].path, format!("/dns/deleteByNameType/a.com/TXT/{sent}"));
  }
  let server = FakeServer::start(&[(200, r#"{"status":"SUCCESS"}"#)]);
  client(&server).domain("a.com/ns1?").delete_glue_record("ns2").await.unwrap();
  assert_eq!(server.requests()[0].path, "/domain/deleteGlue/a.com%2Fns1%3F/ns2");
}

#[tokio::test]
async fn redirects_are_not_followed() {
  for status in [301, 302, 307, 308] {
    let other = FakeServer::start(&[(200, r#"{"status":"SUCCESS","yourIp":"192.0.2.1"}"#), (200, r#"{"status":"SUCCESS","eventTypes":[]}"#)]);
    let location = format!("Location: {}/x\r\n", other.url);
    let server = FakeServer::start_with_headers(&[(status, &location, ""), (status, &location, "")]);
    let client = client(&server);
    assert!(client.ping().await.is_err());
    assert!(client.webhooks().event_types().await.is_err());
    assert_eq!(other.requests().len(), 0, "{status}");
  }
}

#[tokio::test]
async fn a_server_that_never_answers_times_out() {
  let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
  let client = Porkbun::with_base_url(format!("http://{}", silent.local_addr().unwrap()), "k".to_string(), "s".to_string());
  assert!(format!("{client:?}").contains("timeout: 120s"));
  let client = client.with_timeout(std::time::Duration::from_millis(200));
  let result = tokio::time::timeout(std::time::Duration::from_secs(5), client.ping()).await;
  assert!(matches!(result, Ok(Err(Error::Http(fibre_http::Error::Timeout)))), "{result:?}");
}

#[tokio::test]
async fn api_errors_carry_status_code_and_retry_delay() {
  let body = r#"{"status":"ERROR","code":"RATE_LIMIT_EXCEEDED","message":"slow down"}"#;
  let server = FakeServer::start_with_headers(&[(429, "Retry-After: 7\r\n", body), (200, "", body)]);
  for (status, wait) in [(429, Some(7)), (200, None)] {
    match client(&server).ping().await {
      Err(Error::Api(error)) => {
        assert_eq!((error.status, error.code.as_deref(), error.message.as_str()), (status, Some("RATE_LIMIT_EXCEEDED"), "slow down"));
        assert_eq!(error.retry_after.map(|wait| wait.as_secs()), wait);
      }
      other => panic!("expected an API error, got {other:?}"),
    }
  }
}

#[tokio::test]
async fn retry_delay_is_only_read_from_a_429() {
  let body = r#"{"status":"ERROR","code":"INVALID_DOMAIN","message":"no"}"#;
  let server = FakeServer::start_with_headers(&[(400, "X-RateLimit-Reset: 1\r\nRetry-After: 9\r\n", body)]);
  match client(&server).ping().await {
    Err(Error::Api(error)) => assert_eq!(error.retry_after, None),
    other => panic!("expected an API error, got {other:?}"),
  }
}

#[tokio::test]
async fn contacts_that_are_not_set_are_read() {
  for body in [
    r#"{"status":"SUCCESS","contacts":[]}"#,
    r#"{"status":"SUCCESS","contacts":null}"#,
    r#"{"status":"SUCCESS","contacts":{"registrant":[],"admin":null}}"#,
  ] {
    let server = FakeServer::start(&[(200, body)]);
    let contacts = client(&server).domain("a.com").contacts().await.unwrap_or_else(|e| panic!("{body}: {e}"));
    assert_eq!(contacts, Default::default());
  }
}
