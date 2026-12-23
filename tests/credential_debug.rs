use std::fmt::Debug;

fn assert_hidden(value: &impl Debug, secrets: &[&str]) {
  for output in [format!("{value:?}"), format!("{value:#?}")] {
    for secret in secrets {
      assert!(!output.contains(secret), "Debug output shows {secret}: {output}");
    }
  }
}

#[cfg(feature = "porkbun")]
mod porkbun {
  use super::assert_hidden;
  use registrar::porkbun::{Porkbun, ssl::types::SslBundleResponse, types::Auth};

  #[test]
  fn client_debug_hides_keys() {
    let client = Porkbun::new("pk1_fake".to_string(), "sk1_fake".to_string());
    assert_hidden(&client, &["pk1_fake", "sk1_fake"]);
  }

  #[test]
  fn auth_debug_hides_keys_and_still_serializes_them() {
    let auth = Auth {
      apikey: "pk1_fake".to_string(),
      secretapikey: "sk1_fake".to_string(),
    };
    assert_hidden(&auth, &["pk1_fake", "sk1_fake"]);

    let body = serde_json::to_value(&auth).unwrap();
    assert_eq!(body["apikey"], "pk1_fake");
    assert_eq!(body["secretapikey"], "sk1_fake");
  }

  #[test]
  fn ssl_bundle_debug_hides_private_key() {
    let bundle = SslBundleResponse {
      status: "SUCCESS".to_string(),
      certificatechain: "fake_chain".to_string(),
      privatekey: "fake_private_key".to_string(),
      publickey: "fake_public_key".to_string(),
    };
    assert_hidden(&bundle, &["fake_private_key"]);
    assert!(format!("{bundle:?}").contains("fake_chain"));
  }

  #[test]
  fn returned_and_sent_secrets_are_hidden() {
    use registrar::porkbun::{
      account::types::Invite,
      api_keys::types::{ApiKeyClaim, ApiKeyGrant, ApiKeyRequest, ApiKeyShare},
      domain::types::TransferOptions,
      email::types::{MailboxCreateOptions, MailboxResponse, MailboxSetupOptions},
      webhooks::types::WebhookEndpoint,
    };
    fn read<T: serde::de::DeserializeOwned>(body: serde_json::Value) -> T {
      serde_json::from_value(body).unwrap()
    }
    use serde_json::json;
    let secret = ["fake_secret"];
    assert_hidden(&read::<ApiKeyGrant>(json!({"status": "SUCCESS", "apikey": "fake_secret", "secretapikey": "fake_secret"})), &secret);
    assert_hidden(&read::<ApiKeyClaim>(json!({"apikey": "fake_secret", "secretapikey": "fake_secret"})), &secret);
    assert_hidden(&read::<ApiKeyRequest>(json!({"requestToken": "fake_secret", "authUrl": "https://x/fake_secret"})), &secret);
    assert_hidden(&read::<ApiKeyShare>(json!({"id": 1, "shareCode": "fake_secret", "shareUrl": "https://x/fake_secret", "handoffPrompt": "fake_secret"})), &secret);
    assert_hidden(&read::<Invite>(json!({"inviteToken": "fake_secret", "inviteUrl": "https://x/fake_secret", "expires": "soon"})), &secret);
    assert_hidden(&read::<MailboxResponse>(json!({"password": "fake_secret", "clientSettings": {"password": "fake_secret"}})), &secret);
    assert_hidden(&read::<WebhookEndpoint>(json!({"id": 1, "url": "https://x", "secret": "fake_secret"})), &secret);
    assert_hidden(&TransferOptions { auth_code: "fake_secret", ..Default::default() }, &secret);
    use registrar::porkbun::{
      hosting::types::{PasswordProtection, StagingGateOptions, WpCredentials},
      link_in_bio::types::{LinkProtection, LinkProtectionOptions},
      types::DryRunPreview,
    };
    assert_hidden(&read::<WpCredentials>(json!({"username": "u", "applicationPassword": "fake_secret", "authorization": "Basic fake_secret"})), &secret);
    assert_hidden(&read::<PasswordProtection>(json!({"enabled": true, "password": "fake_secret"})), &secret);
    assert_hidden(&read::<LinkProtection>(json!({"type": "code", "value": "fake_secret"})), &secret);
    assert_hidden(&read::<DryRunPreview>(json!({"passwordProtection": {"password": "fake_secret"}})), &secret);
    assert_hidden(&StagingGateOptions { password: Some("fake_secret"), ..Default::default() }, &secret);
    assert_hidden(&LinkProtectionOptions { value: Some("fake_secret"), ..Default::default() }, &secret);
    assert_hidden(&MailboxSetupOptions { password: Some("fake_secret"), ..Default::default() }, &secret);
    assert_hidden(&MailboxCreateOptions { password: Some("fake_secret"), ..Default::default() }, &secret);
  }
}

#[cfg(feature = "name-com")]
mod name_com {
  use super::assert_hidden;
  use registrar::name_com::{NameDotCom, domain::types::GetAuthCodeResponse};

  #[test]
  fn client_debug_hides_username_and_token() {
    let client = NameDotCom::new_dev("fake_user".to_string(), "fake_token".to_string());
    assert_hidden(&client, &["fake_user", "fake_token"]);
    assert!(format!("{client:?}").contains(NameDotCom::DEVELOPMENT_HOST));
  }

  #[test]
  fn auth_code_debug_hides_code() {
    let response = GetAuthCodeResponse {
      auth_code: "fake_epp_code".to_string(),
    };
    assert_hidden(&response, &["fake_epp_code"]);
  }

  #[test]
  fn returned_and_sent_secrets_are_hidden() {
    use registrar::name_com::{
      account::types::{CreateAccountPayload, CreateAccountResponse},
      pricing::types::PremiumDomainsDownload,
      transfers::types::{CreateTransferPayload, InternalTransferPayload},
    };
    let secret = ["fake_secret"];
    assert_hidden(&CreateAccountPayload { password: Some("fake_secret"), ..Default::default() }, &secret);
    let account = CreateAccountResponse { account_name: "a".into(), api_token: "fake_secret".into(), api_token_name: "t".into() };
    assert_hidden(&account, &secret);
    let link = PremiumDomainsDownload { download_url: "https://x/fake_secret".into(), expire_date: "soon".into() };
    assert_hidden(&link, &secret);
    assert_hidden(&CreateTransferPayload { auth_code: "fake_secret", ..Default::default() }, &secret);
    assert_hidden(&InternalTransferPayload { auth_code: "fake_secret", ..Default::default() }, &secret);
  }
}
