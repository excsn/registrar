//! The Account sub-client: balance, funding, invoices, invites and verification.

use self::types::*;
use super::{client::Porkbun, types::Empty};
use crate::{Result, http::segment};

pub mod types;

/// Provides access to the account itself. Amounts are in US cents.
///
/// Created via `Porkbun::account()`.
pub struct Account<'a> {
  client: &'a Porkbun,
}

impl<'a> Account<'a> {
  pub(super) fn new(client: &'a Porkbun) -> Self {
    Self { client }
  }

  /// Retrieves the account credit balance.
  pub async fn balance(&self) -> Result<Balance> {
    self.client.get("/account/balance", &[]).await
  }

  /// Retrieves the spend limits and top-up settings of the API.
  pub async fn api_settings(&self) -> Result<ApiSettingsResponse> {
    self.client.get("/account/apiSettings", &[]).await
  }

  /// Retrieves the automatic top-up settings.
  pub async fn auto_topup(&self) -> Result<AutoTopup> {
    self.client.get("/account/autoTopup", &[]).await
  }

  /// Changes the automatic top-up settings.
  pub async fn set_auto_topup(&self, options: &AutoTopupOptions) -> Result<AutoTopup> {
    self.client.write("/account/autoTopup", options).await
  }

  /// Charges the card on file and adds the amount to the balance.
  pub async fn topup(&self, options: &TopupOptions) -> Result<TopupResponse> {
    self.client.write("/account/topup", options).await
  }

  /// Starts a cryptocurrency payment that adds to the balance.
  pub async fn topup_crypto(&self, options: &TopupOptions) -> Result<CryptoTopup> {
    self.client.write("/account/topupCrypto", options).await
  }

  /// Retrieves the state of a cryptocurrency payment.
  pub async fn topup_crypto_status(&self, checkout_id: &str) -> Result<CryptoTopupStatus> {
    self
      .client
      .get(&format!("/account/topupCryptoStatus/{}", segment(checkout_id)), &[])
      .await
  }

  /// Starts a Machine Payments Protocol payment that adds to the balance.
  pub async fn topup_mpp(&self, options: &TopupOptions) -> Result<MppTopup> {
    self.client.write("/account/topupMpp", options).await
  }

  /// Retrieves one page of invoices.
  pub async fn invoices(&self, options: &ListInvoicesOptions) -> Result<InvoiceListResponse> {
    self.client.get("/account/invoices", &options.query()).await
  }

  /// Retrieves an invoice.
  pub async fn invoice(&self, order_id: i64) -> Result<Invoice> {
    let response: InvoiceResponse = self.client.get(&format!("/account/invoice/{order_id}"), &[]).await?;
    Ok(response.invoice)
  }

  /// Retrieves an invoice as a base64-encoded PDF.
  pub async fn invoice_pdf(&self, order_id: i64) -> Result<InvoicePdf> {
    self.client.get(&format!("/account/invoicePdf/{order_id}"), &[]).await
  }

  /// Creates a link that invites a person to open an account.
  pub async fn invite(&self, options: &InviteOptions<'_>) -> Result<Invite> {
    self.client.write_only("/account/invite", options).await
  }

  /// Retrieves the state of an invite.
  pub async fn invite_status(&self, token: &str) -> Result<InviteStatus> {
    self
      .client
      .get("/account/inviteStatus", &[("token", token.to_string())])
      .await
  }

  /// Sends a code to the account's phone.
  ///
  /// # Arguments
  /// * `channel` - "sms" or "call".
  pub async fn send_phone_code(&self, channel: Option<&str>) -> Result<VerificationCode> {
    self
      .client
      .write("/account/verifyPhone/send", &PhoneCodeBody { channel })
      .await
  }

  /// Confirms the account's phone with the code it received.
  pub async fn confirm_phone(&self, code: &str) -> Result<VerificationResult> {
    self
      .client
      .write_only("/account/verifyPhone/confirm", &ConfirmBody { code })
      .await
  }

  /// Sends a code to the account's email address.
  pub async fn send_email_code(&self) -> Result<VerificationCode> {
    self.client.write_only("/account/verifyEmail/send", &Empty {}).await
  }

  /// Confirms the account's email address with the code it received.
  pub async fn confirm_email(&self, code: &str) -> Result<VerificationResult> {
    self
      .client
      .write_only("/account/verifyEmail/confirm", &ConfirmBody { code })
      .await
  }
}
