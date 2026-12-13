use super::{common, models::api_v2::ScanContentResponse};
use crate::{Client, RawRequest, RequestOptions, Result};

/// Scan reports produced by DLP content inspection.
#[derive(Clone, Debug)]
pub struct ReportsClient {
    pub(super) client: Client,
}
impl ReportsClient {
    /// Read one scan report (`GET /v1/public/report/{reportId}`).
    ///
    /// `fetch_snippets` asks the service to include matched content snippets,
    /// which are sensitive data.
    pub async fn get(
        &self,
        report_id: &str,
        fetch_snippets: Option<bool>,
        options: Option<&RequestOptions>,
    ) -> Result<ScanContentResponse> {
        let query = fetch_snippets
            .map(|value| ("fetchSnippets".to_owned(), value.to_string()))
            .into_iter()
            .collect();
        self.client
            .send_contract(
                RawRequest::read("/v1/public/report")
                    .segment(report_id)?
                    .query(common::v2_query("getReport", query)?)
                    .named("dlp.reports.get"),
                v2_root!("getReport", "response"),
                options,
            )
            .await
    }
}
