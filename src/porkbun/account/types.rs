//! Contains all serde structs for the Porkbun account endpoints. Amounts are in US cents.

use crate::{porkbun::types::push_query, redact::Redacted};
use crate::porkbun::lenient;
use serde::{Deserialize, Serialize};
use std::fmt;

/// The account credit balance.
#[derive(Deserialize, Debug, Clone)]
pub struct Balance {
  #[serde(deserialize_with = "lenient::number")]
  pub balance: i64,
  /// Such as "$12.34".
  pub display: Option<String>,
}

/// The top-up settings the API uses.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ApiSettings {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub monthly_spend_limit: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub low_balance_alert: Option<i64>,
  pub auto_topup: Option<bool>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub topup_threshold: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub topup_amount: Option<i64>,
}

/// The monthly spend limit in force.
#[derive(Deserialize, Debug, Clone)]
pub struct SpendLimit {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub limit: Option<i64>,
  /// "account", "default" or "none".
  pub source: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub spent: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub remaining: Option<i64>,
}

/// The top-up limit in force.
#[derive(Deserialize, Debug, Clone)]
pub struct TopupLimit {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub limit: Option<i64>,
  /// "account" or "default".
  pub source: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub added: Option<i64>,
}

/// The response containing the API settings.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ApiSettingsResponse {
  pub settings: ApiSettings,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub monthly_spend: Option<i64>,
  pub spend_limit: Option<SpendLimit>,
  pub topup_limit: Option<TopupLimit>,
}

/// A payment card.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Card {
  /// "primary" or "backup".
  pub role: Option<String>,
  /// "card" or "link".
  #[serde(rename = "type")]
  pub r#type: Option<String>,
  pub brand: Option<String>,
  pub last4: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub exp_month: Option<i32>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub exp_year: Option<i32>,
  pub nickname: Option<String>,
  /// "active", "expired" or "declined".
  pub status: Option<String>,
  pub last_decline_code: Option<String>,
  pub decline_code: Option<String>,
  pub retry_after: Option<String>,
  pub used_for_topups: Option<bool>,
}

/// The automatic top-up settings.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AutoTopup {
  pub enabled: bool,
  /// The balance below which a top-up happens.
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub threshold: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub amount: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub effective_amount: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub default_amount: Option<i64>,
  pub payment_method_on_file: Option<bool>,
  #[serde(default)]
  pub cards: Vec<Card>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub balance: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub charges_today: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub charges_this_month: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub max_charges_per_day: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub max_charges_per_month: Option<i64>,
  #[serde(default)]
  pub warnings: Vec<String>,
}

/// Options for changing automatic top-up.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct AutoTopupOptions {
  pub enabled: bool,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub threshold: Option<i64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub amount: Option<i64>,
}

/// Options for adding to the balance. Only the card top-up works without an amount.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct TopupOptions {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub amount: Option<i64>,
}

/// The response after a card top-up.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TopupResponse {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub charged: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub balance: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub order_id: Option<i64>,
  pub used_default_amount: Option<bool>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub charges_today: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub charges_this_month: Option<i64>,
  pub simulated: Option<bool>,
  pub message: Option<String>,
  pub card: Option<Card>,
  pub used_backup: Option<bool>,
  #[serde(default)]
  pub declined_first: Vec<Card>,
}

/// A started cryptocurrency payment.
#[derive(Deserialize, Debug, Clone)]
pub struct CryptoTopup {
  #[serde(rename = "checkoutId")]
  pub checkout_id: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub amount_cents: Option<i64>,
  #[serde(rename = "estimatedFee_cents")]
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub estimated_fee_cents: Option<i64>,
  #[serde(rename = "estimatedCredit_cents")]
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub estimated_credit_cents: Option<i64>,
  pub currency: Option<String>,
  pub network: Option<String>,
  #[serde(rename = "payUrl")]
  pub pay_url: Option<String>,
  #[serde(rename = "x402Url")]
  pub x402_url: Option<String>,
  #[serde(rename = "expiresAt")]
  pub expires_at: Option<String>,
  pub message: Option<String>,
}

/// The state of a cryptocurrency payment.
#[derive(Deserialize, Debug, Clone)]
pub struct CryptoTopupStatus {
  #[serde(rename = "checkoutId")]
  pub checkout_id: Option<String>,
  /// "ACTIVE", "PROCESSING", "COMPLETED", "EXPIRED", "FAILED" or "DEACTIVATED".
  pub state: String,
  pub credited: Option<bool>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub balance_cents: Option<i64>,
}

/// A started Machine Payments Protocol payment.
#[derive(Deserialize, Debug, Clone)]
pub struct MppTopup {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub amount_cents: Option<i64>,
  #[serde(rename = "payUrl")]
  pub pay_url: Option<String>,
  #[serde(rename = "expiresAt")]
  pub expires_at: Option<String>,
  pub protocol: Option<String>,
  #[serde(default)]
  pub methods: Vec<String>,
  pub message: Option<String>,
}

/// Filters for listing invoices.
#[derive(Debug, Clone, Default)]
pub struct ListInvoicesOptions {
  pub year: Option<i32>,
  pub start: Option<u64>,
  pub limit: Option<u64>,
}

impl ListInvoicesOptions {
  pub(crate) fn query(&self) -> Vec<(&'static str, String)> {
    let mut query = Vec::new();
    push_query(&mut query, "year", self.year);
    push_query(&mut query, "start", self.start);
    push_query(&mut query, "limit", self.limit);
    query
  }
}

/// An invoice in a list.
#[derive(Deserialize, Debug, Clone)]
pub struct InvoiceSummary {
  #[serde(deserialize_with = "lenient::number")]
  pub id: i64,
  pub date: Option<String>,
  /// "PAID", "PARTIALLY_REFUNDED", "REFUNDED" or "UNPAID".
  pub state: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub total_cents: Option<i64>,
  #[serde(rename = "itemCount")]
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub item_count: Option<i64>,
  #[serde(default)]
  pub domains: Vec<String>,
  pub url: Option<String>,
}

/// One page of invoices.
#[derive(Deserialize, Debug, Clone)]
pub struct InvoiceListResponse {
  #[serde(default)]
  pub invoices: Vec<InvoiceSummary>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub total: Option<u64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub start: Option<u64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub limit: Option<u64>,
  #[serde(default)]
  #[serde(deserialize_with = "lenient::numbers")]
  pub years: Vec<i32>,
}

/// Who an invoice is made out to.
#[derive(Deserialize, Debug, Clone)]
pub struct BillTo {
  pub company: Option<String>,
  pub name: Option<String>,
  pub address: Option<String>,
  pub vat: Option<String>,
}

/// One line of an invoice.
#[derive(Deserialize, Debug, Clone)]
pub struct InvoiceItem {
  pub domain: Option<String>,
  pub product: Option<String>,
  #[serde(rename = "type")]
  pub r#type: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub years: Option<i32>,
  pub expires: Option<String>,
  pub status: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub price_cents: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub discount_cents: Option<i64>,
  #[serde(default)]
  pub tags: Vec<String>,
}

/// An invoice.
///
/// `Debug` hides the download link, which works without signing in.
#[derive(Deserialize, Clone)]
pub struct Invoice {
  #[serde(deserialize_with = "lenient::number")]
  pub id: i64,
  pub date: Option<String>,
  pub state: Option<String>,
  #[serde(rename = "billTo")]
  pub bill_to: Option<BillTo>,
  #[serde(rename = "paymentMethods", default)]
  pub payment_methods: Vec<String>,
  #[serde(default)]
  pub items: Vec<InvoiceItem>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub gross_cents: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub refunded_cents: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub total_cents: Option<i64>,
  pub currency: Option<String>,
  pub url: Option<String>,
  #[serde(rename = "pdfUrl")]
  pub pdf_url: Option<String>,
  #[serde(rename = "downloadUrl")]
  pub download_url: Option<String>,
  #[serde(rename = "downloadExpires")]
  pub download_expires: Option<String>,
}

impl fmt::Debug for Invoice {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Invoice")
      .field("id", &self.id)
      .field("date", &self.date)
      .field("state", &self.state)
      .field("items", &self.items)
      .field("total_cents", &self.total_cents)
      .field("currency", &self.currency)
      .field("download_url", &self.download_url.as_ref().map(|_| Redacted))
      .finish_non_exhaustive()
  }
}

#[derive(Deserialize)]
pub(crate) struct InvoiceResponse {
  pub invoice: Invoice,
}

/// An invoice as a PDF.
///
/// `Debug` hides the content and the download link.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct InvoicePdf {
  pub filename: Option<String>,
  pub content_type: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub size_bytes: Option<u64>,
  pub content_base64: String,
  pub download_url: Option<String>,
  pub download_expires: Option<String>,
}

impl fmt::Debug for InvoicePdf {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("InvoicePdf")
      .field("filename", &self.filename)
      .field("size_bytes", &self.size_bytes)
      .finish_non_exhaustive()
  }
}

/// Options for inviting a person.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct InviteOptions<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub email: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub return_url: Option<&'a str>,
}

/// An invite to open an account.
///
/// `Debug` hides the token and the URL that carries it.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Invite {
  pub invite_token: String,
  pub invite_url: String,
  pub expires: String,
}

impl fmt::Debug for Invite {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Invite")
      .field("invite_token", &Redacted)
      .field("invite_url", &Redacted)
      .field("expires", &self.expires)
      .finish()
  }
}

/// The state of an invite.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct InviteStatus {
  /// "PENDING", "ACCEPTED" or "EXPIRED".
  pub invite_status: String,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub new_account_id: Option<i64>,
}

#[derive(Serialize)]
pub(crate) struct PhoneCodeBody<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub channel: Option<&'a str>,
}

#[derive(Serialize)]
pub(crate) struct ConfirmBody<'a> {
  pub code: &'a str,
}

/// The outcome of asking for a verification code.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct VerificationCode {
  pub sent: Option<bool>,
  pub code_already_sent: Option<bool>,
  pub already_verified: Option<bool>,
  pub channel: Option<String>,
  /// The masked phone number or email address.
  pub sent_to: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub expires_in_minutes: Option<i64>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub retry_after_seconds: Option<i64>,
  pub message: Option<String>,
  pub phone_verified: Option<bool>,
}

/// The outcome of confirming a verification code.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct VerificationResult {
  pub verified: Option<bool>,
  pub already_verified: Option<bool>,
  pub phone_verified: Option<bool>,
  pub email_verified: Option<bool>,
  pub message: Option<String>,
}
