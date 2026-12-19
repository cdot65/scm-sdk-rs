//! Prisma Access ADEM Telemetry v2 (`/adem/telemetry/v2/*`).
//!
//! Backed by pinned `PaloAltoNetworks/pan.dev` (`fdd6556`) `New-ADEM-Spec.yaml`
//! (all 13 read-only telemetry endpoints).

use crate::data::JsonValue;
#[cfg(feature = "prisma-access-adem")]
use crate::{Client, Error, ErrorKind, RawRequest, RequestOptions, Result};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Typed contracts for Prisma Access ADEM Telemetry v2.
pub mod models {
    pub use super::{AdemEndpointType, AdemQueryOptions, AdemResponse, AdemResponseType};
}

/// Endpoint category selector (`endpoint-type` query parameter).
#[derive(Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AdemEndpointType {
    MuAgent,
    RnAgent,
    MuProbe,
    RnProbe,
    Custom(String),
}
crate::redaction::redacted_debug!(AdemEndpointType);

impl AdemEndpointType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::MuAgent => "muAgent",
            Self::RnAgent => "rnAgent",
            Self::MuProbe => "muProbe",
            Self::RnProbe => "rnProbe",
            Self::Custom(v) => v.as_str(),
        }
    }
}

/// Response aggregation shape selector (`response-type` query parameter).
#[derive(Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AdemResponseType {
    Summary,
    Timeseries,
    Distribution,
    GroupedSummary,
    GroupedTimeseries,
    GroupedDistribution,
    Custom(String),
}
crate::redaction::redacted_debug!(AdemResponseType);

impl AdemResponseType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Summary => "summary",
            Self::Timeseries => "timeseries",
            Self::Distribution => "distribution",
            Self::GroupedSummary => "grouped-summary",
            Self::GroupedTimeseries => "grouped-timeseries",
            Self::GroupedDistribution => "grouped-distribution",
            Self::Custom(v) => v.as_str(),
        }
    }
}

/// Query parameters and request tracing header for ADEM Telemetry v2 reads.
#[derive(Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct AdemQueryOptions {
    pub start: Option<String>,
    pub end: Option<String>,
    pub timerange: Option<String>,
    pub truncate_timerange: Option<bool>,
    pub filter: Option<String>,
    pub include: Option<String>,
    pub group: Option<String>,
    pub endpoint_type: Option<AdemEndpointType>,
    pub response_type: Option<AdemResponseType>,
    pub result_filter: Option<String>,
    pub pagination: Option<String>,
    pub distribution_by: Option<String>,
    pub distribution_score: Option<String>,
    pub client_request_id: Option<String>,
}
crate::redaction::redacted_debug!(AdemQueryOptions);

impl AdemQueryOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_start(mut self, start: impl Into<String>) -> Self {
        self.start = Some(start.into());
        self
    }

    pub fn with_end(mut self, end: impl Into<String>) -> Self {
        self.end = Some(end.into());
        self
    }

    pub fn with_timerange(mut self, timerange: impl Into<String>) -> Self {
        self.timerange = Some(timerange.into());
        self
    }

    pub fn with_truncate_timerange(mut self, truncate: bool) -> Self {
        self.truncate_timerange = Some(truncate);
        self
    }

    pub fn with_filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }

    pub fn with_include(mut self, include: impl Into<String>) -> Self {
        self.include = Some(include.into());
        self
    }

    pub fn with_group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    pub fn with_endpoint_type(mut self, endpoint_type: AdemEndpointType) -> Self {
        self.endpoint_type = Some(endpoint_type);
        self
    }

    pub fn with_response_type(mut self, response_type: AdemResponseType) -> Self {
        self.response_type = Some(response_type);
        self
    }

    pub fn with_result_filter(mut self, result_filter: impl Into<String>) -> Self {
        self.result_filter = Some(result_filter.into());
        self
    }

    pub fn with_pagination(mut self, pagination: impl Into<String>) -> Self {
        self.pagination = Some(pagination.into());
        self
    }

    pub fn with_distribution_by(mut self, distribution_by: impl Into<String>) -> Self {
        self.distribution_by = Some(distribution_by.into());
        self
    }

    pub fn with_distribution_score(mut self, distribution_score: impl Into<String>) -> Self {
        self.distribution_score = Some(distribution_score.into());
        self
    }

    pub fn with_client_request_id(mut self, request_id: impl Into<String>) -> Self {
        self.client_request_id = Some(request_id.into());
        self
    }

    #[cfg(feature = "prisma-access-adem")]
    fn to_query(&self) -> Result<Vec<(String, String)>> {
        let mut pairs = Vec::new();
        let push_opt = |pairs: &mut Vec<(String, String)>, key: &str, value: &Option<String>| {
            if let Some(v) = value {
                validate_nonblank(v)?;
                pairs.push((key.to_owned(), v.clone()));
            }
            Ok(())
        };
        push_opt(&mut pairs, "start", &self.start)?;
        push_opt(&mut pairs, "end", &self.end)?;
        push_opt(&mut pairs, "timerange", &self.timerange)?;
        if let Some(trunc) = self.truncate_timerange {
            pairs.push(("truncate-timerange".into(), trunc.to_string()));
        }
        push_opt(&mut pairs, "filter", &self.filter)?;
        push_opt(&mut pairs, "include", &self.include)?;
        push_opt(&mut pairs, "group", &self.group)?;
        if let Some(ep) = &self.endpoint_type {
            validate_nonblank(ep.as_str())?;
            pairs.push(("endpoint-type".into(), ep.as_str().to_owned()));
        }
        if let Some(rt) = &self.response_type {
            validate_nonblank(rt.as_str())?;
            pairs.push(("response-type".into(), rt.as_str().to_owned()));
        }
        push_opt(&mut pairs, "result-filter", &self.result_filter)?;
        push_opt(&mut pairs, "pagination", &self.pagination)?;
        push_opt(&mut pairs, "distribution-by", &self.distribution_by)?;
        push_opt(&mut pairs, "distribution-score", &self.distribution_score)?;
        Ok(pairs)
    }
}

/// Redacted lossless ADEM telemetry response payload.
///
/// ADEM endpoints return polymorphic shapes depending on `response-type`
/// (summary, timeseries, distribution, grouped collections). Access raw fields
/// via [`Self::as_value`] or deserialize into a custom target with
/// [`Self::deserialize_as`]. Ordinary `Debug` output is always redacted.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct AdemResponse {
    pub body: JsonValue,
}
crate::redaction::redacted_debug!(AdemResponse);

impl AdemResponse {
    pub fn as_value(&self) -> &serde_json::Value {
        self.body.as_value()
    }

    pub fn deserialize_as<T: serde::de::DeserializeOwned>(&self) -> crate::Result<T> {
        crate::json_decode::from_value(self.body.as_value().clone())
            .map_err(|_| crate::Error::new(crate::ErrorKind::Decode))
    }
}

impl<'de> Deserialize<'de> for AdemResponse {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        Ok(Self {
            body: JsonValue::new(value),
        })
    }
}

impl Serialize for AdemResponse {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        self.body.serialize(serializer)
    }
}

#[cfg(feature = "prisma-access-adem")]
fn validate_nonblank(value: &str) -> Result<()> {
    if value.is_empty() || value.trim() != value || value.chars().any(char::is_control) {
        return Err(Error::new(ErrorKind::Validation));
    }
    Ok(())
}

/// Prisma Access ADEM Telemetry v2 client (`/adem/telemetry/v2/*`).
///
/// Requires an explicit SASE endpoint (`https://api.sase.paloaltonetworks.com`)
/// and a tenant ID for the `Prisma-Tenant` header (auto-derived from OAuth2
/// context or supplied via [`Self::with_tenant_id`]).
#[cfg(feature = "prisma-access-adem")]
#[derive(Clone)]
pub struct AdemClient {
    client: Client,
    tenant_id: Option<String>,
    sub_tenant_id: Option<String>,
}

#[cfg(feature = "prisma-access-adem")]
impl std::fmt::Debug for AdemClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AdemClient")
            .field("endpoint", self.client.endpoint())
            .field("has_tenant_id", &self.tenant_id.is_some())
            .field("has_sub_tenant_id", &self.sub_tenant_id.is_some())
            .finish_non_exhaustive()
    }
}

#[cfg(feature = "prisma-access-adem")]
impl AdemClient {
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        let tenant_id = client.oauth_context().map(|ctx| ctx.tsg_id().to_owned());
        Ok(Self {
            client,
            tenant_id,
            sub_tenant_id: None,
        })
    }

    pub(super) fn from_validated(client: Client, tenant_id: Option<String>) -> Self {
        Self {
            client,
            tenant_id,
            sub_tenant_id: None,
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    pub fn with_tenant_id(mut self, tsg_id: impl Into<String>) -> Result<Self> {
        let tsg_id = tsg_id.into();
        crate::scm_config::validate_tenant_id(&tsg_id)?;
        self.tenant_id = Some(tsg_id);
        Ok(self)
    }

    pub fn with_sub_tenant_id(mut self, sub_tsg_id: impl Into<String>) -> Result<Self> {
        let sub_tsg_id = sub_tsg_id.into();
        crate::scm_config::validate_tenant_id(&sub_tsg_id)?;
        self.sub_tenant_id = Some(sub_tsg_id);
        Ok(self)
    }

    async fn get_telemetry(
        &self,
        path: &'static str,
        name: &'static str,
        query: &AdemQueryOptions,
        options: Option<&RequestOptions>,
    ) -> Result<AdemResponse> {
        let tenant = self
            .tenant_id
            .as_deref()
            .ok_or_else(|| Error::new(ErrorKind::Configuration))?;
        let params = query.to_query()?;
        let mut request = RawRequest::read(path)
            .named(name)
            .header("Prisma-Tenant", tenant)?;
        if let Some(sub) = &self.sub_tenant_id {
            request = request.header("Prisma-SubTenant", sub)?;
        }
        if let Some(req_id) = &query.client_request_id {
            validate_nonblank(req_id)?;
            request = request.header("Prisma-Client-RequestId", req_id)?;
        }
        if !params.is_empty() {
            request = request.query(params);
        }
        self.client.send_json(request, options).await
    }

    /// `GET /adem/telemetry/v2/agent/properties`
    pub async fn agent_properties(
        &self,
        query: &AdemQueryOptions,
        options: Option<&RequestOptions>,
    ) -> Result<AdemResponse> {
        self.get_telemetry(
            "/adem/telemetry/v2/agent/properties",
            "prisma_access.adem.agent_properties",
            query,
            options,
        )
        .await
    }

    /// `GET /adem/telemetry/v2/measure/agent/metric`
    pub async fn agent_metric(
        &self,
        query: &AdemQueryOptions,
        options: Option<&RequestOptions>,
    ) -> Result<AdemResponse> {
        self.get_telemetry(
            "/adem/telemetry/v2/measure/agent/metric",
            "prisma_access.adem.agent_metric",
            query,
            options,
        )
        .await
    }

    /// `GET /adem/telemetry/v2/measure/agent/score`
    pub async fn agent_score(
        &self,
        query: &AdemQueryOptions,
        options: Option<&RequestOptions>,
    ) -> Result<AdemResponse> {
        self.get_telemetry(
            "/adem/telemetry/v2/measure/agent/score",
            "prisma_access.adem.agent_score",
            query,
            options,
        )
        .await
    }

    /// `GET /adem/telemetry/v2/measure/application/metric`
    pub async fn application_metric(
        &self,
        query: &AdemQueryOptions,
        options: Option<&RequestOptions>,
    ) -> Result<AdemResponse> {
        self.get_telemetry(
            "/adem/telemetry/v2/measure/application/metric",
            "prisma_access.adem.application_metric",
            query,
            options,
        )
        .await
    }

    /// `GET /adem/telemetry/v2/measure/application/score`
    pub async fn application_score(
        &self,
        query: &AdemQueryOptions,
        options: Option<&RequestOptions>,
    ) -> Result<AdemResponse> {
        self.get_telemetry(
            "/adem/telemetry/v2/measure/application/score",
            "prisma_access.adem.application_score",
            query,
            options,
        )
        .await
    }

    /// `GET /adem/telemetry/v2/measure/internet/metric`
    pub async fn internet_metric(
        &self,
        query: &AdemQueryOptions,
        options: Option<&RequestOptions>,
    ) -> Result<AdemResponse> {
        self.get_telemetry(
            "/adem/telemetry/v2/measure/internet/metric",
            "prisma_access.adem.internet_metric",
            query,
            options,
        )
        .await
    }

    /// `GET /adem/telemetry/v2/measure/nav/traffic`
    pub async fn nav_traffic(
        &self,
        query: &AdemQueryOptions,
        options: Option<&RequestOptions>,
    ) -> Result<AdemResponse> {
        self.get_telemetry(
            "/adem/telemetry/v2/measure/nav/traffic",
            "prisma_access.adem.nav_traffic",
            query,
            options,
        )
        .await
    }

    /// `GET /adem/telemetry/v2/measure/route/hops`
    pub async fn route_hops(
        &self,
        query: &AdemQueryOptions,
        options: Option<&RequestOptions>,
    ) -> Result<AdemResponse> {
        self.get_telemetry(
            "/adem/telemetry/v2/measure/route/hops",
            "prisma_access.adem.route_hops",
            query,
            options,
        )
        .await
    }

    /// `GET /adem/telemetry/v2/measure/rum/metric`
    pub async fn rum_metric(
        &self,
        query: &AdemQueryOptions,
        options: Option<&RequestOptions>,
    ) -> Result<AdemResponse> {
        self.get_telemetry(
            "/adem/telemetry/v2/measure/rum/metric",
            "prisma_access.adem.rum_metric",
            query,
            options,
        )
        .await
    }

    /// `GET /adem/telemetry/v2/measure/rum/score`
    pub async fn rum_score(
        &self,
        query: &AdemQueryOptions,
        options: Option<&RequestOptions>,
    ) -> Result<AdemResponse> {
        self.get_telemetry(
            "/adem/telemetry/v2/measure/rum/score",
            "prisma_access.adem.rum_score",
            query,
            options,
        )
        .await
    }

    /// `GET /adem/telemetry/v2/measure/zoom/participant`
    pub async fn zoom_participant(
        &self,
        query: &AdemQueryOptions,
        options: Option<&RequestOptions>,
    ) -> Result<AdemResponse> {
        self.get_telemetry(
            "/adem/telemetry/v2/measure/zoom/participant",
            "prisma_access.adem.zoom_participant",
            query,
            options,
        )
        .await
    }

    /// `GET /adem/telemetry/v2/measure/zoom/participant-score`
    pub async fn zoom_participant_score(
        &self,
        query: &AdemQueryOptions,
        options: Option<&RequestOptions>,
    ) -> Result<AdemResponse> {
        self.get_telemetry(
            "/adem/telemetry/v2/measure/zoom/participant-score",
            "prisma_access.adem.zoom_participant_score",
            query,
            options,
        )
        .await
    }

    /// `GET /adem/telemetry/v2/measure/zoom/qos`
    pub async fn zoom_qos(
        &self,
        query: &AdemQueryOptions,
        options: Option<&RequestOptions>,
    ) -> Result<AdemResponse> {
        self.get_telemetry(
            "/adem/telemetry/v2/measure/zoom/qos",
            "prisma_access.adem.zoom_qos",
            query,
            options,
        )
        .await
    }
}
