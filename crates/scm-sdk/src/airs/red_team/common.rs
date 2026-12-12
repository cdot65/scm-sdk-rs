use super::models::RedTeamPagination;
use crate::{
    Client, Error, ErrorKind, RawRequest, RequestOptions, Result, data::Patch, pagination::Page,
};
use bytes::Bytes;
use serde::{Serialize, de::DeserializeOwned};
use std::sync::Arc;
pub(super) const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;
const WORKSPACE_HEADER: &str = "x-workspace-id";

/// Why the service refused a workspace-scoped request with HTTP 403.
///
/// Upstream returns `{ "code": ..., "message": ... }`. The SDK keeps only the
/// allowlisted code; service message text is never retained.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WorkspaceScopeError {
    /// No workspace was selected and the caller has no usable default workspace.
    MissingScopeHeader,
    /// The caller cannot access the selected workspace.
    MissingScopeAccess,
}
impl WorkspaceScopeError {
    /// The upstream `code` value.
    pub fn code(self) -> &'static str {
        match self {
            Self::MissingScopeHeader => "missing_scope_header",
            Self::MissingScopeAccess => "missing_scope_access",
        }
    }
    /// Classify an error returned by a Red Team request, if it is a scope refusal.
    pub fn from_error(error: &Error) -> Option<Self> {
        if error.status() != Some(403) {
            return None;
        }
        match error.service_code()? {
            "missing_scope_header" => Some(Self::MissingScopeHeader),
            "missing_scope_access" => Some(Self::MissingScopeAccess),
            _ => None,
        }
    }
}

/// One plane client plus the caller's optional workspace selection.
///
/// The pinned specifications declare the optional `x-workspace-id` header on 88
/// of their 94 operations. Sends through this wrapper carry the selected
/// workspace; a method whose operation does not declare the header sends
/// through [`Scoped::plain`] instead. With no selection nothing is added and
/// the service uses the caller's default workspace.
#[derive(Clone)]
pub(super) struct Scoped {
    client: Client,
    workspace: Option<Arc<str>>,
}
impl std::ops::Deref for Scoped {
    type Target = Client;
    fn deref(&self) -> &Client {
        &self.client
    }
}
impl std::fmt::Debug for Scoped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Scoped")
            .field("client", &self.client)
            .field("workspace_selected", &self.workspace.is_some())
            .finish()
    }
}
impl Scoped {
    pub(super) fn new(client: Client) -> Self {
        Self {
            client,
            workspace: None,
        }
    }
    /// The same workspace selection on another plane of the same identity.
    pub(super) fn on(&self, client: Client) -> Self {
        Self {
            client,
            workspace: self.workspace.clone(),
        }
    }
    /// Select a workspace. The identifier is an opaque visible-ASCII token.
    pub(super) fn with_workspace(&self, workspace_id: &str) -> Result<Self> {
        if workspace_id.is_empty()
            || workspace_id.len() > 256
            || !workspace_id.bytes().all(|byte| byte.is_ascii_graphic())
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        Ok(Self {
            client: self.client.clone(),
            workspace: Some(workspace_id.into()),
        })
    }
    pub(super) fn without_workspace(&self) -> Self {
        Self::new(self.client.clone())
    }
    pub(super) fn workspace(&self) -> Option<&str> {
        self.workspace.as_deref()
    }
    /// The client for operations that do not declare a workspace scope.
    pub(super) fn plain(&self) -> &Client {
        &self.client
    }
    fn scope(&self, request: RawRequest) -> Result<RawRequest> {
        match &self.workspace {
            Some(workspace) => request.header(WORKSPACE_HEADER, workspace),
            None => Ok(request),
        }
    }
    pub(super) async fn send_contract<R: DeserializeOwned>(
        &self,
        request: RawRequest,
        schema: &str,
        options: Option<&RequestOptions>,
    ) -> Result<R> {
        self.client
            .send_contract(self.scope(request)?, schema, options)
            .await
    }
    pub(super) async fn send_optional_contract<R: DeserializeOwned>(
        &self,
        request: RawRequest,
        schema: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<R>> {
        self.client
            .send_optional_contract(self.scope(request)?, schema, options)
            .await
    }
    pub(super) async fn send_model<T: Serialize, R: DeserializeOwned>(
        &self,
        request: RawRequest,
        body: &T,
        request_schema: &str,
        response_schema: &str,
        options: Option<&RequestOptions>,
    ) -> Result<R> {
        self.client
            .send_model(
                self.scope(request)?,
                body,
                request_schema,
                response_schema,
                options,
            )
            .await
    }
    pub(super) async fn send_model_optional<T: Serialize, R: DeserializeOwned>(
        &self,
        request: RawRequest,
        body: &T,
        request_schema: &str,
        response_schema: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Option<R>> {
        self.client
            .send_model_optional(
                self.scope(request)?,
                body,
                request_schema,
                response_schema,
                options,
            )
            .await
    }
    pub(super) async fn send_json<R: DeserializeOwned>(
        &self,
        request: RawRequest,
        options: Option<&RequestOptions>,
    ) -> Result<R> {
        self.client.send_json(self.scope(request)?, options).await
    }
    pub(super) async fn send_bytes(
        &self,
        request: RawRequest,
        options: Option<&RequestOptions>,
    ) -> Result<Bytes> {
        self.client.send_bytes(self.scope(request)?, options).await
    }
    pub(super) async fn send_text(
        &self,
        request: RawRequest,
        options: Option<&RequestOptions>,
    ) -> Result<String> {
        self.client.send_text(self.scope(request)?, options).await
    }
    pub(super) async fn send_empty(
        &self,
        request: RawRequest,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        self.client.send_empty(self.scope(request)?, options).await
    }
}

/// Validate declared query values and reject unsupported filters before auth.
pub(super) fn current_query(
    operation: &str,
    query: Vec<(String, String)>,
) -> Result<Vec<(String, String)>> {
    use serde::Deserialize;
    use serde_json::{Map, Value};
    use std::{collections::BTreeMap, sync::OnceLock};
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Contract {
        query_kinds: BTreeMap<String, String>,
        query_schema: String,
    }
    static CONTRACTS: OnceLock<std::result::Result<BTreeMap<String, Contract>, ()>> =
        OnceLock::new();
    let contracts = CONTRACTS
        .get_or_init(|| serde_json::from_str(include_str!("contract.json")).map_err(|_| ()))
        .as_ref()
        .map_err(|_| Error::new(ErrorKind::Configuration))?;
    let contract = contracts
        .get(operation)
        .ok_or_else(|| Error::new(ErrorKind::Configuration))?;
    let mut values = Map::new();
    for (key, value) in &query {
        let value = match contract.query_kinds.get(key).map(String::as_str) {
            Some("integer") => Value::from(
                value
                    .parse::<u64>()
                    .map_err(|_| Error::new(ErrorKind::Validation))?,
            ),
            Some("boolean") => match value.as_str() {
                "true" => Value::Bool(true),
                "false" => Value::Bool(false),
                _ => return Err(Error::new(ErrorKind::Validation)),
            },
            _ => Value::String(value.clone()),
        };
        if values.insert(key.clone(), value).is_some() {
            return Err(Error::new(ErrorKind::Validation));
        }
    }
    crate::validation::parse(
        &contract.query_schema,
        Value::Object(values),
        crate::validation::Mode::Request,
    )?;
    Ok(query)
}

/// Skip/limit/search values are omitted on direct reads unless explicitly supplied.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct RedTeamListOptions {
    pub skip: Option<u64>,
    pub limit: Option<u32>,
    pub search: Option<String>,
}

impl RedTeamListOptions {
    pub(super) fn query(&self) -> Result<Vec<(String, String)>> {
        listing(self.skip, self.limit, self.search.as_deref())
    }
}
pub(super) fn listing(
    skip: Option<u64>,
    limit: Option<u32>,
    search: Option<&str>,
) -> Result<Vec<(String, String)>> {
    if skip.is_some_and(|value| value > MAX_SAFE_INTEGER) || limit == Some(0) {
        return Err(Error::new(ErrorKind::Validation));
    }
    let mut values = Vec::new();
    if let Some(value) = skip {
        values.push(("skip".into(), value.to_string()));
    }
    if let Some(value) = limit {
        values.push(("limit".into(), value.to_string()));
    }
    push_filter(&mut values, "search", search)?;
    Ok(values)
}
pub(super) fn filter(value: &str) -> Result<()> {
    if value.len() > 4096 || value.chars().any(char::is_control) {
        Err(Error::new(ErrorKind::Validation))
    } else {
        Ok(())
    }
}
pub(super) fn push_filter(
    values: &mut Vec<(String, String)>,
    key: &str,
    value: Option<&str>,
) -> Result<()> {
    if let Some(value) = value {
        filter(value)?;
        values.push((key.into(), value.into()));
    }
    Ok(())
}
pub(super) fn uuid(value: &str) -> Result<()> {
    if crate::data::is_uuid(value) {
        Ok(())
    } else {
        Err(Error::new(ErrorKind::Validation))
    }
}
/// Match collectSkipPages: an empty page ends the walk even if totals are stale.
pub(super) fn skip_page<T>(
    items: Vec<T>,
    pagination: RedTeamPagination,
    skip: u64,
    limit: u32,
) -> Result<Page<T, u64>> {
    if items.is_empty() {
        return Ok(Page { items, next: None });
    }
    let next = skip
        .checked_add(u64::try_from(items.len()).map_err(|_| Error::new(ErrorKind::Pagination))?)
        .filter(|value| *value <= MAX_SAFE_INTEGER)
        .ok_or_else(|| Error::new(ErrorKind::Pagination))?;
    let more = match pagination.total_items {
        Patch::Unset | Patch::Null => items.len() == limit as usize,
        Patch::Value(total) => {
            let total = total
                .as_f64()
                .ok_or_else(|| Error::new(ErrorKind::Pagination))?;
            if total < 0.0 || total.fract() != 0.0 || total > MAX_SAFE_INTEGER as f64 {
                return Err(Error::new(ErrorKind::Pagination));
            }
            (next as f64) < total
        }
    };
    Ok(Page {
        items,
        next: more.then_some(next),
    })
}

crate::redaction::redacted_debug!(RedTeamListOptions);
