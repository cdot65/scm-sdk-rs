//! Prisma Access Insights v3.0 query and alerts client.
//!
//! Covers `AlertsClient` (`/insights/v3.0/resource/query/prisma_sase_external_alerts_current`)
//! plus generic `query_resource` support for any Prisma Access Insights v3.0 query path
//! (matching both `pan-scm-sdk 0.15.1` and `pan.dev` `access/insights` v3.0 specs).

use crate::{
    Client, Error, ErrorKind, RawRequest, RequestOptions, Result,
    data::{Extensions, JsonValue},
    scm_config::{
        attach_region_tenant_headers, validate_object_id, validate_query_text, validate_region,
        validate_tenant_id,
    },
};
use http::Method;
use serde::{Deserialize, Serialize, ser::SerializeMap};
use serde_json::{Value, json};

/// Native typed models for Prisma Access Insights.
pub mod models {
    pub use crate::models::prisma_access_insights::*;
}

use models::{
    alerts::{Alert, AlertStatistic},
    common::InsightsResponse,
};

const INSIGHTS_QUERY_BASE: &str = "/insights/v3.0/resource/query";
const ALERTS_RESOURCE_PATH: &str = "prisma_sase_external_alerts_current";
const MAX_INSIGHTS_RESULTS: u32 = 5_000;

const QUERY_KNOWN: &[&str] = &["properties", "filter", "count", "histogram"];

/// Query payload for Prisma Access Insights v3.0 `POST /insights/v3.0/resource/query/{resource}`.
#[derive(Clone, Default, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InsightsQueryRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub properties: Option<Vec<JsonValue>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<JsonValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub histogram: Option<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(InsightsQueryRequest);

impl InsightsQueryRequest {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn properties(mut self, properties: Vec<JsonValue>) -> Self {
        self.properties = Some(properties);
        self
    }

    pub fn filter(mut self, filter: JsonValue) -> Self {
        self.filter = Some(filter);
        self
    }

    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    pub fn histogram(mut self, histogram: JsonValue) -> Self {
        self.histogram = Some(histogram);
        self
    }

    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }

    pub fn validate(&self) -> Result<()> {
        if let Some(count) = self.count
            && (count == 0 || count > MAX_INSIGHTS_RESULTS)
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        if self
            .extensions
            .keys()
            .any(|key| QUERY_KNOWN.contains(&key.as_str()))
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        Ok(())
    }
}

impl Serialize for InsightsQueryRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        if self
            .extensions
            .keys()
            .any(|key| QUERY_KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if let Some(properties) = &self.properties {
            map.serialize_entry("properties", properties)?;
        }
        if let Some(filter) = &self.filter {
            map.serialize_entry("filter", filter)?;
        }
        if let Some(count) = &self.count {
            map.serialize_entry("count", count)?;
        }
        if let Some(histogram) = &self.histogram {
            map.serialize_entry("histogram", histogram)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Filter options for [`AlertsClient::list`].
#[derive(Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct AlertListOptions {
    pub folder: Option<String>,
    pub severity: Option<Vec<String>>,
    /// Relative days when `< 365`, otherwise Unix epoch seconds.
    pub start_time: Option<i64>,
    pub end_time: Option<i64>,
    pub status: Option<Vec<String>>,
    pub category: Option<String>,
    pub max_results: Option<u32>,
}
crate::redaction::redacted_debug!(AlertListOptions);

impl AlertListOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn folder(mut self, value: impl Into<String>) -> Self {
        self.folder = Some(value.into());
        self
    }

    pub fn severity(mut self, values: Vec<String>) -> Self {
        self.severity = Some(values);
        self
    }

    pub fn start_time(mut self, value: i64) -> Self {
        self.start_time = Some(value);
        self
    }

    pub fn end_time(mut self, value: i64) -> Self {
        self.end_time = Some(value);
        self
    }

    pub fn status(mut self, values: Vec<String>) -> Self {
        self.status = Some(values);
        self
    }

    pub fn category(mut self, value: impl Into<String>) -> Self {
        self.category = Some(value.into());
        self
    }

    pub fn max_results(mut self, value: u32) -> Self {
        self.max_results = Some(value);
        self
    }
}

/// Options for [`AlertsClient::get_statistics`].
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct AlertStatisticsOptions {
    pub time_range: u32,
    pub group_by: String,
    pub exclude_notifications: bool,
}
crate::redaction::redacted_debug!(AlertStatisticsOptions);

impl Default for AlertStatisticsOptions {
    fn default() -> Self {
        Self {
            time_range: 30,
            group_by: "severity".to_owned(),
            exclude_notifications: true,
        }
    }
}

impl AlertStatisticsOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn time_range(mut self, days: u32) -> Self {
        self.time_range = days;
        self
    }

    pub fn group_by(mut self, field: impl Into<String>) -> Self {
        self.group_by = field.into();
        self
    }

    pub fn exclude_notifications(mut self, value: bool) -> Self {
        self.exclude_notifications = value;
        self
    }
}

/// Options for [`AlertsClient::get_timeline`].
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct AlertTimelineOptions {
    pub time_range: u32,
    pub interval: String,
    pub status: Option<String>,
    pub exclude_notifications: bool,
}
crate::redaction::redacted_debug!(AlertTimelineOptions);

impl Default for AlertTimelineOptions {
    fn default() -> Self {
        Self {
            time_range: 7,
            interval: "hour".to_owned(),
            status: Some("Raised".to_owned()),
            exclude_notifications: true,
        }
    }
}

impl AlertTimelineOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn time_range(mut self, days: u32) -> Self {
        self.time_range = days;
        self
    }

    pub fn interval(mut self, value: impl Into<String>) -> Self {
        self.interval = value.into();
        self
    }

    pub fn status(mut self, value: Option<String>) -> Self {
        self.status = value;
        self
    }

    pub fn exclude_notifications(mut self, value: bool) -> Self {
        self.exclude_notifications = value;
        self
    }
}

/// Client for Prisma Access Insights v3.0 alerts and generic Insights resource queries.
#[derive(Clone)]
pub struct AlertsClient {
    client: Client,
    region: String,
    tenant_id: Option<String>,
}

impl std::fmt::Debug for AlertsClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AlertsClient")
            .field("endpoint", self.client.endpoint())
            .field("region", &self.region)
            .field("has_tenant_id", &self.tenant_id.is_some())
            .finish_non_exhaustive()
    }
}

impl AlertsClient {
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

    /// Execute a query against the alerts Insights resource
    /// (`POST /insights/v3.0/resource/query/prisma_sase_external_alerts_current`).
    pub async fn query(
        &self,
        query: &InsightsQueryRequest,
        options: Option<&RequestOptions>,
    ) -> Result<InsightsResponse> {
        self.query_resource(ALERTS_RESOURCE_PATH, query, options)
            .await
    }

    /// Execute a query against any Prisma Access Insights v3.0 resource path
    /// (`POST /insights/v3.0/resource/query/{resource_path}`).
    ///
    /// Every `/`-separated path segment is locally validated against traversal and control
    /// characters before authentication or transport dispatch.
    pub async fn query_resource(
        &self,
        resource_path: &str,
        query: &InsightsQueryRequest,
        options: Option<&RequestOptions>,
    ) -> Result<InsightsResponse> {
        query.validate()?;
        let segments = parse_resource_segments(resource_path)?;
        let mut request = RawRequest::new(Method::POST, INSIGHTS_QUERY_BASE)
            .named("prisma_access.insights.query");
        for seg in segments {
            request = request.segment(seg)?;
        }
        request = attach_region_tenant_headers(request, &self.region, self.tenant_id.as_deref())?;
        request = request.json(query, self.client.limits().max_request_bytes)?;
        self.client.send_json(request, options).await
    }

    /// List alerts using typed filter criteria matching `pan-scm-sdk`'s `Alerts.list()`.
    pub async fn list(
        &self,
        filter: &AlertListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<Alert>> {
        let mut rules: Vec<Value> = Vec::new();
        if let Some(folder) = &filter.folder {
            validate_query_text(folder)?;
            rules.push(json!({"property": "folder", "operator": "equals", "values": [folder]}));
        }
        if let Some(severities) = &filter.severity
            && !severities.is_empty()
        {
            rules.push(json!({"property": "severity", "operator": "in", "values": severities}));
        }
        if let Some(statuses) = &filter.status
            && !statuses.is_empty()
        {
            rules.push(json!({"property": "state", "operator": "in", "values": statuses}));
        }
        if let Some(start_time) = filter.start_time {
            if start_time < 0 {
                return Err(Error::new(ErrorKind::Validation));
            }
            if start_time < 365 {
                rules.push(json!({
                    "property": "updated_time",
                    "operator": "last_n_days",
                    "values": [start_time]
                }));
            } else {
                rules.push(json!({
                    "property": "updated_time",
                    "operator": "greater_or_equal",
                    "values": [start_time]
                }));
            }
        }
        if let Some(end_time) = filter.end_time {
            if end_time < 0 {
                return Err(Error::new(ErrorKind::Validation));
            }
            rules.push(json!({
                "property": "updated_time",
                "operator": "less_or_equal",
                "values": [end_time]
            }));
        }
        if let Some(category) = &filter.category {
            validate_query_text(category)?;
            rules.push(json!({"property": "category", "operator": "equals", "values": [category]}));
        }

        let mut query = InsightsQueryRequest::new()
            .properties(default_alert_properties())
            .count(filter.max_results.unwrap_or(100));
        if !rules.is_empty() {
            query = query.filter(JsonValue::new(json!({"rules": rules})));
        }

        let response = self.query(&query, options).await?;
        decode_rows(&response)
    }

    /// Fetch a specific alert by `alert_id`, returning `Ok(None)` when no matching row exists.
    pub async fn get(
        &self,
        alert_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<Alert>> {
        validate_query_text(alert_id)?;
        let query = InsightsQueryRequest::new()
            .properties(default_alert_properties())
            .filter(JsonValue::new(json!({
                "rules": [{"property": "alert_id", "operator": "equals", "values": [alert_id]}]
            })))
            .count(1);
        let response = self.query(&query, options).await?;
        let mut rows: Vec<Alert> = decode_rows(&response)?;
        Ok(rows.drain(..).next())
    }

    /// Retrieve grouped alert statistics (`distinct_count` by `group_by`).
    pub async fn get_statistics(
        &self,
        filter: &AlertStatisticsOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<AlertStatistic>> {
        if filter.time_range == 0 {
            return Err(Error::new(ErrorKind::Validation));
        }
        validate_query_text(&filter.group_by)?;
        let mut rules = vec![json!({
            "property": "updated_time",
            "operator": "last_n_days",
            "values": [filter.time_range]
        })];
        if filter.exclude_notifications {
            rules.push(json!({
                "property": "severity",
                "operator": "not_in",
                "values": ["Notification"]
            }));
        }
        let query = InsightsQueryRequest::new()
            .properties(vec![
                JsonValue::new(json!({"property": filter.group_by})),
                JsonValue::new(json!({
                    "property": "alert_id",
                    "function": "distinct_count",
                    "alias": "count"
                })),
            ])
            .filter(JsonValue::new(json!({"rules": rules})));
        let response = self.query(&query, options).await?;
        decode_rows(&response)
    }

    /// Retrieve time-bucketed alert timeline histogram statistics.
    pub async fn get_timeline(
        &self,
        filter: &AlertTimelineOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<AlertStatistic>> {
        if filter.time_range == 0 {
            return Err(Error::new(ErrorKind::Validation));
        }
        validate_query_text(&filter.interval)?;
        let time_field = if filter.status.as_deref() == Some("Raised") {
            "raised_time"
        } else {
            "updated_time"
        };
        let mut rules = vec![json!({
            "property": time_field,
            "operator": "last_n_days",
            "values": [filter.time_range]
        })];
        if let Some(status) = &filter.status {
            validate_query_text(status)?;
            rules.push(json!({
                "property": "state",
                "operator": "equals",
                "values": [status]
            }));
        }
        if filter.exclude_notifications {
            rules.push(json!({
                "property": "severity",
                "operator": "not_in",
                "values": ["Notification"]
            }));
        }
        let query = InsightsQueryRequest::new()
            .properties(vec![JsonValue::new(json!({
                "property": "alert_id",
                "function": "distinct_count",
                "alias": "count"
            }))])
            .histogram(JsonValue::new(json!({
                "property": time_field,
                "enableEmptyInterval": true,
                "range": filter.interval,
                "value": "1"
            })))
            .filter(JsonValue::new(json!({"rules": rules})));
        let response = self.query(&query, options).await?;
        decode_rows(&response)
    }
}

fn default_alert_properties() -> Vec<JsonValue> {
    vec![
        JsonValue::new(json!({"property": "alert_id"})),
        JsonValue::new(json!({"property": "severity"})),
        JsonValue::new(json!({"property": "severity_id"})),
        JsonValue::new(json!({"property": "message", "alias": "name"})),
        JsonValue::new(json!({"property": "raised_time"})),
        JsonValue::new(json!({"property": "updated_time"})),
        JsonValue::new(json!({"property": "state"})),
        JsonValue::new(json!({"property": "category"})),
        JsonValue::new(json!({"property": "code"})),
        JsonValue::new(
            json!({"property": "primary_impacted_objects", "function": "to_json_string"}),
        ),
        JsonValue::new(json!({"property": "resource_context", "function": "to_json_string"})),
        JsonValue::new(json!({"property": "clear_reason"})),
        JsonValue::new(json!({"property": "age"})),
    ]
}

fn parse_resource_segments(resource_path: &str) -> Result<Vec<&str>> {
    if resource_path.is_empty()
        || resource_path.starts_with('/')
        || resource_path.ends_with('/')
        || resource_path.contains('\\')
    {
        return Err(Error::new(ErrorKind::Validation));
    }
    let segments: Vec<&str> = resource_path.split('/').collect();
    if segments.is_empty() || segments.len() > 8 {
        return Err(Error::new(ErrorKind::Validation));
    }
    for segment in &segments {
        validate_object_id(segment)?;
    }
    Ok(segments)
}

fn decode_rows<T: serde::de::DeserializeOwned>(response: &InsightsResponse) -> Result<Vec<T>> {
    response
        .data
        .iter()
        .map(|row| {
            let value = serde_json::to_value(row).map_err(|_| Error::new(ErrorKind::Decode))?;
            crate::json_decode::from_value(value).map_err(|_| Error::new(ErrorKind::Decode))
        })
        .collect()
}
