//! Strata Cloud Manager Network configuration clients.
//!
//! Covers `scm.config.network.*` services from pinned `pan-scm-sdk 0.15.1` and
//! `pan.dev` `network-services` / `logical-routers` / `vr-routing-profiles`
//! OpenAPI contracts (Part 1: IKE/IPsec VPN, Zones, QoS, DNS Proxy, NAT, and PBF).

use crate::{
    Client, RequestOptions, Result,
    scm_config::{
        Container, ContainerPolicy, ListOptions, ListPage, RuleMoveRequest, Rulebase,
        crud_create_with_position, crud_delete, crud_fetch_by_name_with_position, crud_get,
        crud_list_all_flexible, crud_list_page_flexible, crud_move_rule, crud_update_with_position,
        strata_crud_client,
    },
};

/// Native typed models for Strata Network services.
pub mod models {
    pub use crate::models::strata_network::*;
}

use models::{
    dns_proxy::{DnsProxyCreateModel, DnsProxyResponseModel, DnsProxyUpdateModel},
    ike_crypto_profile::{
        IKECryptoProfileCreateModel, IKECryptoProfileResponseModel, IKECryptoProfileUpdateModel,
    },
    ike_gateway::{IKEGatewayCreateModel, IKEGatewayResponseModel, IKEGatewayUpdateModel},
    ipsec_crypto_profile::{
        IPsecCryptoProfileCreateModel, IPsecCryptoProfileResponseModel,
        IPsecCryptoProfileUpdateModel,
    },
    ipsec_tunnel::{IPsecTunnelCreateModel, IPsecTunnelResponseModel, IPsecTunnelUpdateModel},
    nat_rules::{NatRuleCreateModel, NatRuleResponseModel, NatRuleUpdateModel},
    pbf_rule::{PbfRuleCreateModel, PbfRuleResponseModel, PbfRuleUpdateModel},
    qos_profile::{QosProfileCreateModel, QosProfileResponseModel, QosProfileUpdateModel},
    qos_rule::{QosRuleCreateModel, QosRuleResponseModel, QosRuleUpdateModel},
    security_zone::{SecurityZoneCreateModel, SecurityZoneResponseModel, SecurityZoneUpdateModel},
    zone_protection_profile::{
        ZoneProtectionProfileCreateModel, ZoneProtectionProfileResponseModel,
        ZoneProtectionProfileUpdateModel,
    },
};

strata_crud_client! {
    /// Client for Strata IKE Crypto Profiles (`/config/network/v1/ike-crypto-profiles`).
    pub struct IkeCryptoProfileClient {
        endpoint: "/config/network/v1/ike-crypto-profiles",
        op_prefix: "strata.network.ike_crypto_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: IKECryptoProfileCreateModel,
        update: IKECryptoProfileUpdateModel,
        response: IKECryptoProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata IKE Gateways (`/config/network/v1/ike-gateways`).
    pub struct IkeGatewayClient {
        endpoint: "/config/network/v1/ike-gateways",
        op_prefix: "strata.network.ike_gateways",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: IKEGatewayCreateModel,
        update: IKEGatewayUpdateModel,
        response: IKEGatewayResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata IPsec Crypto Profiles (`/config/network/v1/ipsec-crypto-profiles`).
    pub struct IpsecCryptoProfileClient {
        endpoint: "/config/network/v1/ipsec-crypto-profiles",
        op_prefix: "strata.network.ipsec_crypto_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: IPsecCryptoProfileCreateModel,
        update: IPsecCryptoProfileUpdateModel,
        response: IPsecCryptoProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata IPsec Tunnels (`/config/network/v1/ipsec-tunnels`).
    pub struct IpsecTunnelClient {
        endpoint: "/config/network/v1/ipsec-tunnels",
        op_prefix: "strata.network.ipsec_tunnels",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: IPsecTunnelCreateModel,
        update: IPsecTunnelUpdateModel,
        response: IPsecTunnelResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Security Zones (`/config/network/v1/zones`).
    pub struct SecurityZoneClient {
        endpoint: "/config/network/v1/zones",
        op_prefix: "strata.network.security_zones",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: SecurityZoneCreateModel,
        update: SecurityZoneUpdateModel,
        response: SecurityZoneResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Zone Protection Profiles (`/config/network/v1/zone-protection-profiles`).
    pub struct ZoneProtectionProfileClient {
        endpoint: "/config/network/v1/zone-protection-profiles",
        op_prefix: "strata.network.zone_protection_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: ZoneProtectionProfileCreateModel,
        update: ZoneProtectionProfileUpdateModel,
        response: ZoneProtectionProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata QoS Profiles (`/config/network/v1/qos-profiles`).
    pub struct QosProfileClient {
        endpoint: "/config/network/v1/qos-profiles",
        op_prefix: "strata.network.qos_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: QosProfileCreateModel,
        update: QosProfileUpdateModel,
        response: QosProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata QoS Policy Rules (`/config/network/v1/qos-policy-rules`).
    pub struct QosRuleClient {
        endpoint: "/config/network/v1/qos-policy-rules",
        op_prefix: "strata.network.qos_rules",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: true,
        create: QosRuleCreateModel,
        update: QosRuleUpdateModel,
        response: QosRuleResponseModel,
    }
}

impl QosRuleClient {
    /// Reorder a QoS policy rule (`POST /config/network/v1/qos-policy-rules/{id}:move`).
    ///
    /// Validates `id` and move invariants locally before authentication or dispatch.
    pub async fn move_rule(
        &self,
        id: &str,
        request: &RuleMoveRequest,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        crud_move_rule(
            &self.client,
            "/config/network/v1/qos-policy-rules",
            "strata.network.qos_rules.move",
            id,
            request,
            options,
        )
        .await
    }
}

strata_crud_client! {
    /// Client for Strata DNS Proxies (`/config/network/v1/dns-proxies`).
    pub struct DnsProxyClient {
        endpoint: "/config/network/v1/dns-proxies",
        op_prefix: "strata.network.dns_proxies",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: DnsProxyCreateModel,
        update: DnsProxyUpdateModel,
        response: DnsProxyResponseModel,
    }
}

const NAT_RULES_ENDPOINT: &str = "/config/network/v1/nat-rules";

/// Client for Strata NAT Rules (`/config/network/v1/nat-rules`).
///
/// Mirrors the SCM NAT rule wire contract (`?position=pre|post` on create,
/// update, list, and fetch; `DELETE /{id}` without a position query parameter).
#[derive(Clone)]
pub struct NatRuleClient {
    client: Client,
}

impl std::fmt::Debug for NatRuleClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NatRuleClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl NatRuleClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Create a NAT rule (`POST /config/network/v1/nat-rules?position=pre|post`).
    ///
    /// Non-replayable write: ambiguous post-send failures retain [`crate::RemoteOutcome::Unknown`].
    pub async fn create(
        &self,
        request: &NatRuleCreateModel,
        rulebase: Rulebase,
        options: Option<&RequestOptions>,
    ) -> Result<NatRuleResponseModel> {
        crud_create_with_position(
            &self.client,
            NAT_RULES_ENDPOINT,
            "strata.network.nat_rules.create",
            request,
            rulebase,
            options,
        )
        .await
    }

    /// Retrieve a NAT rule by UUID (`GET /config/network/v1/nat-rules/{id}`).
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<NatRuleResponseModel> {
        crud_get(
            &self.client,
            NAT_RULES_ENDPOINT,
            "strata.network.nat_rules.get",
            id,
            options,
        )
        .await
    }

    /// Update a NAT rule (`PUT /config/network/v1/nat-rules/{id}?position=pre|post`, stripping `id`).
    pub async fn update(
        &self,
        id: &str,
        request: &NatRuleUpdateModel,
        rulebase: Rulebase,
        options: Option<&RequestOptions>,
    ) -> Result<NatRuleResponseModel> {
        crud_update_with_position(
            &self.client,
            NAT_RULES_ENDPOINT,
            "strata.network.nat_rules.update",
            id,
            request,
            rulebase,
            options,
        )
        .await
    }

    /// Delete a NAT rule (`DELETE /config/network/v1/nat-rules/{id}`). Never automatically replayed.
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        crud_delete(
            &self.client,
            NAT_RULES_ENDPOINT,
            "strata.network.nat_rules.delete",
            id,
            options,
        )
        .await
    }

    /// List a single page of NAT rules (defaults `position` to [`Rulebase::Pre`] if unset).
    pub async fn list(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListPage<NatRuleResponseModel>> {
        let mut normalized = query.clone();
        if normalized.position.is_none() {
            normalized.position = Some(Rulebase::Pre);
        }
        crud_list_page_flexible(
            &self.client,
            NAT_RULES_ENDPOINT,
            "strata.network.nat_rules.list",
            &normalized,
            ContainerPolicy::FolderSnippetDevice,
            true,
            options,
        )
        .await
    }

    /// Paginate through all NAT rules matching `query` (defaults `position` to [`Rulebase::Pre`]).
    pub async fn list_all(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<NatRuleResponseModel>> {
        let mut normalized = query.clone();
        if normalized.position.is_none() {
            normalized.position = Some(Rulebase::Pre);
        }
        crud_list_all_flexible(
            &self.client,
            NAT_RULES_ENDPOINT,
            "strata.network.nat_rules.list",
            &normalized,
            ContainerPolicy::FolderSnippetDevice,
            true,
            options,
        )
        .await
    }

    /// Fetch a single NAT rule by exact `name`, `container`, and `rulebase`.
    pub async fn fetch(
        &self,
        name: &str,
        container: &Container,
        rulebase: Rulebase,
        options: Option<&RequestOptions>,
    ) -> Result<Option<NatRuleResponseModel>> {
        crud_fetch_by_name_with_position(
            &self.client,
            NAT_RULES_ENDPOINT,
            "strata.network.nat_rules.fetch",
            name,
            container,
            ContainerPolicy::FolderSnippetDevice,
            rulebase,
            options,
        )
        .await
    }
}

strata_crud_client! {
    /// Client for Strata Policy-Based Forwarding Rules (`/config/network/v1/pbf-rules`).
    pub struct PbfRuleClient {
        endpoint: "/config/network/v1/pbf-rules",
        op_prefix: "strata.network.pbf_rules",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: PbfRuleCreateModel,
        update: PbfRuleUpdateModel,
        response: PbfRuleResponseModel,
    }
}
