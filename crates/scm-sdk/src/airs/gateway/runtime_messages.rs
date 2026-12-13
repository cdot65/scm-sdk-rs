//! Anthropic Messages and Decisions on the runtime plane, from the official specification.
use super::super::models::official::{
    CountMessageTokensRequest, CountMessageTokensResponse, CreateAnthropicMessageRequest,
    CreateDecisionsRequest, CreateDecisionsResponse, CreateMessageResponse,
};
use super::RuntimeClient;
use crate::{RequestOptions, Result};
use http::Method;

impl RuntimeClient {
    /// Create an Anthropic-format message (`POST /messages`).
    ///
    /// The official specification documents the JSON response only, so a request
    /// with `stream: true` is rejected before it is sent.
    pub async fn create_message(
        &self,
        body: &CreateAnthropicMessageRequest,
        options: Option<&RequestOptions>,
    ) -> Result<CreateMessageResponse> {
        let (request, options) = self
            .input(
                self.request(Method::POST, "/messages", &[], "airs.gateway.messages")?,
                body,
                official_root!("createMessage", "body"),
                Some(false),
                options,
            )
            .await?;
        self.client
            .send_contract(
                request,
                official_root!("createMessage", "response"),
                Some(&options),
            )
            .await
    }
    /// Count the input tokens of an Anthropic-format message
    /// (`POST /messages/count_tokens`).
    pub async fn count_message_tokens(
        &self,
        body: &CountMessageTokensRequest,
        options: Option<&RequestOptions>,
    ) -> Result<CountMessageTokensResponse> {
        let (request, options) = self
            .input(
                self.request(
                    Method::POST,
                    "/messages/count_tokens",
                    &[],
                    "airs.gateway.messages_count_tokens",
                )?,
                body,
                official_root!("countMessageTokens", "body"),
                None,
                options,
            )
            .await?;
        self.client
            .send_contract(
                request,
                official_root!("countMessageTokens", "response"),
                Some(&options),
            )
            .await
    }
    /// Ask the model to answer a set of typed questions about one state
    /// (`POST /decisions`).
    pub async fn create_decisions(
        &self,
        body: &CreateDecisionsRequest,
        options: Option<&RequestOptions>,
    ) -> Result<CreateDecisionsResponse> {
        let (request, options) = self
            .input(
                self.request(Method::POST, "/decisions", &[], "airs.gateway.decisions")?,
                body,
                official_root!("createDecisions", "body"),
                None,
                options,
            )
            .await?;
        self.client
            .send_contract(
                request,
                official_root!("createDecisions", "response"),
                Some(&options),
            )
            .await
    }
}
