//! Strata Cloud Manager Unified Incident Framework client (`/incidents/v1`).

use crate::{
    Client, Error, ErrorKind, RawRequest, RequestOptions, Result,
    data::{JsonValue, Optional, Patch},
    scm_config::{
        attach_region_tenant_headers, validate_object_id, validate_region, validate_tenant_id,
    },
};
use http::Method;
use serde_json::{Value, json};

/// Native typed models for Strata Incidents.
pub mod models {
    pub use crate::models::strata_incidents::*;
}

use models::incidents::{
    IncidentDetailModel, IncidentSearchRequestModel, IncidentSearchResponseModel,
};

const INCIDENTS_SEARCH_PATH: &str = "/incidents/v1/search";
const INCIDENTS_DETAILS_BASE: &str = "/incidents/v1/details";
const MAX_PAGE_SIZE: u32 = 1_000;

/// Builder-style query options for [`IncidentsClient::search`].
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct IncidentSearchOptions {
    pub status: Option<Vec<String>>,
    pub severity: Option<Vec<String>>,
    pub product: Option<Vec<String>>,
    pub filter_rules: Option<Vec<JsonValue>>,
    pub page_size: u32,
    pub page_number: u32,
    pub order_by: Option<Vec<JsonValue>>,
}
crate::redaction::redacted_debug!(IncidentSearchOptions);

impl Default for IncidentSearchOptions {
    fn default() -> Self {
        Self {
            status: None,
            severity: None,
            product: None,
            filter_rules: None,
            page_size: 50,
            page_number: 1,
            order_by: None,
        }
    }
}

impl IncidentSearchOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn status(mut self, values: Vec<String>) -> Self {
        self.status = Some(values);
        self
    }

    pub fn severity(mut self, values: Vec<String>) -> Self {
        self.severity = Some(values);
        self
    }

    pub fn product(mut self, values: Vec<String>) -> Self {
        self.product = Some(values);
        self
    }

    pub fn filter_rules(mut self, rules: Vec<JsonValue>) -> Self {
        self.filter_rules = Some(rules);
        self
    }

    pub fn page_size(mut self, value: u32) -> Self {
        self.page_size = value;
        self
    }

    pub fn page_number(mut self, value: u32) -> Self {
        self.page_number = value;
        self
    }

    pub fn order_by(mut self, values: Vec<JsonValue>) -> Self {
        self.order_by = Some(values);
        self
    }
}

/// Client for Strata Cloud Manager Unified Incidents (`/incidents/v1`).
///
/// Injects `X-PANW-Region` and `prisma-tenant` headers on every request.
#[derive(Clone)]
pub struct IncidentsClient {
    client: Client,
    region: String,
    tenant_id: Option<String>,
}

impl std::fmt::Debug for IncidentsClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IncidentsClient")
            .field("endpoint", self.client.endpoint())
            .field("region", &self.region)
            .field("has_tenant_id", &self.tenant_id.is_some())
            .finish_non_exhaustive()
    }
}

impl IncidentsClient {
    /// Construct directly with explicit Strata client, `X-PANW-Region`, and optional `prisma-tenant` TSG ID.
    pub fn new(
        client: Client,
        region: impl Into<String>,
        tenant_id: Option<String>,
    ) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        let region = region.into();
        validate_region(&region)?;
        if let Some(tsg_id) = tenant_id.as_deref() {
            validate_tenant_id(tsg_id)?;
        }
        Ok(Self {
            client,
            region,
            tenant_id,
        })
    }

    pub(crate) fn from_validated(
        client: Client,
        region: String,
        tenant_id: Option<String>,
    ) -> Self {
        Self {
            client,
            region,
            tenant_id,
        }
    }

    /// Search incidents (`POST /incidents/v1/search`) using typed convenience filters.
    pub async fn search(
        &self,
        query: &IncidentSearchOptions,
        options: Option<&RequestOptions>,
    ) -> Result<IncidentSearchResponseModel> {
        if query.page_size == 0 || query.page_size > MAX_PAGE_SIZE || query.page_number == 0 {
            return Err(Error::new(ErrorKind::Validation));
        }
        let rules: Vec<Value> = if let Some(raw_rules) = &query.filter_rules {
            raw_rules.iter().map(|r| r.as_value().clone()).collect()
        } else {
            let mut built = Vec::new();
            if let Some(status) = &query.status
                && !status.is_empty()
            {
                built.push(json!({"property": "status", "operator": "in", "values": status}));
            }
            if let Some(severity) = &query.severity
                && !severity.is_empty()
            {
                built.push(json!({"property": "severity", "operator": "in", "values": severity}));
            }
            if let Some(product) = &query.product
                && !product.is_empty()
            {
                built.push(json!({"property": "product", "operator": "in", "values": product}));
            }
            built
        };

        let mut pagination = json!({
            "page_size": query.page_size,
            "page_number": query.page_number,
        });
        if let Some(order_by) = &query.order_by
            && !order_by.is_empty()
        {
            pagination["order_by"] =
                Value::Array(order_by.iter().map(|v| v.as_value().clone()).collect());
        }

        let mut payload = json!({ "pagination": pagination });
        if !rules.is_empty() {
            payload["filter"] = json!({ "rules": rules });
        }

        let mut req = RawRequest::new(Method::POST, INCIDENTS_SEARCH_PATH)
            .named("strata.incidents.search")
            .json(&payload, self.client.limits().max_request_bytes)?;
        req = attach_region_tenant_headers(req, &self.region, self.tenant_id.as_deref())?;
        self.client.send_json(req, options).await
    }

    /// Search incidents (`POST /incidents/v1/search`) with a raw generated [`IncidentSearchRequestModel`].
    pub async fn search_raw(
        &self,
        body: &IncidentSearchRequestModel,
        options: Option<&RequestOptions>,
    ) -> Result<IncidentSearchResponseModel> {
        if let Patch::Value(pagination) = &body.pagination
            && let Optional::Value(size) = pagination.page_size
            && (size <= 0 || size > i64::from(MAX_PAGE_SIZE))
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        let mut req = RawRequest::new(Method::POST, INCIDENTS_SEARCH_PATH)
            .named("strata.incidents.search")
            .json(body, self.client.limits().max_request_bytes)?;
        req = attach_region_tenant_headers(req, &self.region, self.tenant_id.as_deref())?;
        self.client.send_json(req, options).await
    }

    /// Retrieve detailed incident information (`GET /incidents/v1/details/{incident_id}`).
    pub async fn get_details(
        &self,
        incident_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<IncidentDetailModel> {
        validate_object_id(incident_id)?;
        let mut req = RawRequest::read(INCIDENTS_DETAILS_BASE)
            .segment(incident_id)?
            .named("strata.incidents.get_details");
        req = attach_region_tenant_headers(req, &self.region, self.tenant_id.as_deref())?;
        self.client.send_json(req, options).await
    }
}
