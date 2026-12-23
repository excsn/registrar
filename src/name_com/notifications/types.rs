//! Contains all serde structs for the Name.com Core API Notification endpoints and the webhook payloads.

use crate::name_com::domain::types::Domain;
use serde::{Deserialize, Serialize};

/// Represents a webhook subscription.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Subscription {
  pub id: i32,
  pub event_name: String,
  pub url: String,
  pub active: bool,
  pub create_date: String,
  pub update_date: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub(crate) struct ListSubscriptionsResponse {
  #[serde(default)]
  pub subscriptions: Vec<Subscription>,
}

#[derive(Deserialize, Debug, Clone)]
pub(crate) struct SubscriptionResponse {
  pub subscription: Subscription,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubscribePayload<'a> {
  pub event_name: &'a str,
  pub url: &'a str,
  pub active: bool,
}

/// The request body used for changing a subscription. At least one field must be set.
#[derive(Serialize, Debug, Clone, Default)]
pub struct SubscriptionUpdatePayload<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub url: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub active: Option<bool>,
}

/// The body name.com posts to a webhook URL.
///
/// This type does not check the `X-NAMECOM-SIGNATURE` header.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WebhookPayload {
  pub event_id: String,
  #[serde(flatten)]
  pub event: WebhookEvent,
}

/// The event a webhook reports, chosen by its `eventName`.
#[derive(Deserialize, Debug, Clone)]
#[serde(tag = "eventName")]
#[non_exhaustive]
pub enum WebhookEvent {
  #[serde(rename = "account.credit.balance_change", rename_all = "camelCase")]
  AccountCreditBalanceChange { account_id: Option<i64>, balance: Option<f64> },
  #[serde(rename = "account.domain.removal", rename_all = "camelCase")]
  AccountDomainRemoval {
    domain_name: String,
    /// "expiration", "agp_refund" or "administrative".
    reason: String,
    expire_date: String,
  },
  #[serde(rename = "domain.lock.status_change", rename_all = "camelCase")]
  DomainLockStatusChange {
    domain_name: String,
    /// "added" or "removed".
    action: String,
    lock_type: String,
    registry_statuses: Vec<String>,
  },
  #[serde(rename = "domain.transfer.status_change", rename_all = "camelCase")]
  DomainTransferStatusChange {
    domain_name: String,
    status: String,
    warning: Option<String>,
  },
  #[serde(rename = "domain.transfer_out.status_change", rename_all = "camelCase")]
  DomainTransferOutStatusChange {
    domain_name: String,
    /// "initiated", "completed" or "canceled".
    status: String,
    registry_client_id: Option<String>,
  },
  #[serde(rename = "contact.verification.status_change", rename_all = "camelCase")]
  ContactVerificationStatusChange {
    domains: Vec<String>,
    verification_id: i64,
    verification: ContactVerificationStatus,
  },
  #[serde(rename = "domain.transfer.internal_in", rename_all = "camelCase")]
  DomainTransferInternalIn {
    source_account_id: i32,
    destination_account_id: i32,
    status: String,
    occurred_at: String,
    domain: Box<Domain>,
  },
  #[serde(rename = "domain.transfer.internal_out", rename_all = "camelCase")]
  DomainTransferInternalOut {
    transfer_id: Option<i32>,
    source_account_id: i32,
    destination_account_id: i32,
    status: String,
    occurred_at: String,
    domain: Box<Domain>,
  },
  #[serde(rename = "domain.registry.rejection", rename_all = "camelCase")]
  DomainRegistryRejection {
    domain_name: String,
    order_id: i32,
    order_item_id: i32,
    occurred_at: String,
    reason: Option<String>,
  },
  #[serde(rename = "domain.registry.compliance_notice")]
  DomainRegistryComplianceNotice(Box<RegistryComplianceNotice>),
  #[serde(rename = "domain.expiration", rename_all = "camelCase")]
  DomainExpiration { domain_name: String, expiration_date: String },
  /// An event this crate does not know. Its name and fields are in the body you received.
  #[serde(other)]
  Unknown,
}

/// A contact's verification state.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ContactVerificationStatus {
  /// "verified" or "unverified".
  pub status: String,
  /// Set while unverified.
  pub verify_by: Option<String>,
}

/// A policy issue a registry reports for a domain.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RegistryComplianceNotice {
  pub domain_name: String,
  pub policy: String,
  pub policy_name: String,
  pub policy_url: String,
  pub registry_name: String,
  pub registry_email: Option<String>,
  pub original_message_id: Option<String>,
  pub issue_description: String,
  pub remediation_instructions: String,
  pub agreement_reminder: String,
  pub noncompliance_consequences: String,
  pub contact_instructions: String,
  pub compliance_deadline: String,
  pub remediation_period_days: i32,
}
