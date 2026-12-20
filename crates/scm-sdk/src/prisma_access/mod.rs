//! Prisma Access parent-level SDK namespace (`deployment`, `mobile_agent`, `insights`).
//!
//! Covers Prisma Access–specific SASE configuration and telemetry APIs while
//! sharing core authentication, transport, destination policy, and redaction
//! guarantees with [`crate::strata`], [`crate::airs`], [`crate::dlp`], and
//! [`crate::shared`].

#[cfg(feature = "prisma-access-deployment")]
pub mod deployment;
#[cfg(all(
    not(feature = "prisma-access-deployment"),
    feature = "models-prisma-access-deployment"
))]
pub mod deployment {
    //! Native typed models for Prisma Access Deployment services.
    pub mod models {
        pub use crate::models::prisma_access_deployment::*;
        pub use crate::models::prisma_access_shared_infrastructure as shared_infrastructure_settings;
    }
}

#[cfg(feature = "prisma-access-insights")]
pub mod insights;
#[cfg(all(
    not(feature = "prisma-access-insights"),
    feature = "models-prisma-access-insights"
))]
pub mod insights {
    //! Native typed models for Prisma Access Insights services.
    pub mod models {
        pub use crate::models::prisma_access_insights::*;
    }
}

#[cfg(feature = "prisma-access-mobile-agent")]
pub mod mobile_agent;
#[cfg(all(
    not(feature = "prisma-access-mobile-agent"),
    feature = "models-prisma-access-mobile-agent"
))]
pub mod mobile_agent {
    //! Native typed models for Prisma Access Mobile Agent services.
    pub mod models {
        pub use crate::models::prisma_access_mobile_agent::*;
        pub use crate::models::prisma_access_mobile_users::{
            mobile_users_enable, mobile_users_locations,
        };
    }
}

#[cfg(feature = "models-prisma-access-adem")]
pub mod adem;
#[cfg(feature = "models-prisma-access-ztna")]
pub mod ztna;

#[cfg(any(
    feature = "prisma-access-deployment",
    feature = "prisma-access-mobile-agent",
    feature = "prisma-access-insights",
    feature = "prisma-access-ztna",
    feature = "prisma-access-adem"
))]
pub use crate::scm_config::{
    Container, DEFAULT_SASE_ENDPOINT, DEFAULT_STRATA_ENDPOINT, DEFAULT_STRATA_INSIGHTS_ENDPOINT,
    DEFAULT_STRATA_REGION, DEFAULT_STRATA_TOKEN_ENDPOINT, HEADER_PANW_REGION, HEADER_PRISMA_TENANT,
    ListOptions, ListPage, MoveDestination, RuleMoveRequest, Rulebase,
};

#[cfg(any(
    feature = "prisma-access-deployment",
    feature = "prisma-access-mobile-agent",
    feature = "prisma-access-insights",
    feature = "prisma-access-ztna",
    feature = "prisma-access-adem"
))]
use crate::{Client, Endpoint, Result};

/// Parent-level Prisma Access client facade.
///
/// Accepts either OAuth2 client-credentials (`AuthContext` against
/// [`DEFAULT_STRATA_TOKEN_ENDPOINT`]) or a caller-managed stateless bearer token
/// ([`crate::ClientBuilder::bearer_token`]).
///
/// Services targeting `https://api.sase.paloaltonetworks.com` (such as Remote
/// Networks) require explicit opt-in via [`Self::with_sase_endpoint`] or
/// [`Self::with_sase_client`] so caller [`crate::config::DestinationPolicy`] is
/// never bypassed implicitly.
#[cfg(any(
    feature = "prisma-access-deployment",
    feature = "prisma-access-mobile-agent",
    feature = "prisma-access-insights",
    feature = "prisma-access-ztna",
    feature = "prisma-access-adem"
))]
#[derive(Clone)]
pub struct PrismaAccessClient {
    client: Client,
    sase_client: Option<Client>,
    region: String,
    tenant_id: Option<String>,
}

#[cfg(any(
    feature = "prisma-access-deployment",
    feature = "prisma-access-mobile-agent",
    feature = "prisma-access-insights",
    feature = "prisma-access-ztna",
    feature = "prisma-access-adem"
))]
impl std::fmt::Debug for PrismaAccessClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrismaAccessClient")
            .field("endpoint", self.client.endpoint())
            .field("has_sase_client", &self.sase_client.is_some())
            .field("region", &self.region)
            .field("has_tenant_id", &self.tenant_id.is_some())
            .finish_non_exhaustive()
    }
}

#[cfg(any(
    feature = "prisma-access-deployment",
    feature = "prisma-access-mobile-agent",
    feature = "prisma-access-insights",
    feature = "prisma-access-ztna",
    feature = "prisma-access-adem"
))]
impl PrismaAccessClient {
    /// Construct a Prisma Access client bound to the caller's Strata endpoint and auth.
    ///
    /// Automatically derives `tenant_id` from [`Client::oauth_context`] when OAuth2 is used.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        let tenant_id = client.oauth_context().map(|ctx| ctx.tsg_id().to_owned());
        Ok(Self {
            client,
            sase_client: None,
            region: DEFAULT_STRATA_REGION.to_owned(),
            tenant_id,
        })
    }

    /// Admit an explicit SASE endpoint (for example [`DEFAULT_SASE_ENDPOINT`]) using
    /// the primary client's authentication, transport, session, and destination policy.
    pub fn with_sase_endpoint(mut self, endpoint: Endpoint) -> Result<Self> {
        let scoped = self.client.with_endpoint(endpoint)?;
        self.sase_client = Some(scoped);
        Ok(self)
    }

    /// Attach an independently constructed SASE client (validated for Strata/SASE auth).
    pub fn with_sase_client(mut self, sase_client: Client) -> Result<Self> {
        sase_client.require_auth(crate::engine::AuthKind::Strata)?;
        self.sase_client = Some(sase_client);
        Ok(self)
    }

    /// Set the `X-PANW-Region` routing header used by Prisma Access Insights (default: `"americas"`).
    pub fn with_region(mut self, region: impl Into<String>) -> Result<Self> {
        let region = region.into();
        crate::scm_config::validate_region(&region)?;
        self.region = region;
        Ok(self)
    }

    /// Override or supply the numeric TSG ID sent in `prisma-tenant` headers
    /// (required for Insights when using stateless bearer authentication).
    pub fn with_tenant_id(mut self, tsg_id: impl Into<String>) -> Result<Self> {
        let tsg_id = tsg_id.into();
        crate::scm_config::validate_tenant_id(&tsg_id)?;
        self.tenant_id = Some(tsg_id);
        Ok(self)
    }

    /// Borrow the underlying primary Strata API client.
    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Borrow the configured SASE API client, when explicitly enabled.
    pub fn sase_client(&self) -> Option<&Client> {
        self.sase_client.as_ref()
    }

    /// Active `X-PANW-Region` header value.
    pub fn region(&self) -> &str {
        &self.region
    }

    /// Active numeric TSG ID used for `prisma-tenant` headers, if known.
    pub fn tenant_id(&self) -> Option<&str> {
        self.tenant_id.as_deref()
    }

    /// Access Prisma Access Remote Networks (`/sse/config/v1/remote-networks`).
    ///
    /// Requires explicit SASE endpoint opt-in via [`Self::with_sase_endpoint`] or
    /// [`Self::with_sase_client`]; otherwise returns [`crate::ErrorKind::Configuration`].
    #[cfg(feature = "prisma-access-deployment")]
    pub fn remote_networks(&self) -> Result<deployment::RemoteNetworksClient> {
        let sase = self
            .sase_client
            .as_ref()
            .ok_or_else(|| crate::Error::new(crate::ErrorKind::Configuration))?;
        Ok(deployment::RemoteNetworksClient::from_validated(
            sase.clone(),
        ))
    }

    /// Access Prisma Access Remote Networks using an explicit caller-admitted SASE endpoint.
    #[cfg(feature = "prisma-access-deployment")]
    pub fn remote_networks_at(
        &self,
        endpoint: Endpoint,
    ) -> Result<deployment::RemoteNetworksClient> {
        let scoped = self.client.with_endpoint(endpoint)?;
        Ok(deployment::RemoteNetworksClient::from_validated(scoped))
    }

    /// Access Prisma Access Service Connections (`/config/deployment/v1/service-connections`).
    #[cfg(feature = "prisma-access-deployment")]
    pub fn service_connections(&self) -> deployment::ServiceConnectionsClient {
        deployment::ServiceConnectionsClient::from_validated(self.client.clone())
    }

    /// Access Prisma Access Bandwidth Allocations (`/config/deployment/v1/bandwidth-allocations`).
    #[cfg(feature = "prisma-access-deployment")]
    pub fn bandwidth_allocations(&self) -> deployment::BandwidthAllocationsClient {
        deployment::BandwidthAllocationsClient::from_validated(self.client.clone())
    }

    /// Access Prisma Access singleton BGP Routing settings (`/config/deployment/v1/bgp-routing`).
    #[cfg(feature = "prisma-access-deployment")]
    pub fn bgp_routing(&self) -> deployment::BgpRoutingClient {
        deployment::BgpRoutingClient::from_validated(self.client.clone())
    }

    /// Access Prisma Access Internal DNS Servers (`/config/deployment/v1/internal-dns-servers`).
    #[cfg(feature = "prisma-access-deployment")]
    pub fn internal_dns_servers(&self) -> deployment::InternalDnsServersClient {
        deployment::InternalDnsServersClient::from_validated(self.client.clone())
    }

    /// Access Prisma Access Network Locations (`/config/deployment/v1/locations`, read-only).
    #[cfg(feature = "prisma-access-deployment")]
    pub fn network_locations(&self) -> deployment::NetworkLocationsClient {
        deployment::NetworkLocationsClient::from_validated(self.client.clone())
    }

    /// Access singleton Prisma Access Shared Infrastructure Settings
    /// (`/config/deployment/v1/shared-infrastructure-settings`).
    #[cfg(feature = "prisma-access-deployment")]
    pub fn shared_infrastructure_settings(&self) -> deployment::SharedInfrastructureSettingsClient {
        deployment::SharedInfrastructureSettingsClient::from_validated(self.client.clone())
    }

    /// Access Prisma Access Insights Alerts and generic Insights v3.0 query client.
    #[cfg(feature = "prisma-access-insights")]
    pub fn alerts(&self) -> insights::AlertsClient {
        insights::AlertsClient::from_validated(
            self.client.clone(),
            self.region.clone(),
            self.tenant_id.clone(),
        )
    }

    /// Access GlobalProtect Agent Profiles (`/config/mobile-agent/v1/agent-profiles`).
    #[cfg(feature = "prisma-access-mobile-agent")]
    pub fn agent_profiles(&self) -> mobile_agent::AgentProfilesClient {
        mobile_agent::AgentProfilesClient::from_validated(self.client.clone())
    }

    /// Access read-only GlobalProtect Agent Versions (`/config/mobile-agent/v1/agent-versions`).
    #[cfg(feature = "prisma-access-mobile-agent")]
    pub fn agent_versions(&self) -> mobile_agent::AgentVersionsClient {
        mobile_agent::AgentVersionsClient::from_validated(self.client.clone())
    }

    /// Access GlobalProtect Authentication Settings (`/config/mobile-agent/v1/authentication-settings`).
    #[cfg(feature = "prisma-access-mobile-agent")]
    pub fn auth_settings(&self) -> mobile_agent::AuthSettingsClient {
        mobile_agent::AuthSettingsClient::from_validated(self.client.clone())
    }

    /// Access GlobalProtect Forwarding Profiles (`/config/mobile-agent/v1/forwarding-profiles`).
    #[cfg(feature = "prisma-access-mobile-agent")]
    pub fn forwarding_profiles(&self) -> mobile_agent::ForwardingProfilesClient {
        mobile_agent::ForwardingProfilesClient::from_validated(self.client.clone())
    }

    /// Access GlobalProtect Forwarding Profile Destinations (`/config/mobile-agent/v1/forwarding-profile-destinations`).
    #[cfg(feature = "prisma-access-mobile-agent")]
    pub fn forwarding_profile_destinations(
        &self,
    ) -> mobile_agent::ForwardingProfileDestinationsClient {
        mobile_agent::ForwardingProfileDestinationsClient::from_validated(self.client.clone())
    }

    /// Access GlobalProtect Forwarding Profile Regional and Custom Proxies.
    #[cfg(feature = "prisma-access-mobile-agent")]
    pub fn forwarding_profile_regional_and_custom_proxies(
        &self,
    ) -> mobile_agent::ForwardingProfileRegionalAndCustomProxiesClient {
        mobile_agent::ForwardingProfileRegionalAndCustomProxiesClient::from_validated(
            self.client.clone(),
        )
    }

    /// Access GlobalProtect Forwarding Profile Source Applications.
    #[cfg(feature = "prisma-access-mobile-agent")]
    pub fn forwarding_profile_source_applications(
        &self,
    ) -> mobile_agent::ForwardingProfileSourceApplicationsClient {
        mobile_agent::ForwardingProfileSourceApplicationsClient::from_validated(self.client.clone())
    }

    /// Access GlobalProtect Forwarding Profile User Locations.
    #[cfg(feature = "prisma-access-mobile-agent")]
    pub fn forwarding_profile_user_locations(
        &self,
    ) -> mobile_agent::ForwardingProfileUserLocationsClient {
        mobile_agent::ForwardingProfileUserLocationsClient::from_validated(self.client.clone())
    }

    /// Access singleton GlobalProtect Global Settings (`/config/mobile-agent/v1/global-settings`).
    #[cfg(feature = "prisma-access-mobile-agent")]
    pub fn global_settings(&self) -> mobile_agent::GlobalSettingsClient {
        mobile_agent::GlobalSettingsClient::from_validated(self.client.clone())
    }

    /// Access GlobalProtect Infrastructure Settings (`/config/mobile-agent/v1/infrastructure-settings`).
    #[cfg(feature = "prisma-access-mobile-agent")]
    pub fn infrastructure_settings(&self) -> mobile_agent::InfrastructureSettingsClient {
        mobile_agent::InfrastructureSettingsClient::from_validated(self.client.clone())
    }

    /// Access GlobalProtect Tunnel Profiles (`/config/mobile-agent/v1/tunnel-profiles`).
    #[cfg(feature = "prisma-access-mobile-agent")]
    pub fn tunnel_profiles(&self) -> mobile_agent::TunnelProfilesClient {
        mobile_agent::TunnelProfilesClient::from_validated(self.client.clone())
    }

    /// Access Prisma Access Mobile Users locations (`/sse/config/v1/mobile-agent/locations`).
    ///
    /// Requires explicit SASE endpoint opt-in via [`Self::with_sase_endpoint`] or
    /// [`Self::with_sase_client`]; otherwise returns [`crate::ErrorKind::Configuration`].
    #[cfg(feature = "prisma-access-mobile-agent")]
    pub fn mobile_users_locations(&self) -> Result<mobile_agent::MobileUsersLocationsClient> {
        let sase = self
            .sase_client
            .as_ref()
            .ok_or_else(|| crate::Error::new(crate::ErrorKind::Configuration))?;
        Ok(mobile_agent::MobileUsersLocationsClient::from_validated(
            sase.clone(),
        ))
    }

    /// Access Prisma Access Mobile Users locations using an explicit caller-admitted SASE endpoint.
    #[cfg(feature = "prisma-access-mobile-agent")]
    pub fn mobile_users_locations_at(
        &self,
        endpoint: Endpoint,
    ) -> Result<mobile_agent::MobileUsersLocationsClient> {
        let scoped = self.client.with_endpoint(endpoint)?;
        Ok(mobile_agent::MobileUsersLocationsClient::from_validated(
            scoped,
        ))
    }

    /// Access Prisma Access GlobalProtect Mobile Users enablement
    /// (`/sse/config/v1/mobile-agent/enable`).
    ///
    /// Requires explicit SASE endpoint opt-in via [`Self::with_sase_endpoint`] or
    /// [`Self::with_sase_client`]; otherwise returns [`crate::ErrorKind::Configuration`].
    #[cfg(feature = "prisma-access-mobile-agent")]
    pub fn mobile_users_enable(&self) -> Result<mobile_agent::MobileUsersEnableClient> {
        let sase = self
            .sase_client
            .as_ref()
            .ok_or_else(|| crate::Error::new(crate::ErrorKind::Configuration))?;
        Ok(mobile_agent::MobileUsersEnableClient::from_validated(
            sase.clone(),
        ))
    }

    /// Access Prisma Access GlobalProtect Mobile Users enablement using an explicit
    /// caller-admitted SASE endpoint.
    #[cfg(feature = "prisma-access-mobile-agent")]
    pub fn mobile_users_enable_at(
        &self,
        endpoint: Endpoint,
    ) -> Result<mobile_agent::MobileUsersEnableClient> {
        let scoped = self.client.with_endpoint(endpoint)?;
        Ok(mobile_agent::MobileUsersEnableClient::from_validated(
            scoped,
        ))
    }

    /// Access Prisma Access ZTNA Connector v2.0 (`/sse/connector/v2.0/api`).
    ///
    /// Requires explicit SASE endpoint opt-in via [`Self::with_sase_endpoint`] or
    /// [`Self::with_sase_client`]; otherwise returns [`crate::ErrorKind::Configuration`].
    #[cfg(feature = "prisma-access-ztna")]
    pub fn ztna(&self) -> Result<ztna::ZtnaClient> {
        let sase = self
            .sase_client
            .as_ref()
            .ok_or_else(|| crate::Error::new(crate::ErrorKind::Configuration))?;
        Ok(ztna::ZtnaClient::from_validated(
            sase.clone(),
            Some(self.region.clone()),
        ))
    }

    /// Access Prisma Access ZTNA Connector v2.0 using an explicit caller-admitted SASE endpoint.
    #[cfg(feature = "prisma-access-ztna")]
    pub fn ztna_at(&self, endpoint: Endpoint) -> Result<ztna::ZtnaClient> {
        let scoped = self.client.with_endpoint(endpoint)?;
        Ok(ztna::ZtnaClient::from_validated(
            scoped,
            Some(self.region.clone()),
        ))
    }

    /// Access Prisma Access ADEM Telemetry v2 (`/adem/telemetry/v2`).
    ///
    /// Requires explicit SASE endpoint opt-in via [`Self::with_sase_endpoint`] or
    /// [`Self::with_sase_client`]; otherwise returns [`crate::ErrorKind::Configuration`].
    #[cfg(feature = "prisma-access-adem")]
    pub fn adem(&self) -> Result<adem::AdemClient> {
        let sase = self
            .sase_client
            .as_ref()
            .ok_or_else(|| crate::Error::new(crate::ErrorKind::Configuration))?;
        Ok(adem::AdemClient::from_validated(
            sase.clone(),
            self.tenant_id.clone(),
        ))
    }

    /// Access Prisma Access ADEM Telemetry v2 using an explicit caller-admitted SASE endpoint.
    #[cfg(feature = "prisma-access-adem")]
    pub fn adem_at(&self, endpoint: Endpoint) -> Result<adem::AdemClient> {
        let scoped = self.client.with_endpoint(endpoint)?;
        Ok(adem::AdemClient::from_validated(
            scoped,
            self.tenant_id.clone(),
        ))
    }

    /// Access Prisma Access Browser Management Console API (`/seb-api/v1`).
    ///
    /// Requires explicit SASE endpoint opt-in via [`Self::with_sase_endpoint`] or
    /// [`Self::with_sase_client`]; otherwise returns [`crate::ErrorKind::Configuration`].
    #[cfg(feature = "prisma-browser")]
    pub fn browser(&self) -> Result<crate::prisma_browser::PrismaBrowserClient> {
        let sase = self
            .sase_client
            .as_ref()
            .ok_or_else(|| crate::Error::new(crate::ErrorKind::Configuration))?;
        crate::prisma_browser::PrismaBrowserClient::new(sase.clone())
    }

    /// Access Prisma Access Browser Management Console API using an explicit caller-admitted SASE endpoint.
    #[cfg(feature = "prisma-browser")]
    pub fn browser_at(
        &self,
        endpoint: Endpoint,
    ) -> Result<crate::prisma_browser::PrismaBrowserClient> {
        let scoped = self.client.with_endpoint(endpoint)?;
        crate::prisma_browser::PrismaBrowserClient::new(scoped)
    }
}
