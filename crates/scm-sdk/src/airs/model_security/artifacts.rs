use super::{data_query, models::data_plane::*, next_offset, oauth, uuid};
use crate::{
    Client, Error, ErrorKind, RawRequest, RequestOptions, Result,
    data::Optional,
    pagination::{CollectOptions, CollectionResult, Page, Pages},
    vendor_contract::Pairs,
};

/// Filters for artifact listing. `artifact_type` is required by the service.
#[derive(Clone)]
#[non_exhaustive]
pub struct ArtifactListOptions {
    pub artifact_type: String,
    pub skip: Option<u64>,
    pub limit: Option<u32>,
    pub search_query: Option<String>,
    pub fingerprint: Option<String>,
    pub latest_version_outcomes: Option<Vec<String>>,
    pub latest_version_source_types: Option<Vec<String>>,
    pub latest_version_channels: Option<Vec<String>>,
    pub sort_field: Option<String>,
    pub sort_order: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
}
impl ArtifactListOptions {
    /// Select the artifact type to list, for example `SKILL`.
    pub fn new(artifact_type: impl Into<String>) -> Self {
        Self {
            artifact_type: artifact_type.into(),
            skip: None,
            limit: None,
            search_query: None,
            fingerprint: None,
            latest_version_outcomes: None,
            latest_version_source_types: None,
            latest_version_channels: None,
            sort_field: None,
            sort_order: None,
            start_time: None,
            end_time: None,
        }
    }
    fn query(&self) -> Result<Vec<(String, String)>> {
        if self.artifact_type.is_empty() {
            return Err(Error::new(ErrorKind::Validation));
        }
        let mut query = Pairs::new();
        query.text("artifact_type", Some(&self.artifact_type))?;
        query.text("search_query", self.search_query.as_deref())?;
        query.text("fingerprint", self.fingerprint.as_deref())?;
        query.list(
            "latest_version_outcomes",
            self.latest_version_outcomes.as_deref(),
        )?;
        query.list(
            "latest_version_source_types",
            self.latest_version_source_types.as_deref(),
        )?;
        query.list(
            "latest_version_channels",
            self.latest_version_channels.as_deref(),
        )?;
        query.text("sort_field", self.sort_field.as_deref())?;
        query.text("sort_order", self.sort_order.as_deref())?;
        query.number("limit", self.limit.map(u64::from))?;
        query.number("skip", self.skip)?;
        query.text("start_time", self.start_time.as_deref())?;
        query.text("end_time", self.end_time.as_deref())?;
        data_query("list_artifacts_v1_artifacts_get", query.finish())
    }
}
crate::redaction::redacted_debug!(ArtifactListOptions);

/// Scanned supply chain artifacts on the Model Security data plane.
#[derive(Clone, Debug)]
pub struct ModelSecurityArtifactsClient {
    pub(super) client: Client,
}
impl ModelSecurityArtifactsClient {
    pub fn new(client: Client) -> Result<Self> {
        Ok(Self {
            client: oauth(client)?,
        })
    }
    /// List artifacts of one type (`GET /v1/artifacts`).
    pub async fn list(
        &self,
        query: &ArtifactListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ArtifactList> {
        self.client
            .send_contract(
                RawRequest::read("/v1/artifacts")
                    .named("airs.model_security.artifacts.list")
                    .query(query.query()?),
                data_root!("list_artifacts_v1_artifacts_get", "response"),
                options,
            )
            .await
    }
    /// Walk artifacts by offset. A capped count never ends the walk early.
    pub fn pages(
        &self,
        query: ArtifactListOptions,
        max_pages: usize,
        options: Option<&RequestOptions>,
    ) -> Result<Pages<'static, ArtifactResponse, u64>> {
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
                    let capped = matches!(page.count_capped, Optional::Value(true));
                    let next = next_offset(
                        skip,
                        page.artifacts.len(),
                        limit,
                        &page.pagination.total_items,
                        capped,
                    )?;
                    Ok(Page {
                        items: page.artifacts,
                        next,
                    })
                }
            },
        )
    }
    /// Collect artifacts within explicit item, byte and page bounds.
    pub async fn list_all(
        &self,
        query: ArtifactListOptions,
        collect: CollectOptions,
        options: Option<&RequestOptions>,
    ) -> CollectionResult<ArtifactResponse, u64> {
        self.pages(query, collect.max_pages, options)?
            .collect(collect)
            .await
    }
    /// Read one artifact (`GET /v1/artifacts/{uuid}`).
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<ArtifactResponse> {
        uuid(id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/artifacts")
                    .segment(id)?
                    .named("airs.model_security.artifacts.get"),
                data_root!("get_artifact_v1_artifacts__uuid__get", "response"),
                options,
            )
            .await
    }
}
