use super::{
    EdmDatasetListParams, common,
    models::api_v2::{EdmDatasetResponse, PageEdmDatasetResponse},
};
use crate::{Client, RawRequest, RequestOptions, Result};
use http::Method;
const PATH: &str = "/v2/api/edm-datasets";

/// Exact data matching datasets. Datasets are uploaded with the EDM CLI;
/// this API lists, reads and deletes them.
#[derive(Clone, Debug)]
pub struct EdmDatasetsClient {
    pub(super) client: Client,
}
impl EdmDatasetsClient {
    pub async fn list(
        &self,
        params: &EdmDatasetListParams,
        options: Option<&RequestOptions>,
    ) -> Result<PageEdmDatasetResponse> {
        let query = common::query(params.page, params.size, &params.sort)?;
        self.client
            .send_contract(
                RawRequest::read(PATH)
                    .query(common::v2_query("listEdmDatasets", query)?)
                    .named("dlp.edm_datasets.list"),
                v2_root!("listEdmDatasets", "response"),
                options,
            )
            .await
    }
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<EdmDatasetResponse> {
        self.client
            .send_contract(
                RawRequest::read(PATH)
                    .segment(id)?
                    .named("dlp.edm_datasets.get"),
                v2_root!("getEdmDataset", "response"),
                options,
            )
            .await
    }
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        self.client
            .send_empty(
                RawRequest::new(Method::DELETE, PATH)
                    .segment(id)?
                    .named("dlp.edm_datasets.delete"),
                options,
            )
            .await
    }
}
common::spring_walk!(EdmDatasetsClient, EdmDatasetListParams, EdmDatasetResponse);
