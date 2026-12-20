//! Prisma Access Mobile Agent (GlobalProtect) configuration clients.
//!
//! Covers all 13 Prisma Access Mobile Agent services from pinned `pan-scm-sdk 0.15.1`
//! and `pan.dev` OpenAPI contracts:
//! - [`AgentProfilesClient`] (`/config/mobile-agent/v1/agent-profiles`)
//! - [`AgentVersionsClient`] (`/config/mobile-agent/v1/agent-versions`)
//! - [`AuthSettingsClient`] (`/config/mobile-agent/v1/authentication-settings`, name-addressed)
//! - [`ForwardingProfilesClient`] (`/config/mobile-agent/v1/forwarding-profiles`)
//! - [`ForwardingProfileDestinationsClient`] (`/config/mobile-agent/v1/forwarding-profile-destinations`)
//! - [`ForwardingProfileRegionalAndCustomProxiesClient`] (`/config/mobile-agent/v1/forwarding-profile-regional-and-custom-proxies`)
//! - [`ForwardingProfileSourceApplicationsClient`] (`/config/mobile-agent/v1/forwarding-profile-source-applications`)
//! - [`ForwardingProfileUserLocationsClient`] (`/config/mobile-agent/v1/forwarding-profile-user-locations`)
//! - [`GlobalSettingsClient`] (`/config/mobile-agent/v1/global-settings`)
//! - [`InfrastructureSettingsClient`] (`/config/mobile-agent/v1/infrastructure-settings`)
//! - [`TunnelProfilesClient`] (`/config/mobile-agent/v1/tunnel-profiles`)
//! - [`MobileUsersLocationsClient`] (`/sse/config/v1/mobile-agent/locations` on `api.sase.paloaltonetworks.com`)
//! - [`MobileUsersEnableClient`] (`/sse/config/v1/mobile-agent/enable` on `api.sase.paloaltonetworks.com`)

use crate::{
    Client, Error, ErrorKind, RawRequest, RequestOptions, Result,
    data::{Extensions, JsonValue, Optional, Patch},
    scm_config::{
        Container, ContainerPolicy, ListOptions, ListPage, crud_delete, crud_delete_with_query,
        crud_fetch_by_name, crud_get, crud_list_all_flexible, crud_list_page_flexible, crud_update,
        send_optional_json, validate_object_id, validate_query_text,
    },
};
use http::Method;

/// Native typed models for Prisma Access Mobile Agent services.
pub mod models {
    pub use crate::models::prisma_access_mobile_agent::*;
    pub use crate::models::prisma_access_mobile_users::{
        mobile_users_enable, mobile_users_locations,
    };
}

use models::{
    agent_profiles::{
        AgentProfilesCreateModel, AgentProfilesResponseModel, AgentProfilesUpdateModel,
    },
    agent_versions::AgentVersionsModel,
    auth_settings::{
        AuthSettingsCreateModel, AuthSettingsMoveModel, AuthSettingsResponseModel,
        AuthSettingsUpdateModel, MovePosition,
    },
    forwarding_profile_destinations::{
        ForwardingProfileDestinationCreateModel, ForwardingProfileDestinationResponseModel,
        ForwardingProfileDestinationUpdateModel,
    },
    forwarding_profile_regional_and_custom_proxies::{
        ForwardingProfileRegionalAndCustomProxyCreateModel,
        ForwardingProfileRegionalAndCustomProxyResponseModel,
        ForwardingProfileRegionalAndCustomProxyUpdateModel,
    },
    forwarding_profile_source_applications::{
        ForwardingProfileSourceApplicationCreateModel,
        ForwardingProfileSourceApplicationResponseModel,
        ForwardingProfileSourceApplicationUpdateModel,
    },
    forwarding_profile_user_locations::{
        ForwardingProfileUserLocationCreateModel, ForwardingProfileUserLocationResponseModel,
        ForwardingProfileUserLocationUpdateModel,
    },
    forwarding_profiles::{
        ForwardingProfileCreateModel, ForwardingProfileResponseModel, ForwardingProfileUpdateModel,
    },
    global_settings::{GlobalSettingsResponseModel, GlobalSettingsUpdateModel},
    infrastructure_settings::{
        InfrastructureSettingsCreateModel, InfrastructureSettingsResponseModel,
        InfrastructureSettingsUpdateModel,
    },
    mobile_users_enable::MobileUsersEnableStatus,
    mobile_users_locations::MobileUsersLocationsModel,
    tunnel_profiles::{
        TunnelProfileCreateModel, TunnelProfileResponseModel, TunnelProfileUpdateModel,
    },
};

/// Required SCM folder name for all folder-scoped Mobile Agent configuration resources.
pub const MOBILE_USERS_FOLDER: &str = "Mobile Users";

const AGENT_PROFILES_ENDPOINT: &str = "/config/mobile-agent/v1/agent-profiles";
const AGENT_VERSIONS_ENDPOINT: &str = "/config/mobile-agent/v1/agent-versions";
const AUTH_SETTINGS_ENDPOINT: &str = "/config/mobile-agent/v1/authentication-settings";
const FORWARDING_PROFILES_ENDPOINT: &str = "/config/mobile-agent/v1/forwarding-profiles";
const FORWARDING_PROFILE_DESTINATIONS_ENDPOINT: &str =
    "/config/mobile-agent/v1/forwarding-profile-destinations";
const FORWARDING_PROFILE_PROXIES_ENDPOINT: &str =
    "/config/mobile-agent/v1/forwarding-profile-regional-and-custom-proxies";
const FORWARDING_PROFILE_SOURCE_APPS_ENDPOINT: &str =
    "/config/mobile-agent/v1/forwarding-profile-source-applications";
const FORWARDING_PROFILE_USER_LOCATIONS_ENDPOINT: &str =
    "/config/mobile-agent/v1/forwarding-profile-user-locations";
const GLOBAL_SETTINGS_ENDPOINT: &str = "/config/mobile-agent/v1/global-settings";
const INFRASTRUCTURE_SETTINGS_ENDPOINT: &str = "/config/mobile-agent/v1/infrastructure-settings";
const TUNNEL_PROFILES_ENDPOINT: &str = "/config/mobile-agent/v1/tunnel-profiles";
const MOBILE_USERS_LOCATIONS_ENDPOINT: &str = "/sse/config/v1/mobile-agent/locations";
const MOBILE_USERS_ENABLE_ENDPOINT: &str = "/sse/config/v1/mobile-agent/enable";

fn validate_mobile_users_folder_patch(folder: &Patch<String>) -> Result<()> {
    match folder {
        Patch::Unset | Patch::Null => Ok(()),
        Patch::Value(v) if v == MOBILE_USERS_FOLDER => Ok(()),
        Patch::Value(_) => Err(Error::new(ErrorKind::Validation)),
    }
}

fn normalize_mobile_users_list_options(query: &ListOptions) -> Result<ListOptions> {
    let mut normalized = query.clone();
    match &normalized.container {
        None => {
            normalized.container = Some(Container::folder(MOBILE_USERS_FOLDER)?);
        }
        Some(Container::Folder(folder)) if folder == MOBILE_USERS_FOLDER => {}
        Some(_) => return Err(Error::new(ErrorKind::Validation)),
    }
    Ok(normalized)
}

fn mobile_users_query() -> Vec<(String, String)> {
    vec![("folder".to_owned(), MOBILE_USERS_FOLDER.to_owned())]
}

/// Client for GlobalProtect Agent Profiles (`/config/mobile-agent/v1/agent-profiles`).
///
/// Agent profiles are addressed by `name` within `folder="Mobile Users"` (no `/{id}` routes).
#[derive(Clone)]
pub struct AgentProfilesClient {
    client: Client,
}

impl std::fmt::Debug for AgentProfilesClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AgentProfilesClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl AgentProfilesClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Create an Agent Profile (`POST /config/mobile-agent/v1/agent-profiles?folder=Mobile+Users`).
    pub async fn create(
        &self,
        request: &AgentProfilesCreateModel,
        options: Option<&RequestOptions>,
    ) -> Result<AgentProfilesResponseModel> {
        validate_mobile_users_folder_patch(&request.folder)?;
        let req = RawRequest::new(Method::POST, AGENT_PROFILES_ENDPOINT)
            .named("prisma_access.mobile_agent.agent_profiles.create")
            .query(mobile_users_query())
            .json(request, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    /// Update an Agent Profile (`PUT /config/mobile-agent/v1/agent-profiles?folder=Mobile+Users`).
    ///
    /// Returns `Ok(None)` when the API responds with `200 OK` and an empty body.
    pub async fn update(
        &self,
        request: &AgentProfilesUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<Option<AgentProfilesResponseModel>> {
        validate_mobile_users_folder_patch(&request.folder)?;
        let req = RawRequest::new(Method::PUT, AGENT_PROFILES_ENDPOINT)
            .named("prisma_access.mobile_agent.agent_profiles.update")
            .query(mobile_users_query())
            .json(request, self.client.limits().max_request_bytes)?;
        send_optional_json(&self.client, req, options).await
    }

    /// List a single page of Agent Profiles (`folder="Mobile Users"`).
    pub async fn list(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListPage<AgentProfilesResponseModel>> {
        let normalized = normalize_mobile_users_list_options(query)?;
        crud_list_page_flexible(
            &self.client,
            AGENT_PROFILES_ENDPOINT,
            "prisma_access.mobile_agent.agent_profiles.list",
            &normalized,
            ContainerPolicy::FolderOnly,
            false,
            options,
        )
        .await
    }

    /// Paginate through all Agent Profiles (`folder="Mobile Users"`).
    pub async fn list_all(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<AgentProfilesResponseModel>> {
        let normalized = normalize_mobile_users_list_options(query)?;
        crud_list_all_flexible(
            &self.client,
            AGENT_PROFILES_ENDPOINT,
            "prisma_access.mobile_agent.agent_profiles.list",
            &normalized,
            ContainerPolicy::FolderOnly,
            false,
            options,
        )
        .await
    }

    /// Fetch a single Agent Profile by exact `name` (`folder="Mobile Users"`).
    pub async fn fetch(
        &self,
        name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<AgentProfilesResponseModel>> {
        let folder = Container::folder(MOBILE_USERS_FOLDER)?;
        crud_fetch_by_name(
            &self.client,
            AGENT_PROFILES_ENDPOINT,
            "prisma_access.mobile_agent.agent_profiles.fetch",
            name,
            Some(&folder),
            ContainerPolicy::FolderOnly,
            options,
        )
        .await
    }

    /// Delete an Agent Profile by `name` (`DELETE ?name=...&folder=Mobile+Users`).
    pub async fn delete(&self, name: &str, options: Option<&RequestOptions>) -> Result<()> {
        validate_query_text(name)?;
        crud_delete_with_query(
            &self.client,
            AGENT_PROFILES_ENDPOINT,
            "prisma_access.mobile_agent.agent_profiles.delete",
            vec![
                ("name".to_owned(), name.to_owned()),
                ("folder".to_owned(), MOBILE_USERS_FOLDER.to_owned()),
            ],
            options,
        )
        .await
    }
}

/// Read-only client for GlobalProtect Agent Versions (`/config/mobile-agent/v1/agent-versions`).
#[derive(Clone)]
pub struct AgentVersionsClient {
    client: Client,
}

impl std::fmt::Debug for AgentVersionsClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AgentVersionsClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl AgentVersionsClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Retrieve the full `AgentVersionsModel` envelope (preserving unknown extension fields).
    pub async fn get(&self, options: Option<&RequestOptions>) -> Result<AgentVersionsModel> {
        let req = RawRequest::read(AGENT_VERSIONS_ENDPOINT)
            .named("prisma_access.mobile_agent.agent_versions.get");
        self.client.send_json(req, options).await
    }

    /// List all available GlobalProtect agent version strings.
    pub async fn list(&self, options: Option<&RequestOptions>) -> Result<Vec<String>> {
        Ok(self.get(options).await?.agent_versions)
    }

    /// Fetch a single agent version string matching `version` (case-insensitive).
    pub async fn fetch(
        &self,
        version: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<String>> {
        validate_query_text(version)?;
        let versions = self.list(options).await?;
        Ok(versions
            .into_iter()
            .find(|candidate| candidate.eq_ignore_ascii_case(version)))
    }
}

/// Client for GlobalProtect Authentication Settings (`/config/mobile-agent/v1/authentication-settings`).
///
/// Authentication settings return no `id` and are addressed by `name` within
/// `folder="Mobile Users"` (no `/{id}` routes).
#[derive(Clone)]
pub struct AuthSettingsClient {
    client: Client,
}

impl std::fmt::Debug for AuthSettingsClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuthSettingsClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl AuthSettingsClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Create Authentication Settings (`POST ?folder=Mobile+Users`, with `folder` omitted from JSON body).
    pub async fn create(
        &self,
        request: &AuthSettingsCreateModel,
        options: Option<&RequestOptions>,
    ) -> Result<AuthSettingsResponseModel> {
        validate_mobile_users_folder_patch(&request.folder)?;
        let mut payload =
            serde_json::to_value(request).map_err(|_| Error::new(ErrorKind::Validation))?;
        if let Some(map) = payload.as_object_mut() {
            map.remove("folder");
        }
        let req = RawRequest::new(Method::POST, AUTH_SETTINGS_ENDPOINT)
            .named("prisma_access.mobile_agent.auth_settings.create")
            .query(mobile_users_query())
            .json(&payload, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    /// Retrieve Authentication Settings by exact `name` (`GET ?name=...&folder=Mobile+Users`).
    ///
    /// Alias for [`Self::fetch`]; returns `Ok(None)` when no setting with `name` exists.
    pub async fn get(
        &self,
        name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<AuthSettingsResponseModel>> {
        self.fetch(name, options).await
    }

    /// Update Authentication Settings by `name` in the request body
    /// (`PUT /config/mobile-agent/v1/authentication-settings?folder=Mobile+Users`,
    /// with `folder` omitted from the JSON body).
    ///
    /// Locally validates that `request.name` is set and non-empty before dispatch.
    /// Returns `Ok(None)` when the API responds with `200 OK` and an empty body.
    pub async fn update(
        &self,
        request: &AuthSettingsUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<Option<AuthSettingsResponseModel>> {
        validate_mobile_users_folder_patch(&request.folder)?;
        match &request.name {
            Patch::Value(name) => validate_query_text(name)?,
            Patch::Unset | Patch::Null => return Err(Error::new(ErrorKind::Validation)),
        }
        let mut payload =
            serde_json::to_value(request).map_err(|_| Error::new(ErrorKind::Validation))?;
        if let Some(map) = payload.as_object_mut() {
            map.remove("folder");
        }
        let req = RawRequest::new(Method::PUT, AUTH_SETTINGS_ENDPOINT)
            .named("prisma_access.mobile_agent.auth_settings.update")
            .query(mobile_users_query())
            .json(&payload, self.client.limits().max_request_bytes)?;
        send_optional_json(&self.client, req, options).await
    }

    /// Delete Authentication Settings by `name` (`DELETE ?name=...&folder=Mobile+Users`).
    pub async fn delete(&self, name: &str, options: Option<&RequestOptions>) -> Result<()> {
        validate_query_text(name)?;
        crud_delete_with_query(
            &self.client,
            AUTH_SETTINGS_ENDPOINT,
            "prisma_access.mobile_agent.auth_settings.delete",
            vec![
                ("name".to_owned(), name.to_owned()),
                ("folder".to_owned(), MOBILE_USERS_FOLDER.to_owned()),
            ],
            options,
        )
        .await
    }

    /// Reorder Authentication Settings (`POST /config/mobile-agent/v1/authentication-settings/{name}:move?folder=Mobile+Users`).
    ///
    /// Locally validates `name` against path traversal, validates `folder` if present,
    /// and enforces `Before`/`After` vs. `Top`/`Bottom` destination semantics.
    pub async fn move_rule(
        &self,
        request: &AuthSettingsMoveModel,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_object_id(&request.name)?;
        validate_mobile_users_folder_patch(&request.folder)?;
        match (&request.r#where, &request.destination) {
            (MovePosition::Top | MovePosition::Bottom, Patch::Unset | Patch::Null) => {}
            (MovePosition::Before | MovePosition::After, Patch::Value(dest)) => {
                validate_query_text(dest)?;
            }
            (MovePosition::Unknown(_), _) => {}
            _ => return Err(Error::new(ErrorKind::Validation)),
        }
        let encoded_name = crate::config::encode_segment(&request.name)?;
        let path = format!("{AUTH_SETTINGS_ENDPOINT}/{encoded_name}:move");
        let req = RawRequest::new(Method::POST, path)
            .named("prisma_access.mobile_agent.auth_settings.move")
            .query(mobile_users_query())
            .json(request, self.client.limits().max_request_bytes)?;
        self.client.send_empty(req, options).await
    }

    /// List a single page of Authentication Settings (`folder="Mobile Users"`).
    pub async fn list(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListPage<AuthSettingsResponseModel>> {
        let normalized = normalize_mobile_users_list_options(query)?;
        crud_list_page_flexible(
            &self.client,
            AUTH_SETTINGS_ENDPOINT,
            "prisma_access.mobile_agent.auth_settings.list",
            &normalized,
            ContainerPolicy::FolderOnly,
            false,
            options,
        )
        .await
    }

    /// Paginate through all Authentication Settings (`folder="Mobile Users"`).
    pub async fn list_all(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<AuthSettingsResponseModel>> {
        let normalized = normalize_mobile_users_list_options(query)?;
        crud_list_all_flexible(
            &self.client,
            AUTH_SETTINGS_ENDPOINT,
            "prisma_access.mobile_agent.auth_settings.list",
            &normalized,
            ContainerPolicy::FolderOnly,
            false,
            options,
        )
        .await
    }

    /// Fetch Authentication Settings by exact `name` (`folder="Mobile Users"`).
    pub async fn fetch(
        &self,
        name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<AuthSettingsResponseModel>> {
        let folder = Container::folder(MOBILE_USERS_FOLDER)?;
        crud_fetch_by_name(
            &self.client,
            AUTH_SETTINGS_ENDPOINT,
            "prisma_access.mobile_agent.auth_settings.fetch",
            name,
            Some(&folder),
            ContainerPolicy::FolderOnly,
            options,
        )
        .await
    }
}

macro_rules! mobile_users_crud_client {
    (
        $(#[$meta:meta])*
        pub struct $client_name:ident {
            endpoint: $endpoint:expr,
            op_prefix: $op_prefix:literal,
            create: $create_ty:ty,
            update: $update_ty:ty,
            response: $resp_ty:ty,
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone)]
        pub struct $client_name {
            client: Client,
        }

        impl std::fmt::Debug for $client_name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct(stringify!($client_name))
                    .field("endpoint", self.client.endpoint())
                    .finish_non_exhaustive()
            }
        }

        impl $client_name {
            /// Construct directly from a client pointed at the Strata API endpoint.
            pub fn new(client: Client) -> Result<Self> {
                client.require_auth(crate::engine::AuthKind::Strata)?;
                Ok(Self { client })
            }

            pub(crate) fn from_validated(client: Client) -> Self {
                Self { client }
            }

            /// Create a resource (`POST` with `?folder=Mobile+Users`).
            pub async fn create(
                &self,
                request: &$create_ty,
                options: Option<&RequestOptions>,
            ) -> Result<$resp_ty> {
                let mut payload =
                    serde_json::to_value(request).map_err(|_| Error::new(ErrorKind::Validation))?;
                if let Some(map) = payload.as_object_mut() {
                    if let Some(folder_val) = map.remove("folder")
                        && folder_val.as_str() != Some(MOBILE_USERS_FOLDER)
                    {
                        return Err(Error::new(ErrorKind::Validation));
                    }
                }
                let req = RawRequest::new(Method::POST, $endpoint)
                    .named(concat!("prisma_access.mobile_agent.", $op_prefix, ".create"))
                    .query(mobile_users_query())
                    .json(&payload, self.client.limits().max_request_bytes)?;
                self.client.send_json(req, options).await
            }

            /// Retrieve a resource by ID (`GET /{id}`).
            pub async fn get(
                &self,
                id: &str,
                options: Option<&RequestOptions>,
            ) -> Result<$resp_ty> {
                crud_get(
                    &self.client,
                    $endpoint,
                    concat!("prisma_access.mobile_agent.", $op_prefix, ".get"),
                    id,
                    options,
                )
                .await
            }

            /// Update a resource by ID (`PUT /{id}`, stripping read-only `id` from body).
            pub async fn update(
                &self,
                id: &str,
                request: &$update_ty,
                options: Option<&RequestOptions>,
            ) -> Result<$resp_ty> {
                crud_update(
                    &self.client,
                    $endpoint,
                    concat!("prisma_access.mobile_agent.", $op_prefix, ".update"),
                    id,
                    request,
                    options,
                )
                .await
            }

            /// Delete a resource by ID (`DELETE /{id}`).
            pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
                crud_delete(
                    &self.client,
                    $endpoint,
                    concat!("prisma_access.mobile_agent.", $op_prefix, ".delete"),
                    id,
                    options,
                )
                .await
            }

            /// List a single page of resources (`folder="Mobile Users"`).
            pub async fn list(
                &self,
                query: &ListOptions,
                options: Option<&RequestOptions>,
            ) -> Result<ListPage<$resp_ty>> {
                let normalized = normalize_mobile_users_list_options(query)?;
                crud_list_page_flexible(
                    &self.client,
                    $endpoint,
                    concat!("prisma_access.mobile_agent.", $op_prefix, ".list"),
                    &normalized,
                    ContainerPolicy::FolderOnly,
                    false,
                    options,
                )
                .await
            }

            /// Paginate through all resources (`folder="Mobile Users"`).
            pub async fn list_all(
                &self,
                query: &ListOptions,
                options: Option<&RequestOptions>,
            ) -> Result<Vec<$resp_ty>> {
                let normalized = normalize_mobile_users_list_options(query)?;
                crud_list_all_flexible(
                    &self.client,
                    $endpoint,
                    concat!("prisma_access.mobile_agent.", $op_prefix, ".list"),
                    &normalized,
                    ContainerPolicy::FolderOnly,
                    false,
                    options,
                )
                .await
            }

            /// Fetch a single resource by exact `name` (`folder="Mobile Users"`).
            pub async fn fetch(
                &self,
                name: &str,
                options: Option<&RequestOptions>,
            ) -> Result<Option<$resp_ty>> {
                let folder = Container::folder(MOBILE_USERS_FOLDER)?;
                crud_fetch_by_name(
                    &self.client,
                    $endpoint,
                    concat!("prisma_access.mobile_agent.", $op_prefix, ".fetch"),
                    name,
                    Some(&folder),
                    ContainerPolicy::FolderOnly,
                    options,
                )
                .await
            }
        }
    };
}

mobile_users_crud_client! {
    /// Client for GlobalProtect Forwarding Profiles (`/config/mobile-agent/v1/forwarding-profiles`).
    pub struct ForwardingProfilesClient {
        endpoint: FORWARDING_PROFILES_ENDPOINT,
        op_prefix: "forwarding_profiles",
        create: ForwardingProfileCreateModel,
        update: ForwardingProfileUpdateModel,
        response: ForwardingProfileResponseModel,
    }
}

mobile_users_crud_client! {
    /// Client for GlobalProtect Forwarding Profile Destinations (`/config/mobile-agent/v1/forwarding-profile-destinations`).
    pub struct ForwardingProfileDestinationsClient {
        endpoint: FORWARDING_PROFILE_DESTINATIONS_ENDPOINT,
        op_prefix: "forwarding_profile_destinations",
        create: ForwardingProfileDestinationCreateModel,
        update: ForwardingProfileDestinationUpdateModel,
        response: ForwardingProfileDestinationResponseModel,
    }
}

mobile_users_crud_client! {
    /// Client for GlobalProtect Forwarding Profile Regional and Custom Proxies (`/config/mobile-agent/v1/forwarding-profile-regional-and-custom-proxies`).
    pub struct ForwardingProfileRegionalAndCustomProxiesClient {
        endpoint: FORWARDING_PROFILE_PROXIES_ENDPOINT,
        op_prefix: "forwarding_profile_regional_and_custom_proxies",
        create: ForwardingProfileRegionalAndCustomProxyCreateModel,
        update: ForwardingProfileRegionalAndCustomProxyUpdateModel,
        response: ForwardingProfileRegionalAndCustomProxyResponseModel,
    }
}

mobile_users_crud_client! {
    /// Client for GlobalProtect Forwarding Profile Source Applications (`/config/mobile-agent/v1/forwarding-profile-source-applications`).
    pub struct ForwardingProfileSourceApplicationsClient {
        endpoint: FORWARDING_PROFILE_SOURCE_APPS_ENDPOINT,
        op_prefix: "forwarding_profile_source_applications",
        create: ForwardingProfileSourceApplicationCreateModel,
        update: ForwardingProfileSourceApplicationUpdateModel,
        response: ForwardingProfileSourceApplicationResponseModel,
    }
}

mobile_users_crud_client! {
    /// Client for GlobalProtect Forwarding Profile User Locations (`/config/mobile-agent/v1/forwarding-profile-user-locations`).
    pub struct ForwardingProfileUserLocationsClient {
        endpoint: FORWARDING_PROFILE_USER_LOCATIONS_ENDPOINT,
        op_prefix: "forwarding_profile_user_locations",
        create: ForwardingProfileUserLocationCreateModel,
        update: ForwardingProfileUserLocationUpdateModel,
        response: ForwardingProfileUserLocationResponseModel,
    }
}

/// Singleton client for GlobalProtect Global Settings (`/config/mobile-agent/v1/global-settings`).
#[derive(Clone)]
pub struct GlobalSettingsClient {
    client: Client,
}

impl std::fmt::Debug for GlobalSettingsClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GlobalSettingsClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl GlobalSettingsClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Get the tenant's GlobalProtect Global Settings (`GET /config/mobile-agent/v1/global-settings`).
    pub async fn get(
        &self,
        options: Option<&RequestOptions>,
    ) -> Result<GlobalSettingsResponseModel> {
        let req = RawRequest::read(GLOBAL_SETTINGS_ENDPOINT)
            .named("prisma_access.mobile_agent.global_settings.get");
        self.client.send_json(req, options).await
    }

    /// Update GlobalProtect Global Settings (`PUT /config/mobile-agent/v1/global-settings`).
    ///
    /// Rejects empty update payloads locally (`ErrorKind::Validation`). Returns `Ok(None)`
    /// when the API replies with `200 OK` and an empty body.
    pub async fn update(
        &self,
        request: &GlobalSettingsUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<Option<GlobalSettingsResponseModel>> {
        if request.agent_version.is_unset()
            && request.manual_gateway.is_unset()
            && request.extensions.is_empty()
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        let req = RawRequest::new(Method::PUT, GLOBAL_SETTINGS_ENDPOINT)
            .named("prisma_access.mobile_agent.global_settings.update")
            .json(request, self.client.limits().max_request_bytes)?;
        send_optional_json(&self.client, req, options).await
    }
}

/// Client for GlobalProtect Infrastructure Settings (`/config/mobile-agent/v1/infrastructure-settings`).
///
/// Addressed by `name` within `folder="Mobile Users"` (no `/{id}` routes).
#[derive(Clone)]
pub struct InfrastructureSettingsClient {
    client: Client,
}

impl std::fmt::Debug for InfrastructureSettingsClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InfrastructureSettingsClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl InfrastructureSettingsClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Create Infrastructure Settings (`POST ?folder=Mobile+Users`).
    ///
    /// Returns `Ok(None)` when the API responds with `201 Created` and an empty body.
    pub async fn create(
        &self,
        request: &InfrastructureSettingsCreateModel,
        options: Option<&RequestOptions>,
    ) -> Result<Option<InfrastructureSettingsResponseModel>> {
        let req = RawRequest::new(Method::POST, INFRASTRUCTURE_SETTINGS_ENDPOINT)
            .named("prisma_access.mobile_agent.infrastructure_settings.create")
            .query(mobile_users_query())
            .json(request, self.client.limits().max_request_bytes)?;
        send_optional_json(&self.client, req, options).await
    }

    /// Update Infrastructure Settings (`PUT ?folder=Mobile+Users`).
    ///
    /// Returns `Ok(None)` when the API responds with `200 OK` and an empty body.
    pub async fn update(
        &self,
        request: &InfrastructureSettingsUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<Option<InfrastructureSettingsResponseModel>> {
        let req = RawRequest::new(Method::PUT, INFRASTRUCTURE_SETTINGS_ENDPOINT)
            .named("prisma_access.mobile_agent.infrastructure_settings.update")
            .query(mobile_users_query())
            .json(request, self.client.limits().max_request_bytes)?;
        send_optional_json(&self.client, req, options).await
    }

    /// List Infrastructure Settings matching required `name` within `folder="Mobile Users"`.
    ///
    /// Supports `{"data": [...]}`, direct JSON arrays, and one-level nested arrays returned by SCM.
    pub async fn list(
        &self,
        name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<InfrastructureSettingsResponseModel>> {
        validate_query_text(name)?;
        let req = RawRequest::read(INFRASTRUCTURE_SETTINGS_ENDPOINT)
            .named("prisma_access.mobile_agent.infrastructure_settings.list")
            .query(vec![
                ("name".to_owned(), name.to_owned()),
                ("folder".to_owned(), MOBILE_USERS_FOLDER.to_owned()),
            ]);
        let raw: JsonValue = self.client.send_json(req, options).await?;
        let value = raw.into_value();
        let items: Vec<serde_json::Value> = match value {
            serde_json::Value::Array(arr) => {
                let mut flattened = Vec::new();
                for entry in arr {
                    match entry {
                        serde_json::Value::Array(inner) => flattened.extend(inner),
                        other => flattened.push(other),
                    }
                }
                flattened
            }
            serde_json::Value::Object(mut obj) => {
                let Some(serde_json::Value::Array(data)) = obj.remove("data") else {
                    return Err(Error::new(ErrorKind::Decode));
                };
                data
            }
            _ => return Err(Error::new(ErrorKind::Decode)),
        };
        items
            .into_iter()
            .map(|item| {
                crate::json_decode::from_value(item).map_err(|_| Error::new(ErrorKind::Decode))
            })
            .collect()
    }

    /// Fetch Infrastructure Settings by exact `name` (`folder="Mobile Users"`).
    pub async fn fetch(
        &self,
        name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<InfrastructureSettingsResponseModel>> {
        let items = self.list(name, options).await?;
        Ok(items.into_iter().find(|item| item.name == name))
    }

    /// Delete Infrastructure Settings by `name` (`DELETE ?name=...&folder=Mobile+Users`).
    pub async fn delete(&self, name: &str, options: Option<&RequestOptions>) -> Result<()> {
        validate_query_text(name)?;
        crud_delete_with_query(
            &self.client,
            INFRASTRUCTURE_SETTINGS_ENDPOINT,
            "prisma_access.mobile_agent.infrastructure_settings.delete",
            vec![
                ("name".to_owned(), name.to_owned()),
                ("folder".to_owned(), MOBILE_USERS_FOLDER.to_owned()),
            ],
            options,
        )
        .await
    }
}

/// Client for GlobalProtect Tunnel Profiles (`/config/mobile-agent/v1/tunnel-profiles`).
///
/// Addressed by `name` within `folder="Mobile Users"` (no `/{id}` routes).
#[derive(Clone)]
pub struct TunnelProfilesClient {
    client: Client,
}

impl std::fmt::Debug for TunnelProfilesClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TunnelProfilesClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl TunnelProfilesClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Create a Tunnel Profile (`POST ?folder=Mobile+Users`).
    pub async fn create(
        &self,
        request: &TunnelProfileCreateModel,
        options: Option<&RequestOptions>,
    ) -> Result<TunnelProfileResponseModel> {
        let req = RawRequest::new(Method::POST, TUNNEL_PROFILES_ENDPOINT)
            .named("prisma_access.mobile_agent.tunnel_profiles.create")
            .query(mobile_users_query())
            .json(request, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    /// Update a Tunnel Profile (`PUT ?folder=Mobile+Users`, no `/{id}` path segment).
    pub async fn update(
        &self,
        request: &TunnelProfileUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<TunnelProfileResponseModel> {
        let req = RawRequest::new(Method::PUT, TUNNEL_PROFILES_ENDPOINT)
            .named("prisma_access.mobile_agent.tunnel_profiles.update")
            .query(mobile_users_query())
            .json(request, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    /// List a single page of Tunnel Profiles (`folder="Mobile Users"`).
    pub async fn list(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListPage<TunnelProfileResponseModel>> {
        let normalized = normalize_mobile_users_list_options(query)?;
        crud_list_page_flexible(
            &self.client,
            TUNNEL_PROFILES_ENDPOINT,
            "prisma_access.mobile_agent.tunnel_profiles.list",
            &normalized,
            ContainerPolicy::FolderOnly,
            false,
            options,
        )
        .await
    }

    /// Paginate through all Tunnel Profiles (`folder="Mobile Users"`).
    pub async fn list_all(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<TunnelProfileResponseModel>> {
        let normalized = normalize_mobile_users_list_options(query)?;
        crud_list_all_flexible(
            &self.client,
            TUNNEL_PROFILES_ENDPOINT,
            "prisma_access.mobile_agent.tunnel_profiles.list",
            &normalized,
            ContainerPolicy::FolderOnly,
            false,
            options,
        )
        .await
    }

    /// Fetch a Tunnel Profile by exact `name` (`folder="Mobile Users"`).
    pub async fn fetch(
        &self,
        name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<TunnelProfileResponseModel>> {
        let folder = Container::folder(MOBILE_USERS_FOLDER)?;
        crud_fetch_by_name(
            &self.client,
            TUNNEL_PROFILES_ENDPOINT,
            "prisma_access.mobile_agent.tunnel_profiles.fetch",
            name,
            Some(&folder),
            ContainerPolicy::FolderOnly,
            options,
        )
        .await
    }

    /// Delete a Tunnel Profile by `name` (`DELETE ?name=...&folder=Mobile+Users`).
    pub async fn delete(&self, name: &str, options: Option<&RequestOptions>) -> Result<()> {
        validate_query_text(name)?;
        crud_delete_with_query(
            &self.client,
            TUNNEL_PROFILES_ENDPOINT,
            "prisma_access.mobile_agent.tunnel_profiles.delete",
            vec![
                ("name".to_owned(), name.to_owned()),
                ("folder".to_owned(), MOBILE_USERS_FOLDER.to_owned()),
            ],
            options,
        )
        .await
    }
}

/// Client for Prisma Access Mobile Users locations (`/sse/config/v1/mobile-agent/locations`).
///
/// Targets `https://api.sase.paloaltonetworks.com` via an explicitly admitted SASE client.
#[derive(Clone)]
pub struct MobileUsersLocationsClient {
    client: Client,
}

impl std::fmt::Debug for MobileUsersLocationsClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MobileUsersLocationsClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

fn validate_mobile_users_locations(request: &MobileUsersLocationsModel) -> Result<()> {
    if request.region.is_unset() && request.extensions.is_empty() {
        return Err(Error::new(ErrorKind::Validation));
    }
    if let Optional::Value(regions) = &request.region {
        for region in regions {
            if let Optional::Value(name) = &region.name {
                validate_query_text(name)?;
            }
            if let Optional::Value(locations) = &region.locations {
                for location in locations {
                    validate_query_text(location)?;
                }
            }
        }
    }
    Ok(())
}

impl MobileUsersLocationsClient {
    /// Construct directly from a client pointed at the SASE API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Retrieve selected GlobalProtect Mobile Users locations
    /// (`GET /sse/config/v1/mobile-agent/locations?folder=Mobile+Users`).
    ///
    /// Supports paginated `{"data": [...], "limit": ..., "offset": ..., "total": ...}`
    /// envelopes, direct JSON arrays `[...]`, and singleton `{"region": [...]}` objects.
    pub async fn get(
        &self,
        options: Option<&RequestOptions>,
    ) -> Result<ListPage<MobileUsersLocationsModel>> {
        let req = RawRequest::read(MOBILE_USERS_LOCATIONS_ENDPOINT)
            .named("prisma_access.mobile_agent.mobile_users_locations.get")
            .query(mobile_users_query());
        let raw: JsonValue = self.client.send_json(req, options).await?;
        let value = raw.into_value();
        match value {
            serde_json::Value::Array(items) => {
                let data: Vec<MobileUsersLocationsModel> = items
                    .into_iter()
                    .map(|item| {
                        crate::json_decode::from_value(item)
                            .map_err(|_| Error::new(ErrorKind::Decode))
                    })
                    .collect::<Result<_>>()?;
                let count = data.len() as u64;
                Ok(ListPage {
                    data,
                    offset: Some(0),
                    limit: Some(count),
                    total: Some(count),
                    extensions: Extensions::default(),
                })
            }
            serde_json::Value::Object(ref map) if map.contains_key("data") => {
                crate::json_decode::from_value(value).map_err(|_| Error::new(ErrorKind::Decode))
            }
            serde_json::Value::Object(_) => {
                let single: MobileUsersLocationsModel = crate::json_decode::from_value(value)
                    .map_err(|_| Error::new(ErrorKind::Decode))?;
                Ok(ListPage {
                    data: vec![single],
                    offset: Some(0),
                    limit: Some(1),
                    total: Some(1),
                    extensions: Extensions::default(),
                })
            }
            _ => Err(Error::new(ErrorKind::Decode)),
        }
    }

    /// Alias for [`Self::get`] matching OpenAPI `ListGlobalProtectLocations`.
    pub async fn list(
        &self,
        options: Option<&RequestOptions>,
    ) -> Result<ListPage<MobileUsersLocationsModel>> {
        self.get(options).await
    }

    /// Update selected GlobalProtect Mobile Users locations
    /// (`PUT /sse/config/v1/mobile-agent/locations?folder=Mobile+Users`).
    ///
    /// Rejects completely empty payloads or blank/control-character region/location
    /// names locally before dispatch. Returns `Ok(None)` when the API responds with
    /// `200 OK` and an empty body.
    pub async fn update(
        &self,
        request: &MobileUsersLocationsModel,
        options: Option<&RequestOptions>,
    ) -> Result<Option<MobileUsersLocationsModel>> {
        validate_mobile_users_locations(request)?;
        let req = RawRequest::new(Method::PUT, MOBILE_USERS_LOCATIONS_ENDPOINT)
            .named("prisma_access.mobile_agent.mobile_users_locations.update")
            .query(mobile_users_query())
            .json(request, self.client.limits().max_request_bytes)?;
        send_optional_json(&self.client, req, options).await
    }
}

/// Client for Prisma Access GlobalProtect Mobile Users enablement
/// (`/sse/config/v1/mobile-agent/enable`).
///
/// Targets `https://api.sase.paloaltonetworks.com` via an explicitly admitted SASE client.
#[derive(Clone)]
pub struct MobileUsersEnableClient {
    client: Client,
}

impl std::fmt::Debug for MobileUsersEnableClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MobileUsersEnableClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl MobileUsersEnableClient {
    /// Construct directly from a client pointed at the SASE API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Get GlobalProtect Mobile Users enablement status
    /// (`GET /sse/config/v1/mobile-agent/enable`).
    pub async fn get(&self, options: Option<&RequestOptions>) -> Result<MobileUsersEnableStatus> {
        let req = RawRequest::read(MOBILE_USERS_ENABLE_ENDPOINT)
            .named("prisma_access.mobile_agent.mobile_users_enable.get");
        self.client.send_json(req, options).await
    }

    /// Enable GlobalProtect Mobile Users on the tenant
    /// (`POST /sse/config/v1/mobile-agent/enable`).
    ///
    /// Non-replayable mutation. Returns `Ok(None)` when the API responds with
    /// `201 Created` / `200 OK` and an empty body, or `Ok(Some(status))` when a
    /// JSON status payload is returned.
    pub async fn enable(
        &self,
        options: Option<&RequestOptions>,
    ) -> Result<Option<MobileUsersEnableStatus>> {
        let req = RawRequest::new(Method::POST, MOBILE_USERS_ENABLE_ENDPOINT)
            .named("prisma_access.mobile_agent.mobile_users_enable.enable");
        send_optional_json(&self.client, req, options).await
    }
}
