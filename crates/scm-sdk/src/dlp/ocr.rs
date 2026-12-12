use super::{
    common,
    models::api_v2::{OcrEnablementRequest, OcrEnablementResponse},
};
use crate::{Client, RawRequest, RequestOptions, Result};
use http::Method;
const PATH: &str = "/v2/api/ocr";

/// Optical character recognition enablement per target service.
#[derive(Clone, Debug)]
pub struct OcrEnablementClient {
    pub(super) client: Client,
}
impl OcrEnablementClient {
    /// Read the OCR setting, optionally for one target service such as `prisma-access`.
    pub async fn get(
        &self,
        target_service_name: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<OcrEnablementResponse> {
        let mut query = Vec::new();
        if let Some(value) = target_service_name {
            common::filter(value)?;
            query.push(("target-service-name".into(), value.to_owned()));
        }
        self.client
            .send_contract(
                RawRequest::read(PATH)
                    .query(common::v2_query("getOcrEnablement", query)?)
                    .named("dlp.ocr.get"),
                v2_root!("getOcrEnablement", "response"),
                options,
            )
            .await
    }
    /// Change the OCR setting of one target service. The service returns no content.
    pub async fn update(
        &self,
        body: &OcrEnablementRequest,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        common::send_model_empty(
            &self.client,
            RawRequest::new(Method::PUT, PATH).named("dlp.ocr.update"),
            body,
            v2_root!("updateOcrEnablement", "body"),
            options,
        )
        .await
    }
}
