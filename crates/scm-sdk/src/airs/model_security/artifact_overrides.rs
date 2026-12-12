use super::{management_query, models::management::*, next_offset, oauth, uuid};
use crate::{
    Client, RawRequest, RequestOptions, Result,
    pagination::{CollectOptions, CollectionResult, Page, Pages},
    vendor_contract::Pairs,
};
use http::Method;

/// Filters for artifact override listing. Omitted values are not sent.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct ArtifactOverrideListOptions {
    pub skip: Option<u64>,
    pub limit: Option<u32>,
    pub sort_field: Option<String>,
    pub sort_dir: Option<String>,
    pub artifact_type: Option<String>,
    pub artifact_name: Option<String>,
    pub fingerprint: Option<String>,
    pub trusted_by: Option<String>,
    /// Free-text search (`q`).
    pub q: Option<String>,
}
impl ArtifactOverrideListOptions {
    fn query(&self) -> Result<Vec<(String, String)>> {
        let mut query = Pairs::new();
        query.number("limit", self.limit.map(u64::from))?;
        query.number("skip", self.skip)?;
        query.text("sort_field", self.sort_field.as_deref())?;
        query.text("sort_dir", self.sort_dir.as_deref())?;
        query.text("artifact_type", self.artifact_type.as_deref())?;
        query.text("artifact_name", self.artifact_name.as_deref())?;
        query.text("fingerprint", self.fingerprint.as_deref())?;
        query.text("trusted_by", self.trusted_by.as_deref())?;
        query.text("q", self.q.as_deref())?;
        management_query(
            "list_artifact_overrides_v1_artifact_overrides_get",
            query.finish(),
        )
    }
}
crate::redaction::redacted_debug!(ArtifactOverrideListOptions);

/// Trust decisions that override an artifact's verdict (management plane).
#[derive(Clone, Debug)]
pub struct ModelSecurityArtifactOverridesClient {
    pub(super) client: Client,
}
impl ModelSecurityArtifactOverridesClient {
    pub fn new(client: Client) -> Result<Self> {
        Ok(Self {
            client: oauth(client)?,
        })
    }
    /// List overrides (`GET /v1/artifact-overrides`).
    pub async fn list(
        &self,
        query: &ArtifactOverrideListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListArtifactOverridesResponse> {
        self.client
            .send_contract(
                RawRequest::read("/v1/artifact-overrides")
                    .named("airs.model_security.artifact_overrides.list")
                    .query(query.query()?),
                management_root!(
                    "list_artifact_overrides_v1_artifact_overrides_get",
                    "response"
                ),
                options,
            )
            .await
    }
    /// Walk overrides by offset.
    pub fn pages(
        &self,
        query: ArtifactOverrideListOptions,
        max_pages: usize,
        options: Option<&RequestOptions>,
    ) -> Result<Pages<'static, ArtifactOverrideResponse, u64>> {
        query.query()?;
        let limit = query.limit.unwrap_or(50);
        let client = self.clone();
        Pages::new(
            query.skip.unwrap_or(0),
            self.client.operation_options(options)?,
            self.client.session(),
            max_pages,
            move |skip, options| {
                let client = client.clone();
                let mut query = query.clone();
                query.skip = Some(skip);
                query.limit = Some(limit);
                async move {
                    let page = client.list(&query, Some(&options)).await?;
                    let next = next_offset(
                        skip,
                        page.artifact_overrides.len(),
                        limit,
                        &page.pagination.total_items,
                        false,
                    )?;
                    Ok(Page {
                        items: page.artifact_overrides,
                        next,
                    })
                }
            },
        )
    }
    /// Collect overrides within explicit item, byte and page bounds.
    pub async fn list_all(
        &self,
        query: ArtifactOverrideListOptions,
        collect: CollectOptions,
        options: Option<&RequestOptions>,
    ) -> CollectionResult<ArtifactOverrideResponse, u64> {
        self.pages(query, collect.max_pages, options)?
            .collect(collect)
            .await
    }
    /// Record an override (`POST /v1/artifact-overrides`).
    pub async fn create(
        &self,
        body: &ArtifactOverrideCreateRequest,
        options: Option<&RequestOptions>,
    ) -> Result<ArtifactOverrideResponse> {
        self.client
            .send_model(
                RawRequest::new(Method::POST, "/v1/artifact-overrides")
                    .named("airs.model_security.artifact_overrides.create"),
                body,
                management_root!(
                    "create_artifact_override_v1_artifact_overrides_post",
                    "body"
                ),
                management_root!(
                    "create_artifact_override_v1_artifact_overrides_post",
                    "response"
                ),
                options,
            )
            .await
    }
    /// Read one override (`GET /v1/artifact-overrides/{override_uuid}`).
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<ArtifactOverrideResponse> {
        uuid(id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/artifact-overrides")
                    .segment(id)?
                    .named("airs.model_security.artifact_overrides.get"),
                management_root!(
                    "get_artifact_override_v1_artifact_overrides__override_uuid__get",
                    "response"
                ),
                options,
            )
            .await
    }
    /// Remove one override (`DELETE /v1/artifact-overrides/{override_uuid}`).
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        uuid(id)?;
        self.client
            .send_empty(
                RawRequest::new(Method::DELETE, "/v1/artifact-overrides")
                    .segment(id)?
                    .named("airs.model_security.artifact_overrides.delete"),
                options,
            )
            .await
    }
}
