//! Prisma Access Deployment configuration clients.
//!
//! Covers all 7 Prisma Access Deployment services from pinned `pan-scm-sdk 0.15.1`
//! and `pan.dev` OpenAPI contracts:
//! - [`RemoteNetworksClient`] (`/sse/config/v1/remote-networks` on `api.sase.paloaltonetworks.com`)
//! - [`ServiceConnectionsClient`] (`/config/deployment/v1/service-connections`)
//! - [`BandwidthAllocationsClient`] (`/config/deployment/v1/bandwidth-allocations`)
//! - [`BgpRoutingClient`] (`/config/deployment/v1/bgp-routing`)
//! - [`InternalDnsServersClient`] (`/config/deployment/v1/internal-dns-servers`)
//! - [`NetworkLocationsClient`] (`/config/deployment/v1/locations`)
//! - [`SharedInfrastructureSettingsClient`] (`/config/deployment/v1/shared-infrastructure-settings`)

use crate::{
    Client, Error, ErrorKind, RawRequest, RequestOptions, Result,
    data::Patch,
    scm_config::{
        Container, ContainerPolicy, ListOptions, ListPage, crud_create, crud_delete,
        crud_delete_with_query, crud_fetch_by_name, crud_get, crud_list_all, crud_list_page,
        crud_put_singleton, crud_update, validate_query_text,
    },
};
use http::Method;
use serde_json::json;

/// Native typed models for Prisma Access Deployment services.
pub mod models {
    pub use crate::models::prisma_access_deployment::*;
    pub use crate::models::prisma_access_shared_infrastructure as shared_infrastructure_settings;
}

use models::{
    bandwidth_allocations::{
        BandwidthAllocationCreateModel, BandwidthAllocationResponseModel,
        BandwidthAllocationUpdateModel,
    },
    bgp_routing::{BGPRoutingResponseModel, BGPRoutingUpdateModel},
    internal_dns_servers::{
        InternalDnsServersCreateModel, InternalDnsServersResponseModel,
        InternalDnsServersUpdateModel,
    },
    network_locations::NetworkLocationModel,
    remote_networks::{
        RemoteNetworkCreateModel, RemoteNetworkResponseModel, RemoteNetworkUpdateModel,
    },
    service_connections::{
        ServiceConnectionCreateModel, ServiceConnectionResponseModel, ServiceConnectionUpdateModel,
    },
    shared_infrastructure_settings::{
        SharedInfrastructureSettingsResponseModel, SharedInfrastructureSettingsUpdateModel,
    },
};

const REMOTE_NETWORKS_ENDPOINT: &str = "/sse/config/v1/remote-networks";
const SERVICE_CONNECTIONS_ENDPOINT: &str = "/config/deployment/v1/service-connections";
const SERVICE_CONNECTIONS_FOLDER: &str = "Service Connections";
const BANDWIDTH_ALLOCATIONS_ENDPOINT: &str = "/config/deployment/v1/bandwidth-allocations";
const BGP_ROUTING_ENDPOINT: &str = "/config/deployment/v1/bgp-routing";
const INTERNAL_DNS_SERVERS_ENDPOINT: &str = "/config/deployment/v1/internal-dns-servers";
const NETWORK_LOCATIONS_ENDPOINT: &str = "/config/deployment/v1/locations";
const SHARED_INFRASTRUCTURE_SETTINGS_ENDPOINT: &str =
    "/config/deployment/v1/shared-infrastructure-settings";
const MAX_CONNECTOR_CIDR_BLOCKS: usize = 100;

/// Client for Prisma Access Remote Networks (`/sse/config/v1/remote-networks`).
///
/// Targets `https://api.sase.paloaltonetworks.com` via an explicitly admitted SASE client.
#[derive(Clone)]
pub struct RemoteNetworksClient {
    client: Client,
}

impl std::fmt::Debug for RemoteNetworksClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RemoteNetworksClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl RemoteNetworksClient {
    /// Construct directly from a client pointed at the SASE API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Create a new Remote Network (`POST /sse/config/v1/remote-networks`).
    pub async fn create(
        &self,
        request: &RemoteNetworkCreateModel,
        options: Option<&RequestOptions>,
    ) -> Result<RemoteNetworkResponseModel> {
        crud_create(
            &self.client,
            REMOTE_NETWORKS_ENDPOINT,
            "prisma_access.deployment.remote_networks.create",
            request,
            options,
        )
        .await
    }

    /// Retrieve a Remote Network by UUID (`GET /sse/config/v1/remote-networks/{id}`).
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<RemoteNetworkResponseModel> {
        crud_get(
            &self.client,
            REMOTE_NETWORKS_ENDPOINT,
            "prisma_access.deployment.remote_networks.get",
            id,
            options,
        )
        .await
    }

    /// Update an existing Remote Network (`PUT /sse/config/v1/remote-networks/{id}`).
    pub async fn update(
        &self,
        id: &str,
        request: &RemoteNetworkUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<RemoteNetworkResponseModel> {
        crud_update(
            &self.client,
            REMOTE_NETWORKS_ENDPOINT,
            "prisma_access.deployment.remote_networks.update",
            id,
            request,
            options,
        )
        .await
    }

    /// Delete a Remote Network by UUID (`DELETE /sse/config/v1/remote-networks/{id}`).
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        crud_delete(
            &self.client,
            REMOTE_NETWORKS_ENDPOINT,
            "prisma_access.deployment.remote_networks.delete",
            id,
            options,
        )
        .await
    }

    /// List a single page of Remote Networks (`GET /sse/config/v1/remote-networks`).
    pub async fn list(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListPage<RemoteNetworkResponseModel>> {
        crud_list_page(
            &self.client,
            REMOTE_NETWORKS_ENDPOINT,
            "prisma_access.deployment.remote_networks.list",
            query,
            ContainerPolicy::FolderSnippetDevice,
            false,
            options,
        )
        .await
    }

    /// Paginate through all Remote Networks matching `query`.
    pub async fn list_all(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<RemoteNetworkResponseModel>> {
        crud_list_all(
            &self.client,
            REMOTE_NETWORKS_ENDPOINT,
            "prisma_access.deployment.remote_networks.list",
            query,
            ContainerPolicy::FolderSnippetDevice,
            false,
            options,
        )
        .await
    }

    /// Fetch a single Remote Network by exact `name` and container (`folder`/`snippet`/`device`).
    pub async fn fetch(
        &self,
        name: &str,
        container: &Container,
        options: Option<&RequestOptions>,
    ) -> Result<Option<RemoteNetworkResponseModel>> {
        crud_fetch_by_name(
            &self.client,
            REMOTE_NETWORKS_ENDPOINT,
            "prisma_access.deployment.remote_networks.fetch",
            name,
            Some(container),
            ContainerPolicy::FolderSnippetDevice,
            options,
        )
        .await
    }
}

/// Client for Prisma Access Service Connections (`/config/deployment/v1/service-connections`).
#[derive(Clone)]
pub struct ServiceConnectionsClient {
    client: Client,
}

impl std::fmt::Debug for ServiceConnectionsClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ServiceConnectionsClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl ServiceConnectionsClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    fn normalize_list_options(query: &ListOptions) -> Result<ListOptions> {
        let mut normalized = query.clone();
        match &normalized.container {
            None => {
                normalized.container = Some(Container::folder(SERVICE_CONNECTIONS_FOLDER)?);
            }
            Some(Container::Folder(folder)) if folder == SERVICE_CONNECTIONS_FOLDER => {}
            Some(_) => return Err(Error::new(ErrorKind::Validation)),
        }
        Ok(normalized)
    }

    /// Create a new Service Connection (`POST /config/deployment/v1/service-connections`).
    pub async fn create(
        &self,
        request: &ServiceConnectionCreateModel,
        options: Option<&RequestOptions>,
    ) -> Result<ServiceConnectionResponseModel> {
        crud_create(
            &self.client,
            SERVICE_CONNECTIONS_ENDPOINT,
            "prisma_access.deployment.service_connections.create",
            request,
            options,
        )
        .await
    }

    /// Retrieve a Service Connection by UUID (`GET /config/deployment/v1/service-connections/{id}`).
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<ServiceConnectionResponseModel> {
        crud_get(
            &self.client,
            SERVICE_CONNECTIONS_ENDPOINT,
            "prisma_access.deployment.service_connections.get",
            id,
            options,
        )
        .await
    }

    /// Update an existing Service Connection (`PUT /config/deployment/v1/service-connections/{id}`).
    pub async fn update(
        &self,
        id: &str,
        request: &ServiceConnectionUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<ServiceConnectionResponseModel> {
        crud_update(
            &self.client,
            SERVICE_CONNECTIONS_ENDPOINT,
            "prisma_access.deployment.service_connections.update",
            id,
            request,
            options,
        )
        .await
    }

    /// Delete a Service Connection by UUID (`DELETE /config/deployment/v1/service-connections/{id}`).
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        crud_delete(
            &self.client,
            SERVICE_CONNECTIONS_ENDPOINT,
            "prisma_access.deployment.service_connections.delete",
            id,
            options,
        )
        .await
    }

    /// List a single page of Service Connections (always scoped to `folder="Service Connections"`).
    pub async fn list(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListPage<ServiceConnectionResponseModel>> {
        let normalized = Self::normalize_list_options(query)?;
        crud_list_page(
            &self.client,
            SERVICE_CONNECTIONS_ENDPOINT,
            "prisma_access.deployment.service_connections.list",
            &normalized,
            ContainerPolicy::FolderOnly,
            false,
            options,
        )
        .await
    }

    /// Paginate through all Service Connections (always scoped to `folder="Service Connections"`).
    pub async fn list_all(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<ServiceConnectionResponseModel>> {
        let normalized = Self::normalize_list_options(query)?;
        crud_list_all(
            &self.client,
            SERVICE_CONNECTIONS_ENDPOINT,
            "prisma_access.deployment.service_connections.list",
            &normalized,
            ContainerPolicy::FolderOnly,
            false,
            options,
        )
        .await
    }

    /// Fetch a single Service Connection by exact `name` (`folder="Service Connections"`).
    pub async fn fetch(
        &self,
        name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<ServiceConnectionResponseModel>> {
        let folder = Container::folder(SERVICE_CONNECTIONS_FOLDER)?;
        crud_fetch_by_name(
            &self.client,
            SERVICE_CONNECTIONS_ENDPOINT,
            "prisma_access.deployment.service_connections.fetch",
            name,
            Some(&folder),
            ContainerPolicy::FolderOnly,
            options,
        )
        .await
    }
}

/// Client for Prisma Access Bandwidth Allocations (`/config/deployment/v1/bandwidth-allocations`).
#[derive(Clone)]
pub struct BandwidthAllocationsClient {
    client: Client,
}

impl std::fmt::Debug for BandwidthAllocationsClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BandwidthAllocationsClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl BandwidthAllocationsClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Create a Bandwidth Allocation (`POST /config/deployment/v1/bandwidth-allocations`).
    pub async fn create(
        &self,
        request: &BandwidthAllocationCreateModel,
        options: Option<&RequestOptions>,
    ) -> Result<BandwidthAllocationResponseModel> {
        crud_create(
            &self.client,
            BANDWIDTH_ALLOCATIONS_ENDPOINT,
            "prisma_access.deployment.bandwidth_allocations.create",
            request,
            options,
        )
        .await
    }

    /// Update a Bandwidth Allocation (`PUT /config/deployment/v1/bandwidth-allocations`, no `/{id}` path segment).
    pub async fn update(
        &self,
        request: &BandwidthAllocationUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<BandwidthAllocationResponseModel> {
        crud_put_singleton(
            &self.client,
            BANDWIDTH_ALLOCATIONS_ENDPOINT,
            "prisma_access.deployment.bandwidth_allocations.update",
            request,
            options,
        )
        .await
    }

    /// Retrieve a Bandwidth Allocation by region `name` (`GET ?name=...`).
    pub async fn get(
        &self,
        name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<BandwidthAllocationResponseModel>> {
        crud_fetch_by_name(
            &self.client,
            BANDWIDTH_ALLOCATIONS_ENDPOINT,
            "prisma_access.deployment.bandwidth_allocations.get",
            name,
            None,
            ContainerPolicy::None,
            options,
        )
        .await
    }

    /// Alias for [`Self::get`] matching `pan-scm-sdk`'s `fetch(name)` workflow.
    pub async fn fetch(
        &self,
        name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<BandwidthAllocationResponseModel>> {
        self.get(name, options).await
    }

    /// Delete a Bandwidth Allocation (`DELETE ?name=...&spn_name_list=...`).
    ///
    /// Locally validates that `name` is non-empty and `spn_name_list` is a non-empty,
    /// comma-separated list with no blank entries before authentication or transport dispatch.
    pub async fn delete(
        &self,
        name: &str,
        spn_name_list: &str,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_query_text(name)?;
        validate_spn_name_list(spn_name_list)?;
        crud_delete_with_query(
            &self.client,
            BANDWIDTH_ALLOCATIONS_ENDPOINT,
            "prisma_access.deployment.bandwidth_allocations.delete",
            vec![
                ("name".to_owned(), name.to_owned()),
                ("spn_name_list".to_owned(), spn_name_list.to_owned()),
            ],
            options,
        )
        .await
    }

    /// List a single page of Bandwidth Allocations.
    pub async fn list(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListPage<BandwidthAllocationResponseModel>> {
        crud_list_page(
            &self.client,
            BANDWIDTH_ALLOCATIONS_ENDPOINT,
            "prisma_access.deployment.bandwidth_allocations.list",
            query,
            ContainerPolicy::None,
            false,
            options,
        )
        .await
    }

    /// Paginate through all Bandwidth Allocations.
    pub async fn list_all(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<BandwidthAllocationResponseModel>> {
        crud_list_all(
            &self.client,
            BANDWIDTH_ALLOCATIONS_ENDPOINT,
            "prisma_access.deployment.bandwidth_allocations.list",
            query,
            ContainerPolicy::None,
            false,
            options,
        )
        .await
    }
}

fn validate_spn_name_list(value: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > 2048 || value.chars().any(char::is_control) {
        return Err(Error::new(ErrorKind::Validation));
    }
    let parts: Vec<&str> = value.split(',').collect();
    if parts.is_empty() || parts.iter().any(|part| part.trim().is_empty()) {
        return Err(Error::new(ErrorKind::Validation));
    }
    Ok(())
}

/// Client for singleton Prisma Access BGP Routing configuration (`/config/deployment/v1/bgp-routing`).
#[derive(Clone)]
pub struct BgpRoutingClient {
    client: Client,
}

impl std::fmt::Debug for BgpRoutingClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BgpRoutingClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl BgpRoutingClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Get the current BGP routing settings (`GET /config/deployment/v1/bgp-routing`).
    pub async fn get(&self, options: Option<&RequestOptions>) -> Result<BGPRoutingResponseModel> {
        let request = RawRequest::read(BGP_ROUTING_ENDPOINT)
            .named("prisma_access.deployment.bgp_routing.get");
        self.client.send_json(request, options).await
    }

    /// Create/set BGP routing settings (singleton alias for [`Self::update`] using `PUT`).
    pub async fn create(
        &self,
        request: &BGPRoutingUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<BGPRoutingResponseModel> {
        self.update(request, options).await
    }

    /// Update BGP routing settings (`PUT /config/deployment/v1/bgp-routing`).
    pub async fn update(
        &self,
        request: &BGPRoutingUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<BGPRoutingResponseModel> {
        if request.accept_route_over_sc.is_unset()
            && request.add_host_route_to_ike_peer.is_unset()
            && request.backbone_routing.is_unset()
            && request.outbound_routes_for_services.is_unset()
            && request.routing_preference.is_unset()
            && request.withdraw_static_route.is_unset()
            && request.extensions.is_empty()
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        crud_put_singleton(
            &self.client,
            BGP_ROUTING_ENDPOINT,
            "prisma_access.deployment.bgp_routing.update",
            request,
            options,
        )
        .await
    }

    /// Reset singleton BGP routing settings to Strata defaults via `PUT`.
    pub async fn delete(&self, options: Option<&RequestOptions>) -> Result<()> {
        let default_payload = json!({
            "routing_preference": {"default": {}},
            "backbone_routing": "no-asymmetric-routing",
            "accept_route_over_SC": false,
            "outbound_routes_for_services": [],
            "add_host_route_to_ike_peer": false,
            "withdraw_static_route": false
        });
        let request = RawRequest::new(Method::PUT, BGP_ROUTING_ENDPOINT)
            .named("prisma_access.deployment.bgp_routing.delete")
            .json(&default_payload, self.client.limits().max_request_bytes)?;
        self.client.send_empty(request, options).await
    }
}

/// Client for Prisma Access Internal DNS Servers (`/config/deployment/v1/internal-dns-servers`).
#[derive(Clone)]
pub struct InternalDnsServersClient {
    client: Client,
}

impl std::fmt::Debug for InternalDnsServersClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InternalDnsServersClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl InternalDnsServersClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Create an Internal DNS Server (`POST /config/deployment/v1/internal-dns-servers`).
    pub async fn create(
        &self,
        request: &InternalDnsServersCreateModel,
        options: Option<&RequestOptions>,
    ) -> Result<InternalDnsServersResponseModel> {
        crud_create(
            &self.client,
            INTERNAL_DNS_SERVERS_ENDPOINT,
            "prisma_access.deployment.internal_dns_servers.create",
            request,
            options,
        )
        .await
    }

    /// Retrieve an Internal DNS Server by UUID (`GET /config/deployment/v1/internal-dns-servers/{id}`).
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<InternalDnsServersResponseModel> {
        crud_get(
            &self.client,
            INTERNAL_DNS_SERVERS_ENDPOINT,
            "prisma_access.deployment.internal_dns_servers.get",
            id,
            options,
        )
        .await
    }

    /// Update an Internal DNS Server (`PUT /config/deployment/v1/internal-dns-servers/{id}`).
    pub async fn update(
        &self,
        id: &str,
        request: &InternalDnsServersUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<InternalDnsServersResponseModel> {
        crud_update(
            &self.client,
            INTERNAL_DNS_SERVERS_ENDPOINT,
            "prisma_access.deployment.internal_dns_servers.update",
            id,
            request,
            options,
        )
        .await
    }

    /// Delete an Internal DNS Server by UUID (`DELETE /config/deployment/v1/internal-dns-servers/{id}`).
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        crud_delete(
            &self.client,
            INTERNAL_DNS_SERVERS_ENDPOINT,
            "prisma_access.deployment.internal_dns_servers.delete",
            id,
            options,
        )
        .await
    }

    /// List a single page of Internal DNS Servers.
    pub async fn list(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListPage<InternalDnsServersResponseModel>> {
        crud_list_page(
            &self.client,
            INTERNAL_DNS_SERVERS_ENDPOINT,
            "prisma_access.deployment.internal_dns_servers.list",
            query,
            ContainerPolicy::None,
            false,
            options,
        )
        .await
    }

    /// Paginate through all Internal DNS Servers.
    pub async fn list_all(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<InternalDnsServersResponseModel>> {
        crud_list_all(
            &self.client,
            INTERNAL_DNS_SERVERS_ENDPOINT,
            "prisma_access.deployment.internal_dns_servers.list",
            query,
            ContainerPolicy::None,
            false,
            options,
        )
        .await
    }

    /// Fetch a single Internal DNS Server by exact `name`.
    pub async fn fetch(
        &self,
        name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<InternalDnsServersResponseModel>> {
        crud_fetch_by_name(
            &self.client,
            INTERNAL_DNS_SERVERS_ENDPOINT,
            "prisma_access.deployment.internal_dns_servers.fetch",
            name,
            None,
            ContainerPolicy::None,
            options,
        )
        .await
    }
}

/// Read-only client for Prisma Access Network Locations (`/config/deployment/v1/locations`).
#[derive(Clone)]
pub struct NetworkLocationsClient {
    client: Client,
}

impl std::fmt::Debug for NetworkLocationsClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NetworkLocationsClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl NetworkLocationsClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// List all Prisma Access Network Locations (direct JSON array response).
    pub async fn list(
        &self,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<NetworkLocationModel>> {
        let request = RawRequest::read(NETWORK_LOCATIONS_ENDPOINT)
            .named("prisma_access.deployment.network_locations.list");
        self.client.send_json(request, options).await
    }

    /// Fetch a single Network Location matching `value` (case-insensitive).
    pub async fn fetch(
        &self,
        value: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<NetworkLocationModel>> {
        validate_query_text(value)?;
        let locations = self.list(options).await?;
        Ok(locations
            .into_iter()
            .find(|loc| loc.value.eq_ignore_ascii_case(value)))
    }
}

/// Client for singleton Prisma Access Shared Infrastructure Settings
/// (`/config/deployment/v1/shared-infrastructure-settings`).
#[derive(Clone)]
pub struct SharedInfrastructureSettingsClient {
    client: Client,
}

impl std::fmt::Debug for SharedInfrastructureSettingsClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SharedInfrastructureSettingsClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

fn validate_connector_blocks(blocks: &Patch<Vec<String>>) -> Result<()> {
    if let Patch::Value(entries) = blocks {
        if entries.len() > MAX_CONNECTOR_CIDR_BLOCKS {
            return Err(Error::new(ErrorKind::Validation));
        }
        for cidr in entries {
            validate_query_text(cidr)?;
        }
    }
    Ok(())
}

impl SharedInfrastructureSettingsClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Get the current Shared Infrastructure Settings
    /// (`GET /config/deployment/v1/shared-infrastructure-settings`).
    pub async fn get(
        &self,
        options: Option<&RequestOptions>,
    ) -> Result<SharedInfrastructureSettingsResponseModel> {
        let request = RawRequest::read(SHARED_INFRASTRUCTURE_SETTINGS_ENDPOINT)
            .named("prisma_access.deployment.shared_infrastructure_settings.get");
        self.client.send_json(request, options).await
    }

    /// Update Shared Infrastructure Settings
    /// (`PUT /config/deployment/v1/shared-infrastructure-settings`).
    ///
    /// Rejects completely empty payloads and oversized/blank connector CIDR block
    /// lists locally before authentication or transport dispatch.
    pub async fn update(
        &self,
        request: &SharedInfrastructureSettingsUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<SharedInfrastructureSettingsResponseModel> {
        if request.infrastructure_subnet.is_unset()
            && request.infrastructure_subnet_ipv6.is_unset()
            && request.infra_bgp_as.is_unset()
            && request.egress_ip_notification_url.is_unset()
            && request.connector_connector_blocks.is_unset()
            && request.connector_application_blocks.is_unset()
            && request.extensions.is_empty()
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        validate_connector_blocks(&request.connector_connector_blocks)?;
        validate_connector_blocks(&request.connector_application_blocks)?;
        crud_put_singleton(
            &self.client,
            SHARED_INFRASTRUCTURE_SETTINGS_ENDPOINT,
            "prisma_access.deployment.shared_infrastructure_settings.update",
            request,
            options,
        )
        .await
    }
}
