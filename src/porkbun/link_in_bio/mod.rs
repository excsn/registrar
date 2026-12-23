//! The Link in Bio sub-client.

use self::types::*;
use super::client::Porkbun;
use crate::{Result, http::segment};
use serde::Serialize;

pub mod types;

/// Provides access to the Link in Bio page of a specific domain.
///
/// Created via `Porkbun::link_in_bio("example.com")`.
pub struct LinkInBio<'a> {
  client: &'a Porkbun,
  domain: &'a str,
}

impl<'a> LinkInBio<'a> {
  pub(super) fn new(client: &'a Porkbun, domain: &'a str) -> Self {
    Self { client, domain }
  }

  async fn change<B: Serialize>(&self, operation: &str, body: &B) -> Result<LinkInBioPage> {
    let path = format!("/linkinbio/{operation}/{}", segment(self.domain));
    let response: PageResponse = self.client.write(&path, body).await?;
    Ok(response.link_in_bio)
  }

  /// Retrieves the page.
  pub async fn get(&self) -> Result<LinkInBioPage> {
    let path = format!("/linkinbio/get/{}", segment(self.domain));
    let response: PageResponse = self.client.get(&path, &[]).await?;
    Ok(response.link_in_bio)
  }

  /// Turns on a free page. Buy a paid one with `Hosting::create`.
  ///
  /// # Arguments
  /// * `agree_to_nameserver_change` - Allows Porkbun to switch the domain to its own nameservers.
  pub async fn create(&self, agree_to_nameserver_change: bool) -> Result<LinkInBioPage> {
    let body = CreateBody {
      agree_to_nameserver_change,
    };
    self.change("create", &body).await
  }

  /// Changes the title, bio and avatar.
  pub async fn update_profile(&self, options: &ProfileOptions<'_>) -> Result<LinkInBioPage> {
    self.change("updateProfile", options).await
  }

  /// Adds a link.
  ///
  /// # Arguments
  /// * `position` - "top" or "bottom".
  pub async fn add_link(&self, link: &LinkOptions<'_>, position: Option<&str>) -> Result<LinkResponse> {
    let path = format!("/linkinbio/addLink/{}", segment(self.domain));
    self.client.write(&path, &AddLinkBody { link, position }).await
  }

  /// Changes a link. Unset fields keep their value.
  pub async fn edit_link(&self, id: i64, link: &LinkOptions<'_>) -> Result<LinkResponse> {
    let path = format!("/linkinbio/editLink/{}", segment(self.domain));
    self.client.write(&path, &EditLinkBody { id, link }).await
  }

  /// Deletes a link.
  pub async fn delete_link(&self, id: i64) -> Result<LinkInBioPage> {
    self.change("deleteLink", &LinkIdBody { id }).await
  }

  /// Sets the order of the links. `ids` names every link once.
  pub async fn reorder_links(&self, ids: &[i64]) -> Result<LinkInBioPage> {
    self.change("reorderLinks", &ReorderBody { ids }).await
  }

  /// Changes the social icons.
  ///
  /// # Arguments
  /// * `location` - "top" or "bottom".
  /// * `socials` - A network such as "instagram" with a handle or URL. `None` removes it.
  pub async fn update_socials(
    &self,
    location: Option<&str>,
    socials: &[(&str, Option<&str>)],
  ) -> Result<LinkInBioPage> {
    let body = SocialsBody {
      location,
      socials: socials.iter().copied().collect(),
    };
    self.change("updateSocials", &body).await
  }

  /// Changes the look of the page.
  pub async fn update_appearance(&self, options: &AppearanceOptions<'_>) -> Result<LinkInBioPage> {
    self.change("updateAppearance", options).await
  }

  /// Changes the content warning and the tracking IDs.
  pub async fn update_settings(&self, options: &PageSettingsOptions<'_>) -> Result<LinkInBioPage> {
    self.change("updateSettings", options).await
  }
}
