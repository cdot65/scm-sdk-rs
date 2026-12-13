use super::{
    DocumentTypeListParams, common,
    models::{
        BinaryFile,
        api_v2::{
            DocumentTypePatchRequest, DocumentTypeRequest, DocumentTypeResponse,
            PageDocumentTypeResponse,
        },
    },
};
use crate::{Client, RawRequest, RequestOptions, Result, multipart::Multipart};
use http::Method;
const PATH: &str = "/v2/api/document-types";

/// Owned multipart input for a new document type.
///
/// `file` takes its part filename from the metadata's `original_file_name`.
/// `positive` and `negative` are optional training samples.
#[derive(Clone)]
#[non_exhaustive]
pub struct DocumentTypeUpload {
    pub metadata: DocumentTypeRequest,
    pub file: Option<BinaryFile>,
    pub positive: Option<BinaryFile>,
    pub negative: Option<BinaryFile>,
}
impl DocumentTypeUpload {
    pub fn new(metadata: DocumentTypeRequest) -> Self {
        Self {
            metadata,
            file: None,
            positive: None,
            negative: None,
        }
    }
    pub fn file(mut self, value: BinaryFile) -> Self {
        self.file = Some(value);
        self
    }
    pub fn positive(mut self, value: BinaryFile) -> Self {
        self.positive = Some(value);
        self
    }
    pub fn negative(mut self, value: BinaryFile) -> Self {
        self.negative = Some(value);
        self
    }
}
impl std::fmt::Debug for DocumentTypeUpload {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DocumentTypeUpload([REDACTED])")
    }
}

/// Document types used for fingerprint and trainable-classifier detection.
#[derive(Clone, Debug)]
pub struct DocumentTypesClient {
    pub(super) client: Client,
}
impl DocumentTypesClient {
    pub async fn list(
        &self,
        params: &DocumentTypeListParams,
        options: Option<&RequestOptions>,
    ) -> Result<PageDocumentTypeResponse> {
        let query = common::query(params.page, params.size, &params.sort)?;
        self.client
            .send_contract(
                RawRequest::read(PATH)
                    .query(common::v2_query("listDocumentTypes", query)?)
                    .named("dlp.document_types.list"),
                v2_root!("listDocumentTypes", "response"),
                options,
            )
            .await
    }
    /// Create a document type from validated metadata and optional files
    /// (`multipart/form-data` parts `json`, `file`, `positive`, `negative`).
    pub async fn create(
        &self,
        upload: &DocumentTypeUpload,
        options: Option<&RequestOptions>,
    ) -> Result<DocumentTypeResponse> {
        let options = self.client.operation_options(options)?;
        let limit = self.client.limits().max_request_bytes;
        // createDocumentType declares the `json` part as DocumentTypeRequest.
        let metadata = self
            .client
            .validated_json(&upload.metadata, v2_root!("DocumentTypeRequest"), &options)
            .await?;
        let mut multipart = Multipart::new(limit)?;
        multipart.part(
            "json",
            Some("metadata.json"),
            Some("application/json"),
            metadata,
        )?;
        if let Some(file) = &upload.file {
            let file = file
                .clone()
                .with_filename(upload.metadata.original_file_name.clone())?;
            multipart.file("file", &file)?;
        }
        for (name, file) in [
            ("positive", &upload.positive),
            ("negative", &upload.negative),
        ] {
            if let Some(file) = file {
                multipart.file(name, file)?;
            }
        }
        let (body, content_type) = multipart.finish()?;
        self.client
            .send_contract(
                RawRequest::new(Method::POST, PATH)
                    .named("dlp.document_types.create")
                    .body(body, &content_type)?,
                v2_root!("createDocumentType", "response"),
                Some(&options),
            )
            .await
    }
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<DocumentTypeResponse> {
        self.client
            .send_contract(
                RawRequest::read(PATH)
                    .segment(id)?
                    .named("dlp.document_types.get"),
                v2_root!("getDocumentType", "response"),
                options,
            )
            .await
    }
    pub async fn replace(
        &self,
        id: &str,
        body: &DocumentTypeRequest,
        options: Option<&RequestOptions>,
    ) -> Result<DocumentTypeResponse> {
        self.client
            .send_model(
                RawRequest::new(Method::PUT, PATH)
                    .segment(id)?
                    .named("dlp.document_types.replace"),
                body,
                v2_root!("updateDocumentType", "body"),
                v2_root!("updateDocumentType", "response"),
                options,
            )
            .await
    }
    /// JSON Merge Patch. An explicit null clears a clearable member.
    pub async fn patch(
        &self,
        id: &str,
        body: &DocumentTypePatchRequest,
        options: Option<&RequestOptions>,
    ) -> Result<DocumentTypeResponse> {
        self.client
            .send_model(
                RawRequest::new(Method::PATCH, PATH)
                    .segment(id)?
                    .content_type("application/merge-patch+json")?
                    .named("dlp.document_types.patch"),
                body,
                v2_root!("patchDocumentType", "body"),
                v2_root!("patchDocumentType", "response"),
                options,
            )
            .await
    }
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        self.client
            .send_empty(
                RawRequest::new(Method::DELETE, PATH)
                    .segment(id)?
                    .named("dlp.document_types.delete"),
                options,
            )
            .await
    }
}
common::spring_walk!(
    DocumentTypesClient,
    DocumentTypeListParams,
    DocumentTypeResponse
);
