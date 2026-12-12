use super::{
    common,
    models::api_v1::{
        IncidentDetailResponse, IncidentInventoryRequest, IncidentInventoryResponse,
        IncidentUpdateRequest, IncidentUpdateResults, ResultsDownloadRequest,
        ResultsDownloadResponse,
    },
};
use crate::{Client, Error, ErrorKind, RawRequest, RequestOptions, Result, vendor_contract::Pairs};
use http::Method;
const PATH: &str = "/v4/api/incidents";

/// One page of a submitted incident query (`GET /v4/api/incidents`).
#[derive(Clone)]
#[non_exhaustive]
pub struct IncidentResultsParams {
    /// The `query_token` returned by [`IncidentsClient::query`].
    pub token: String,
    pub offset: u64,
    pub page_size: u32,
    /// Ask for the matched data profiles of each incident.
    pub include_data_profiles: Option<bool>,
}
impl IncidentResultsParams {
    pub fn new(token: impl Into<String>, offset: u64, page_size: u32) -> Self {
        Self {
            token: token.into(),
            offset,
            page_size,
            include_data_profiles: None,
        }
    }
    pub fn include_data_profiles(mut self, value: bool) -> Self {
        self.include_data_profiles = Some(value);
        self
    }
}
crate::redaction::redacted_debug!(IncidentResultsParams);

/// Incident inventory, detail, export and bulk update (`/v4/api/incidents`).
///
/// A query is asynchronous: [`query`](Self::query) returns a token and a status;
/// [`results`](Self::results) reads pages for that token. The SDK does not poll.
#[derive(Clone, Debug)]
pub struct IncidentsClient {
    pub(super) client: Client,
}
impl IncidentsClient {
    /// Submit an incident query (`POST /v4/api/incidents`).
    pub async fn query(
        &self,
        body: &IncidentInventoryRequest,
        include_data_profiles: Option<bool>,
        options: Option<&RequestOptions>,
    ) -> Result<IncidentInventoryResponse> {
        let mut query = Pairs::new();
        query.boolean("include_data_profiles", include_data_profiles)?;
        self.client
            .send_model(
                RawRequest::new(Method::POST, PATH)
                    .query(common::v1_query("getIncidentInventory", query.finish())?)
                    .named("dlp.incidents.query"),
                body,
                v1_root!("getIncidentInventory", "body"),
                v1_root!("getIncidentInventory", "response"),
                options,
            )
            .await
    }
    /// Read one page of a submitted query (`GET /v4/api/incidents`).
    pub async fn results(
        &self,
        params: &IncidentResultsParams,
        options: Option<&RequestOptions>,
    ) -> Result<IncidentInventoryResponse> {
        if params.token.is_empty() || params.page_size == 0 {
            return Err(Error::new(ErrorKind::Validation));
        }
        let mut query = Pairs::new();
        query.text("token", Some(&params.token))?;
        query.number("offset", Some(params.offset))?;
        query.number("pageSize", Some(u64::from(params.page_size)))?;
        query.boolean("include_data_profiles", params.include_data_profiles)?;
        self.client
            .send_contract(
                RawRequest::read(PATH)
                    .query(common::v1_query(
                        "getIncidentInventoryTableResults",
                        query.finish(),
                    )?)
                    .named("dlp.incidents.results"),
                v1_root!("getIncidentInventoryTableResults", "response"),
                options,
            )
            .await
    }
    /// Request an export (`POST /v4/api/incidents/download`).
    ///
    /// The returned `download_url` is data. The SDK never fetches it.
    pub async fn export(
        &self,
        body: &ResultsDownloadRequest,
        options: Option<&RequestOptions>,
    ) -> Result<ResultsDownloadResponse> {
        self.client
            .send_model(
                RawRequest::new(Method::POST, PATH)
                    .segment("download")?
                    .named("dlp.incidents.export"),
                body,
                v1_root!("exportIncidentsAndGetUrl", "body"),
                v1_root!("exportIncidentsAndGetUrl", "response"),
                options,
            )
            .await
    }
    /// Update several incidents (`POST /v4/api/incidents/management`).
    pub async fn update(
        &self,
        body: &IncidentUpdateRequest,
        options: Option<&RequestOptions>,
    ) -> Result<IncidentUpdateResults> {
        self.client
            .send_model(
                RawRequest::new(Method::POST, PATH)
                    .segment("management")?
                    .named("dlp.incidents.update"),
                body,
                v1_root!("updateIncidents", "body"),
                v1_root!("updateIncidents", "response"),
                options,
            )
            .await
    }
    /// Read one incident (`GET /v4/api/incidents/{id}`).
    ///
    /// `include_snippets` asks for matched content snippets, which are sensitive data.
    pub async fn get(
        &self,
        id: &str,
        include_snippets: Option<bool>,
        options: Option<&RequestOptions>,
    ) -> Result<IncidentDetailResponse> {
        // `download` and `management` are sibling routes, never incident identifiers.
        if matches!(id, "download" | "management") {
            return Err(Error::new(ErrorKind::Validation));
        }
        let mut query = Pairs::new();
        query.boolean("includeSnippets", include_snippets)?;
        self.client
            .send_contract(
                RawRequest::read(PATH)
                    .segment(id)?
                    .query(common::v1_query("getIncidentDetails", query.finish())?)
                    .named("dlp.incidents.get"),
                v1_root!("getIncidentDetails", "response"),
                options,
            )
            .await
    }
}
