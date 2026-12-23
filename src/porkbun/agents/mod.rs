//! The Agents sub-client: verifiable names for AI agents (ANS). Porkbun marks these endpoints as experimental.

use self::types::*;
use super::{
  client::Porkbun,
  types::{Empty, push_query},
};
use crate::{Result, http::segment};

pub mod types;

/// Provides access to agent names.
///
/// Created via `Porkbun::agents()`.
pub struct Agents<'a> {
  client: &'a Porkbun,
}

impl<'a> Agents<'a> {
  pub(super) fn new(client: &'a Porkbun) -> Self {
    Self { client }
  }

  /// Registers an agent. The registration is public and permanent.
  pub async fn register(&self, options: &AgentRegistration<'_>) -> Result<AgentProgress> {
    self.client.write("/ans/register", options).await
  }

  /// Runs one round of validation. Repeat it until `agent_status` is "ACTIVE".
  pub async fn advance(&self, agent_id: &str) -> Result<AgentProgress> {
    self.client.write(&format!("/ans/advance/{}", segment(agent_id)), &Empty {}).await
  }

  /// Retrieves every agent of the account, newest first.
  pub async fn list(&self) -> Result<Vec<Agent>> {
    let response: AgentListResponse = self.client.get("/ans/listAll", &[]).await?;
    Ok(response.agents)
  }

  /// Retrieves one agent.
  pub async fn get(&self, agent_id: &str) -> Result<Agent> {
    let response: AgentResponse = self.client.get(&format!("/ans/get/{}", segment(agent_id)), &[]).await?;
    Ok(response.agent)
  }

  /// Checks one agent from public data.
  pub async fn check(&self, agent_id: &str) -> Result<AgentCheck> {
    self.client.get(&format!("/ans/check/{}", segment(agent_id)), &[]).await
  }

  /// Revokes an agent. The revocation is public and permanent.
  pub async fn revoke(&self, agent_id: &str, options: &AgentRevocation<'_>) -> Result<AgentRevoked> {
    let body = RevokeBody {
      confirm: "revoke",
      options,
    };
    self.client.write(&format!("/ans/revoke/{}", segment(agent_id)), &body).await
  }

  /// Turns on DNSSEC for the agent's domain.
  pub async fn enable_dnssec(&self, agent_id: &str) -> Result<AgentDnssec> {
    self
      .client
      .write(&format!("/ans/enableDnssec/{}", segment(agent_id)), &Empty {})
      .await
  }

  /// Searches the public directory of agents.
  pub async fn search(&self, options: &AgentSearchOptions<'_>) -> Result<AgentSearchResponse> {
    self.client.post_authed("/ans/search", options).await
  }

  /// Issues a certificate for a new identity key. The agent keeps its name.
  ///
  /// # Arguments
  /// * `identity_csr_pem` - The certificate request for the new key.
  pub async fn rotate_identity(&self, agent_id: &str, identity_csr_pem: &str) -> Result<AgentCertificates> {
    let body = RotateBody { identity_csr_pem };
    self
      .client
      .write(&format!("/ans/rotateIdentity/{}", segment(agent_id)), &body)
      .await
  }

  /// Retrieves the agent's identity certificates.
  pub async fn certificates(&self, agent_id: &str) -> Result<AgentCertificates> {
    self.client.get(&format!("/ans/certificates/{}", segment(agent_id)), &[]).await
  }

  /// Checks the agent of any host from public data. This endpoint does not use the client's keys.
  pub async fn verify_host(&self, host: &str, version: Option<&str>) -> Result<HostCheck> {
    let mut query = Vec::new();
    push_query(&mut query, "version", version);
    self.client.get_public(&format!("/ans/verifyHost/{}", segment(host)), &query).await
  }

  /// Checks that the agent a manifest names signed it. This endpoint does not use the client's keys.
  ///
  /// # Arguments
  /// * `check_artifacts` - Also compares the files the manifest lists.
  /// * `fresh` - Ignores a cached result.
  pub async fn verify_manifest(&self, url: &str, check_artifacts: bool, fresh: bool) -> Result<ManifestCheck> {
    let mut query = vec![("url", url.to_string())];
    push_query(&mut query, "checkArtifacts", check_artifacts.then_some(1));
    push_query(&mut query, "fresh", fresh.then_some(1));
    self.client.get_public("/ans/verifyManifest", &query).await
  }

  /// Checks which agent published a file. This endpoint does not use the client's keys.
  ///
  /// # Arguments
  /// * `fresh` - Ignores a cached result.
  pub async fn verify_artifact(&self, url: &str, fresh: bool) -> Result<ArtifactProvenance> {
    let mut query = vec![("url", url.to_string())];
    push_query(&mut query, "fresh", fresh.then_some(1));
    self.client.get_public("/ans/verifyArtifact", &query).await
  }
}
