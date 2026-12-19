//! Strata Cloud Manager Network configuration clients (all 30 services).
//!
//! Covers every `scm.config.network.*` service from pinned `pan-scm-sdk 0.15.1`
//! and `pan.dev` `network-services` / `logical-routers` / `vr-routing-profiles`
//! OpenAPI contracts (IKE/IPsec VPN, Zones, QoS, DNS Proxy, NAT, PBF,
//! interfaces, logical routers, BGP, OSPF, and route filters).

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
    aggregate_interface::{
        AggregateInterfaceCreateModel, AggregateInterfaceResponseModel,
        AggregateInterfaceUpdateModel,
    },
    bgp_address_family_profile::{
        BgpAddressFamilyProfileCreateModel, BgpAddressFamilyProfileResponseModel,
        BgpAddressFamilyProfileUpdateModel,
    },
    bgp_auth_profile::{
        BgpAuthProfileCreateModel, BgpAuthProfileResponseModel, BgpAuthProfileUpdateModel,
    },
    bgp_filtering_profile::{
        BgpFilteringProfileCreateModel, BgpFilteringProfileResponseModel,
        BgpFilteringProfileUpdateModel,
    },
    bgp_redistribution_profile::{
        BgpRedistributionProfileCreateModel, BgpRedistributionProfileResponseModel,
        BgpRedistributionProfileUpdateModel,
    },
    bgp_route_map::{BgpRouteMapCreateModel, BgpRouteMapResponseModel, BgpRouteMapUpdateModel},
    bgp_route_map_redistribution::{
        BgpRouteMapRedistributionCreateModel, BgpRouteMapRedistributionResponseModel,
        BgpRouteMapRedistributionUpdateModel,
    },
    dhcp_interface::{
        DhcpInterfaceCreateModel, DhcpInterfaceResponseModel, DhcpInterfaceUpdateModel,
    },
    dns_proxy::{DnsProxyCreateModel, DnsProxyResponseModel, DnsProxyUpdateModel},
    ethernet_interface::{
        EthernetInterfaceCreateModel, EthernetInterfaceResponseModel, EthernetInterfaceUpdateModel,
    },
    ike_crypto_profile::{
        IKECryptoProfileCreateModel, IKECryptoProfileResponseModel, IKECryptoProfileUpdateModel,
    },
    ike_gateway::{IKEGatewayCreateModel, IKEGatewayResponseModel, IKEGatewayUpdateModel},
    interface_management_profile::{
        InterfaceManagementProfileCreateModel, InterfaceManagementProfileResponseModel,
        InterfaceManagementProfileUpdateModel,
    },
    ipsec_crypto_profile::{
        IPsecCryptoProfileCreateModel, IPsecCryptoProfileResponseModel,
        IPsecCryptoProfileUpdateModel,
    },
    ipsec_tunnel::{IPsecTunnelCreateModel, IPsecTunnelResponseModel, IPsecTunnelUpdateModel},
    layer2_subinterface::{
        Layer2SubinterfaceCreateModel, Layer2SubinterfaceResponseModel,
        Layer2SubinterfaceUpdateModel,
    },
    layer3_subinterface::{
        Layer3SubinterfaceCreateModel, Layer3SubinterfaceResponseModel,
        Layer3SubinterfaceUpdateModel,
    },
    logical_router::{
        LogicalRouterCreateModel, LogicalRouterResponseModel, LogicalRouterUpdateModel,
    },
    loopback_interface::{
        LoopbackInterfaceCreateModel, LoopbackInterfaceResponseModel, LoopbackInterfaceUpdateModel,
    },
    nat_rules::{NatRuleCreateModel, NatRuleResponseModel, NatRuleUpdateModel},
    ospf_auth_profile::{
        OspfAuthProfileCreateModel, OspfAuthProfileResponseModel, OspfAuthProfileUpdateModel,
    },
    pbf_rule::{PbfRuleCreateModel, PbfRuleResponseModel, PbfRuleUpdateModel},
    qos_profile::{QosProfileCreateModel, QosProfileResponseModel, QosProfileUpdateModel},
    qos_rule::{QosRuleCreateModel, QosRuleResponseModel, QosRuleUpdateModel},
    route_access_list::{
        RouteAccessListCreateModel, RouteAccessListResponseModel, RouteAccessListUpdateModel,
    },
    route_prefix_list::{
        RoutePrefixListCreateModel, RoutePrefixListResponseModel, RoutePrefixListUpdateModel,
    },
    security_zone::{SecurityZoneCreateModel, SecurityZoneResponseModel, SecurityZoneUpdateModel},
    tunnel_interface::{
        TunnelInterfaceCreateModel, TunnelInterfaceResponseModel, TunnelInterfaceUpdateModel,
    },
    vlan_interface::{
        VlanInterfaceCreateModel, VlanInterfaceResponseModel, VlanInterfaceUpdateModel,
    },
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

strata_crud_client! {
    /// Client for Strata Aggregate Interfaces (`/config/network/v1/aggregate-interfaces`).
    pub struct AggregateInterfaceClient {
        endpoint: "/config/network/v1/aggregate-interfaces",
        op_prefix: "strata.network.aggregate_interfaces",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: AggregateInterfaceCreateModel,
        update: AggregateInterfaceUpdateModel,
        response: AggregateInterfaceResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Ethernet Interfaces (`/config/network/v1/ethernet-interfaces`).
    pub struct EthernetInterfaceClient {
        endpoint: "/config/network/v1/ethernet-interfaces",
        op_prefix: "strata.network.ethernet_interfaces",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: EthernetInterfaceCreateModel,
        update: EthernetInterfaceUpdateModel,
        response: EthernetInterfaceResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Layer 2 Subinterfaces (`/config/network/v1/layer2-subinterfaces`).
    pub struct Layer2SubinterfaceClient {
        endpoint: "/config/network/v1/layer2-subinterfaces",
        op_prefix: "strata.network.layer2_subinterfaces",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: Layer2SubinterfaceCreateModel,
        update: Layer2SubinterfaceUpdateModel,
        response: Layer2SubinterfaceResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Layer 3 Subinterfaces (`/config/network/v1/layer3-subinterfaces`).
    pub struct Layer3SubinterfaceClient {
        endpoint: "/config/network/v1/layer3-subinterfaces",
        op_prefix: "strata.network.layer3_subinterfaces",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: Layer3SubinterfaceCreateModel,
        update: Layer3SubinterfaceUpdateModel,
        response: Layer3SubinterfaceResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Loopback Interfaces (`/config/network/v1/loopback-interfaces`).
    pub struct LoopbackInterfaceClient {
        endpoint: "/config/network/v1/loopback-interfaces",
        op_prefix: "strata.network.loopback_interfaces",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: LoopbackInterfaceCreateModel,
        update: LoopbackInterfaceUpdateModel,
        response: LoopbackInterfaceResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Tunnel Interfaces (`/config/network/v1/tunnel-interfaces`).
    pub struct TunnelInterfaceClient {
        endpoint: "/config/network/v1/tunnel-interfaces",
        op_prefix: "strata.network.tunnel_interfaces",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: TunnelInterfaceCreateModel,
        update: TunnelInterfaceUpdateModel,
        response: TunnelInterfaceResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata VLAN Interfaces (`/config/network/v1/vlan-interfaces`).
    pub struct VlanInterfaceClient {
        endpoint: "/config/network/v1/vlan-interfaces",
        op_prefix: "strata.network.vlan_interfaces",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: VlanInterfaceCreateModel,
        update: VlanInterfaceUpdateModel,
        response: VlanInterfaceResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata DHCP Interfaces (`/config/network/v1/dhcp-interfaces`).
    pub struct DhcpInterfaceClient {
        endpoint: "/config/network/v1/dhcp-interfaces",
        op_prefix: "strata.network.dhcp_interfaces",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: DhcpInterfaceCreateModel,
        update: DhcpInterfaceUpdateModel,
        response: DhcpInterfaceResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Interface Management Profiles (`/config/network/v1/interface-management-profiles`).
    pub struct InterfaceManagementProfileClient {
        endpoint: "/config/network/v1/interface-management-profiles",
        op_prefix: "strata.network.interface_management_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: InterfaceManagementProfileCreateModel,
        update: InterfaceManagementProfileUpdateModel,
        response: InterfaceManagementProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Logical Routers (`/config/network/v1/logical-routers`).
    pub struct LogicalRouterClient {
        endpoint: "/config/network/v1/logical-routers",
        op_prefix: "strata.network.logical_routers",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: LogicalRouterCreateModel,
        update: LogicalRouterUpdateModel,
        response: LogicalRouterResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata BGP Address Family Profiles (`/config/network/v1/bgp-address-family-profiles`).
    pub struct BgpAddressFamilyProfileClient {
        endpoint: "/config/network/v1/bgp-address-family-profiles",
        op_prefix: "strata.network.bgp_address_family_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: BgpAddressFamilyProfileCreateModel,
        update: BgpAddressFamilyProfileUpdateModel,
        response: BgpAddressFamilyProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata BGP Authentication Profiles (`/config/network/v1/bgp-auth-profiles`).
    pub struct BgpAuthProfileClient {
        endpoint: "/config/network/v1/bgp-auth-profiles",
        op_prefix: "strata.network.bgp_auth_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: BgpAuthProfileCreateModel,
        update: BgpAuthProfileUpdateModel,
        response: BgpAuthProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata BGP Filtering Profiles (`/config/network/v1/bgp-filtering-profiles`).
    pub struct BgpFilteringProfileClient {
        endpoint: "/config/network/v1/bgp-filtering-profiles",
        op_prefix: "strata.network.bgp_filtering_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: BgpFilteringProfileCreateModel,
        update: BgpFilteringProfileUpdateModel,
        response: BgpFilteringProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata BGP Redistribution Profiles (`/config/network/v1/bgp-redistribution-profiles`).
    pub struct BgpRedistributionProfileClient {
        endpoint: "/config/network/v1/bgp-redistribution-profiles",
        op_prefix: "strata.network.bgp_redistribution_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: BgpRedistributionProfileCreateModel,
        update: BgpRedistributionProfileUpdateModel,
        response: BgpRedistributionProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata BGP Route Maps (`/config/network/v1/bgp-route-maps`).
    pub struct BgpRouteMapClient {
        endpoint: "/config/network/v1/bgp-route-maps",
        op_prefix: "strata.network.bgp_route_maps",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: BgpRouteMapCreateModel,
        update: BgpRouteMapUpdateModel,
        response: BgpRouteMapResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata BGP Route Map Redistributions (`/config/network/v1/bgp-route-map-redistributions`).
    pub struct BgpRouteMapRedistributionClient {
        endpoint: "/config/network/v1/bgp-route-map-redistributions",
        op_prefix: "strata.network.bgp_route_map_redistributions",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: BgpRouteMapRedistributionCreateModel,
        update: BgpRouteMapRedistributionUpdateModel,
        response: BgpRouteMapRedistributionResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata OSPF Authentication Profiles (`/config/network/v1/ospf-auth-profiles`).
    pub struct OspfAuthProfileClient {
        endpoint: "/config/network/v1/ospf-auth-profiles",
        op_prefix: "strata.network.ospf_auth_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: OspfAuthProfileCreateModel,
        update: OspfAuthProfileUpdateModel,
        response: OspfAuthProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Route Access Lists (`/config/network/v1/route-access-lists`).
    pub struct RouteAccessListClient {
        endpoint: "/config/network/v1/route-access-lists",
        op_prefix: "strata.network.route_access_lists",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: RouteAccessListCreateModel,
        update: RouteAccessListUpdateModel,
        response: RouteAccessListResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Route Prefix Lists (`/config/network/v1/route-prefix-lists`).
    pub struct RoutePrefixListClient {
        endpoint: "/config/network/v1/route-prefix-lists",
        op_prefix: "strata.network.route_prefix_lists",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: RoutePrefixListCreateModel,
        update: RoutePrefixListUpdateModel,
        response: RoutePrefixListResponseModel,
    }
}
