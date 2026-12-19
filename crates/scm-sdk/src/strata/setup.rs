//! Strata Cloud Manager Setup configuration clients (`devices`, `folders`, `labels`, `snippets`, `variables`).
//!
//! Covers all 5 Setup services from pinned `pan-scm-sdk 0.15.1` and `pan.dev` `config-setup` contracts:
//! - [`DeviceClient`] (`/config/setup/v1/devices`)
//! - [`FolderClient`] (`/config/setup/v1/folders`)
//! - [`LabelClient`] (`/config/setup/v1/labels`)
//! - [`SnippetClient`] (`/config/setup/v1/snippets`)
//! - [`VariableClient`] (`/config/setup/v1/variables`)

use crate::{
    Client, Error, ErrorKind, RawRequest, RequestOptions, Result,
    scm_config::{
        Container, ContainerPolicy, ListOptions, ListPage, crud_create, crud_delete,
        crud_fetch_by_name, crud_get, crud_list_all_flexible, crud_list_page_flexible, crud_update,
        send_single_or_first, validate_object_id, validate_query_text,
    },
};
use http::Method;

/// Native typed models for Strata Setup services.
pub mod models {
    pub use crate::models::strata_setup::*;
}

use models::{
    device::{DeviceResponseModel, DeviceUpdateModel},
    folder::{FolderCreateModel, FolderResponseModel, FolderUpdateModel},
    label::{LabelCreateModel, LabelResponseModel, LabelUpdateModel},
    snippet::{SnippetCreateModel, SnippetResponseModel, SnippetUpdateModel},
    variable::{VariableCreateModel, VariableResponseModel, VariableUpdateModel},
};

const DEVICES_ENDPOINT: &str = "/config/setup/v1/devices";
const FOLDERS_ENDPOINT: &str = "/config/setup/v1/folders";
const LABELS_ENDPOINT: &str = "/config/setup/v1/labels";
const SNIPPETS_ENDPOINT: &str = "/config/setup/v1/snippets";
const VARIABLES_ENDPOINT: &str = "/config/setup/v1/variables";

/// Client for Strata Cloud Manager Setup Devices (`/config/setup/v1/devices`).
///
/// Devices are onboarded out-of-band; supports `get`, `update`, `list`, `list_all`, and `fetch`.
#[derive(Clone)]
pub struct DeviceClient {
    client: Client,
}

impl std::fmt::Debug for DeviceClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeviceClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl DeviceClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Retrieve a device by ID (`GET /config/setup/v1/devices/{id}`).
    ///
    /// Handles both direct JSON object responses and single-element JSON array responses.
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<DeviceResponseModel> {
        validate_object_id(id)?;
        let req = RawRequest::read(DEVICES_ENDPOINT)
            .segment(id)?
            .named("strata.setup.devices.get");
        send_single_or_first(&self.client, req, options).await
    }

    /// Update writable device fields (`PUT /config/setup/v1/devices/{id}`, stripping `id` from body).
    ///
    /// Handles both direct JSON object responses and single-element JSON array responses.
    pub async fn update(
        &self,
        id: &str,
        request: &DeviceUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<DeviceResponseModel> {
        validate_object_id(id)?;
        let mut payload =
            serde_json::to_value(request).map_err(|_| Error::new(ErrorKind::Validation))?;
        if let Some(map) = payload.as_object_mut() {
            map.remove("id");
        }
        let req = RawRequest::new(Method::PUT, DEVICES_ENDPOINT)
            .segment(id)?
            .named("strata.setup.devices.update")
            .json(&payload, self.client.limits().max_request_bytes)?;
        send_single_or_first(&self.client, req, options).await
    }

    /// List a single page of devices.
    pub async fn list(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListPage<DeviceResponseModel>> {
        crud_list_page_flexible(
            &self.client,
            DEVICES_ENDPOINT,
            "strata.setup.devices.list",
            query,
            ContainerPolicy::None,
            false,
            options,
        )
        .await
    }

    /// Paginate through all devices.
    pub async fn list_all(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<DeviceResponseModel>> {
        crud_list_all_flexible(
            &self.client,
            DEVICES_ENDPOINT,
            "strata.setup.devices.list",
            query,
            ContainerPolicy::None,
            false,
            options,
        )
        .await
    }

    /// Fetch a device by exact `name`.
    pub async fn fetch(
        &self,
        name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<DeviceResponseModel>> {
        validate_query_text(name)?;
        let all = self.list_all(&ListOptions::new(), options).await?;
        Ok(all
            .into_iter()
            .find(|device| device.name.as_ref() == crate::data::Patch::Value(&name.to_owned())))
    }
}

/// Client for Strata Cloud Manager Setup Folders (`/config/setup/v1/folders`).
#[derive(Clone)]
pub struct FolderClient {
    client: Client,
}

impl std::fmt::Debug for FolderClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FolderClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl FolderClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Create a Folder (`POST /config/setup/v1/folders`).
    pub async fn create(
        &self,
        request: &FolderCreateModel,
        options: Option<&RequestOptions>,
    ) -> Result<FolderResponseModel> {
        crud_create(
            &self.client,
            FOLDERS_ENDPOINT,
            "strata.setup.folders.create",
            request,
            options,
        )
        .await
    }

    /// Retrieve a Folder by UUID (`GET /config/setup/v1/folders/{id}`).
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<FolderResponseModel> {
        crud_get(
            &self.client,
            FOLDERS_ENDPOINT,
            "strata.setup.folders.get",
            id,
            options,
        )
        .await
    }

    /// Update a Folder (`PUT /config/setup/v1/folders/{id}`, stripping `id` from body).
    ///
    /// Snippet associations are managed via the `snippets` field on [`FolderUpdateModel`].
    pub async fn update(
        &self,
        id: &str,
        request: &FolderUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<FolderResponseModel> {
        crud_update(
            &self.client,
            FOLDERS_ENDPOINT,
            "strata.setup.folders.update",
            id,
            request,
            options,
        )
        .await
    }

    /// Delete a Folder by UUID (`DELETE /config/setup/v1/folders/{id}`).
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        crud_delete(
            &self.client,
            FOLDERS_ENDPOINT,
            "strata.setup.folders.delete",
            id,
            options,
        )
        .await
    }

    /// List a single page of Folders.
    pub async fn list(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListPage<FolderResponseModel>> {
        crud_list_page_flexible(
            &self.client,
            FOLDERS_ENDPOINT,
            "strata.setup.folders.list",
            query,
            ContainerPolicy::None,
            false,
            options,
        )
        .await
    }

    /// Paginate through all Folders.
    pub async fn list_all(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<FolderResponseModel>> {
        crud_list_all_flexible(
            &self.client,
            FOLDERS_ENDPOINT,
            "strata.setup.folders.list",
            query,
            ContainerPolicy::None,
            false,
            options,
        )
        .await
    }

    /// Fetch a Folder by exact `name`.
    pub async fn fetch(
        &self,
        name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<FolderResponseModel>> {
        crud_fetch_by_name(
            &self.client,
            FOLDERS_ENDPOINT,
            "strata.setup.folders.fetch",
            name,
            None,
            ContainerPolicy::None,
            options,
        )
        .await
    }
}

/// Client for Strata Cloud Manager Setup Labels (`/config/setup/v1/labels`).
#[derive(Clone)]
pub struct LabelClient {
    client: Client,
}

impl std::fmt::Debug for LabelClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LabelClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl LabelClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Create a Label (`POST /config/setup/v1/labels`).
    pub async fn create(
        &self,
        request: &LabelCreateModel,
        options: Option<&RequestOptions>,
    ) -> Result<LabelResponseModel> {
        crud_create(
            &self.client,
            LABELS_ENDPOINT,
            "strata.setup.labels.create",
            request,
            options,
        )
        .await
    }

    /// Retrieve a Label by UUID (`GET /config/setup/v1/labels/{id}`).
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<LabelResponseModel> {
        crud_get(
            &self.client,
            LABELS_ENDPOINT,
            "strata.setup.labels.get",
            id,
            options,
        )
        .await
    }

    /// Update a Label (`PUT /config/setup/v1/labels/{id}`).
    ///
    /// Handles both direct JSON object responses and single-element JSON array responses.
    pub async fn update(
        &self,
        id: &str,
        request: &LabelUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<LabelResponseModel> {
        validate_object_id(id)?;
        let mut payload =
            serde_json::to_value(request).map_err(|_| Error::new(ErrorKind::Validation))?;
        if let Some(map) = payload.as_object_mut() {
            map.remove("id");
        }
        let req = RawRequest::new(Method::PUT, LABELS_ENDPOINT)
            .segment(id)?
            .named("strata.setup.labels.update")
            .json(&payload, self.client.limits().max_request_bytes)?;
        send_single_or_first(&self.client, req, options).await
    }

    /// Delete a Label by UUID (`DELETE /config/setup/v1/labels/{id}`).
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        crud_delete(
            &self.client,
            LABELS_ENDPOINT,
            "strata.setup.labels.delete",
            id,
            options,
        )
        .await
    }

    /// List a single page of Labels.
    pub async fn list(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListPage<LabelResponseModel>> {
        crud_list_page_flexible(
            &self.client,
            LABELS_ENDPOINT,
            "strata.setup.labels.list",
            query,
            ContainerPolicy::None,
            false,
            options,
        )
        .await
    }

    /// Paginate through all Labels.
    pub async fn list_all(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<LabelResponseModel>> {
        crud_list_all_flexible(
            &self.client,
            LABELS_ENDPOINT,
            "strata.setup.labels.list",
            query,
            ContainerPolicy::None,
            false,
            options,
        )
        .await
    }

    /// Fetch a Label by exact `name`.
    pub async fn fetch(
        &self,
        name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<LabelResponseModel>> {
        crud_fetch_by_name(
            &self.client,
            LABELS_ENDPOINT,
            "strata.setup.labels.fetch",
            name,
            None,
            ContainerPolicy::None,
            options,
        )
        .await
    }
}

/// Client for Strata Cloud Manager Setup Snippets (`/config/setup/v1/snippets`).
///
/// Note: The SCM Setup API exposes no standalone snippet-folder association endpoint;
/// associate snippets with folders via [`FolderClient::update`] (`snippets` field).
#[derive(Clone)]
pub struct SnippetClient {
    client: Client,
}

impl std::fmt::Debug for SnippetClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SnippetClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl SnippetClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Create a Snippet (`POST /config/setup/v1/snippets`).
    pub async fn create(
        &self,
        request: &SnippetCreateModel,
        options: Option<&RequestOptions>,
    ) -> Result<SnippetResponseModel> {
        crud_create(
            &self.client,
            SNIPPETS_ENDPOINT,
            "strata.setup.snippets.create",
            request,
            options,
        )
        .await
    }

    /// Retrieve a Snippet by UUID (`GET /config/setup/v1/snippets/{id}`).
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SnippetResponseModel> {
        crud_get(
            &self.client,
            SNIPPETS_ENDPOINT,
            "strata.setup.snippets.get",
            id,
            options,
        )
        .await
    }

    /// Update a Snippet (`PUT /config/setup/v1/snippets/{id}`).
    pub async fn update(
        &self,
        id: &str,
        request: &SnippetUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<SnippetResponseModel> {
        crud_update(
            &self.client,
            SNIPPETS_ENDPOINT,
            "strata.setup.snippets.update",
            id,
            request,
            options,
        )
        .await
    }

    /// Delete a Snippet by UUID (`DELETE /config/setup/v1/snippets/{id}`).
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        crud_delete(
            &self.client,
            SNIPPETS_ENDPOINT,
            "strata.setup.snippets.delete",
            id,
            options,
        )
        .await
    }

    /// List a single page of Snippets.
    pub async fn list(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListPage<SnippetResponseModel>> {
        crud_list_page_flexible(
            &self.client,
            SNIPPETS_ENDPOINT,
            "strata.setup.snippets.list",
            query,
            ContainerPolicy::None,
            false,
            options,
        )
        .await
    }

    /// Paginate through all Snippets.
    pub async fn list_all(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<SnippetResponseModel>> {
        crud_list_all_flexible(
            &self.client,
            SNIPPETS_ENDPOINT,
            "strata.setup.snippets.list",
            query,
            ContainerPolicy::None,
            false,
            options,
        )
        .await
    }

    /// Fetch a Snippet by exact `name`.
    pub async fn fetch(
        &self,
        name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<SnippetResponseModel>> {
        crud_fetch_by_name(
            &self.client,
            SNIPPETS_ENDPOINT,
            "strata.setup.snippets.fetch",
            name,
            None,
            ContainerPolicy::None,
            options,
        )
        .await
    }
}

/// Client for Strata Cloud Manager Setup Variables (`/config/setup/v1/variables`).
#[derive(Clone)]
pub struct VariableClient {
    client: Client,
}

impl std::fmt::Debug for VariableClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VariableClient")
            .field("endpoint", self.client.endpoint())
            .finish_non_exhaustive()
    }
}

impl VariableClient {
    /// Construct directly from a client pointed at the Strata API endpoint.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_validated(client: Client) -> Self {
        Self { client }
    }

    /// Create a Variable (`POST /config/setup/v1/variables`).
    pub async fn create(
        &self,
        request: &VariableCreateModel,
        options: Option<&RequestOptions>,
    ) -> Result<VariableResponseModel> {
        crud_create(
            &self.client,
            VARIABLES_ENDPOINT,
            "strata.setup.variables.create",
            request,
            options,
        )
        .await
    }

    /// Retrieve a Variable by UUID (`GET /config/setup/v1/variables/{id}`).
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<VariableResponseModel> {
        crud_get(
            &self.client,
            VARIABLES_ENDPOINT,
            "strata.setup.variables.get",
            id,
            options,
        )
        .await
    }

    /// Update a Variable (`PUT /config/setup/v1/variables/{id}`).
    pub async fn update(
        &self,
        id: &str,
        request: &VariableUpdateModel,
        options: Option<&RequestOptions>,
    ) -> Result<VariableResponseModel> {
        crud_update(
            &self.client,
            VARIABLES_ENDPOINT,
            "strata.setup.variables.update",
            id,
            request,
            options,
        )
        .await
    }

    /// Delete a Variable by UUID (`DELETE /config/setup/v1/variables/{id}`).
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        crud_delete(
            &self.client,
            VARIABLES_ENDPOINT,
            "strata.setup.variables.delete",
            id,
            options,
        )
        .await
    }

    /// List a single page of Variables (supports `folder`, `snippet`, or `device` containers).
    pub async fn list(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListPage<VariableResponseModel>> {
        crud_list_page_flexible(
            &self.client,
            VARIABLES_ENDPOINT,
            "strata.setup.variables.list",
            query,
            ContainerPolicy::FolderSnippetDevice,
            false,
            options,
        )
        .await
    }

    /// Paginate through all Variables matching `query`.
    pub async fn list_all(
        &self,
        query: &ListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<VariableResponseModel>> {
        crud_list_all_flexible(
            &self.client,
            VARIABLES_ENDPOINT,
            "strata.setup.variables.list",
            query,
            ContainerPolicy::FolderSnippetDevice,
            false,
            options,
        )
        .await
    }

    /// Fetch a Variable by exact `name` within `container`.
    pub async fn fetch(
        &self,
        name: &str,
        container: &Container,
        options: Option<&RequestOptions>,
    ) -> Result<Option<VariableResponseModel>> {
        crud_fetch_by_name(
            &self.client,
            VARIABLES_ENDPOINT,
            "strata.setup.variables.fetch",
            name,
            Some(container),
            ContainerPolicy::FolderSnippetDevice,
            options,
        )
        .await
    }
}
