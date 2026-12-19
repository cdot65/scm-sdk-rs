//! Prisma Access Browser Management Console clients covering all 79 paths / 126 operations.

use super::models_impl::{
    ApplicationGroupsListOptions, ApplicationTagsListOptions, ApplicationType,
    ApplicationsListOptions, BrowserApplication, BrowserApplicationGroup, BrowserApplicationTag,
    BrowserAssetUpload, BrowserCategoryList, BrowserDevice, BrowserDeviceGroup, BrowserPage,
    BrowserPendingChangesPage, BrowserPolicyItem, BrowserProviderList, BrowserResource,
    BrowserUser, BrowserUserGroup, BrowserUserRequest, BulkDeleteApplicationsRequest,
    ConfigurationVersion, DeviceGroupsListOptions, DeviceIdsRequest, DevicesListOptions,
    EvidenceListOptions, PartialPublishDraftRequest, PendingChangesOptions, PolicyOverviewOptions,
    PublishDraftRequest, TerraformExportOptions, UserGroupMembersOptions, UserGroupsListOptions,
    UserIdsRequest, UserRequestActionRequest, UserRequestsListOptions, UsersListOptions,
    validate_nonblank,
};
use crate::{
    Client, Error, ErrorKind, RawRequest, RequestOptions, Result, models::BinaryFile,
    multipart::Multipart,
};
use http::Method;

const HEADER_PREVIEW: &str = "x-prisma-browser-preview";

fn validate_segment(value: &str) -> Result<()> {
    validate_nonblank(value)?;
    if value == "."
        || value == ".."
        || value.contains(['/', '\\', '?', '#'])
        || value.to_ascii_lowercase().contains("%2f")
        || value.to_ascii_lowercase().contains("%2e")
    {
        return Err(Error::new(ErrorKind::Validation));
    }
    crate::config::encode_segment(value).map(|_| ())
}

fn scope_browser_client(client: Client) -> Result<Client> {
    client.require_auth(crate::engine::AuthKind::Strata)?;
    if client.oauth_context().is_some() {
        client.with_tsg_header(false)
    } else {
        Ok(client)
    }
}

/// Parent-level Prisma Access Browser Management Console client (`/seb-api/v1/*`).
///
/// Configure the underlying [`Client`] with [`super::DEFAULT_PRISMA_BROWSER_ENDPOINT`]
/// (`https://api.sase.paloaltonetworks.com`) using SCM OAuth2 or a caller-managed
/// bearer token (`ClientBuilder::bearer_token`).
#[derive(Clone, Debug)]
pub struct PrismaBrowserClient {
    client: Client,
}

impl PrismaBrowserClient {
    pub fn new(client: Client) -> Result<Self> {
        Ok(Self {
            client: scope_browser_client(client)?,
        })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    pub fn users(&self) -> UsersClient {
        UsersClient {
            client: self.client.clone(),
        }
    }

    pub fn user_groups(&self) -> UserGroupsClient {
        UserGroupsClient {
            client: self.client.clone(),
        }
    }

    pub fn devices(&self) -> DevicesClient {
        DevicesClient {
            client: self.client.clone(),
        }
    }

    pub fn device_groups(&self) -> DeviceGroupsClient {
        DeviceGroupsClient {
            client: self.client.clone(),
        }
    }

    pub fn applications(&self) -> ApplicationsClient {
        ApplicationsClient {
            client: self.client.clone(),
        }
    }

    pub fn application_groups(&self) -> ApplicationGroupsClient {
        ApplicationGroupsClient {
            client: self.client.clone(),
        }
    }

    pub fn application_tags(&self) -> ApplicationTagsClient {
        ApplicationTagsClient {
            client: self.client.clone(),
        }
    }

    pub fn assets(&self) -> AssetsClient {
        AssetsClient {
            client: self.client.clone(),
        }
    }

    pub fn policy(&self) -> PolicyClient {
        PolicyClient {
            client: self.client.clone(),
        }
    }

    pub fn user_requests(&self) -> UserRequestsClient {
        UserRequestsClient {
            client: self.client.clone(),
        }
    }

    pub fn evidences(&self) -> EvidencesClient {
        EvidencesClient {
            client: self.client.clone(),
        }
    }

    pub fn integrations(&self) -> IntegrationsClient {
        IntegrationsClient {
            client: self.client.clone(),
        }
    }

    pub fn configuration(&self) -> ConfigurationClient {
        ConfigurationClient {
            client: self.client.clone(),
        }
    }
}

// ---------------------------------------------------------------------------
// 1. Users (5 operations)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct UsersClient {
    client: Client,
}

impl UsersClient {
    pub async fn list(
        &self,
        query: &UsersListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserPage<BrowserUser>> {
        let params = query.to_query()?;
        let mut req = RawRequest::read("/seb-api/v1/users").named("prisma_browser.users.list");
        if !params.is_empty() {
            req = req.query(params);
        }
        self.client.send_json(req, options).await
    }

    pub async fn get(&self, id: &str, options: Option<&RequestOptions>) -> Result<BrowserUser> {
        validate_segment(id)?;
        let req = RawRequest::read("/seb-api/v1/users")
            .segment(id)?
            .named("prisma_browser.users.get");
        self.client.send_json(req, options).await
    }

    async fn action(
        &self,
        action: &'static str,
        name: &'static str,
        body: &UserIdsRequest,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        body.validate()?;
        let req = RawRequest::new(Method::POST, "/seb-api/v1/users")
            .segment(action)?
            .named(name)
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn force_reauth(
        &self,
        body: &UserIdsRequest,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        self.action(
            "force-reauth",
            "prisma_browser.users.force_reauth",
            body,
            options,
        )
        .await
    }

    pub async fn resume(
        &self,
        body: &UserIdsRequest,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        self.action("resume", "prisma_browser.users.resume", body, options)
            .await
    }

    pub async fn suspend(
        &self,
        body: &UserIdsRequest,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        self.action("suspend", "prisma_browser.users.suspend", body, options)
            .await
    }
}

// ---------------------------------------------------------------------------
// 2. User Groups (6 operations)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct UserGroupsClient {
    client: Client,
}

impl UserGroupsClient {
    const BASE: &'static str = "/seb-api/v1/user-groups";

    pub async fn list(
        &self,
        query: &UserGroupsListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserPage<BrowserUserGroup>> {
        let params = query.to_query()?;
        let mut req = RawRequest::read(Self::BASE).named("prisma_browser.user_groups.list");
        if !params.is_empty() {
            req = req.query(params);
        }
        self.client.send_json(req, options).await
    }

    pub async fn create(
        &self,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserUserGroup> {
        let req = RawRequest::new(Method::POST, Self::BASE)
            .named("prisma_browser.user_groups.create")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserUserGroup> {
        validate_segment(id)?;
        let req = RawRequest::read(Self::BASE)
            .segment(id)?
            .named("prisma_browser.user_groups.get");
        self.client.send_json(req, options).await
    }

    pub async fn update(
        &self,
        id: &str,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserUserGroup> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::PUT, Self::BASE)
            .segment(id)?
            .named("prisma_browser.user_groups.update")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn delete(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::DELETE, Self::BASE)
            .segment(id)?
            .named("prisma_browser.user_groups.delete");
        self.client.send_json(req, options).await
    }

    /// Preview endpoint (`x-prisma-browser-preview: user-group-members`).
    pub async fn list_members(
        &self,
        id: &str,
        query: &UserGroupMembersOptions,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserPage<BrowserUser>> {
        validate_segment(id)?;
        let params = query.to_query()?;
        let mut req = RawRequest::read(Self::BASE)
            .segment(id)?
            .segment("members")?
            .header(HEADER_PREVIEW, "user-group-members")?
            .named("prisma_browser.user_groups.members");
        if !params.is_empty() {
            req = req.query(params);
        }
        self.client.send_json(req, options).await
    }
}

// ---------------------------------------------------------------------------
// 3. Devices (8 operations)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct DevicesClient {
    client: Client,
}

impl DevicesClient {
    const BASE: &'static str = "/seb-api/v1/devices";

    pub async fn list(
        &self,
        query: &DevicesListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserPage<BrowserDevice>> {
        let params = query.to_query()?;
        let mut req = RawRequest::read(Self::BASE).named("prisma_browser.devices.list");
        if !params.is_empty() {
            req = req.query(params);
        }
        self.client.send_json(req, options).await
    }

    pub async fn get(&self, id: &str, options: Option<&RequestOptions>) -> Result<BrowserDevice> {
        validate_segment(id)?;
        let req = RawRequest::read(Self::BASE)
            .segment(id)?
            .named("prisma_browser.devices.get");
        self.client.send_json(req, options).await
    }

    async fn action(
        &self,
        action: &'static str,
        name: &'static str,
        body: &DeviceIdsRequest,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        body.validate()?;
        let req = RawRequest::new(Method::POST, Self::BASE)
            .segment(action)?
            .named(name)
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn archive(
        &self,
        body: &DeviceIdsRequest,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        self.action("archive", "prisma_browser.devices.archive", body, options)
            .await
    }

    pub async fn delete(
        &self,
        body: &DeviceIdsRequest,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        self.action("delete", "prisma_browser.devices.delete", body, options)
            .await
    }

    pub async fn force_reauth(
        &self,
        body: &DeviceIdsRequest,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        self.action(
            "force-reauth",
            "prisma_browser.devices.force_reauth",
            body,
            options,
        )
        .await
    }

    pub async fn restore(
        &self,
        body: &DeviceIdsRequest,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        self.action("restore", "prisma_browser.devices.restore", body, options)
            .await
    }

    pub async fn resume(
        &self,
        body: &DeviceIdsRequest,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        self.action("resume", "prisma_browser.devices.resume", body, options)
            .await
    }

    pub async fn suspend(
        &self,
        body: &DeviceIdsRequest,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        self.action("suspend", "prisma_browser.devices.suspend", body, options)
            .await
    }
}

// ---------------------------------------------------------------------------
// 4. Device Groups (6 operations)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct DeviceGroupsClient {
    client: Client,
}

impl DeviceGroupsClient {
    const BASE: &'static str = "/seb-api/v1/device-groups";

    pub async fn list(
        &self,
        query: &DeviceGroupsListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserPage<BrowserDeviceGroup>> {
        let params = query.to_query()?;
        let mut req = RawRequest::read(Self::BASE).named("prisma_browser.device_groups.list");
        if !params.is_empty() {
            req = req.query(params);
        }
        self.client.send_json(req, options).await
    }

    pub async fn create(
        &self,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserDeviceGroup> {
        let req = RawRequest::new(Method::POST, Self::BASE)
            .named("prisma_browser.device_groups.create")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn get(
        &self,
        id: &str,
        configuration_version: Option<&ConfigurationVersion>,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserDeviceGroup> {
        validate_segment(id)?;
        let mut req = RawRequest::read(Self::BASE)
            .segment(id)?
            .named("prisma_browser.device_groups.get");
        if let Some(ver) = configuration_version {
            validate_nonblank(ver.as_str())?;
            req = req.query(vec![(
                "configurationVersion".into(),
                ver.as_str().to_owned(),
            )]);
        }
        self.client.send_json(req, options).await
    }

    pub async fn update(
        &self,
        id: &str,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserDeviceGroup> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::PUT, Self::BASE)
            .segment(id)?
            .named("prisma_browser.device_groups.update")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn patch(
        &self,
        id: &str,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserDeviceGroup> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::PATCH, Self::BASE)
            .segment(id)?
            .named("prisma_browser.device_groups.patch")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::DELETE, Self::BASE)
            .segment(id)?
            .named("prisma_browser.device_groups.delete");
        self.client.send_empty(req, options).await
    }
}

// ---------------------------------------------------------------------------
// 5. Applications, Bulk, Categories & Plugins (16 operations)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct ApplicationsClient {
    client: Client,
}

impl ApplicationsClient {
    const BASE: &'static str = "/seb-api/v1/applications";

    pub async fn list(
        &self,
        query: &ApplicationsListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserPage<BrowserApplication>> {
        let params = query.to_query()?;
        let mut req = RawRequest::read(Self::BASE).named("prisma_browser.applications.list");
        if !params.is_empty() {
            req = req.query(params);
        }
        self.client.send_json(req, options).await
    }

    pub async fn get(
        &self,
        id: &str,
        configuration_version: Option<&ConfigurationVersion>,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserApplication> {
        validate_segment(id)?;
        let mut req = RawRequest::read(Self::BASE)
            .segment(id)?
            .named("prisma_browser.applications.get");
        if let Some(ver) = configuration_version {
            validate_nonblank(ver.as_str())?;
            req = req.query(vec![(
                "configurationVersion".into(),
                ver.as_str().to_owned(),
            )]);
        }
        self.client.send_json(req, options).await
    }

    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::DELETE, Self::BASE)
            .segment(id)?
            .named("prisma_browser.applications.delete");
        self.client.send_empty(req, options).await
    }

    pub async fn list_by_type(
        &self,
        app_type: &ApplicationType,
        query: &ApplicationsListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserPage<BrowserApplication>> {
        validate_segment(app_type.as_str())?;
        let params = query.to_query()?;
        let mut req = RawRequest::read(Self::BASE)
            .segment("type")?
            .segment(app_type.as_str())?
            .named("prisma_browser.applications.list_by_type");
        if !params.is_empty() {
            req = req.query(params);
        }
        self.client.send_json(req, options).await
    }

    pub async fn create(
        &self,
        app_type: &ApplicationType,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_segment(app_type.as_str())?;
        let req = RawRequest::new(Method::POST, Self::BASE)
            .segment("type")?
            .segment(app_type.as_str())?
            .named("prisma_browser.applications.create")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_empty(req, options).await
    }

    pub async fn get_by_type(
        &self,
        app_type: &ApplicationType,
        id: &str,
        configuration_version: Option<&ConfigurationVersion>,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserApplication> {
        validate_segment(app_type.as_str())?;
        validate_segment(id)?;
        let mut req = RawRequest::read(Self::BASE)
            .segment("type")?
            .segment(app_type.as_str())?
            .segment(id)?
            .named("prisma_browser.applications.get_by_type");
        if let Some(ver) = configuration_version {
            validate_nonblank(ver.as_str())?;
            req = req.query(vec![(
                "configurationVersion".into(),
                ver.as_str().to_owned(),
            )]);
        }
        self.client.send_json(req, options).await
    }

    pub async fn patch_by_type(
        &self,
        app_type: &ApplicationType,
        id: &str,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_segment(app_type.as_str())?;
        validate_segment(id)?;
        let req = RawRequest::new(Method::PATCH, Self::BASE)
            .segment("type")?
            .segment(app_type.as_str())?
            .segment(id)?
            .named("prisma_browser.applications.patch_by_type")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_empty(req, options).await
    }

    pub async fn delete_by_type(
        &self,
        app_type: &ApplicationType,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_segment(app_type.as_str())?;
        validate_segment(id)?;
        let req = RawRequest::new(Method::DELETE, Self::BASE)
            .segment("type")?
            .segment(app_type.as_str())?
            .segment(id)?
            .named("prisma_browser.applications.delete_by_type");
        self.client.send_empty(req, options).await
    }

    pub async fn bulk_create(
        &self,
        app_type: &ApplicationType,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_segment(app_type.as_str())?;
        let req = RawRequest::new(Method::POST, Self::BASE)
            .segment("bulk-create")?
            .segment(app_type.as_str())?
            .named("prisma_browser.applications.bulk_create")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_empty(req, options).await
    }

    pub async fn bulk_delete(
        &self,
        body: &BulkDeleteApplicationsRequest,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        body.validate()?;
        let req = RawRequest::new(Method::POST, Self::BASE)
            .segment("bulk-delete")?
            .named("prisma_browser.applications.bulk_delete")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_empty(req, options).await
    }

    pub async fn categories(
        &self,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserCategoryList> {
        let req = RawRequest::read(Self::BASE)
            .segment("categories")?
            .named("prisma_browser.applications.categories");
        self.client.send_json(req, options).await
    }

    pub async fn list_plugins(&self, options: Option<&RequestOptions>) -> Result<BrowserResource> {
        let req = RawRequest::read(Self::BASE)
            .segment("plugins")?
            .named("prisma_browser.applications.plugins.list");
        self.client.send_json(req, options).await
    }

    pub async fn get_app_plugins(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(id)?;
        let req = RawRequest::read(Self::BASE)
            .segment(id)?
            .segment("plugins")?
            .named("prisma_browser.applications.plugins.get");
        self.client.send_json(req, options).await
    }

    pub async fn create_app_plugins(
        &self,
        id: &str,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::POST, Self::BASE)
            .segment(id)?
            .segment("plugins")?
            .named("prisma_browser.applications.plugins.create")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn update_app_plugins(
        &self,
        id: &str,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::PUT, Self::BASE)
            .segment(id)?
            .segment("plugins")?
            .named("prisma_browser.applications.plugins.update")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn delete_app_plugins(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::DELETE, Self::BASE)
            .segment(id)?
            .segment("plugins")?
            .named("prisma_browser.applications.plugins.delete");
        self.client.send_json(req, options).await
    }
}

// ---------------------------------------------------------------------------
// 6. Application Groups (5 operations)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct ApplicationGroupsClient {
    client: Client,
}

impl ApplicationGroupsClient {
    const BASE: &'static str = "/seb-api/v1/application-groups";

    pub async fn list(
        &self,
        query: &ApplicationGroupsListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserPage<BrowserApplicationGroup>> {
        let params = query.to_query()?;
        let mut req = RawRequest::read(Self::BASE).named("prisma_browser.application_groups.list");
        if !params.is_empty() {
            req = req.query(params);
        }
        self.client.send_json(req, options).await
    }

    pub async fn create(
        &self,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        let req = RawRequest::new(Method::POST, Self::BASE)
            .named("prisma_browser.application_groups.create")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_empty(req, options).await
    }

    pub async fn get(
        &self,
        id: &str,
        configuration_version: Option<&ConfigurationVersion>,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserApplicationGroup> {
        validate_segment(id)?;
        let mut req = RawRequest::read(Self::BASE)
            .segment(id)?
            .named("prisma_browser.application_groups.get");
        if let Some(ver) = configuration_version {
            validate_nonblank(ver.as_str())?;
            req = req.query(vec![(
                "configurationVersion".into(),
                ver.as_str().to_owned(),
            )]);
        }
        self.client.send_json(req, options).await
    }

    pub async fn patch(
        &self,
        id: &str,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::PATCH, Self::BASE)
            .segment(id)?
            .named("prisma_browser.application_groups.patch")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_empty(req, options).await
    }

    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::DELETE, Self::BASE)
            .segment(id)?
            .named("prisma_browser.application_groups.delete");
        self.client.send_empty(req, options).await
    }
}

// ---------------------------------------------------------------------------
// 7. Application Tags (6 preview operations: x-prisma-browser-preview: application-tags)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct ApplicationTagsClient {
    client: Client,
}

impl ApplicationTagsClient {
    const BASE: &'static str = "/seb-api/v1/applications/tags";
    const PREVIEW: &'static str = "application-tags";

    pub async fn list(
        &self,
        query: &ApplicationTagsListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserPage<BrowserApplicationTag>> {
        let params = query.to_query()?;
        let mut req = RawRequest::read(Self::BASE)
            .header(HEADER_PREVIEW, Self::PREVIEW)?
            .named("prisma_browser.application_tags.list");
        if !params.is_empty() {
            req = req.query(params);
        }
        self.client.send_json(req, options).await
    }

    pub async fn create(
        &self,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        let req = RawRequest::new(Method::POST, Self::BASE)
            .header(HEADER_PREVIEW, Self::PREVIEW)?
            .named("prisma_browser.application_tags.create")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_empty(req, options).await
    }

    pub async fn bulk_update(
        &self,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        let req = RawRequest::new(Method::POST, Self::BASE)
            .segment("bulk-update")?
            .header(HEADER_PREVIEW, Self::PREVIEW)?
            .named("prisma_browser.application_tags.bulk_update")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_empty(req, options).await
    }

    pub async fn get(
        &self,
        id: &str,
        configuration_version: Option<&ConfigurationVersion>,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserApplicationTag> {
        validate_segment(id)?;
        let mut req = RawRequest::read(Self::BASE)
            .segment(id)?
            .header(HEADER_PREVIEW, Self::PREVIEW)?
            .named("prisma_browser.application_tags.get");
        if let Some(ver) = configuration_version {
            validate_nonblank(ver.as_str())?;
            req = req.query(vec![(
                "configurationVersion".into(),
                ver.as_str().to_owned(),
            )]);
        }
        self.client.send_json(req, options).await
    }

    pub async fn update(
        &self,
        id: &str,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::PUT, Self::BASE)
            .segment(id)?
            .header(HEADER_PREVIEW, Self::PREVIEW)?
            .named("prisma_browser.application_tags.update")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_empty(req, options).await
    }

    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::DELETE, Self::BASE)
            .segment(id)?
            .header(HEADER_PREVIEW, Self::PREVIEW)?
            .named("prisma_browser.application_tags.delete");
        self.client.send_empty(req, options).await
    }
}

// ---------------------------------------------------------------------------
// 8. Assets (6 multipart/form-data upload operations)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct AssetsClient {
    client: Client,
}

impl AssetsClient {
    async fn upload(
        &self,
        path: &'static str,
        name: &'static str,
        preview: Option<&'static str>,
        file: &BinaryFile,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserAssetUpload> {
        let mut form = Multipart::new(self.client.limits().max_request_bytes)?;
        form.file("file", file)?;
        let (body, content_type) = form.finish()?;
        let mut req = RawRequest::new(Method::POST, path)
            .named(name)
            .body(body, &content_type)?;
        if let Some(preview_val) = preview {
            req = req.header(HEADER_PREVIEW, preview_val)?;
        }
        self.client.send_json(req, options).await
    }

    pub async fn upload_background_image(
        &self,
        file: &BinaryFile,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserAssetUpload> {
        self.upload(
            "/seb-api/v1/assets/background-image",
            "prisma_browser.assets.background_image",
            None,
            file,
            options,
        )
        .await
    }

    pub async fn upload_browser_icon(
        &self,
        file: &BinaryFile,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserAssetUpload> {
        self.upload(
            "/seb-api/v1/assets/browser-icon",
            "prisma_browser.assets.browser_icon",
            None,
            file,
            options,
        )
        .await
    }

    pub async fn upload_company_logo(
        &self,
        file: &BinaryFile,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserAssetUpload> {
        self.upload(
            "/seb-api/v1/assets/company-logo",
            "prisma_browser.assets.company_logo",
            None,
            file,
            options,
        )
        .await
    }

    /// Preview endpoint (`x-prisma-browser-preview: eula-upload`).
    pub async fn upload_eula(
        &self,
        file: &BinaryFile,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserAssetUpload> {
        self.upload(
            "/seb-api/v1/assets/eula",
            "prisma_browser.assets.eula",
            Some("eula-upload"),
            file,
            options,
        )
        .await
    }

    pub async fn upload_pac_file(
        &self,
        file: &BinaryFile,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserAssetUpload> {
        self.upload(
            "/seb-api/v1/assets/pac-file",
            "prisma_browser.assets.pac_file",
            None,
            file,
            options,
        )
        .await
    }

    pub async fn upload_web_app_icon(
        &self,
        file: &BinaryFile,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserAssetUpload> {
        self.upload(
            "/seb-api/v1/assets/web-app-icon",
            "prisma_browser.assets.web_app_icon",
            None,
            file,
            options,
        )
        .await
    }
}

// ---------------------------------------------------------------------------
// 9. Policies (4 planes x 12 operations = 48 operations)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct PolicyClient {
    client: Client,
}

impl PolicyClient {
    pub fn access_and_data(&self) -> PolicyPlaneClient {
        PolicyPlaneClient {
            client: self.client.clone(),
            base: "/seb-api/v1/policy/access-and-data",
        }
    }

    pub fn customization(&self) -> PolicyPlaneClient {
        PolicyPlaneClient {
            client: self.client.clone(),
            base: "/seb-api/v1/policy/customization",
        }
    }

    pub fn security(&self) -> PolicyPlaneClient {
        PolicyPlaneClient {
            client: self.client.clone(),
            base: "/seb-api/v1/policy/security",
        }
    }

    pub fn sign_in(&self) -> PolicyPlaneClient {
        PolicyPlaneClient {
            client: self.client.clone(),
            base: "/seb-api/v1/policy/sign-in",
        }
    }
}

/// Client for a single Prisma Access Browser policy plane (`overview`, `positions`, `rules`, `sections`).
#[derive(Clone, Debug)]
pub struct PolicyPlaneClient {
    client: Client,
    base: &'static str,
}

impl PolicyPlaneClient {
    pub async fn overview(
        &self,
        query: &PolicyOverviewOptions,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserPage<BrowserPolicyItem>> {
        let params = query.to_query()?;
        let mut req = RawRequest::read(self.base).named("prisma_browser.policy.overview");
        if !params.is_empty() {
            req = req.query(params);
        }
        self.client.send_json(req, options).await
    }

    pub async fn replace_positions(
        &self,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        let req = RawRequest::new(Method::PUT, self.base)
            .segment("positions")?
            .named("prisma_browser.policy.positions.replace")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn patch_positions(
        &self,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        let req = RawRequest::new(Method::PATCH, self.base)
            .segment("positions")?
            .named("prisma_browser.policy.positions.patch")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn create_rule(
        &self,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        let req = RawRequest::new(Method::POST, self.base)
            .segment("rules")?
            .named("prisma_browser.policy.rules.create")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn get_rule(
        &self,
        id: &str,
        configuration_version: Option<&ConfigurationVersion>,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(id)?;
        let mut req = RawRequest::read(self.base)
            .segment("rules")?
            .segment(id)?
            .named("prisma_browser.policy.rules.get");
        if let Some(ver) = configuration_version {
            validate_nonblank(ver.as_str())?;
            req = req.query(vec![(
                "configurationVersion".into(),
                ver.as_str().to_owned(),
            )]);
        }
        self.client.send_json(req, options).await
    }

    pub async fn patch_rule(
        &self,
        id: &str,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::PATCH, self.base)
            .segment("rules")?
            .segment(id)?
            .named("prisma_browser.policy.rules.patch")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn delete_rule(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::DELETE, self.base)
            .segment("rules")?
            .segment(id)?
            .named("prisma_browser.policy.rules.delete");
        self.client.send_empty(req, options).await
    }

    pub async fn create_section(
        &self,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        let req = RawRequest::new(Method::POST, self.base)
            .segment("sections")?
            .named("prisma_browser.policy.sections.create")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn get_section(
        &self,
        id: &str,
        configuration_version: Option<&ConfigurationVersion>,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(id)?;
        let mut req = RawRequest::read(self.base)
            .segment("sections")?
            .segment(id)?
            .named("prisma_browser.policy.sections.get");
        if let Some(ver) = configuration_version {
            validate_nonblank(ver.as_str())?;
            req = req.query(vec![(
                "configurationVersion".into(),
                ver.as_str().to_owned(),
            )]);
        }
        self.client.send_json(req, options).await
    }

    pub async fn update_section(
        &self,
        id: &str,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::PUT, self.base)
            .segment("sections")?
            .segment(id)?
            .named("prisma_browser.policy.sections.update")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn patch_section(
        &self,
        id: &str,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::PATCH, self.base)
            .segment("sections")?
            .segment(id)?
            .named("prisma_browser.policy.sections.patch")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn delete_section(
        &self,
        id: &str,
        delete_rules: Option<bool>,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_segment(id)?;
        let mut req = RawRequest::new(Method::DELETE, self.base)
            .segment("sections")?
            .segment(id)?
            .named("prisma_browser.policy.sections.delete");
        if let Some(delete_rules) = delete_rules {
            req = req.query(vec![("deleteRules".into(), delete_rules.to_string())]);
        }
        self.client.send_empty(req, options).await
    }
}

// ---------------------------------------------------------------------------
// 10. User Requests (4 operations)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct UserRequestsClient {
    client: Client,
}

impl UserRequestsClient {
    const BASE: &'static str = "/seb-api/v1/user-requests";

    pub async fn list(
        &self,
        query: &UserRequestsListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserPage<BrowserUserRequest>> {
        let params = query.to_query()?;
        let mut req = RawRequest::read(Self::BASE).named("prisma_browser.user_requests.list");
        if !params.is_empty() {
            req = req.query(params);
        }
        self.client.send_json(req, options).await
    }

    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserUserRequest> {
        validate_segment(id)?;
        let req = RawRequest::read(Self::BASE)
            .segment(id)?
            .named("prisma_browser.user_requests.get");
        self.client.send_json(req, options).await
    }

    pub async fn action(
        &self,
        id: &str,
        body: &UserRequestActionRequest,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(id)?;
        body.validate()?;
        let req = RawRequest::new(Method::POST, Self::BASE)
            .segment(id)?
            .segment("action")?
            .named("prisma_browser.user_requests.action")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn revoke(
        &self,
        id: &str,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(id)?;
        let req = RawRequest::new(Method::POST, Self::BASE)
            .segment(id)?
            .segment("revoke")?
            .named("prisma_browser.user_requests.revoke")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }
}

// ---------------------------------------------------------------------------
// 11. Evidences (4 preview operations: x-prisma-browser-preview: evidences)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct EvidencesClient {
    client: Client,
}

impl EvidencesClient {
    const PREVIEW: &'static str = "evidences";

    pub async fn list_recordings(
        &self,
        query: &EvidenceListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserPage<BrowserResource>> {
        let params = query.to_query()?;
        let req = RawRequest::read("/seb-api/v1/evidences/recordings")
            .header(HEADER_PREVIEW, Self::PREVIEW)?
            .query(params)
            .named("prisma_browser.evidences.recordings.list");
        self.client.send_json(req, options).await
    }

    pub async fn download_recording(
        &self,
        session_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(session_id)?;
        let req = RawRequest::read("/seb-api/v1/evidences/recordings")
            .segment(session_id)?
            .segment("download")?
            .header(HEADER_PREVIEW, Self::PREVIEW)?
            .named("prisma_browser.evidences.recordings.download");
        self.client.send_json(req, options).await
    }

    pub async fn list_screenshots(
        &self,
        query: &EvidenceListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserPage<BrowserResource>> {
        let params = query.to_query()?;
        let req = RawRequest::read("/seb-api/v1/evidences/screenshots")
            .header(HEADER_PREVIEW, Self::PREVIEW)?
            .query(params)
            .named("prisma_browser.evidences.screenshots.list");
        self.client.send_json(req, options).await
    }

    pub async fn download_screenshot(
        &self,
        event_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(event_id)?;
        let req = RawRequest::read("/seb-api/v1/evidences/screenshots")
            .segment(event_id)?
            .segment("download")?
            .header(HEADER_PREVIEW, Self::PREVIEW)?
            .named("prisma_browser.evidences.screenshots.download");
        self.client.send_json(req, options).await
    }
}

// ---------------------------------------------------------------------------
// 12. Integrations (Cloud Storage 5 + IDP Application Sync 2 = 7 operations)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct IntegrationsClient {
    client: Client,
}

impl IntegrationsClient {
    const CLOUD_STORAGE: &'static str = "/seb-api/v1/integrations/cloud-storage";
    const IDP_SYNC: &'static str = "/seb-api/v1/integrations/idp-application-sync";

    pub async fn list_cloud_storage(
        &self,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserProviderList> {
        let req = RawRequest::read(Self::CLOUD_STORAGE)
            .named("prisma_browser.integrations.cloud_storage.list");
        self.client.send_json(req, options).await
    }

    pub async fn create_cloud_storage(
        &self,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        let req = RawRequest::new(Method::POST, Self::CLOUD_STORAGE)
            .named("prisma_browser.integrations.cloud_storage.create")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn get_cloud_storage(
        &self,
        provider_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(provider_id)?;
        let req = RawRequest::read(Self::CLOUD_STORAGE)
            .segment(provider_id)?
            .named("prisma_browser.integrations.cloud_storage.get");
        self.client.send_json(req, options).await
    }

    pub async fn update_cloud_storage(
        &self,
        provider_id: &str,
        body: &BrowserResource,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(provider_id)?;
        let req = RawRequest::new(Method::PUT, Self::CLOUD_STORAGE)
            .segment(provider_id)?
            .named("prisma_browser.integrations.cloud_storage.update")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    pub async fn delete_cloud_storage(
        &self,
        provider_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_segment(provider_id)?;
        let req = RawRequest::new(Method::DELETE, Self::CLOUD_STORAGE)
            .segment(provider_id)?
            .named("prisma_browser.integrations.cloud_storage.delete");
        self.client.send_empty(req, options).await
    }

    pub async fn list_idp_application_sync(
        &self,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserProviderList> {
        let req =
            RawRequest::read(Self::IDP_SYNC).named("prisma_browser.integrations.idp_sync.list");
        self.client.send_json(req, options).await
    }

    pub async fn get_idp_application_sync(
        &self,
        provider_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        validate_segment(provider_id)?;
        let req = RawRequest::read(Self::IDP_SYNC)
            .segment(provider_id)?
            .named("prisma_browser.integrations.idp_sync.get");
        self.client.send_json(req, options).await
    }
}

// ---------------------------------------------------------------------------
// 13. Configuration Management & Terraform Export (5 operations)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct ConfigurationClient {
    client: Client,
}

impl ConfigurationClient {
    const BASE: &'static str = "/seb-api/v1/configuration-management";

    pub async fn pending_changes(
        &self,
        query: &PendingChangesOptions,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserPendingChangesPage> {
        let params = query.to_query()?;
        let mut req = RawRequest::read(Self::BASE)
            .segment("draft")?
            .segment("pending-changes")?
            .named("prisma_browser.configuration.pending_changes");
        if !params.is_empty() {
            req = req.query(params);
        }
        self.client.send_json(req, options).await
    }

    pub async fn publish(
        &self,
        body: &PublishDraftRequest,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        let req = RawRequest::new(Method::POST, Self::BASE)
            .segment("draft")?
            .segment("publish")?
            .named("prisma_browser.configuration.publish")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_empty(req, options).await
    }

    /// Preview endpoint (`x-prisma-browser-preview: partial-publish`).
    pub async fn partial_publish(
        &self,
        body: &PartialPublishDraftRequest,
        options: Option<&RequestOptions>,
    ) -> Result<BrowserResource> {
        body.validate()?;
        let req = RawRequest::new(Method::POST, Self::BASE)
            .segment("draft")?
            .segment("partial-publish")?
            .header(HEADER_PREVIEW, "partial-publish")?
            .named("prisma_browser.configuration.partial_publish")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    /// Preview endpoint (`x-prisma-browser-preview: discard-draft`).
    pub async fn discard(&self, options: Option<&RequestOptions>) -> Result<BrowserResource> {
        let req = RawRequest::new(Method::POST, Self::BASE)
            .segment("draft")?
            .segment("discard")?
            .header(HEADER_PREVIEW, "discard-draft")?
            .named("prisma_browser.configuration.discard");
        self.client.send_json(req, options).await
    }

    /// Export Prisma Access Browser configuration as Terraform HCL (`text/plain`).
    pub async fn export_to_terraform(
        &self,
        query: &TerraformExportOptions,
        options: Option<&RequestOptions>,
    ) -> Result<String> {
        let params = query.to_query()?;
        let mut req = RawRequest::read(Self::BASE)
            .segment("export-to-terraform")?
            .named("prisma_browser.configuration.export_to_terraform");
        if !params.is_empty() {
            req = req.query(params);
        }
        let bytes = self.client.send_bytes(req, options).await?;
        String::from_utf8(bytes.to_vec()).map_err(|_| Error::new(ErrorKind::Decode))
    }
}
