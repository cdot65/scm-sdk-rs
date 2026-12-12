use super::{common, models::official::*};
use crate::{
    Client, Error, ErrorKind, RawRequest, RequestOptions, Result, data::JsonObject,
    vendor_contract::Pairs,
};
use http::Method;
const PATH: &str = "/egress-allowlist";

/// Paging and search for the egress allowlist. Omitted values are not sent.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct EgressAllowlistListOptions {
    pub search: Option<String>,
    pub current_page: Option<u64>,
    pub page_size: Option<u32>,
}
crate::redaction::redacted_debug!(EgressAllowlistListOptions);

/// Organisation-wide allowlist of domains the gateway may reach (admin plane).
#[derive(Clone, Debug)]
pub struct AIGatewayEgressAllowlistClient {
    pub(super) client: Client,
}
impl AIGatewayEgressAllowlistClient {
    pub fn new(client: Client) -> Result<Self> {
        Ok(Self {
            client: common::oauth(client)?,
        })
    }
    /// List entries (`GET /egress-allowlist`).
    pub async fn list(
        &self,
        query: &EgressAllowlistListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListEgressAllowlistResponse> {
        let mut pairs = Pairs::new();
        pairs.text("search", query.search.as_deref())?;
        pairs.number("current_page", query.current_page)?;
        pairs.number("page_size", query.page_size.map(u64::from))?;
        self.client
            .send_contract(
                RawRequest::read(PATH)
                    .query(common::official_query(
                        "listEgressAllowlist",
                        pairs.finish(),
                    )?)
                    .named("airs.gateway.egress_allowlist.list"),
                official_root!("listEgressAllowlist", "response"),
                options,
            )
            .await
    }
    /// Add a domain (`POST /egress-allowlist`).
    pub async fn create(
        &self,
        body: &CreateEgressAllowlistRequest,
        options: Option<&RequestOptions>,
    ) -> Result<CreateEgressAllowlistEntryResponse> {
        self.client
            .send_model(
                RawRequest::new(Method::POST, PATH).named("airs.gateway.egress_allowlist.create"),
                body,
                official_root!("createEgressAllowlistEntry", "body"),
                official_root!("createEgressAllowlistEntry", "response"),
                options,
            )
            .await
    }
    /// Read one entry (`GET /egress-allowlist/{egressAllowlistId}`).
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<EgressAllowlistEntry> {
        common::uuid(id)?;
        self.client
            .send_contract(
                RawRequest::read(PATH)
                    .segment(id)?
                    .named("airs.gateway.egress_allowlist.get"),
                official_root!("getEgressAllowlistEntry", "response"),
                options,
            )
            .await
    }
    /// Change an entry's domain or description. At least one must be supplied;
    /// a null description clears it.
    pub async fn update(
        &self,
        id: &str,
        body: &UpdateEgressAllowlistRequest,
        options: Option<&RequestOptions>,
    ) -> Result<JsonObject> {
        common::uuid(id)?;
        if body.domain.is_unset() && body.description.is_unset() {
            return Err(Error::new(ErrorKind::Validation));
        }
        self.client
            .send_model(
                RawRequest::new(Method::PUT, PATH)
                    .segment(id)?
                    .named("airs.gateway.egress_allowlist.update"),
                body,
                official_root!("updateEgressAllowlistEntry", "body"),
                official_root!("updateEgressAllowlistEntry", "response"),
                options,
            )
            .await
    }
    /// Remove an entry (`DELETE /egress-allowlist/{egressAllowlistId}`).
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<JsonObject> {
        common::uuid(id)?;
        self.client
            .send_contract(
                RawRequest::new(Method::DELETE, PATH)
                    .segment(id)?
                    .named("airs.gateway.egress_allowlist.delete"),
                official_root!("deleteEgressAllowlistEntry", "response"),
                options,
            )
            .await
    }
}
