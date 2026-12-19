//! Strata Cloud Manager Objects configuration clients (all 19 services).
//!
//! Covers every `scm.config.objects.*` service from pinned `pan-scm-sdk 0.15.1`
//! and `pan.dev` `config-objects` OpenAPI contracts.

use crate::{
    Client, Error, ErrorKind, RawRequest, RequestOptions, Result,
    scm_config::{
        Container, ContainerPolicy, ListOptions, ListPage, crud_create, crud_delete,
        crud_delete_with_query, crud_fetch_by_name, crud_get, crud_list_all_flexible,
        crud_list_page_flexible, strata_crud_client, validate_object_id, validate_query_text,
    },
};
use http::Method;

/// Native typed models for Strata Objects services.
pub mod models {
    pub use crate::models::strata_objects::*;
}

use models::{
    address::{AddressCreateModel, AddressResponseModel, AddressUpdateModel},
    address_group::{AddressGroupCreateModel, AddressGroupResponseModel, AddressGroupUpdateModel},
    application::{ApplicationCreateModel, ApplicationResponseModel, ApplicationUpdateModel},
    application_filters::{
        ApplicationFiltersCreateModel, ApplicationFiltersResponseModel,
        ApplicationFiltersUpdateModel,
    },
    application_group::{
        ApplicationGroupCreateModel, ApplicationGroupResponseModel, ApplicationGroupUpdateModel,
    },
    auto_tag_actions::{
        AutoTagActionCreateModel, AutoTagActionResponseModel, AutoTagActionUpdateModel,
    },
    dynamic_user_group::{
        DynamicUserGroupCreateModel, DynamicUserGroupResponseModel, DynamicUserGroupUpdateModel,
    },
    external_dynamic_lists::{
        ExternalDynamicListsCreateModel, ExternalDynamicListsResponseModel,
        ExternalDynamicListsUpdateModel,
    },
    hip_object::{HIPObjectCreateModel, HIPObjectResponseModel, HIPObjectUpdateModel},
    hip_profile::{HIPProfileCreateModel, HIPProfileResponseModel, HIPProfileUpdateModel},
    http_server_profiles::{
        HTTPServerProfileCreateModel, HTTPServerProfileResponseModel, HTTPServerProfileUpdateModel,
    },
    log_forwarding_profile::{
        LogForwardingProfileCreateModel, LogForwardingProfileResponseModel,
        LogForwardingProfileUpdateModel,
    },
    quarantined_devices::{QuarantinedDevicesCreateModel, QuarantinedDevicesResponseModel},
    regions::{RegionCreateModel, RegionResponseModel, RegionUpdateModel},
    schedules::{ScheduleCreateModel, ScheduleResponseModel, ScheduleUpdateModel},
    service::{ServiceCreateModel, ServiceResponseModel, ServiceUpdateModel},
    service_group::{ServiceGroupCreateModel, ServiceGroupResponseModel, ServiceGroupUpdateModel},
    syslog_server_profiles::{
        SyslogServerProfileCreateModel, SyslogServerProfileResponseModel,
        SyslogServerProfileUpdateModel,
    },
    tag::{TagCreateModel, TagResponseModel, TagUpdateModel},
};

strata_crud_client! {
    /// Client for Strata Addresses (`/config/objects/v1/addresses`).
    pub struct AddressClient {
        endpoint: "/config/objects/v1/addresses",
        op_prefix: "strata.objects.addresses",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: AddressCreateModel,
        update: AddressUpdateModel,
        response: AddressResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Address Groups (`/config/objects/v1/address-groups`).
    pub struct AddressGroupClient {
        endpoint: "/config/objects/v1/address-groups",
        op_prefix: "strata.objects.address_groups",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: AddressGroupCreateModel,
        update: AddressGroupUpdateModel,
        response: AddressGroupResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Custom Applications (`/config/objects/v1/applications`; `folder`/`snippet` only).
    pub struct ApplicationClient {
        endpoint: "/config/objects/v1/applications",
        op_prefix: "strata.objects.applications",
        policy: ContainerPolicy::FolderSnippet,
        allow_position: false,
        create: ApplicationCreateModel,
        update: ApplicationUpdateModel,
        response: ApplicationResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Application Filters (`/config/objects/v1/application-filters`; `folder`/`snippet` only).
    pub struct ApplicationFiltersClient {
        endpoint: "/config/objects/v1/application-filters",
        op_prefix: "strata.objects.application_filters",
        policy: ContainerPolicy::FolderSnippet,
        allow_position: false,
        create: ApplicationFiltersCreateModel,
        update: ApplicationFiltersUpdateModel,
        response: ApplicationFiltersResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Application Groups (`/config/objects/v1/application-groups`).
    pub struct ApplicationGroupClient {
        endpoint: "/config/objects/v1/application-groups",
        op_prefix: "strata.objects.application_groups",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: ApplicationGroupCreateModel,
        update: ApplicationGroupUpdateModel,
        response: ApplicationGroupResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Auto Tag Actions (`/config/objects/v1/auto-tag-actions`).
    pub struct AutoTagActionsClient {
        endpoint: "/config/objects/v1/auto-tag-actions",
        op_prefix: "strata.objects.auto_tag_actions",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: AutoTagActionCreateModel,
        update: AutoTagActionUpdateModel,
        response: AutoTagActionResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Dynamic User Groups (`/config/objects/v1/dynamic-user-groups`).
    pub struct DynamicUserGroupClient {
        endpoint: "/config/objects/v1/dynamic-user-groups",
        op_prefix: "strata.objects.dynamic_user_groups",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: DynamicUserGroupCreateModel,
        update: DynamicUserGroupUpdateModel,
        response: DynamicUserGroupResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata External Dynamic Lists (`/config/objects/v1/external-dynamic-lists`).
    pub struct ExternalDynamicListsClient {
        endpoint: "/config/objects/v1/external-dynamic-lists",
        op_prefix: "strata.objects.external_dynamic_lists",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: ExternalDynamicListsCreateModel,
        update: ExternalDynamicListsUpdateModel,
        response: ExternalDynamicListsResponseModel,
    }
}

const HIP_OBJECTS_ENDPOINT: &str = "/config/objects/v1/hip-objects";

/// Client for Strata HIP Objects (`/config/objects/v1/hip-objects`).
///
/// On `update`, container fields (`folder`, `snippet`, `device`) are extracted from the
/// JSON payload and forwarded as query parameters to match the SCM HIP Objects wire contract.
#[derive(Clone)]
pub struct HipObjectClient {
    client: Client,
}

impl std::fmt::Debug for HipObjectClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HipObjectClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl HipObjectClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Create a HIP Object (`POST /config/objects/v1/hip-objects`).
    pub async fn create(
        &self,
        request: &HIPObjectCreateModel,
        options: Option<&RequestOptions>,
    ) -> Result<HIPObjectResponseModel> {
        crud_create(
            &self.client,
            HIP_OBJECTS_ENDPOINT,
            "strata.objects.hip_objects.create",
            request,
            options,
        )
        .await
    }

    /// Retrieve a HIP Object by UUID (`GET /config/objects/v1/hip-objects/{id}`).
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<HIPObjectResponseModel> {
        crud_get(
            &self.client,
            HIP_OBJECTS_ENDPOINT,
            "strata.objects.hip_objects.get",
            id,
            options,
        )
        .await
    }

    /// Update a HIP Object by UUID (`PUT /config/objects/v1/hip-objects/{id}`),
    /// extracting `folder`/`snippet`/`device` into query parameters and stripping `id`.
    pub async fn update(
        &self,
        id: &str,
        request: &HIPObjectUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<HIPObjectResponseModel> {
        validate_object_id(id)?;
        let mut payload =
            serde_json::to_value(request).map_err(|_| Error::new(ErrorKind::Validation))?;
        let mut params = Vec::new();
        if let Some(map) = payload.as_object_mut() {
            map.remove("id");
            for key in ["folder", "snippet", "device"] {
                if let Some(val) = map.remove(key)
                    && let Some(text) = val.as_str()
                {
                    validate_query_text(text)?;
                    params.push((key.to_owned(), text.to_owned()));
                }
            }
        }
        let mut req = RawRequest::new(Method::PUT, HIP_OBJECTS_ENDPOINT)
            .segment(id)?
            .named("strata.objects.hip_objects.update")
            .json(&payload, self.client.limits().max_request_bytes)?;
        if !params.is_empty() {
            req = req.query(params);
        }
        self.client.send_json(req, options).await
    }

    /// Delete a HIP Object by UUID (`DELETE /config/objects/v1/hip-objects/{id}`).
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        crud_delete(
            &self.client,
            HIP_OBJECTS_ENDPOINT,
            "strata.objects.hip_objects.delete",
            id,
            options,
        )
        .await
    }

    /// List a single page of HIP Objects.
    pub async fn list(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListPage<HIPObjectResponseModel>> {
        crud_list_page_flexible(
            &self.client,
            HIP_OBJECTS_ENDPOINT,
            "strata.objects.hip_objects.list",
            query,
            ContainerPolicy::FolderSnippetDevice,
            false,
            options,
        )
        .await
    }

    /// Paginate through all HIP Objects matching `query`.
    pub async fn list_all(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<HIPObjectResponseModel>> {
        crud_list_all_flexible(
            &self.client,
            HIP_OBJECTS_ENDPOINT,
            "strata.objects.hip_objects.list",
            query,
            ContainerPolicy::FolderSnippetDevice,
            false,
            options,
        )
        .await
    }

    /// Fetch a HIP Object by exact `name` within `container`.
    pub async fn fetch(
        &self,
        name: &str,
        container: &Container,
        options: Option<&RequestOptions>,
    ) -> Result<Option<HIPObjectResponseModel>> {
        crud_fetch_by_name(
            &self.client,
            HIP_OBJECTS_ENDPOINT,
            "strata.objects.hip_objects.fetch",
            name,
            Some(container),
            ContainerPolicy::FolderSnippetDevice,
            options,
        )
        .await
    }
}

strata_crud_client! {
    /// Client for Strata HIP Profiles (`/config/objects/v1/hip-profiles`).
    pub struct HipProfileClient {
        endpoint: "/config/objects/v1/hip-profiles",
        op_prefix: "strata.objects.hip_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: HIPProfileCreateModel,
        update: HIPProfileUpdateModel,
        response: HIPProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata HTTP Server Profiles (`/config/objects/v1/http-server-profiles`).
    pub struct HttpServerProfileClient {
        endpoint: "/config/objects/v1/http-server-profiles",
        op_prefix: "strata.objects.http_server_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: HTTPServerProfileCreateModel,
        update: HTTPServerProfileUpdateModel,
        response: HTTPServerProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Log Forwarding Profiles (`/config/objects/v1/log-forwarding-profiles`).
    pub struct LogForwardingProfileClient {
        endpoint: "/config/objects/v1/log-forwarding-profiles",
        op_prefix: "strata.objects.log_forwarding_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: LogForwardingProfileCreateModel,
        update: LogForwardingProfileUpdateModel,
        response: LogForwardingProfileResponseModel,
    }
}

const QUARANTINED_DEVICES_ENDPOINT: &str = "/config/objects/v1/quarantined-devices";

/// Client for Strata Quarantined Devices (`/config/objects/v1/quarantined-devices`).
///
/// Supports `create`, `list(host_id, serial_number)` (direct JSON array response), and
/// query-addressed `delete(host_id)` (`DELETE ?host_id=...`).
#[derive(Clone)]
pub struct QuarantinedDevicesClient {
    client: Client,
}

impl std::fmt::Debug for QuarantinedDevicesClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("QuarantinedDevicesClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl QuarantinedDevicesClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Quarantine a device (`POST /config/objects/v1/quarantined-devices`).
    pub async fn create(
        &self,
        request: &QuarantinedDevicesCreateModel,
        options: Option<&RequestOptions>,
    ) -> Result<QuarantinedDevicesResponseModel> {
        crud_create(
            &self.client,
            QUARANTINED_DEVICES_ENDPOINT,
            "strata.objects.quarantined_devices.create",
            request,
            options,
        )
        .await
    }

    /// List quarantined devices (direct JSON array) with optional `host_id` / `serial_number` filters.
    pub async fn list(
        &self,
        host_id: Option<&str>,
        serial_number: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<QuarantinedDevicesResponseModel>> {
        let mut params = Vec::new();
        if let Some(host_id) = host_id {
            validate_query_text(host_id)?;
            params.push(("host_id".to_owned(), host_id.to_owned()));
        }
        if let Some(serial_number) = serial_number {
            validate_query_text(serial_number)?;
            params.push(("serial_number".to_owned(), serial_number.to_owned()));
        }
        let mut req = RawRequest::read(QUARANTINED_DEVICES_ENDPOINT)
            .named("strata.objects.quarantined_devices.list");
        if !params.is_empty() {
            req = req.query(params);
        }
        self.client.send_json(req, options).await
    }

    /// Remove a device from quarantine (`DELETE /config/objects/v1/quarantined-devices?host_id=...`).
    pub async fn delete(&self, host_id: &str, options: Option<&RequestOptions>) -> Result<()> {
        validate_query_text(host_id)?;
        crud_delete_with_query(
            &self.client,
            QUARANTINED_DEVICES_ENDPOINT,
            "strata.objects.quarantined_devices.delete",
            vec![("host_id".to_owned(), host_id.to_owned())],
            options,
        )
        .await
    }
}

strata_crud_client! {
    /// Client for Strata Regions (`/config/objects/v1/regions`).
    pub struct RegionClient {
        endpoint: "/config/objects/v1/regions",
        op_prefix: "strata.objects.regions",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: RegionCreateModel,
        update: RegionUpdateModel,
        response: RegionResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Schedules (`/config/objects/v1/schedules`).
    pub struct ScheduleClient {
        endpoint: "/config/objects/v1/schedules",
        op_prefix: "strata.objects.schedules",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: ScheduleCreateModel,
        update: ScheduleUpdateModel,
        response: ScheduleResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Services (`/config/objects/v1/services`).
    pub struct ServiceClient {
        endpoint: "/config/objects/v1/services",
        op_prefix: "strata.objects.services",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: ServiceCreateModel,
        update: ServiceUpdateModel,
        response: ServiceResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Service Groups (`/config/objects/v1/service-groups`).
    pub struct ServiceGroupClient {
        endpoint: "/config/objects/v1/service-groups",
        op_prefix: "strata.objects.service_groups",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: ServiceGroupCreateModel,
        update: ServiceGroupUpdateModel,
        response: ServiceGroupResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Syslog Server Profiles (`/config/objects/v1/syslog-server-profiles`).
    pub struct SyslogServerProfileClient {
        endpoint: "/config/objects/v1/syslog-server-profiles",
        op_prefix: "strata.objects.syslog_server_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: SyslogServerProfileCreateModel,
        update: SyslogServerProfileUpdateModel,
        response: SyslogServerProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Tags (`/config/objects/v1/tags`).
    pub struct TagClient {
        endpoint: "/config/objects/v1/tags",
        op_prefix: "strata.objects.tags",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: TagCreateModel,
        update: TagUpdateModel,
        response: TagResponseModel,
    }
}
