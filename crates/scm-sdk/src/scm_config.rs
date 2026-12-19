//! Shared Strata Cloud Manager & Prisma Access configuration primitives.
//!
//! Used internally by both [`crate::prisma_access`] and [`crate::strata`] so every
//! SCM config service enforces identical local validation, bounded pagination,
//! non-replayable writes, and redacted ordinary formatting.
use crate::{
    Client, Error, ErrorKind, RawRequest, RequestOptions, Result,
    data::{Extensions, JsonValue},
};
use http::Method;
use serde::{Deserialize, Serialize, de::DeserializeOwned, ser::SerializeMap};
use std::time::Duration;

/// Default Strata Cloud Manager API base URL.
pub const DEFAULT_STRATA_ENDPOINT: &str = "https://api.strata.paloaltonetworks.com";
/// Default Prisma SASE API base URL (used by Remote Networks and SSE endpoints).
pub const DEFAULT_SASE_ENDPOINT: &str = "https://api.sase.paloaltonetworks.com";
/// Default Strata Cloud Manager OAuth2 token endpoint.
pub const DEFAULT_STRATA_TOKEN_ENDPOINT: &str =
    "https://auth.apps.paloaltonetworks.com/am/oauth2/access_token";
/// Default Prisma Access Insights v3.0 base URL.
pub const DEFAULT_STRATA_INSIGHTS_ENDPOINT: &str =
    "https://api.strata.paloaltonetworks.com/insights/v3.0";
/// Default value for the `X-PANW-Region` header on Insights and Incidents requests.
pub const DEFAULT_STRATA_REGION: &str = "americas";
/// Region routing header required by SCM Insights and Incidents APIs.
pub const HEADER_PANW_REGION: &str = "X-PANW-Region";
/// Tenant header required by SCM Insights and Incidents APIs.
pub const HEADER_PRISMA_TENANT: &str = "prisma-tenant";

const MAX_CONTAINER_NAME_LEN: usize = 256;
const MAX_OBJECT_ID_LEN: usize = 256;
const MAX_LIMIT: u32 = 5_000;
const MAX_PAGES: usize = 1_000;

/// Mutually exclusive SCM configuration container scope (`folder`, `snippet`, or `device`).
///
/// Ordinary `Debug` formatting is redacted so folder, snippet, and device names are
/// never logged implicitly.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Container {
    Folder(String),
    Snippet(String),
    Device(String),
}
crate::redaction::redacted_debug!(Container);

impl Container {
    /// Scope an SCM configuration request to a named folder (e.g. `"Prisma Access"`).
    pub fn folder(name: impl Into<String>) -> Result<Self> {
        let name = name.into();
        validate_container_name(&name)?;
        Ok(Self::Folder(name))
    }

    /// Scope an SCM configuration request to a named snippet.
    pub fn snippet(name: impl Into<String>) -> Result<Self> {
        let name = name.into();
        validate_container_name(&name)?;
        Ok(Self::Snippet(name))
    }

    /// Scope an SCM configuration request to a named device.
    pub fn device(name: impl Into<String>) -> Result<Self> {
        let name = name.into();
        validate_container_name(&name)?;
        Ok(Self::Device(name))
    }

    /// Validate container contents locally before dispatch.
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Folder(v) | Self::Snippet(v) | Self::Device(v) => validate_container_name(v),
        }
    }

    /// Return the `(query_key, value)` pair for this container.
    pub fn query_pair(&self) -> (&'static str, &str) {
        match self {
            Self::Folder(v) => ("folder", v.as_str()),
            Self::Snippet(v) => ("snippet", v.as_str()),
            Self::Device(v) => ("device", v.as_str()),
        }
    }
}

/// Allowed container scope combinations for a given SCM resource endpoint.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContainerPolicy {
    /// Endpoint accepts `folder`, `snippet`, or `device`.
    FolderSnippetDevice,
    /// Endpoint accepts `folder` or `snippet` only (rejects `device`).
    FolderSnippet,
    /// Endpoint accepts `folder` only (rejects `snippet` and `device`).
    FolderOnly,
    /// Endpoint does not accept container query parameters.
    None,
}

#[allow(dead_code)]
impl ContainerPolicy {
    pub(crate) fn check(self, container: Option<&Container>) -> Result<()> {
        match (self, container) {
            (_, None) => Ok(()),
            (Self::FolderSnippetDevice, Some(c)) => c.validate(),
            (Self::FolderSnippet, Some(c @ (Container::Folder(_) | Container::Snippet(_)))) => {
                c.validate()
            }
            (Self::FolderOnly, Some(c @ Container::Folder(_))) => c.validate(),
            _ => Err(Error::new(ErrorKind::Validation)),
        }
    }
}

/// Policy rulebase position (`pre` or `post`).
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Rulebase {
    Pre,
    Post,
}
crate::redaction::redacted_debug!(Rulebase);

impl Rulebase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pre => "pre",
            Self::Post => "post",
        }
    }
}

/// Relative target position for `:move` policy rule operations.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum MoveDestination {
    Top,
    Bottom,
    Before,
    After,
}
crate::redaction::redacted_debug!(MoveDestination);

impl MoveDestination {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Before => "before",
            Self::After => "after",
        }
    }
}

const MOVE_KNOWN: &[&str] = &["destination", "rulebase", "destination_rule"];

/// Request body for `POST <endpoint>/{id}:move` policy rule reordering.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuleMoveRequest {
    pub destination: MoveDestination,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rulebase: Option<Rulebase>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_rule: Option<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(RuleMoveRequest);

impl RuleMoveRequest {
    /// Move the rule to the top of its rulebase.
    pub fn top() -> Self {
        Self {
            destination: MoveDestination::Top,
            rulebase: None,
            destination_rule: None,
            extensions: Extensions::new(),
        }
    }

    /// Move the rule to the bottom of its rulebase.
    pub fn bottom() -> Self {
        Self {
            destination: MoveDestination::Bottom,
            rulebase: None,
            destination_rule: None,
            extensions: Extensions::new(),
        }
    }

    /// Move the rule immediately before `destination_rule`.
    pub fn before(destination_rule: impl Into<String>) -> Result<Self> {
        let rule = destination_rule.into();
        validate_object_id(&rule)?;
        Ok(Self {
            destination: MoveDestination::Before,
            rulebase: None,
            destination_rule: Some(rule),
            extensions: Extensions::new(),
        })
    }

    /// Move the rule immediately after `destination_rule`.
    pub fn after(destination_rule: impl Into<String>) -> Result<Self> {
        let rule = destination_rule.into();
        validate_object_id(&rule)?;
        Ok(Self {
            destination: MoveDestination::After,
            rulebase: None,
            destination_rule: Some(rule),
            extensions: Extensions::new(),
        })
    }

    /// Attach an explicit `pre` or `post` rulebase.
    pub fn with_rulebase(mut self, rulebase: Rulebase) -> Self {
        self.rulebase = Some(rulebase);
        self
    }

    /// Attach an additional forward-compatible wire field.
    pub fn with_extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }

    /// Validate move invariants locally before authentication or transport dispatch.
    pub fn validate(&self) -> Result<()> {
        match (self.destination, self.destination_rule.as_deref()) {
            (MoveDestination::Top | MoveDestination::Bottom, None) => {}
            (MoveDestination::Before | MoveDestination::After, Some(rule)) => {
                validate_object_id(rule)?;
            }
            _ => return Err(Error::new(ErrorKind::Validation)),
        }
        if self
            .extensions
            .keys()
            .any(|key| MOVE_KNOWN.contains(&key.as_str()))
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        Ok(())
    }
}

impl Serialize for RuleMoveRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        if self
            .extensions
            .keys()
            .any(|key| MOVE_KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("destination", &self.destination)?;
        if let Some(rulebase) = &self.rulebase {
            map.serialize_entry("rulebase", rulebase)?;
        }
        if let Some(rule) = &self.destination_rule {
            map.serialize_entry("destination_rule", rule)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Query and pagination options for SCM configuration `list` calls.
#[derive(Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListOptions {
    pub container: Option<Container>,
    pub name: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
    pub position: Option<Rulebase>,
    pub exact_match: bool,
    pub exclude_folders: Vec<String>,
    pub exclude_snippets: Vec<String>,
    pub exclude_devices: Vec<String>,
}
crate::redaction::redacted_debug!(ListOptions);

impl ListOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn container(mut self, value: Container) -> Self {
        self.container = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn limit(mut self, value: u32) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn offset(mut self, value: u32) -> Self {
        self.offset = Some(value);
        self
    }

    pub fn position(mut self, value: Rulebase) -> Self {
        self.position = Some(value);
        self
    }

    pub fn exact_match(mut self, value: bool) -> Self {
        self.exact_match = value;
        self
    }

    pub fn exclude_folders(mut self, values: Vec<String>) -> Self {
        self.exclude_folders = values;
        self
    }

    pub fn exclude_snippets(mut self, values: Vec<String>) -> Self {
        self.exclude_snippets = values;
        self
    }

    pub fn exclude_devices(mut self, values: Vec<String>) -> Self {
        self.exclude_devices = values;
        self
    }

    #[allow(dead_code)]
    pub(crate) fn to_query_pairs(
        &self,
        policy: ContainerPolicy,
        allow_position: bool,
    ) -> Result<Vec<(String, String)>> {
        policy.check(self.container.as_ref())?;
        if self.position.is_some() && !allow_position {
            return Err(Error::new(ErrorKind::Validation));
        }
        if let Some(limit) = self.limit
            && (limit == 0 || limit > MAX_LIMIT)
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        let mut pairs = Vec::new();
        if let Some(container) = &self.container {
            let (k, v) = container.query_pair();
            pairs.push((k.to_owned(), v.to_owned()));
        }
        if let Some(name) = &self.name {
            validate_query_text(name)?;
            pairs.push(("name".to_owned(), name.clone()));
        }
        if let Some(limit) = self.limit {
            pairs.push(("limit".to_owned(), limit.to_string()));
        }
        if let Some(offset) = self.offset {
            pairs.push(("offset".to_owned(), offset.to_string()));
        }
        if let Some(pos) = self.position {
            pairs.push(("position".to_owned(), pos.as_str().to_owned()));
        }
        Ok(pairs)
    }
}

/// Paginated list response returned by SCM configuration collection routes.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
#[non_exhaustive]
pub struct ListPage<T> {
    #[serde(default = "Vec::new")]
    pub data: Vec<T>,
    #[serde(default)]
    pub offset: Option<u64>,
    #[serde(default)]
    pub limit: Option<u64>,
    #[serde(default)]
    pub total: Option<u64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}

impl<T> std::fmt::Debug for ListPage<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ListPage")
            .field("count", &self.data.len())
            .field("offset", &self.offset)
            .field("limit", &self.limit)
            .field("total", &self.total)
            .finish_non_exhaustive()
    }
}

/// Polling bounds for long-running SCM commit and device operation jobs.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct JobPollOptions {
    pub timeout: Duration,
    pub poll_interval: Duration,
}

impl Default for JobPollOptions {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(300),
            poll_interval: Duration::from_secs(10),
        }
    }
}

#[allow(dead_code)]
impl JobPollOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn poll_interval(mut self, poll_interval: Duration) -> Self {
        self.poll_interval = poll_interval;
        self
    }

    pub fn validate(&self) -> Result<()> {
        if self.timeout.is_zero() || self.poll_interval.is_zero() {
            return Err(Error::new(ErrorKind::Validation));
        }
        Ok(())
    }
}

pub(crate) fn validate_container_name(value: &str) -> Result<()> {
    let trimmed = value.trim();
    if trimmed.is_empty()
        || value.len() > MAX_CONTAINER_NAME_LEN
        || value.chars().any(char::is_control)
    {
        return Err(Error::new(ErrorKind::Validation));
    }
    Ok(())
}

pub(crate) fn validate_query_text(value: &str) -> Result<()> {
    if value.trim().is_empty()
        || value.len() > MAX_CONTAINER_NAME_LEN
        || value.chars().any(char::is_control)
    {
        return Err(Error::new(ErrorKind::Validation));
    }
    Ok(())
}

pub(crate) fn validate_object_id(id: &str) -> Result<()> {
    if id.trim().is_empty()
        || id.len() > MAX_OBJECT_ID_LEN
        || id.chars().any(char::is_control)
        || id.contains('/')
        || id.contains('\\')
        || id == "."
        || id == ".."
    {
        return Err(Error::new(ErrorKind::Validation));
    }
    crate::config::encode_segment(id).map(|_| ())
}

pub(crate) fn validate_region(region: &str) -> Result<()> {
    if region.is_empty()
        || region.len() > 64
        || !region
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(Error::new(ErrorKind::Validation));
    }
    Ok(())
}

pub(crate) fn validate_tenant_id(tsg_id: &str) -> Result<()> {
    if tsg_id.is_empty() || tsg_id.len() > 32 || !tsg_id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::new(ErrorKind::Validation));
    }
    Ok(())
}

#[allow(dead_code)]
pub(crate) fn attach_region_tenant_headers(
    mut request: RawRequest,
    region: &str,
    tenant_id: Option<&str>,
) -> Result<RawRequest> {
    validate_region(region)?;
    request = request.header(HEADER_PANW_REGION, region)?;
    if let Some(tsg_id) = tenant_id {
        validate_tenant_id(tsg_id)?;
        request = request.header(HEADER_PRISMA_TENANT, tsg_id)?;
    }
    Ok(request)
}

#[allow(dead_code)]
pub(crate) async fn crud_create<Req: Serialize, Resp: DeserializeOwned>(
    client: &Client,
    endpoint: &str,
    operation: &'static str,
    body: &Req,
    options: Option<&RequestOptions>,
) -> Result<Resp> {
    let request = RawRequest::new(Method::POST, endpoint)
        .named(operation)
        .json(body, client.limits().max_request_bytes)?;
    client.send_json(request, options).await
}

#[allow(dead_code)]
pub(crate) async fn crud_get<Resp: DeserializeOwned>(
    client: &Client,
    endpoint: &str,
    operation: &'static str,
    id: &str,
    options: Option<&RequestOptions>,
) -> Result<Resp> {
    validate_object_id(id)?;
    let request = RawRequest::read(endpoint).segment(id)?.named(operation);
    client.send_json(request, options).await
}

#[allow(dead_code)]
pub(crate) async fn crud_update<Req: Serialize, Resp: DeserializeOwned>(
    client: &Client,
    endpoint: &str,
    operation: &'static str,
    id: &str,
    body: &Req,
    options: Option<&RequestOptions>,
) -> Result<Resp> {
    validate_object_id(id)?;
    let mut payload = serde_json::to_value(body).map_err(|_| Error::new(ErrorKind::Validation))?;
    if let Some(map) = payload.as_object_mut() {
        map.remove("id");
    }
    let request = RawRequest::new(Method::PUT, endpoint)
        .segment(id)?
        .named(operation)
        .json(&payload, client.limits().max_request_bytes)?;
    client.send_json(request, options).await
}

#[allow(dead_code)]
pub(crate) async fn crud_put_singleton<Req: Serialize, Resp: DeserializeOwned>(
    client: &Client,
    endpoint: &str,
    operation: &'static str,
    body: &Req,
    options: Option<&RequestOptions>,
) -> Result<Resp> {
    let request = RawRequest::new(Method::PUT, endpoint)
        .named(operation)
        .json(body, client.limits().max_request_bytes)?;
    client.send_json(request, options).await
}

#[allow(dead_code)]
pub(crate) async fn send_single_or_first<Resp: DeserializeOwned>(
    client: &Client,
    request: RawRequest,
    options: Option<&RequestOptions>,
) -> Result<Resp> {
    let raw: JsonValue = client.send_json(request, options).await?;
    let value = raw.into_value();
    if let serde_json::Value::Array(mut arr) = value {
        let Some(first) = arr.drain(..).next() else {
            return Err(Error::new(ErrorKind::Decode));
        };
        return crate::json_decode::from_value(first).map_err(|_| Error::new(ErrorKind::Decode));
    }
    crate::json_decode::from_value(value).map_err(|_| Error::new(ErrorKind::Decode))
}

#[allow(dead_code)]
pub(crate) async fn send_optional_json<Resp: DeserializeOwned>(
    client: &Client,
    request: RawRequest,
    options: Option<&RequestOptions>,
) -> Result<Option<Resp>> {
    let bytes = client.send_bytes(request, options).await?;
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Ok(None);
    }
    let value =
        crate::json_decode::from_slice(&bytes).map_err(|_| Error::new(ErrorKind::Decode))?;
    crate::json_decode::from_value(value)
        .map(Some)
        .map_err(|_| Error::new(ErrorKind::Decode))
}

#[allow(dead_code)]
pub(crate) async fn crud_fetch_by_name<Resp: DeserializeOwned>(
    client: &Client,
    endpoint: &str,
    operation: &'static str,
    name: &str,
    container: Option<&Container>,
    policy: ContainerPolicy,
    options: Option<&RequestOptions>,
) -> Result<Option<Resp>> {
    validate_query_text(name)?;
    policy.check(container)?;
    let mut params = vec![("name".to_owned(), name.to_owned())];
    if let Some(c) = container {
        let (k, v) = c.query_pair();
        params.push((k.to_owned(), v.to_owned()));
    }
    let request = RawRequest::read(endpoint).named(operation).query(params);
    let raw: JsonValue = client.send_json(request, options).await?;
    let value = raw.into_value();
    if let Some(arr) = value.as_array() {
        if arr.is_empty() {
            return Ok(None);
        }
        let chosen = arr
            .iter()
            .find(|item| item.get("name").and_then(serde_json::Value::as_str) == Some(name))
            .cloned();
        let Some(chosen) = chosen else {
            return Ok(None);
        };
        return crate::json_decode::from_value(chosen)
            .map(Some)
            .map_err(|_| Error::new(ErrorKind::Decode));
    }
    let Some(obj) = value.as_object() else {
        return Err(Error::new(ErrorKind::Decode));
    };
    if let Some(data) = obj.get("data").and_then(serde_json::Value::as_array) {
        if data.is_empty() {
            return Ok(None);
        }
        let chosen = data
            .iter()
            .find(|item| item.get("name").and_then(serde_json::Value::as_str) == Some(name))
            .or_else(|| data.first())
            .cloned()
            .ok_or_else(|| Error::new(ErrorKind::Decode))?;
        return crate::json_decode::from_value(chosen)
            .map(Some)
            .map_err(|_| Error::new(ErrorKind::Decode));
    }
    if obj.contains_key("id") || obj.contains_key("name") {
        return crate::json_decode::from_value(value)
            .map(Some)
            .map_err(|_| Error::new(ErrorKind::Decode));
    }
    Err(Error::new(ErrorKind::Decode))
}

#[allow(dead_code)]
pub(crate) async fn crud_delete(
    client: &Client,
    endpoint: &str,
    operation: &'static str,
    id: &str,
    options: Option<&RequestOptions>,
) -> Result<()> {
    validate_object_id(id)?;
    let request = RawRequest::new(Method::DELETE, endpoint)
        .segment(id)?
        .named(operation);
    client.send_empty(request, options).await
}

#[allow(dead_code)]
pub(crate) async fn crud_delete_with_query(
    client: &Client,
    endpoint: &str,
    operation: &'static str,
    query: Vec<(String, String)>,
    options: Option<&RequestOptions>,
) -> Result<()> {
    let mut request = RawRequest::new(Method::DELETE, endpoint).named(operation);
    if !query.is_empty() {
        request = request.query(query);
    }
    client.send_empty(request, options).await
}

#[allow(dead_code)]
pub(crate) async fn crud_list_page<Resp: DeserializeOwned>(
    client: &Client,
    endpoint: &str,
    operation: &'static str,
    query: &ListOptions,
    policy: ContainerPolicy,
    allow_position: bool,
    options: Option<&RequestOptions>,
) -> Result<ListPage<Resp>> {
    let params = query.to_query_pairs(policy, allow_position)?;
    let mut request = RawRequest::read(endpoint).named(operation);
    if !params.is_empty() {
        request = request.query(params);
    }
    client.send_json(request, options).await
}

#[allow(dead_code)]
pub(crate) async fn crud_list_all<Resp: DeserializeOwned>(
    client: &Client,
    endpoint: &str,
    operation: &'static str,
    query: &ListOptions,
    policy: ContainerPolicy,
    allow_position: bool,
    options: Option<&RequestOptions>,
) -> Result<Vec<Resp>> {
    let page_limit = query.limit.unwrap_or(200);
    let mut offset = query.offset.unwrap_or(0);
    let mut collected = Vec::new();
    for _ in 0..MAX_PAGES {
        let mut page_query = query.clone();
        page_query.limit = Some(page_limit);
        page_query.offset = Some(offset);
        let page: ListPage<Resp> = crud_list_page(
            client,
            endpoint,
            operation,
            &page_query,
            policy,
            allow_position,
            options,
        )
        .await?;
        let count = page.data.len();
        collected.extend(page.data);
        if count == 0 || (count as u32) < page_limit {
            return Ok(collected);
        }
        if let Some(total) = page.total
            && collected.len() as u64 >= total
        {
            return Ok(collected);
        }
        offset = offset
            .checked_add(count as u32)
            .ok_or_else(|| Error::new(ErrorKind::Limit))?;
    }
    Err(Error::new(ErrorKind::Limit))
}

#[allow(dead_code)]
pub(crate) async fn crud_list_page_flexible<Resp: DeserializeOwned>(
    client: &Client,
    endpoint: &str,
    operation: &'static str,
    query: &ListOptions,
    policy: ContainerPolicy,
    allow_position: bool,
    options: Option<&RequestOptions>,
) -> Result<ListPage<Resp>> {
    let params = query.to_query_pairs(policy, allow_position)?;
    let mut request = RawRequest::read(endpoint).named(operation);
    if !params.is_empty() {
        request = request.query(params);
    }
    let raw: JsonValue = client.send_json(request, options).await?;
    let value = raw.into_value();
    if value.is_array() {
        let items: Vec<Resp> =
            crate::json_decode::from_value(value).map_err(|_| Error::new(ErrorKind::Decode))?;
        let total = items.len() as u64;
        return Ok(ListPage {
            data: items,
            offset: None,
            limit: None,
            total: Some(total),
            extensions: Extensions::new(),
        });
    }
    if let Some(obj) = value.as_object()
        && !obj.contains_key("data")
        && (obj.contains_key("id") || obj.contains_key("name"))
    {
        let single: Resp =
            crate::json_decode::from_value(value).map_err(|_| Error::new(ErrorKind::Decode))?;
        return Ok(ListPage {
            data: vec![single],
            offset: None,
            limit: None,
            total: Some(1),
            extensions: Extensions::new(),
        });
    }
    crate::json_decode::from_value(value).map_err(|_| Error::new(ErrorKind::Decode))
}

#[allow(dead_code)]
pub(crate) async fn crud_list_all_flexible<Resp: DeserializeOwned>(
    client: &Client,
    endpoint: &str,
    operation: &'static str,
    query: &ListOptions,
    policy: ContainerPolicy,
    allow_position: bool,
    options: Option<&RequestOptions>,
) -> Result<Vec<Resp>> {
    let page_limit = query.limit.unwrap_or(200);
    let mut offset = query.offset.unwrap_or(0);
    let mut collected = Vec::new();
    for _ in 0..MAX_PAGES {
        let mut page_query = query.clone();
        page_query.limit = Some(page_limit);
        page_query.offset = Some(offset);
        let page: ListPage<Resp> = crud_list_page_flexible(
            client,
            endpoint,
            operation,
            &page_query,
            policy,
            allow_position,
            options,
        )
        .await?;
        let unpaginated = page.limit.is_none() && page.offset.is_none();
        let count = page.data.len();
        collected.extend(page.data);
        if unpaginated || count == 0 || (count as u32) < page_limit {
            return Ok(collected);
        }
        if let Some(total) = page.total
            && collected.len() as u64 >= total
        {
            return Ok(collected);
        }
        offset = offset
            .checked_add(count as u32)
            .ok_or_else(|| Error::new(ErrorKind::Limit))?;
    }
    Err(Error::new(ErrorKind::Limit))
}

#[allow(dead_code)]
pub(crate) async fn crud_move_rule(
    client: &Client,
    endpoint: &str,
    operation: &'static str,
    id_or_name: &str,
    body: &RuleMoveRequest,
    options: Option<&RequestOptions>,
) -> Result<()> {
    validate_object_id(id_or_name)?;
    body.validate()?;
    let encoded = crate::config::encode_segment(id_or_name)?;
    let path = format!("{endpoint}/{encoded}:move");
    let request = RawRequest::new(Method::POST, path)
        .named(operation)
        .json(body, client.limits().max_request_bytes)?;
    client.send_empty(request, options).await
}

/// Reusable macro generating a typed Strata SCM CRUD client backed by shared
/// validation, non-replayable writes, redacted `Debug`, and bounded pagination.
#[allow(unused_macros)]
macro_rules! strata_crud_client {
    (
        $(#[$meta:meta])*
        pub struct $client_name:ident {
            endpoint: $endpoint:expr,
            op_prefix: $op_prefix:literal,
            policy: $policy:expr,
            allow_position: $allow_position:expr,
            create: $create_ty:ty,
            update: $update_ty:ty,
            response: $resp_ty:ty,
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone)]
        pub struct $client_name {
            client: crate::Client,
        }

        impl std::fmt::Debug for $client_name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct(stringify!($client_name))
                    .field("endpoint", self.client.endpoint())
                    .finish_non_exhaustive()
            }
        }

        impl $client_name {
            /// Construct directly from a client pointed at the Strata API endpoint.
            pub fn new(client: crate::Client) -> crate::Result<Self> {
                client.require_auth(crate::engine::AuthKind::Strata)?;
                Ok(Self { client })
            }

            pub(crate) fn from_validated(client: crate::Client) -> Self {
                Self { client }
            }

            /// Create a new resource (`POST`). Never automatically replayed.
            pub async fn create(
                &self,
                request: &$create_ty,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<$resp_ty> {
                crate::scm_config::crud_create(
                    &self.client,
                    $endpoint,
                    concat!($op_prefix, ".create"),
                    request,
                    options,
                )
                .await
            }

            /// Retrieve a resource by UUID (`GET /{id}`).
            pub async fn get(
                &self,
                id: &str,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<$resp_ty> {
                crate::scm_config::crud_get(
                    &self.client,
                    $endpoint,
                    concat!($op_prefix, ".get"),
                    id,
                    options,
                )
                .await
            }

            /// Update an existing resource by UUID (`PUT /{id}`, stripping read-only `id` from body).
            pub async fn update(
                &self,
                id: &str,
                request: &$update_ty,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<$resp_ty> {
                crate::scm_config::crud_update(
                    &self.client,
                    $endpoint,
                    concat!($op_prefix, ".update"),
                    id,
                    request,
                    options,
                )
                .await
            }

            /// Delete a resource by UUID (`DELETE /{id}`). Never automatically replayed.
            pub async fn delete(
                &self,
                id: &str,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<()> {
                crate::scm_config::crud_delete(
                    &self.client,
                    $endpoint,
                    concat!($op_prefix, ".delete"),
                    id,
                    options,
                )
                .await
            }

            /// List a single page of resources matching `query`.
            pub async fn list(
                &self,
                query: &crate::scm_config::ListOptions,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<crate::scm_config::ListPage<$resp_ty>> {
                crate::scm_config::crud_list_page_flexible(
                    &self.client,
                    $endpoint,
                    concat!($op_prefix, ".list"),
                    query,
                    $policy,
                    $allow_position,
                    options,
                )
                .await
            }

            /// Paginate through all resources matching `query`.
            pub async fn list_all(
                &self,
                query: &crate::scm_config::ListOptions,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<Vec<$resp_ty>> {
                crate::scm_config::crud_list_all_flexible(
                    &self.client,
                    $endpoint,
                    concat!($op_prefix, ".list"),
                    query,
                    $policy,
                    $allow_position,
                    options,
                )
                .await
            }

            /// Fetch a single resource by exact `name` within `container`.
            pub async fn fetch(
                &self,
                name: &str,
                container: &crate::scm_config::Container,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<Option<$resp_ty>> {
                crate::scm_config::crud_fetch_by_name(
                    &self.client,
                    $endpoint,
                    concat!($op_prefix, ".fetch"),
                    name,
                    Some(container),
                    $policy,
                    options,
                )
                .await
            }
        }
    };
}
#[allow(unused_imports)]
pub(crate) use strata_crud_client;

#[allow(dead_code)]
pub(crate) async fn crud_create_with_position<Req: Serialize, Resp: DeserializeOwned>(
    client: &Client,
    endpoint: &str,
    operation: &'static str,
    body: &Req,
    rulebase: Rulebase,
    options: Option<&RequestOptions>,
) -> Result<Resp> {
    let request = RawRequest::new(Method::POST, endpoint)
        .named(operation)
        .query([("position".to_owned(), rulebase.as_str().to_owned())])
        .json(body, client.limits().max_request_bytes)?;
    client.send_json(request, options).await
}

#[allow(dead_code)]
pub(crate) async fn crud_update_with_position<Req: Serialize, Resp: DeserializeOwned>(
    client: &Client,
    endpoint: &str,
    operation: &'static str,
    id: &str,
    body: &Req,
    rulebase: Rulebase,
    options: Option<&RequestOptions>,
) -> Result<Resp> {
    validate_object_id(id)?;
    let mut payload = serde_json::to_value(body).map_err(|_| Error::new(ErrorKind::Validation))?;
    if let Some(map) = payload.as_object_mut() {
        map.remove("id");
    }
    let request = RawRequest::new(Method::PUT, endpoint)
        .segment(id)?
        .named(operation)
        .query([("position".to_owned(), rulebase.as_str().to_owned())])
        .json(&payload, client.limits().max_request_bytes)?;
    client.send_json(request, options).await
}

#[allow(dead_code)]
pub(crate) async fn crud_delete_with_position(
    client: &Client,
    endpoint: &str,
    operation: &'static str,
    id: &str,
    rulebase: Rulebase,
    options: Option<&RequestOptions>,
) -> Result<()> {
    validate_object_id(id)?;
    let request = RawRequest::new(Method::DELETE, endpoint)
        .segment(id)?
        .named(operation)
        .query([("position".to_owned(), rulebase.as_str().to_owned())]);
    client.send_empty(request, options).await
}

#[allow(dead_code, clippy::too_many_arguments)]
pub(crate) async fn crud_fetch_by_name_with_position<Resp: DeserializeOwned>(
    client: &Client,
    endpoint: &str,
    operation: &'static str,
    name: &str,
    container: &Container,
    policy: ContainerPolicy,
    rulebase: Rulebase,
    options: Option<&RequestOptions>,
) -> Result<Option<Resp>> {
    validate_query_text(name)?;
    policy.check(Some(container))?;
    let (k, v) = container.query_pair();
    let params = vec![
        ("name".to_owned(), name.to_owned()),
        (k.to_owned(), v.to_owned()),
        ("position".to_owned(), rulebase.as_str().to_owned()),
    ];
    let request = RawRequest::read(endpoint).named(operation).query(params);
    let raw: JsonValue = client.send_json(request, options).await?;
    let value = raw.into_value();
    if let Some(arr) = value.as_array() {
        let chosen = arr
            .iter()
            .find(|item| item.get("name").and_then(serde_json::Value::as_str) == Some(name))
            .cloned();
        let Some(chosen) = chosen else {
            return Ok(None);
        };
        return crate::json_decode::from_value(chosen)
            .map(Some)
            .map_err(|_| Error::new(ErrorKind::Decode));
    }
    let Some(obj) = value.as_object() else {
        return Err(Error::new(ErrorKind::Decode));
    };
    if let Some(data) = obj.get("data").and_then(serde_json::Value::as_array) {
        if data.is_empty() {
            return Ok(None);
        }
        let chosen = data
            .iter()
            .find(|item| item.get("name").and_then(serde_json::Value::as_str) == Some(name))
            .or_else(|| data.first())
            .cloned()
            .ok_or_else(|| Error::new(ErrorKind::Decode))?;
        return crate::json_decode::from_value(chosen)
            .map(Some)
            .map_err(|_| Error::new(ErrorKind::Decode));
    }
    if obj.contains_key("id") || obj.contains_key("name") {
        return crate::json_decode::from_value(value)
            .map(Some)
            .map_err(|_| Error::new(ErrorKind::Decode));
    }
    Err(Error::new(ErrorKind::Decode))
}

/// Reusable macro generating a rulebase-aware Strata SCM policy client with
/// `?position=pre|post` support and `POST /{id}:move` reordering.
#[allow(unused_macros)]
macro_rules! strata_rulebase_client {
    (
        $(#[$meta:meta])*
        pub struct $client_name:ident {
            endpoint: $endpoint:expr,
            op_prefix: $op_prefix:literal,
            policy: $policy:expr,
            create: $create_ty:ty,
            update: $update_ty:ty,
            response: $resp_ty:ty,
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone)]
        pub struct $client_name {
            client: crate::Client,
        }

        impl std::fmt::Debug for $client_name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct(stringify!($client_name))
                    .field("endpoint", self.client.endpoint())
                    .finish_non_exhaustive()
            }
        }

        impl $client_name {
            /// Construct directly from a client pointed at the Strata API endpoint.
            pub fn new(client: crate::Client) -> crate::Result<Self> {
                client.require_auth(crate::engine::AuthKind::Strata)?;
                Ok(Self { client })
            }

            pub(crate) fn from_validated(client: crate::Client) -> Self {
                Self { client }
            }

            /// Create a new rule (`POST ?position=pre|post`). Never automatically replayed.
            pub async fn create(
                &self,
                request: &$create_ty,
                rulebase: crate::scm_config::Rulebase,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<$resp_ty> {
                crate::scm_config::crud_create_with_position(
                    &self.client,
                    $endpoint,
                    concat!($op_prefix, ".create"),
                    request,
                    rulebase,
                    options,
                )
                .await
            }

            /// Retrieve a rule by UUID (`GET /{id}`).
            pub async fn get(
                &self,
                id: &str,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<$resp_ty> {
                crate::scm_config::crud_get(
                    &self.client,
                    $endpoint,
                    concat!($op_prefix, ".get"),
                    id,
                    options,
                )
                .await
            }

            /// Update an existing rule (`PUT /{id}?position=pre|post`, stripping `id` from body).
            pub async fn update(
                &self,
                id: &str,
                request: &$update_ty,
                rulebase: crate::scm_config::Rulebase,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<$resp_ty> {
                crate::scm_config::crud_update_with_position(
                    &self.client,
                    $endpoint,
                    concat!($op_prefix, ".update"),
                    id,
                    request,
                    rulebase,
                    options,
                )
                .await
            }

            /// Delete a rule (`DELETE /{id}?position=pre|post`). Never automatically replayed.
            pub async fn delete(
                &self,
                id: &str,
                rulebase: crate::scm_config::Rulebase,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<()> {
                crate::scm_config::crud_delete_with_position(
                    &self.client,
                    $endpoint,
                    concat!($op_prefix, ".delete"),
                    id,
                    rulebase,
                    options,
                )
                .await
            }

            /// Reorder a rule (`POST /{id}:move`). Validates ID and move payload locally.
            pub async fn move_rule(
                &self,
                id: &str,
                request: &crate::scm_config::RuleMoveRequest,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<()> {
                crate::scm_config::crud_move_rule(
                    &self.client,
                    $endpoint,
                    concat!($op_prefix, ".move"),
                    id,
                    request,
                    options,
                )
                .await
            }

            /// List a single page of rules (defaults `position` to `Rulebase::Pre` if unset).
            pub async fn list(
                &self,
                query: &crate::scm_config::ListOptions,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<crate::scm_config::ListPage<$resp_ty>> {
                let mut normalized = query.clone();
                if normalized.position.is_none() {
                    normalized.position = Some(crate::scm_config::Rulebase::Pre);
                }
                crate::scm_config::crud_list_page_flexible(
                    &self.client,
                    $endpoint,
                    concat!($op_prefix, ".list"),
                    &normalized,
                    $policy,
                    true,
                    options,
                )
                .await
            }

            /// Paginate through all rules matching `query` (defaults `position` to `Rulebase::Pre`).
            pub async fn list_all(
                &self,
                query: &crate::scm_config::ListOptions,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<Vec<$resp_ty>> {
                let mut normalized = query.clone();
                if normalized.position.is_none() {
                    normalized.position = Some(crate::scm_config::Rulebase::Pre);
                }
                crate::scm_config::crud_list_all_flexible(
                    &self.client,
                    $endpoint,
                    concat!($op_prefix, ".list"),
                    &normalized,
                    $policy,
                    true,
                    options,
                )
                .await
            }

            /// Fetch a single rule by exact `name`, `container`, and `rulebase`.
            pub async fn fetch(
                &self,
                name: &str,
                container: &crate::scm_config::Container,
                rulebase: crate::scm_config::Rulebase,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<Option<$resp_ty>> {
                crate::scm_config::crud_fetch_by_name_with_position(
                    &self.client,
                    $endpoint,
                    concat!($op_prefix, ".fetch"),
                    name,
                    container,
                    $policy,
                    rulebase,
                    options,
                )
                .await
            }
        }
    };
}
#[allow(unused_imports)]
pub(crate) use strata_rulebase_client;
