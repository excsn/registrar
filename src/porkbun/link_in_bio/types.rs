//! Contains all serde structs for the Porkbun Link in Bio endpoints.

use crate::redact::Redacted;
use crate::porkbun::lenient;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fmt};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateBody {
  pub agree_to_nameserver_change: bool,
}

/// The plan of a page. The price is in US cents.
#[derive(Deserialize, Debug, Clone)]
pub struct PagePlan {
  pub sku: Option<String>,
  pub name: Option<String>,
  pub free: Option<bool>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub price: Option<i64>,
  pub interval: Option<String>,
}

/// What the plan of a page allows.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PageFeatures {
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub max_links: Option<u32>,
  pub scheduling: Option<bool>,
  pub animation: Option<bool>,
  pub passcode_protection: Option<bool>,
  pub analytics_ids: Option<bool>,
  pub utm_parameters: Option<bool>,
  pub mailing_list: Option<bool>,
}

/// The heading of a page.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PageProfile {
  pub title: Option<String>,
  pub bio: Option<String>,
  pub avatar_url: Option<String>,
}

/// What a visitor has to pass before a link opens.
///
/// `Debug` hides the value.
#[derive(Deserialize, Clone)]
pub struct LinkProtection {
  /// "code", "birthday" or "sensitive".
  pub r#type: String,
  pub value: Option<String>,
  pub explanation: Option<String>,
}

impl fmt::Debug for LinkProtection {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("LinkProtection")
      .field("type", &self.r#type)
      .field("value", &self.value.as_ref().map(|_| Redacted))
      .field("explanation", &self.explanation)
      .finish()
  }
}

/// A link of a page.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PageLink {
  #[serde(deserialize_with = "lenient::number")]
  pub id: i64,
  /// "link", "featured" or "category".
  pub r#type: String,
  pub title: String,
  pub url: Option<String>,
  pub enabled: Option<bool>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub position: Option<i64>,
  pub start_date: Option<String>,
  pub end_date: Option<String>,
  /// "pulse", "bounce" or "shake".
  pub animation: Option<String>,
  pub protection: Option<LinkProtection>,
  pub image_url: Option<String>,
}

/// The social icons of a page.
#[derive(Deserialize, Debug, Clone)]
pub struct PageSocials {
  /// "top" or "bottom".
  pub location: Option<String>,
  pub email: Option<String>,
  pub instagram: Option<String>,
  pub facebook: Option<String>,
  pub tiktok: Option<String>,
  pub youtube: Option<String>,
  pub twitter: Option<String>,
  pub linkedin: Option<String>,
}

/// The look of a page. An unset field uses the default.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PageAppearance {
  pub preset: Option<String>,
  pub font_family: Option<String>,
  pub button_style: Option<String>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub radius: Option<i64>,
  pub page_background_mode: Option<String>,
  pub text_align: Option<String>,
  pub page_background_color: Option<String>,
  pub page_background_color2: Option<String>,
  pub page_color: Option<String>,
  pub box_background_color: Option<String>,
  pub border_color: Option<String>,
}

/// The tracking IDs and UTM parameters of a page.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PageAnalytics {
  pub google_analytics_id: Option<String>,
  pub facebook_pixel_id: Option<String>,
  pub twitter_pixel_id: Option<String>,
  pub tik_tok_pixel_id: Option<String>,
  pub utm_source: Option<String>,
  pub utm_medium: Option<String>,
}

/// The mailing list form of a page.
#[derive(Deserialize, Debug, Clone)]
pub struct PageMailingList {
  pub enabled: Option<bool>,
  pub provider: Option<String>,
}

/// The settings of a page.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PageSettings {
  /// "generic", "18", "21" or "25".
  pub sensitive_content: Option<String>,
  pub analytics: Option<PageAnalytics>,
  pub mailing_list: Option<PageMailingList>,
}

/// A Link in Bio page.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LinkInBioPage {
  pub domain: String,
  pub url: Option<String>,
  /// "domain" or "l.ink".
  pub delivery: Option<String>,
  pub plan: Option<PagePlan>,
  pub status: Option<String>,
  pub is_trial: Option<bool>,
  pub expire_date: Option<String>,
  pub features: Option<PageFeatures>,
  #[serde(default, deserialize_with = "lenient::optional_number")]
  pub link_count: Option<u32>,
  pub profile: Option<PageProfile>,
  /// In display order.
  #[serde(default)]
  pub links: Vec<PageLink>,
  pub socials: Option<PageSocials>,
  pub appearance: Option<PageAppearance>,
  pub settings: Option<PageSettings>,
  pub editor_url: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PageResponse {
  pub link_in_bio: LinkInBioPage,
}

/// The response after adding or changing a link.
#[derive(Deserialize, Debug, Clone)]
pub struct LinkResponse {
  pub link: PageLink,
  #[serde(rename = "linkInBio")]
  pub page: LinkInBioPage,
}

/// Options for changing the heading of a page. Unset fields keep their value.
#[derive(Serialize, Debug, Clone, Default)]
pub struct ProfileOptions<'a> {
  /// Empty text removes the title.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub title: Option<&'a str>,
  /// Empty text removes the bio.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub bio: Option<&'a str>,
  /// A base64-encoded JPEG or PNG. `Some(None)` removes the avatar.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub avatar: Option<Option<&'a str>>,
}

/// What a visitor has to pass before a link opens.
///
/// `Debug` hides the value.
#[derive(Serialize, Clone, Default)]
pub struct LinkProtectionOptions<'a> {
  /// "code", "birthday" or "sensitive".
  pub r#type: &'a str,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub value: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub explanation: Option<&'a str>,
}

impl fmt::Debug for LinkProtectionOptions<'_> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("LinkProtectionOptions")
      .field("type", &self.r#type)
      .field("value", &self.value.as_ref().map(|_| Redacted))
      .field("explanation", &self.explanation)
      .finish()
  }
}

/// The fields of a link. `add_link` needs a title. `Some(None)` clears a field when editing.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct LinkOptions<'a> {
  /// "link", "featured" or "category".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub r#type: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub title: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub url: Option<&'a str>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub enabled: Option<bool>,
  /// Needs a paid plan.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub start_date: Option<Option<&'a str>>,
  /// Needs a paid plan.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub end_date: Option<Option<&'a str>>,
  /// "pulse", "bounce" or "shake". Needs a paid plan.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub animation: Option<Option<&'a str>>,
  /// Needs a paid plan.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub protection: Option<Option<LinkProtectionOptions<'a>>>,
}

#[derive(Serialize)]
pub(crate) struct AddLinkBody<'a> {
  #[serde(flatten)]
  pub link: &'a LinkOptions<'a>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub position: Option<&'a str>,
}

#[derive(Serialize)]
pub(crate) struct EditLinkBody<'a> {
  pub id: i64,
  #[serde(flatten)]
  pub link: &'a LinkOptions<'a>,
}

#[derive(Serialize)]
pub(crate) struct LinkIdBody {
  pub id: i64,
}

#[derive(Serialize)]
pub(crate) struct ReorderBody<'a> {
  pub ids: &'a [i64],
}

#[derive(Serialize)]
pub(crate) struct SocialsBody<'a> {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub location: Option<&'a str>,
  pub socials: HashMap<&'a str, Option<&'a str>>,
}

/// Options for changing the look of a page. Unset fields keep their value and `Some(None)` resets one to the default.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceOptions<'a> {
  /// "classic", "ocean", "midnight", "paper", "forest" or "sunset".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub preset: Option<Option<&'a str>>,
  /// "inter", "poppins", "lora", "mono" or "serif".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub font_family: Option<Option<&'a str>>,
  /// "classic", "pill", "floating" or "hardShadow".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub button_style: Option<Option<&'a str>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub radius: Option<Option<i64>>,
  /// "solid" or "gradient".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub page_background_mode: Option<Option<&'a str>>,
  /// "left", "center" or "right".
  #[serde(skip_serializing_if = "Option::is_none")]
  pub text_align: Option<Option<&'a str>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub page_background_color: Option<Option<&'a str>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub page_background_color2: Option<Option<&'a str>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub page_color: Option<Option<&'a str>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub box_background_color: Option<Option<&'a str>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub border_color: Option<Option<&'a str>>,
}

/// Options for changing the settings of a page. Unset fields keep their value.
#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct PageSettingsOptions<'a> {
  /// "generic", "18", "21" or "25". `Some(None)` turns the warning off.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sensitive_content: Option<Option<&'a str>>,
  /// Keyed by the wire names of `PageAnalytics`, such as "utmSource". Empty text removes one. Needs a paid plan.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub analytics: Option<HashMap<&'a str, &'a str>>,
}
