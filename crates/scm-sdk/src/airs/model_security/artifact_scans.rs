use super::{data_query, models::data_plane::*, next_offset, oauth, uuid};
use crate::{
    Client, RawRequest, RequestOptions, Result,
    data::Optional,
    pagination::{CollectOptions, CollectionResult, Page, Pages},
    vendor_contract::Pairs,
};
use http::Method;

/// Filters for artifact scan listing. Omitted values are not sent.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct ArtifactScanListOptions {
    pub skip: Option<u64>,
    pub limit: Option<u32>,
    pub sort_field: Option<String>,
    pub sort_order: Option<String>,
    pub parent_uuid: Option<String>,
    pub statuses: Option<Vec<String>>,
    pub artifact_types: Option<Vec<String>>,
    pub fingerprint: Option<String>,
    pub search_query: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
}
impl ArtifactScanListOptions {
    fn query(&self) -> Result<Vec<(String, String)>> {
        let mut query = Pairs::new();
        query.text("sort_field", self.sort_field.as_deref())?;
        query.text("sort_order", self.sort_order.as_deref())?;
        query.number("limit", self.limit.map(u64::from))?;
        query.number("skip", self.skip)?;
        query.text("parent_uuid", self.parent_uuid.as_deref())?;
        query.list("statuses", self.statuses.as_deref())?;
        query.list("artifact_types", self.artifact_types.as_deref())?;
        query.text("fingerprint", self.fingerprint.as_deref())?;
        query.text("search_query", self.search_query.as_deref())?;
        query.text("start_time", self.start_time.as_deref())?;
        query.text("end_time", self.end_time.as_deref())?;
        data_query("list_artifact_scans_v1_artifact_scans_get", query.finish())
    }
}
crate::redaction::redacted_debug!(ArtifactScanListOptions);

/// Filters for the rule evaluations of one artifact scan.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct ArtifactScanEvaluationListOptions {
    pub skip: Option<u64>,
    pub limit: Option<u32>,
    pub sort_field: Option<String>,
    pub sort_order: Option<String>,
    pub result: Option<String>,
    pub rule_instance_uuid: Option<String>,
}
impl ArtifactScanEvaluationListOptions {
    fn query(&self) -> Result<Vec<(String, String)>> {
        let mut query = Pairs::new();
        query.number("limit", self.limit.map(u64::from))?;
        query.number("skip", self.skip)?;
        query.text("sort_field", self.sort_field.as_deref())?;
        query.text("sort_order", self.sort_order.as_deref())?;
        query.text("result", self.result.as_deref())?;
        query.text("rule_instance_uuid", self.rule_instance_uuid.as_deref())?;
        data_query(
            "list_artifact_scan_evaluations_v1_artifact_scans__scan_uuid__evaluations_get",
            query.finish(),
        )
    }
}
crate::redaction::redacted_debug!(ArtifactScanEvaluationListOptions);

/// Paging for the rule violations of one artifact scan.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct ArtifactScanViolationListOptions {
    pub skip: Option<u64>,
    pub limit: Option<u32>,
}
impl ArtifactScanViolationListOptions {
    fn query(&self) -> Result<Vec<(String, String)>> {
        let mut query = Pairs::new();
        query.number("limit", self.limit.map(u64::from))?;
        query.number("skip", self.skip)?;
        data_query(
            "list_artifact_scan_violations_v1_artifact_scans__scan_uuid__rule_violations_get",
            query.finish(),
        )
    }
}
crate::redaction::redacted_debug!(ArtifactScanViolationListOptions);

/// Supply chain artifact scans on the Model Security data plane.
#[derive(Clone, Debug)]
pub struct ModelSecurityArtifactScansClient {
    pub(super) client: Client,
}
impl ModelSecurityArtifactScansClient {
    pub fn new(client: Client) -> Result<Self> {
        Ok(Self {
            client: oauth(client)?,
        })
    }
    /// List artifact scans (`GET /v1/artifact-scans`).
    pub async fn list(
        &self,
        query: &ArtifactScanListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ArtifactScanList> {
        self.client
            .send_contract(
                RawRequest::read("/v1/artifact-scans")
                    .named("airs.model_security.artifact_scans.list")
                    .query(query.query()?),
                data_root!("list_artifact_scans_v1_artifact_scans_get", "response"),
                options,
            )
            .await
    }
    /// Walk artifact scans by offset. A capped count never ends the walk early.
    pub fn pages(
        &self,
        query: ArtifactScanListOptions,
        max_pages: usize,
        options: Option<&RequestOptions>,
    ) -> Result<Pages<'static, ArtifactScanDetailResponse, u64>> {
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
                        page.scans.len(),
                        limit,
                        &page.pagination.total_items,
                        capped,
                    )?;
                    Ok(Page {
                        items: page.scans,
                        next,
                    })
                }
            },
        )
    }
    /// Collect artifact scans within explicit item, byte and page bounds.
    pub async fn list_all(
        &self,
        query: ArtifactScanListOptions,
        collect: CollectOptions,
        options: Option<&RequestOptions>,
    ) -> CollectionResult<ArtifactScanDetailResponse, u64> {
        self.pages(query, collect.max_pages, options)?
            .collect(collect)
            .await
    }
    /// Start an artifact scan (`POST /v1/artifact-scans`).
    pub async fn create(
        &self,
        body: &ArtifactScanCreateRequest,
        options: Option<&RequestOptions>,
    ) -> Result<ArtifactScanDetailResponse> {
        self.client
            .send_model(
                RawRequest::new(Method::POST, "/v1/artifact-scans")
                    .named("airs.model_security.artifact_scans.create"),
                body,
                data_root!("create_artifact_scan_v1_artifact_scans_post", "body"),
                data_root!("create_artifact_scan_v1_artifact_scans_post", "response"),
                options,
            )
            .await
    }
    /// Look up or register a scan by content fingerprint
    /// (`POST /v1/artifact-scans/lookup`).
    pub async fn lookup(
        &self,
        body: &ArtifactScanLookupRequest,
        options: Option<&RequestOptions>,
    ) -> Result<ArtifactScanDetailResponse> {
        self.client
            .send_model(
                RawRequest::new(Method::POST, "/v1/artifact-scans/lookup")
                    .named("airs.model_security.artifact_scans.lookup"),
                body,
                data_root!("lookup_artifact_scan_v1_artifact_scans_lookup_post", "body"),
                data_root!(
                    "lookup_artifact_scan_v1_artifact_scans_lookup_post",
                    "response"
                ),
                options,
            )
            .await
    }
    /// Request an upload location (`POST /v1/artifact-scans/upload-url`).
    ///
    /// The returned URL is data. The SDK never uploads to it or follows it.
    pub async fn create_upload_url(
        &self,
        options: Option<&RequestOptions>,
    ) -> Result<ArtifactScanUploadUrlResponse> {
        self.client
            .send_contract(
                RawRequest::new(Method::POST, "/v1/artifact-scans/upload-url")
                    .named("airs.model_security.artifact_scans.create_upload_url"),
                data_root!(
                    "create_upload_url_v1_artifact_scans_upload_url_post",
                    "response"
                ),
                options,
            )
            .await
    }
    /// Read one artifact scan (`GET /v1/artifact-scans/{scan_uuid}`).
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<ArtifactScanDetailResponse> {
        uuid(id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/artifact-scans")
                    .segment(id)?
                    .named("airs.model_security.artifact_scans.get"),
                data_root!(
                    "get_artifact_scan_v1_artifact_scans__scan_uuid__get",
                    "response"
                ),
                options,
            )
            .await
    }
    /// List the rule evaluations of one artifact scan.
    pub async fn list_evaluations(
        &self,
        id: &str,
        query: &ArtifactScanEvaluationListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<RuleEvaluationList> {
        uuid(id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/artifact-scans")
                    .segment(id)?
                    .segment("evaluations")?
                    .named("airs.model_security.artifact_scans.list_evaluations")
                    .query(query.query()?),
                data_root!(
                    "list_artifact_scan_evaluations_v1_artifact_scans__scan_uuid__evaluations_get",
                    "response"
                ),
                options,
            )
            .await
    }
    /// List the rule violations of one artifact scan.
    pub async fn list_violations(
        &self,
        id: &str,
        query: &ArtifactScanViolationListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ViolationList> {
        uuid(id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/artifact-scans")
                    .segment(id)?
                    .segment("rule-violations")?
                    .named("airs.model_security.artifact_scans.list_violations")
                    .query(query.query()?),
                data_root!(
                    "list_artifact_scan_violations_v1_artifact_scans__scan_uuid__rule_violations_get",
                    "response"
                ),
                options,
            )
            .await
    }
}
