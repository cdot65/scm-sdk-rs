use super::{
    EndpointPolicyListParams, common,
    models::api_v2::{
        EndpointPolicyPatchRequest, EndpointPolicyRequest, EndpointPolicyResponse,
        PageEndpointPolicyResponse,
    },
};
use crate::{Client, RawRequest, RequestOptions, Result};
use http::Method;
const PATH: &str = "/v2/api/endpoint-policies";

/// Endpoint DLP policies: classifiers, scope, response and priority.
#[derive(Clone, Debug)]
pub struct EndpointPoliciesClient {
    pub(super) client: Client,
}
impl EndpointPoliciesClient {
    pub async fn list(
        &self,
        params: &EndpointPolicyListParams,
        options: Option<&RequestOptions>,
    ) -> Result<PageEndpointPolicyResponse> {
        let mut query = common::query(params.page, params.size, &params.sort)?;
        if let Some(value) = params.enabled {
            query.push(("enabled".into(), value.to_string()));
        }
        self.client
            .send_contract(
                RawRequest::read(PATH)
                    .query(common::v2_query("listEndpointPolicies", query)?)
                    .named("dlp.endpoint_policies.list"),
                v2_root!("listEndpointPolicies", "response"),
                options,
            )
            .await
    }
    pub async fn create(
        &self,
        body: &EndpointPolicyRequest,
        options: Option<&RequestOptions>,
    ) -> Result<EndpointPolicyResponse> {
        self.client
            .send_model(
                RawRequest::new(Method::POST, PATH).named("dlp.endpoint_policies.create"),
                body,
                v2_root!("createEndpointPolicy", "body"),
                v2_root!("createEndpointPolicy", "response"),
                options,
            )
            .await
    }
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<EndpointPolicyResponse> {
        self.client
            .send_contract(
                RawRequest::read(PATH)
                    .segment(id)?
                    .named("dlp.endpoint_policies.get"),
                v2_root!("getEndpointPolicy", "response"),
                options,
            )
            .await
    }
    pub async fn replace(
        &self,
        id: &str,
        body: &EndpointPolicyRequest,
        options: Option<&RequestOptions>,
    ) -> Result<EndpointPolicyResponse> {
        self.client
            .send_model(
                RawRequest::new(Method::PUT, PATH)
                    .segment(id)?
                    .named("dlp.endpoint_policies.replace"),
                body,
                v2_root!("updateEndpointPolicy", "body"),
                v2_root!("updateEndpointPolicy", "response"),
                options,
            )
            .await
    }
    /// JSON Merge Patch. An explicit null clears a clearable member.
    pub async fn patch(
        &self,
        id: &str,
        body: &EndpointPolicyPatchRequest,
        options: Option<&RequestOptions>,
    ) -> Result<EndpointPolicyResponse> {
        self.client
            .send_model(
                RawRequest::new(Method::PATCH, PATH)
                    .segment(id)?
                    .content_type("application/merge-patch+json")?
                    .named("dlp.endpoint_policies.patch"),
                body,
                v2_root!("patchEndpointPolicy", "body"),
                v2_root!("patchEndpointPolicy", "response"),
                options,
            )
            .await
    }
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        self.client
            .send_empty(
                RawRequest::new(Method::DELETE, PATH)
                    .segment(id)?
                    .named("dlp.endpoint_policies.delete"),
                options,
            )
            .await
    }
}
common::spring_walk!(
    EndpointPoliciesClient,
    EndpointPolicyListParams,
    EndpointPolicyResponse
);
