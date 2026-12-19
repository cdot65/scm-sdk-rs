//! Strata Cloud Manager configuration, operations, and incidents parent namespace.
//!
//! Covers shared SCM domains (`operations`, `setup`, `objects`, `security`,
//! `identity`, `network`, `incidents`) used across both Prisma Access and NGFW
//! deployments.

#[cfg(any(
    feature = "strata-operations",
    feature = "strata-setup",
    feature = "strata-objects",
    feature = "strata-security",
    feature = "strata-identity",
    feature = "strata-network",
    feature = "strata-incidents"
))]
pub use crate::scm_config::{
    Container, DEFAULT_SASE_ENDPOINT, DEFAULT_STRATA_ENDPOINT, DEFAULT_STRATA_INSIGHTS_ENDPOINT,
    DEFAULT_STRATA_REGION, DEFAULT_STRATA_TOKEN_ENDPOINT, HEADER_PANW_REGION, HEADER_PRISMA_TENANT,
    JobPollOptions, ListOptions, ListPage, MoveDestination, RuleMoveRequest, Rulebase,
};

#[cfg(feature = "strata-identity")]
pub mod identity;
#[cfg(all(not(feature = "strata-identity"), feature = "models-strata-identity"))]
pub mod identity {
    //! Native typed models for Strata Identity services.
    pub mod models {
        pub use crate::models::strata_identity::*;
    }
}

#[cfg(feature = "strata-incidents")]
pub mod incidents;
#[cfg(all(not(feature = "strata-incidents"), feature = "models-strata-incidents"))]
pub mod incidents {
    //! Native typed models for Strata Incidents services.
    pub mod models {
        pub use crate::models::strata_incidents::*;
    }
}

#[cfg(feature = "strata-network")]
pub mod network;
#[cfg(all(not(feature = "strata-network"), feature = "models-strata-network"))]
pub mod network {
    //! Native typed models for Strata Network services.
    pub mod models {
        pub use crate::models::strata_network::*;
    }
}

#[cfg(feature = "strata-objects")]
pub mod objects;
#[cfg(all(not(feature = "strata-objects"), feature = "models-strata-objects"))]
pub mod objects {
    //! Native typed models for Strata Objects services.
    pub mod models {
        pub use crate::models::strata_objects::*;
    }
}

pub mod operations;

#[cfg(feature = "strata-security")]
pub mod security;
#[cfg(all(not(feature = "strata-security"), feature = "models-strata-security"))]
pub mod security {
    //! Native typed models for Strata Security services.
    pub mod models {
        pub use crate::models::strata_security::*;
    }
}

#[cfg(feature = "strata-setup")]
pub mod setup;
#[cfg(all(not(feature = "strata-setup"), feature = "models-strata-setup"))]
pub mod setup {
    //! Native typed models for Strata Setup services.
    pub mod models {
        pub use crate::models::strata_setup::*;
    }
}

#[cfg(any(
    feature = "strata-operations",
    feature = "strata-setup",
    feature = "strata-objects",
    feature = "strata-security",
    feature = "strata-identity",
    feature = "strata-network",
    feature = "strata-incidents"
))]
use crate::{Client, Result};

/// Parent-level Strata Cloud Manager client facade.
///
/// Accepts either OAuth2 client-credentials (`AuthContext` against
/// [`DEFAULT_STRATA_TOKEN_ENDPOINT`]) or a caller-managed stateless bearer token
/// ([`crate::ClientBuilder::bearer_token`]).
#[cfg(any(
    feature = "strata-operations",
    feature = "strata-setup",
    feature = "strata-objects",
    feature = "strata-security",
    feature = "strata-identity",
    feature = "strata-network",
    feature = "strata-incidents"
))]
#[derive(Clone)]
pub struct StrataClient {
    client: Client,
    region: String,
    tenant_id: Option<String>,
}

#[cfg(any(
    feature = "strata-operations",
    feature = "strata-setup",
    feature = "strata-objects",
    feature = "strata-security",
    feature = "strata-identity",
    feature = "strata-network",
    feature = "strata-incidents"
))]
impl std::fmt::Debug for StrataClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StrataClient")
            .field("endpoint", self.client.endpoint())
            .field("region", &self.region)
            .field("has_tenant_id", &self.tenant_id.is_some())
            .finish_non_exhaustive()
    }
}

#[cfg(any(
    feature = "strata-operations",
    feature = "strata-setup",
    feature = "strata-objects",
    feature = "strata-security",
    feature = "strata-identity",
    feature = "strata-network",
    feature = "strata-incidents"
))]
impl StrataClient {
    /// Construct a Strata Cloud Manager client bound to the caller's endpoint and auth.
    ///
    /// Automatically derives `tenant_id` from [`Client::oauth_context`] when OAuth2 is used.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        let tenant_id = client.oauth_context().map(|ctx| ctx.tsg_id().to_owned());
        Ok(Self {
            client,
            region: DEFAULT_STRATA_REGION.to_owned(),
            tenant_id,
        })
    }

    /// Set the `X-PANW-Region` routing header used by Incidents requests (default: `"americas"`).
    pub fn with_region(mut self, region: impl Into<String>) -> Result<Self> {
        let region = region.into();
        crate::scm_config::validate_region(&region)?;
        self.region = region;
        Ok(self)
    }

    /// Override or supply the numeric TSG ID sent in `prisma-tenant` headers.
    pub fn with_tenant_id(mut self, tsg_id: impl Into<String>) -> Result<Self> {
        let tsg_id = tsg_id.into();
        crate::scm_config::validate_tenant_id(&tsg_id)?;
        self.tenant_id = Some(tsg_id);
        Ok(self)
    }

    /// Borrow the underlying Strata API client.
    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Active `X-PANW-Region` header value.
    pub fn region(&self) -> &str {
        &self.region
    }

    /// Active numeric TSG ID used for `prisma-tenant` headers, if known.
    pub fn tenant_id(&self) -> Option<&str> {
        self.tenant_id.as_deref()
    }

    /// Access Strata commit and job status operations.
    #[cfg(feature = "strata-operations")]
    pub fn operations(&self) -> operations::OperationsClient {
        operations::OperationsClient::from_client(self.client.clone())
    }

    /// Push candidate configuration changes (`POST /config/operations/v1/config-versions/candidate:push`).
    ///
    /// Non-replayable mutation: ambiguous post-send failures retain [`crate::RemoteOutcome::Unknown`].
    #[cfg(feature = "strata-operations")]
    pub async fn commit(
        &self,
        request: &operations::models::candidate_push::CandidatePushRequestModel,
        options: Option<&crate::RequestOptions>,
    ) -> Result<operations::models::candidate_push::CandidatePushResponseModel> {
        self.operations().commit(request, options).await
    }

    /// Push candidate configuration changes and wait for the resulting job to reach `"FIN"`.
    #[cfg(feature = "strata-operations")]
    pub async fn commit_and_wait(
        &self,
        request: &operations::models::candidate_push::CandidatePushRequestModel,
        poll: &JobPollOptions,
        options: Option<&crate::RequestOptions>,
    ) -> Result<(
        operations::models::candidate_push::CandidatePushResponseModel,
        Option<operations::models::jobs::JobStatusResponse>,
    )> {
        self.operations()
            .commit_and_wait(request, poll, options)
            .await
    }

    /// List SCM configuration jobs (`GET /config/operations/v1/jobs`), optionally filtering by `parent_id`.
    #[cfg(feature = "strata-operations")]
    pub async fn list_jobs(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
        parent_id: Option<&str>,
        options: Option<&crate::RequestOptions>,
    ) -> Result<operations::models::jobs::JobListResponse> {
        self.operations()
            .list_jobs(limit, offset, parent_id, options)
            .await
    }

    /// Fetch the current status of an SCM job (`GET /config/operations/v1/jobs/{job_id}`).
    #[cfg(feature = "strata-operations")]
    pub async fn get_job_status(
        &self,
        job_id: &str,
        options: Option<&crate::RequestOptions>,
    ) -> Result<operations::models::jobs::JobStatusResponse> {
        self.operations().get_job_status(job_id, options).await
    }

    /// Poll an SCM job until `status_str == "FIN"`, respecting `poll` timeout and session cancellation.
    #[cfg(feature = "strata-operations")]
    pub async fn wait_for_job(
        &self,
        job_id: &str,
        poll: &JobPollOptions,
        options: Option<&crate::RequestOptions>,
    ) -> Result<operations::models::jobs::JobStatusResponse> {
        self.operations().wait_for_job(job_id, poll, options).await
    }

    /// Access Strata Local Config versions and bounded XML downloads (`/operations/v1/local-config`).
    #[cfg(feature = "strata-operations")]
    pub fn local_config(&self) -> operations::LocalConfigClient {
        operations::LocalConfigClient::from_client(self.client.clone())
    }

    /// Access Strata Device Operations jobs (`/operations/v1`).
    #[cfg(feature = "strata-operations")]
    pub fn device_operations(&self) -> operations::DeviceOperationsClient {
        operations::DeviceOperationsClient::from_client(self.client.clone())
    }

    /// Access Strata Setup Devices (`/config/setup/v1/devices`).
    #[cfg(feature = "strata-setup")]
    pub fn devices(&self) -> setup::DeviceClient {
        setup::DeviceClient::from_validated(self.client.clone())
    }

    /// Access Strata Setup Folders (`/config/setup/v1/folders`).
    #[cfg(feature = "strata-setup")]
    pub fn folders(&self) -> setup::FolderClient {
        setup::FolderClient::from_validated(self.client.clone())
    }

    /// Access Strata Setup Labels (`/config/setup/v1/labels`).
    #[cfg(feature = "strata-setup")]
    pub fn labels(&self) -> setup::LabelClient {
        setup::LabelClient::from_validated(self.client.clone())
    }

    /// Access Strata Setup Snippets (`/config/setup/v1/snippets`).
    #[cfg(feature = "strata-setup")]
    pub fn snippets(&self) -> setup::SnippetClient {
        setup::SnippetClient::from_validated(self.client.clone())
    }

    /// Access Strata Setup Variables (`/config/setup/v1/variables`).
    #[cfg(feature = "strata-setup")]
    pub fn variables(&self) -> setup::VariableClient {
        setup::VariableClient::from_validated(self.client.clone())
    }

    /// Access Strata Unified Incident Framework (`/incidents/v1`).
    #[cfg(feature = "strata-incidents")]
    pub fn incidents(&self) -> incidents::IncidentsClient {
        incidents::IncidentsClient::from_validated(
            self.client.clone(),
            self.region.clone(),
            self.tenant_id.clone(),
        )
    }

    /// Access Strata Addresses (`/config/objects/v1/addresses`).
    #[cfg(feature = "strata-objects")]
    pub fn addresses(&self) -> objects::AddressClient {
        objects::AddressClient::from_validated(self.client.clone())
    }

    /// Access Strata Address Groups (`/config/objects/v1/address-groups`).
    #[cfg(feature = "strata-objects")]
    pub fn address_groups(&self) -> objects::AddressGroupClient {
        objects::AddressGroupClient::from_validated(self.client.clone())
    }

    /// Access Strata Custom Applications (`/config/objects/v1/applications`).
    #[cfg(feature = "strata-objects")]
    pub fn applications(&self) -> objects::ApplicationClient {
        objects::ApplicationClient::from_validated(self.client.clone())
    }

    /// Access Strata Application Filters (`/config/objects/v1/application-filters`).
    #[cfg(feature = "strata-objects")]
    pub fn application_filters(&self) -> objects::ApplicationFiltersClient {
        objects::ApplicationFiltersClient::from_validated(self.client.clone())
    }

    /// Access Strata Application Groups (`/config/objects/v1/application-groups`).
    #[cfg(feature = "strata-objects")]
    pub fn application_groups(&self) -> objects::ApplicationGroupClient {
        objects::ApplicationGroupClient::from_validated(self.client.clone())
    }

    /// Access Strata Auto Tag Actions (`/config/objects/v1/auto-tag-actions`).
    #[cfg(feature = "strata-objects")]
    pub fn auto_tag_actions(&self) -> objects::AutoTagActionsClient {
        objects::AutoTagActionsClient::from_validated(self.client.clone())
    }

    /// Access Strata Dynamic User Groups (`/config/objects/v1/dynamic-user-groups`).
    #[cfg(feature = "strata-objects")]
    pub fn dynamic_user_groups(&self) -> objects::DynamicUserGroupClient {
        objects::DynamicUserGroupClient::from_validated(self.client.clone())
    }

    /// Access Strata External Dynamic Lists (`/config/objects/v1/external-dynamic-lists`).
    #[cfg(feature = "strata-objects")]
    pub fn external_dynamic_lists(&self) -> objects::ExternalDynamicListsClient {
        objects::ExternalDynamicListsClient::from_validated(self.client.clone())
    }

    /// Access Strata HIP Objects (`/config/objects/v1/hip-objects`).
    #[cfg(feature = "strata-objects")]
    pub fn hip_objects(&self) -> objects::HipObjectClient {
        objects::HipObjectClient::from_validated(self.client.clone())
    }

    /// Access Strata HIP Profiles (`/config/objects/v1/hip-profiles`).
    #[cfg(feature = "strata-objects")]
    pub fn hip_profiles(&self) -> objects::HipProfileClient {
        objects::HipProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata HTTP Server Profiles (`/config/objects/v1/http-server-profiles`).
    #[cfg(feature = "strata-objects")]
    pub fn http_server_profiles(&self) -> objects::HttpServerProfileClient {
        objects::HttpServerProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata Log Forwarding Profiles (`/config/objects/v1/log-forwarding-profiles`).
    #[cfg(feature = "strata-objects")]
    pub fn log_forwarding_profiles(&self) -> objects::LogForwardingProfileClient {
        objects::LogForwardingProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata Quarantined Devices (`/config/objects/v1/quarantined-devices`).
    #[cfg(feature = "strata-objects")]
    pub fn quarantined_devices(&self) -> objects::QuarantinedDevicesClient {
        objects::QuarantinedDevicesClient::from_validated(self.client.clone())
    }

    /// Access Strata Regions (`/config/objects/v1/regions`).
    #[cfg(feature = "strata-objects")]
    pub fn regions(&self) -> objects::RegionClient {
        objects::RegionClient::from_validated(self.client.clone())
    }

    /// Access Strata Schedules (`/config/objects/v1/schedules`).
    #[cfg(feature = "strata-objects")]
    pub fn schedules(&self) -> objects::ScheduleClient {
        objects::ScheduleClient::from_validated(self.client.clone())
    }

    /// Access Strata Services (`/config/objects/v1/services`).
    #[cfg(feature = "strata-objects")]
    pub fn services(&self) -> objects::ServiceClient {
        objects::ServiceClient::from_validated(self.client.clone())
    }

    /// Access Strata Service Groups (`/config/objects/v1/service-groups`).
    #[cfg(feature = "strata-objects")]
    pub fn service_groups(&self) -> objects::ServiceGroupClient {
        objects::ServiceGroupClient::from_validated(self.client.clone())
    }

    /// Access Strata Syslog Server Profiles (`/config/objects/v1/syslog-server-profiles`).
    #[cfg(feature = "strata-objects")]
    pub fn syslog_server_profiles(&self) -> objects::SyslogServerProfileClient {
        objects::SyslogServerProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata Tags (`/config/objects/v1/tags`).
    #[cfg(feature = "strata-objects")]
    pub fn tags(&self) -> objects::TagClient {
        objects::TagClient::from_validated(self.client.clone())
    }

    /// Access Strata Security Rules (`/config/security/v1/security-rules`).
    #[cfg(feature = "strata-security")]
    pub fn security_rules(&self) -> security::SecurityRuleClient {
        security::SecurityRuleClient::from_validated(self.client.clone())
    }

    /// Access Strata Decryption Rules (`/config/security/v1/decryption-rules`).
    #[cfg(feature = "strata-security")]
    pub fn decryption_rules(&self) -> security::DecryptionRuleClient {
        security::DecryptionRuleClient::from_validated(self.client.clone())
    }

    /// Access Strata App Override Rules (`/config/security/v1/app-override-rules`).
    #[cfg(feature = "strata-security")]
    pub fn app_override_rules(&self) -> security::AppOverrideRuleClient {
        security::AppOverrideRuleClient::from_validated(self.client.clone())
    }

    /// Access Strata Authentication Rules (`/config/identity/v1/authentication-rules`).
    #[cfg(feature = "strata-security")]
    pub fn authentication_rules(&self) -> security::AuthenticationRuleClient {
        security::AuthenticationRuleClient::from_validated(self.client.clone())
    }

    /// Access Strata Anti-Spyware Profiles (`/config/security/v1/anti-spyware-profiles`).
    #[cfg(feature = "strata-security")]
    pub fn anti_spyware_profiles(&self) -> security::AntiSpywareProfileClient {
        security::AntiSpywareProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata Decryption Profiles (`/config/security/v1/decryption-profiles`).
    #[cfg(feature = "strata-security")]
    pub fn decryption_profiles(&self) -> security::DecryptionProfileClient {
        security::DecryptionProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata DNS Security Profiles (`/config/security/v1/dns-security-profiles`).
    #[cfg(feature = "strata-security")]
    pub fn dns_security_profiles(&self) -> security::DnsSecurityProfileClient {
        security::DnsSecurityProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata File Blocking Profiles (`/config/security/v1/file-blocking-profiles`).
    #[cfg(feature = "strata-security")]
    pub fn file_blocking_profiles(&self) -> security::FileBlockingProfileClient {
        security::FileBlockingProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata URL Access Profiles (`/config/security/v1/url-access-profiles`).
    #[cfg(feature = "strata-security")]
    pub fn url_access_profiles(&self) -> security::UrlAccessProfileClient {
        security::UrlAccessProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata Custom URL Categories (`/config/security/v1/url-categories`).
    #[cfg(feature = "strata-security")]
    pub fn url_categories(&self) -> security::UrlCategoriesClient {
        security::UrlCategoriesClient::from_validated(self.client.clone())
    }

    /// Access Strata Vulnerability Protection Profiles (`/config/security/v1/vulnerability-protection-profiles`).
    #[cfg(feature = "strata-security")]
    pub fn vulnerability_protection_profiles(
        &self,
    ) -> security::VulnerabilityProtectionProfileClient {
        security::VulnerabilityProtectionProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata WildFire Antivirus Profiles (`/config/security/v1/wildfire-anti-virus-profiles`).
    #[cfg(feature = "strata-security")]
    pub fn wildfire_antivirus_profiles(&self) -> security::WildfireAntivirusProfileClient {
        security::WildfireAntivirusProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata Authentication Profiles (`/config/identity/v1/authentication-profiles`).
    #[cfg(feature = "strata-identity")]
    pub fn authentication_profiles(&self) -> identity::AuthenticationProfileClient {
        identity::AuthenticationProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata Kerberos Server Profiles (`/config/identity/v1/kerberos-server-profiles`).
    #[cfg(feature = "strata-identity")]
    pub fn kerberos_server_profiles(&self) -> identity::KerberosServerProfileClient {
        identity::KerberosServerProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata LDAP Server Profiles (`/config/identity/v1/ldap-server-profiles`).
    #[cfg(feature = "strata-identity")]
    pub fn ldap_server_profiles(&self) -> identity::LdapServerProfileClient {
        identity::LdapServerProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata RADIUS Server Profiles (`/config/identity/v1/radius-server-profiles`).
    #[cfg(feature = "strata-identity")]
    pub fn radius_server_profiles(&self) -> identity::RadiusServerProfileClient {
        identity::RadiusServerProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata SAML Server Profiles (`/config/identity/v1/saml-server-profiles`).
    #[cfg(feature = "strata-identity")]
    pub fn saml_server_profiles(&self) -> identity::SamlServerProfileClient {
        identity::SamlServerProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata TACACS+ Server Profiles (`/config/identity/v1/tacacs-server-profiles`).
    #[cfg(feature = "strata-identity")]
    pub fn tacacs_server_profiles(&self) -> identity::TacacsServerProfileClient {
        identity::TacacsServerProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata IKE Crypto Profiles (`/config/network/v1/ike-crypto-profiles`).
    #[cfg(feature = "strata-network")]
    pub fn ike_crypto_profiles(&self) -> network::IkeCryptoProfileClient {
        network::IkeCryptoProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata IKE Gateways (`/config/network/v1/ike-gateways`).
    #[cfg(feature = "strata-network")]
    pub fn ike_gateways(&self) -> network::IkeGatewayClient {
        network::IkeGatewayClient::from_validated(self.client.clone())
    }

    /// Access Strata IPsec Crypto Profiles (`/config/network/v1/ipsec-crypto-profiles`).
    #[cfg(feature = "strata-network")]
    pub fn ipsec_crypto_profiles(&self) -> network::IpsecCryptoProfileClient {
        network::IpsecCryptoProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata IPsec Tunnels (`/config/network/v1/ipsec-tunnels`).
    #[cfg(feature = "strata-network")]
    pub fn ipsec_tunnels(&self) -> network::IpsecTunnelClient {
        network::IpsecTunnelClient::from_validated(self.client.clone())
    }

    /// Access Strata Security Zones (`/config/network/v1/zones`).
    #[cfg(feature = "strata-network")]
    pub fn security_zones(&self) -> network::SecurityZoneClient {
        network::SecurityZoneClient::from_validated(self.client.clone())
    }

    /// Access Strata Zone Protection Profiles (`/config/network/v1/zone-protection-profiles`).
    #[cfg(feature = "strata-network")]
    pub fn zone_protection_profiles(&self) -> network::ZoneProtectionProfileClient {
        network::ZoneProtectionProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata QoS Profiles (`/config/network/v1/qos-profiles`).
    #[cfg(feature = "strata-network")]
    pub fn qos_profiles(&self) -> network::QosProfileClient {
        network::QosProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata QoS Policy Rules (`/config/network/v1/qos-policy-rules`).
    #[cfg(feature = "strata-network")]
    pub fn qos_rules(&self) -> network::QosRuleClient {
        network::QosRuleClient::from_validated(self.client.clone())
    }

    /// Access Strata DNS Proxies (`/config/network/v1/dns-proxies`).
    #[cfg(feature = "strata-network")]
    pub fn dns_proxies(&self) -> network::DnsProxyClient {
        network::DnsProxyClient::from_validated(self.client.clone())
    }

    /// Access Strata NAT Rules (`/config/network/v1/nat-rules`).
    #[cfg(feature = "strata-network")]
    pub fn nat_rules(&self) -> network::NatRuleClient {
        network::NatRuleClient::from_validated(self.client.clone())
    }

    /// Access Strata Policy-Based Forwarding Rules (`/config/network/v1/pbf-rules`).
    #[cfg(feature = "strata-network")]
    pub fn pbf_rules(&self) -> network::PbfRuleClient {
        network::PbfRuleClient::from_validated(self.client.clone())
    }

    /// Access Strata Aggregate Interfaces (`/config/network/v1/aggregate-interfaces`).
    #[cfg(feature = "strata-network")]
    pub fn aggregate_interfaces(&self) -> network::AggregateInterfaceClient {
        network::AggregateInterfaceClient::from_validated(self.client.clone())
    }

    /// Access Strata Ethernet Interfaces (`/config/network/v1/ethernet-interfaces`).
    #[cfg(feature = "strata-network")]
    pub fn ethernet_interfaces(&self) -> network::EthernetInterfaceClient {
        network::EthernetInterfaceClient::from_validated(self.client.clone())
    }

    /// Access Strata Layer 2 Subinterfaces (`/config/network/v1/layer2-subinterfaces`).
    #[cfg(feature = "strata-network")]
    pub fn layer2_subinterfaces(&self) -> network::Layer2SubinterfaceClient {
        network::Layer2SubinterfaceClient::from_validated(self.client.clone())
    }

    /// Access Strata Layer 3 Subinterfaces (`/config/network/v1/layer3-subinterfaces`).
    #[cfg(feature = "strata-network")]
    pub fn layer3_subinterfaces(&self) -> network::Layer3SubinterfaceClient {
        network::Layer3SubinterfaceClient::from_validated(self.client.clone())
    }

    /// Access Strata Loopback Interfaces (`/config/network/v1/loopback-interfaces`).
    #[cfg(feature = "strata-network")]
    pub fn loopback_interfaces(&self) -> network::LoopbackInterfaceClient {
        network::LoopbackInterfaceClient::from_validated(self.client.clone())
    }

    /// Access Strata Tunnel Interfaces (`/config/network/v1/tunnel-interfaces`).
    #[cfg(feature = "strata-network")]
    pub fn tunnel_interfaces(&self) -> network::TunnelInterfaceClient {
        network::TunnelInterfaceClient::from_validated(self.client.clone())
    }

    /// Access Strata VLAN Interfaces (`/config/network/v1/vlan-interfaces`).
    #[cfg(feature = "strata-network")]
    pub fn vlan_interfaces(&self) -> network::VlanInterfaceClient {
        network::VlanInterfaceClient::from_validated(self.client.clone())
    }

    /// Access Strata DHCP Interfaces (`/config/network/v1/dhcp-interfaces`).
    #[cfg(feature = "strata-network")]
    pub fn dhcp_interfaces(&self) -> network::DhcpInterfaceClient {
        network::DhcpInterfaceClient::from_validated(self.client.clone())
    }

    /// Access Strata Interface Management Profiles (`/config/network/v1/interface-management-profiles`).
    #[cfg(feature = "strata-network")]
    pub fn interface_management_profiles(&self) -> network::InterfaceManagementProfileClient {
        network::InterfaceManagementProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata Logical Routers (`/config/network/v1/logical-routers`).
    #[cfg(feature = "strata-network")]
    pub fn logical_routers(&self) -> network::LogicalRouterClient {
        network::LogicalRouterClient::from_validated(self.client.clone())
    }

    /// Access Strata BGP Address Family Profiles (`/config/network/v1/bgp-address-family-profiles`).
    #[cfg(feature = "strata-network")]
    pub fn bgp_address_family_profiles(&self) -> network::BgpAddressFamilyProfileClient {
        network::BgpAddressFamilyProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata BGP Authentication Profiles (`/config/network/v1/bgp-auth-profiles`).
    #[cfg(feature = "strata-network")]
    pub fn bgp_auth_profiles(&self) -> network::BgpAuthProfileClient {
        network::BgpAuthProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata BGP Filtering Profiles (`/config/network/v1/bgp-filtering-profiles`).
    #[cfg(feature = "strata-network")]
    pub fn bgp_filtering_profiles(&self) -> network::BgpFilteringProfileClient {
        network::BgpFilteringProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata BGP Redistribution Profiles (`/config/network/v1/bgp-redistribution-profiles`).
    #[cfg(feature = "strata-network")]
    pub fn bgp_redistribution_profiles(&self) -> network::BgpRedistributionProfileClient {
        network::BgpRedistributionProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata BGP Route Maps (`/config/network/v1/bgp-route-maps`).
    #[cfg(feature = "strata-network")]
    pub fn bgp_route_maps(&self) -> network::BgpRouteMapClient {
        network::BgpRouteMapClient::from_validated(self.client.clone())
    }

    /// Access Strata BGP Route Map Redistributions (`/config/network/v1/bgp-route-map-redistributions`).
    #[cfg(feature = "strata-network")]
    pub fn bgp_route_map_redistributions(&self) -> network::BgpRouteMapRedistributionClient {
        network::BgpRouteMapRedistributionClient::from_validated(self.client.clone())
    }

    /// Access Strata OSPF Authentication Profiles (`/config/network/v1/ospf-auth-profiles`).
    #[cfg(feature = "strata-network")]
    pub fn ospf_auth_profiles(&self) -> network::OspfAuthProfileClient {
        network::OspfAuthProfileClient::from_validated(self.client.clone())
    }

    /// Access Strata Route Access Lists (`/config/network/v1/route-access-lists`).
    #[cfg(feature = "strata-network")]
    pub fn route_access_lists(&self) -> network::RouteAccessListClient {
        network::RouteAccessListClient::from_validated(self.client.clone())
    }

    /// Access Strata Route Prefix Lists (`/config/network/v1/route-prefix-lists`).
    #[cfg(feature = "strata-network")]
    pub fn route_prefix_lists(&self) -> network::RoutePrefixListClient {
        network::RoutePrefixListClient::from_validated(self.client.clone())
    }
}
