# Usage Guide: registrar

This guide shows how to manage domains, DNS and related services at Porkbun and Name.com.

## Table of Contents

* [Core Concepts](#core-concepts)
* [Quick Start](#quick-start)
  * [Porkbun](#porkbun)
  * [Name.com](#namecom)
* [Listing Domains and Checking Availability](#listing-domains-and-checking-availability)
* [Managing DNS Records](#managing-dns-records)
  * [Restoring DNS Records](#restoring-dns-records)
* [Changing Domain Settings](#changing-domain-settings)
* [Buying and Renewing Domains](#buying-and-renewing-domains)
  * [Meeting TLD Requirements](#meeting-tld-requirements)
* [Reviewing and Refunding Name.com Orders](#reviewing-and-refunding-namecom-orders)
* [Transferring Domains](#transferring-domains)
  * [Moving a Domain to Porkbun Without Losing DNS](#moving-a-domain-to-porkbun-without-losing-dns)
  * [Moving a Domain to Name.com](#moving-a-domain-to-namecom)
* [Forwarding URLs and Email](#forwarding-urls-and-email)
* [Receiving Webhooks](#receiving-webhooks)
* [Verifying Name.com Contacts](#verifying-namecom-contacts)
* [Publishing a Static Site](#publishing-a-static-site)
* [Rehearsing and Repeating Porkbun Writes](#rehearsing-and-repeating-porkbun-writes)
* [Testing Without a Live Account](#testing-without-a-live-account)
* [Error Handling](#error-handling)
  * [Setting a Timeout](#setting-a-timeout)

## Core Concepts

* **Provider**: a registrar the crate talks to. Each has its own module and Cargo feature: `porkbun` and `name-com`. Both features are on by default.
* **Main client**: `porkbun::Porkbun` or `name_com::NameDotCom`. It holds the credentials and the HTTP client.
* **Sub-client**: a short-lived client for one area, such as `client.dns("example.com")` or `client.orders()`. It borrows the main client.
* **Options and payloads**: the structs that hold a call's input. Fill the fields you need and take the rest from `Default`.
* **Pagination**: calls that return a `Vec` read every page. Calls that return a page say so in the reference.
* **Prices**: Porkbun orders use US cents. Name.com uses US dollars.
* **Auth code**: the code a registrar gives out so a domain can be transferred away. It is also called an EPP code.
* **Held transfer**: a Porkbun transfer that waits until you have set up DNS.
* **Dry run**: a Porkbun write that is checked and not carried out.
* **Idempotency key**: a value sent with a write so that repeating it does not do it twice.
* **Test environment**: Name.com's development host or a Porkbun sandbox key.

## Quick Start

### Porkbun

```rust,no_run
use registrar::porkbun::Porkbun;

#[tokio::main]
async fn main() -> registrar::Result<()> {
    let apikey = std::env::var("PORKBUN_API_KEY").expect("PORKBUN_API_KEY not set");
    let secret = std::env::var("PORKBUN_SECRET_KEY").expect("PORKBUN_SECRET_KEY not set");
    let client = Porkbun::new(apikey, secret);

    println!("Your IP: {}", client.ping().await?.your_ip);

    for record in client.dns("example.com").retrieve_all_records().await? {
        println!("[{}] {} -> {}", record.r#type, record.name, record.content);
    }
    Ok(())
}
```

### Name.com

This uses the development environment. `NameDotCom::new` uses the live one.

```rust,no_run
use registrar::name_com::NameDotCom;

#[tokio::main]
async fn main() -> registrar::Result<()> {
    let username = std::env::var("NAMECOM_DEV_USERNAME").expect("NAMECOM_DEV_USERNAME not set");
    let token = std::env::var("NAMECOM_DEV_TOKEN").expect("NAMECOM_DEV_TOKEN not set");
    let client = NameDotCom::new_dev(username, token);

    println!("Logged in as {}", client.hello().await?.username);

    for domain in client.domains().list().await? {
        println!("{} expires {}", domain.domain_name, domain.expire_date);
    }
    Ok(())
}
```

## Listing Domains and Checking Availability

```rust,no_run
use registrar::porkbun::{Porkbun, domains::types::ListDomainsOptions};

async fn porkbun(client: &Porkbun) -> registrar::Result<()> {
    let options = ListDomainsOptions { expiring_within_days: Some(30), ..Default::default() };
    for domain in client.domains().list(&options).await? {
        println!("{} expires {}", domain.domain, domain.expire_date);
    }

    let result = client.domains().check(&["example.com", "example.net"]).await?;
    for (name, domain) in result.domains {
        println!("{name}: {} at {}", domain.avail, domain.price);
    }
    Ok(())
}
```

`search` suggests names from a keyword. `check_availability` checks names you already have.

```rust,no_run
use registrar::name_com::{
    NameDotCom,
    domain::types::{ListDomainsOptions, SearchPayload},
};

async fn name_com(client: &NameDotCom) -> registrar::Result<()> {
    let domains = client.domains();
    let options = ListDomainsOptions { tld: Some("com"), ..Default::default() };
    println!("{} .com domains", domains.list_with(&options).await?.len());

    for result in domains.check_availability(&["example.com"]).await? {
        println!("{}: {}", result.domain_name, result.purchasable);
    }

    let search = SearchPayload { keyword: "fox", timeout: None, tld_filter: Some(vec!["com", "net"]), purchase_type: None };
    for result in domains.search(&search).await? {
        println!("{} for {}", result.domain_name, result.purchase_price);
    }
    Ok(())
}
```

## Managing DNS Records

```rust,no_run
use registrar::porkbun::{Porkbun, dns::types::{DnsRecordCreateOptions, DnsRecordEditOptions}};

async fn porkbun(client: &Porkbun) -> registrar::Result<()> {
    let dns = client.dns("example.com");
    let record = DnsRecordCreateOptions { name: Some("www"), r#type: "A", content: "192.0.2.1", ..Default::default() };
    let id = dns.create_record(record).await?.id;

    dns.edit_record_by_id(id, DnsRecordEditOptions { content: Some("192.0.2.2"), ..Default::default() }).await?;
    dns.delete_record_by_id(id).await?;
    Ok(())
}
```

A Name.com update replaces the whole record, so send every field.

```rust,no_run
use registrar::name_com::{NameDotCom, dns::types::DnsRecordPayload};

async fn name_com(client: &NameDotCom) -> registrar::Result<()> {
    let dns = client.dns("example.com");
    let payload = |answer| DnsRecordPayload { host: Some("www"), r#type: "A", answer, ttl: 300, priority: None };

    let record = dns.create_record(payload("192.0.2.1")).await?;
    dns.update_record(record.id, payload("192.0.2.2")).await?;
    dns.delete_record(record.id).await?;
    Ok(())
}
```

### Restoring DNS Records

Porkbun saves the state of a zone when it changes.

```rust,no_run
use registrar::porkbun::{Porkbun, dns::types::DnsRestoreOptions};

async fn restore_latest(client: &Porkbun) -> registrar::Result<()> {
    let dns = client.dns("example.com");
    if let Some(point) = dns.history().await?.first() {
        let diff = dns.diff(point.id).await?;
        println!("{} missing, {} extra", diff.missing.len(), diff.extra.len());
        dns.restore(&DnsRestoreOptions { snapshot_id: point.id, ..Default::default() }).await?;
    }
    Ok(())
}
```

## Changing Domain Settings

```rust,no_run
use registrar::porkbun::Porkbun;

async fn porkbun(client: &Porkbun) -> registrar::Result<()> {
    let domain = client.domain("example.com");
    domain.update_nameservers(&["ns1.example.net", "ns2.example.net"]).await?;
    domain.set_auto_renew(true).await?;
    Ok(())
}
```

`update` changes only the fields you set. `set_contacts` replaces each contact whole, so read them first.

```rust,no_run
use registrar::name_com::{NameDotCom, domain::types::UpdateDomainPayload};

async fn name_com(client: &NameDotCom) -> registrar::Result<()> {
    let domains = client.domains();
    let domain = domains.domain("example.com");
    domain.set_nameservers(&["ns1.example.net", "ns2.example.net"]).await?;
    domain
        .update(UpdateDomainPayload { autorenew_enabled: Some(true), locked: Some(true), privacy_enabled: None })
        .await?;

    let mut contacts = domain.get().await?.contacts;
    if let Some(registrant) = &mut contacts.registrant {
        registrant.phone = Some("+1.5555550100".to_string());
    }
    domain.set_contacts(&contacts).await?;
    Ok(())
}
```

## Buying and Renewing Domains

These calls spend money. `cost` is the price you expect in US cents and Porkbun rejects the order when it differs. The `preview_` calls run the same checks without placing the order.

```rust,no_run
use registrar::porkbun::{Porkbun, domain::types::RegisterOptions};

async fn porkbun(client: &Porkbun) -> registrar::Result<()> {
    let domain = client.domain("example.com");
    let options = RegisterOptions { cost: 1108, whois_privacy: Some(true), ..Default::default() };

    let preview = domain.preview_register(&options).await?;
    if preview.would_succeed {
        let order = domain.register(&options).await?;
        println!("Order {:?}, balance {:?}", order.order_id, order.balance);
    }
    Ok(())
}
```

Name.com takes the price only for a premium domain. The last argument of `create_with` is an idempotency key.

```rust,no_run
use registrar::name_com::{
    NameDotCom,
    domain::types::{CreateDomainRequest, DomainCreatePayload, PurchasePayload},
};

async fn name_com(client: &NameDotCom, key: &str) -> registrar::Result<()> {
    let domains = client.domains();
    let request = CreateDomainRequest {
        domain: DomainCreatePayload { domain_name: "example.com", privacy_enabled: Some(true), ..Default::default() },
        years: Some(2),
        ..Default::default()
    };
    println!("Paid {}", domains.create_with(&request, Some(key)).await?.total_paid);

    let domain = domains.domain("example.com");
    println!("Renewal costs {:?}", domain.pricing(Some(1)).await?.renewal_price);
    domain.renew(&PurchasePayload { years: Some(1), ..Default::default() }).await?;
    Ok(())
}
```

### Meeting TLD Requirements

Some TLDs ask for more than contacts, such as proof of residence.

```rust,no_run
use registrar::{name_com::NameDotCom, porkbun::Porkbun};

async fn requirements(porkbun: &Porkbun, name_com: &NameDotCom) -> registrar::Result<()> {
    println!("{:?}", porkbun.domains().registration_requirements("us").await?.registry_requirements);
    println!("{:?}", name_com.domain_info().requirements("us").await?);
    Ok(())
}
```

## Reviewing and Refunding Name.com Orders

A refund names the items of an order. Each item gets its own result.

```rust,no_run
use registrar::name_com::{NameDotCom, orders::types::ListOrdersOptions};

async fn refund_latest(client: &NameDotCom, key: &str) -> registrar::Result<()> {
    let orders = client.orders();
    let options = ListOrdersOptions { domain_name: Some("example.com"), ..Default::default() };
    let list = orders.list(&options).await?;

    if let Some(id) = list.first().and_then(|order| order.id) {
        let items: Vec<i32> = orders.get(id).await?.order_items.iter().map(|item| item.id).collect();
        for result in orders.refund(id, &items, Some(key)).await?.results {
            println!("{}: {} refunded", result.order_item_status, result.refund_amount);
        }
    }
    Ok(())
}
```

## Transferring Domains

A transfer starts with the auth code from the current registrar. These calls spend money.

### Moving a Domain to Porkbun Without Losing DNS

A held transfer waits until the DNS records are in place.

```rust,no_run
use registrar::porkbun::{Porkbun, domain::types::TransferOptions};

async fn to_porkbun(client: &Porkbun, auth_code: &str) -> registrar::Result<()> {
    let domain = client.domain("example.com");
    let dns = client.dns("example.com");

    let options = TransferOptions { auth_code, cost: 1108, hold_for_dns_setup: Some(true), ..Default::default() };
    domain.transfer(&options).await?;
    domain.prepare_transfer().await?;

    // A scan cannot find every record, so check the list before importing it.
    let records = dns.scan().await?;
    dns.import(Some(&records)).await?;

    domain.start_transfer(false).await?;
    println!("{}", domain.transfer_status().await?.status);
    Ok(())
}
```

### Moving a Domain to Name.com

`eligibility` says whether the domain is already at Name.com in another account. In that case use `create_internal`.

```rust,no_run
use registrar::name_com::{NameDotCom, transfers::types::{CreateTransferPayload, InternalTransferPayload}};

async fn to_name_com(client: &NameDotCom, auth_code: &str) -> registrar::Result<()> {
    let transfers = client.transfers();
    let domain_name = "example.com";

    if transfers.eligibility(domain_name).await?.supports_internal_transfer {
        transfers.create_internal(&InternalTransferPayload { domain_name, auth_code, ..Default::default() }).await?;
        return Ok(());
    }
    transfers.create(&CreateTransferPayload { domain_name, auth_code, ..Default::default() }).await?;
    println!("{}", transfers.get(domain_name).await?.status);
    Ok(())
}
```

`DomainClient::get_auth_code` gives the code for moving a domain away from Name.com.

## Forwarding URLs and Email

```rust,no_run
use registrar::porkbun::{Porkbun, email::types::EmailForwardOptions};

async fn porkbun(client: &Porkbun) -> registrar::Result<()> {
    let email = client.email("example.com");
    let options = EmailForwardOptions { address: "info", forward_to: "ada@example.net", ..Default::default() };
    email.add_forward(&options).await?;

    for forward in client.domain("example.com").get_url_forwarding().await? {
        println!("{} -> {}", forward.subdomain, forward.location);
    }
    Ok(())
}
```

```rust,no_run
use registrar::name_com::NameDotCom;

async fn name_com(client: &NameDotCom) -> registrar::Result<()> {
    let email = client.email_forwarding("example.com");
    email.create("info", "ada@example.net").await?;
    email.update("info", "grace@example.net").await?;

    for record in client.url_forwarding("example.com").list_by_domain().await? {
        println!("{} -> {}", record.host, record.forwards_to);
    }
    Ok(())
}
```

## Receiving Webhooks

The crate does not check signatures. Check them yourself before trusting a delivery. Porkbun's signing secret is on the endpoint it returns.

```rust,no_run
use registrar::porkbun::Porkbun;

async fn porkbun(client: &Porkbun) -> registrar::Result<()> {
    let webhooks = client.webhooks();
    println!("{:?}", webhooks.event_types().await?);
    let endpoint = webhooks.create("https://example.net/hook", Some(&["domain.renewed"])).await?;
    webhooks.test(endpoint.id).await?;
    Ok(())
}
```

`WebhookPayload` reads the body of a Name.com delivery. An event the crate does not know is read as `WebhookEvent::Unknown`.

```rust,no_run
use registrar::name_com::{NameDotCom, notifications::types::WebhookPayload};

async fn name_com(client: &NameDotCom) -> registrar::Result<()> {
    client.notifications().subscribe("domain.transfer.status_change", "https://example.net/hook", true).await?;
    Ok(())
}

fn receive(body: &[u8]) -> Result<(), serde_json::Error> {
    let payload: WebhookPayload = serde_json::from_slice(body)?;
    println!("{}: {:?}", payload.event_id, payload.event);
    Ok(())
}
```

## Verifying Name.com Contacts

```rust,no_run
use registrar::name_com::NameDotCom;

async fn remind(client: &NameDotCom) -> registrar::Result<()> {
    let contacts = client.contact_verification();
    for contact in contacts.list_unverified().await? {
        println!("{contact:?}");
        contacts.resend_email(contact.verification_id, None).await?;
    }
    Ok(())
}
```

## Publishing a Static Site

The domain needs an active Porkbun static hosting plan. `Porkbun::hosting_plans` lists the plans and `Hosting::create` buys one.

```rust,no_run
use registrar::porkbun::{Porkbun, hosting::types::DeployFile};

async fn publish(client: &Porkbun, logo_base64: &str) -> registrar::Result<()> {
    let hosting = client.hosting("example.com");
    let files = [DeployFile::text("index.html", "<h1>Hello</h1>"), DeployFile::base64("logo.png", logo_base64)];
    for file in hosting.deploy(&files).await?.skipped {
        println!("skipped {:?}: {:?}", file.path, file.reason);
    }
    Ok(())
}
```

## Rehearsing and Repeating Porkbun Writes

`dry_run` asks Porkbun what a write would do. Make the call on the client it hands you. A write Porkbun cannot rehearse gives `Error::NoDryRun` and is not sent.

```rust,no_run
use registrar::porkbun::Porkbun;

async fn rehearse(client: &Porkbun) -> registrar::Result<()> {
    let preview = client
        .dry_run(|c| async move { c.dns("example.com").delete_record_by_id(42).await })
        .await?;
    println!("{:?}: {:?}", preview.would_succeed, preview.message);
    Ok(())
}
```

An idempotency key makes a write safe to repeat after a timeout. Porkbun returns the first response for 24 hours instead of buying twice. Use a new key for each write.

```rust,no_run
use registrar::porkbun::{Porkbun, domain::types::RenewOptions};

async fn renew(client: &Porkbun, key: &str) -> registrar::Result<()> {
    let client = client.with_idempotency_key(key);
    client.domain("example.com").renew(&RenewOptions { cost: 1108, ..Default::default() }).await?;
    Ok(())
}
```

## Testing Without a Live Account

Name.com has a development host with its own credentials. Porkbun has sandbox keys, which start with `pk1_sb_`. Both clients also accept the address of a server of your own.

```rust,no_run
use registrar::{name_com::NameDotCom, porkbun::Porkbun};

async fn test_clients(user: String, token: String, key: String, secret: String) -> registrar::Result<()> {
    let name_com = NameDotCom::new_dev(user, token);
    name_com.hello().await?;

    let porkbun = Porkbun::new(key, secret);
    porkbun.sandbox().topup(Some(5000)).await?;

    let local = Porkbun::with_base_url("http://127.0.0.1:8080".to_string(), "key".to_string(), "secret".to_string());
    local.ping().await?;
    Ok(())
}
```

## Error Handling

Every call returns `registrar::Result<T>`. `Error::Api` holds the HTTP status, the provider's message, Porkbun's error code and how long to wait when a rate limit was hit. `Error::NoDryRun` exists only with the `porkbun` feature.

```rust,no_run
use registrar::{Error, porkbun::Porkbun};

async fn check(client: &Porkbun) {
    match client.ping().await {
        Ok(response) => println!("{}", response.your_ip),
        Err(Error::Api(error)) if error.status == 429 => eprintln!("wait {:?}", error.retry_after),
        Err(Error::Api(error)) => eprintln!("refused: {error} ({:?})", error.code),
        Err(Error::Http(error)) => eprintln!("network: {error}"),
        Err(Error::Json(error)) => eprintln!("unexpected response: {error}"),
        Err(Error::NoDryRun(path)) => eprintln!("cannot rehearse {path}"),
    }
}
```

### Setting a Timeout

A call gives up after 2 minutes with `Error::Http`. `with_timeout` changes that on both clients. A write that times out may still have been carried out, so check before you repeat it or send an idempotency key.

```rust,no_run
use registrar::porkbun::Porkbun;
use std::time::Duration;

async fn quick_check(client: &Porkbun) -> registrar::Result<()> {
    client.with_timeout(Duration::from_secs(10)).ping().await?;
    Ok(())
}
```
