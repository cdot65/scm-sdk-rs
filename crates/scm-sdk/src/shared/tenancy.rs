//! Canonical SCM Tenancy service (`/tenancy/v1/tenant_service_groups`).
//!
//! Backed by pinned `PaloAltoNetworks/pan.dev` (`fdd6556`) `TenantServiceGroup.yaml`
//! and reconciled with live SCM responses.

use crate::data::{Extensions, JsonValue, Optional, Patch};
#[cfg(feature = "tenancy")]
use crate::{Client, Error, ErrorKind, RawRequest, RequestOptions, Result};
#[cfg(feature = "tenancy")]
use http::Method;
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{DeserializeOwned, Error as _},
    ser::{Error as _, SerializeMap},
};
use serde_json::{Map, Value};

/// Default Strata Cloud Manager Tenancy endpoint (`https://api.sase.paloaltonetworks.com`).
pub const DEFAULT_TENANCY_ENDPOINT: &str = "https://api.sase.paloaltonetworks.com";

/// Typed contracts for SCM Tenancy. Enabled by `models-tenancy`, `tenancy`, or `models`.
pub mod models {
    pub use super::{
        TenantServiceGroup, TenantServiceGroupCreateRequest, TenantServiceGroupListResponse,
        TenantServiceGroupUpdateRequest, TsgAncestorsOptions, TsgChildrenOptions, TsgSortOrder,
    };
}

fn take_optional<T: DeserializeOwned>(raw: &mut Map<String, Value>, key: &str) -> Optional<T> {
    let Some(value) = raw.remove(key) else {
        return Optional::Unset;
    };
    match crate::json_decode::from_value::<Optional<T>>(value.clone()) {
        Ok(parsed) => parsed,
        Err(_) => {
            raw.insert(key.into(), value);
            Optional::Unset
        }
    }
}

fn take_patch<T: DeserializeOwned>(raw: &mut Map<String, Value>, key: &str) -> Patch<T> {
    let Some(value) = raw.remove(key) else {
        return Patch::Unset;
    };
    match crate::json_decode::from_value::<Patch<T>>(value.clone()) {
        Ok(parsed) => parsed,
        Err(_) => {
            raw.insert(key.into(), value);
            Patch::Unset
        }
    }
}

fn take_patch_i64_or_string(raw: &mut Map<String, Value>, key: &str) -> Patch<i64> {
    let Some(value) = raw.remove(key) else {
        return Patch::Unset;
    };
    match &value {
        Value::Null => Patch::Null,
        Value::Number(num) => {
            if let Some(v) = num.as_i64() {
                Patch::Value(v)
            } else if let Ok(v) = num.to_string().parse::<i64>() {
                Patch::Value(v)
            } else {
                raw.insert(key.into(), value);
                Patch::Unset
            }
        }
        Value::String(s) => match s.trim().parse::<i64>() {
            Ok(v) => Patch::Value(v),
            Err(_) => {
                raw.insert(key.into(), value);
                Patch::Unset
            }
        },
        _ => {
            raw.insert(key.into(), value);
            Patch::Unset
        }
    }
}

fn remaining_extensions(raw: Map<String, Value>) -> Extensions<JsonValue> {
    raw.into_iter()
        .map(|(k, v)| (k, JsonValue::new(v)))
        .collect()
}

fn check_collisions<S: Serializer>(
    present: &[(&str, bool)],
    extensions: &Extensions<JsonValue>,
) -> std::result::Result<(), S::Error> {
    if present
        .iter()
        .any(|(key, is_set)| *is_set && extensions.get(key).is_some())
    {
        return Err(S::Error::custom(
            "extension collides with a known model field",
        ));
    }
    Ok(())
}

#[cfg(feature = "tenancy")]
fn validate_nonblank(value: &str) -> Result<()> {
    if value.is_empty() || value.trim() != value || value.chars().any(char::is_control) {
        return Err(Error::new(ErrorKind::Validation));
    }
    Ok(())
}

#[cfg(feature = "tenancy")]
fn validate_tsg_id(tsg_id: &str) -> Result<()> {
    if tsg_id.is_empty() || tsg_id.len() > 32 || !tsg_id.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(Error::new(ErrorKind::Validation));
    }
    Ok(())
}

/// Sort order for `list_ancestors` (`asc` = root to leaf, `desc` = leaf to root).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TsgSortOrder {
    Asc,
    Desc,
}
crate::redaction::redacted_debug!(TsgSortOrder);

impl TsgSortOrder {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
        }
    }
}

/// Query options for `POST /tenancy/v1/tenant_service_groups/{tsg_id}/operations/list_ancestors`.
#[derive(Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct TsgAncestorsOptions {
    pub sort: Option<TsgSortOrder>,
    pub include_self: Option<bool>,
    pub fields: Option<String>,
}
crate::redaction::redacted_debug!(TsgAncestorsOptions);

impl TsgAncestorsOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_sort(mut self, sort: TsgSortOrder) -> Self {
        self.sort = Some(sort);
        self
    }

    pub fn with_include_self(mut self, include_self: bool) -> Self {
        self.include_self = Some(include_self);
        self
    }

    pub fn with_fields(mut self, fields: impl Into<String>) -> Self {
        self.fields = Some(fields.into());
        self
    }

    #[cfg(feature = "tenancy")]
    fn to_query(&self) -> Result<Vec<(String, String)>> {
        let mut pairs = Vec::new();
        if let Some(sort) = self.sort {
            pairs.push(("sort".into(), sort.as_str().to_owned()));
        }
        if let Some(include_self) = self.include_self {
            pairs.push(("include_self".into(), include_self.to_string()));
        }
        if let Some(fields) = &self.fields {
            validate_nonblank(fields)?;
            pairs.push(("fields".into(), fields.clone()));
        }
        Ok(pairs)
    }
}

/// Query options for `POST /tenancy/v1/tenant_service_groups/{tsg_id}/operations/list_children`.
#[derive(Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct TsgChildrenOptions {
    pub hierarchy: Option<bool>,
    pub include_self: Option<bool>,
}
crate::redaction::redacted_debug!(TsgChildrenOptions);

impl TsgChildrenOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_hierarchy(mut self, hierarchy: bool) -> Self {
        self.hierarchy = Some(hierarchy);
        self
    }

    pub fn with_include_self(mut self, include_self: bool) -> Self {
        self.include_self = Some(include_self);
        self
    }

    #[cfg(feature = "tenancy")]
    fn to_query(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(hierarchy) = self.hierarchy {
            pairs.push(("hierarchy".into(), hierarchy.to_string()));
        }
        if let Some(include_self) = self.include_self {
            pairs.push(("include_self".into(), include_self.to_string()));
        }
        pairs
    }
}

/// Tenant Service Group entity returned by `/tenancy/v1/tenant_service_groups`.
///
/// Preserves recursive `children` trees (`?hierarchy=true`), live-observed
/// authentication/UI metadata fields, and unknown extensions losslessly.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct TenantServiceGroup {
    pub id: Optional<String>,
    pub display_name: Patch<String>,
    pub name: Patch<String>,
    pub parent_id: Patch<String>,
    pub support_contact: Patch<String>,
    pub vertical: Patch<String>,
    pub children: Patch<Vec<TenantServiceGroup>>,
    pub idp_enabled: Patch<String>,
    pub inactivity_timeout: Patch<i64>,
    pub local_enabled: Patch<String>,
    pub role_optimized_nav_experience: Patch<bool>,
    pub scim_enabled: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(TenantServiceGroup);

impl<'de> Deserialize<'de> for TenantServiceGroup {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let id = take_optional(&mut raw, "id");
        let display_name = take_patch(&mut raw, "display_name");
        let name = take_patch(&mut raw, "name");
        let parent_id = take_patch(&mut raw, "parent_id");
        let support_contact = take_patch(&mut raw, "support_contact");
        let vertical = take_patch(&mut raw, "vertical");
        let children = take_patch(&mut raw, "children");
        let idp_enabled = take_patch(&mut raw, "idp_enabled");
        let inactivity_timeout = take_patch_i64_or_string(&mut raw, "inactivity_timeout");
        let local_enabled = take_patch(&mut raw, "local_enabled");
        let role_optimized_nav_experience = take_patch(&mut raw, "role_optimized_nav_experience");
        let scim_enabled = take_patch(&mut raw, "scim_enabled");
        Ok(Self {
            id,
            display_name,
            name,
            parent_id,
            support_contact,
            vertical,
            children,
            idp_enabled,
            inactivity_timeout,
            local_enabled,
            role_optimized_nav_experience,
            scim_enabled,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for TenantServiceGroup {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("id", !self.id.is_unset()),
                ("display_name", !self.display_name.is_unset()),
                ("name", !self.name.is_unset()),
                ("parent_id", !self.parent_id.is_unset()),
                ("support_contact", !self.support_contact.is_unset()),
                ("vertical", !self.vertical.is_unset()),
                ("children", !self.children.is_unset()),
                ("idp_enabled", !self.idp_enabled.is_unset()),
                ("inactivity_timeout", !self.inactivity_timeout.is_unset()),
                ("local_enabled", !self.local_enabled.is_unset()),
                (
                    "role_optimized_nav_experience",
                    !self.role_optimized_nav_experience.is_unset(),
                ),
                ("scim_enabled", !self.scim_enabled.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.display_name.is_unset() {
            map.serialize_entry("display_name", &self.display_name)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.parent_id.is_unset() {
            map.serialize_entry("parent_id", &self.parent_id)?;
        }
        if !self.support_contact.is_unset() {
            map.serialize_entry("support_contact", &self.support_contact)?;
        }
        if !self.vertical.is_unset() {
            map.serialize_entry("vertical", &self.vertical)?;
        }
        if !self.children.is_unset() {
            map.serialize_entry("children", &self.children)?;
        }
        if !self.idp_enabled.is_unset() {
            map.serialize_entry("idp_enabled", &self.idp_enabled)?;
        }
        if !self.inactivity_timeout.is_unset() {
            map.serialize_entry("inactivity_timeout", &self.inactivity_timeout)?;
        }
        if !self.local_enabled.is_unset() {
            map.serialize_entry("local_enabled", &self.local_enabled)?;
        }
        if !self.role_optimized_nav_experience.is_unset() {
            map.serialize_entry(
                "role_optimized_nav_experience",
                &self.role_optimized_nav_experience,
            )?;
        }
        if !self.scim_enabled.is_unset() {
            map.serialize_entry("scim_enabled", &self.scim_enabled)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Collection response returned by `list`, `list_ancestors`, and `list_children`.
///
/// Accepts both live integer `count` and string-encoded `count` from spec examples.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct TenantServiceGroupListResponse {
    pub items: Patch<Vec<TenantServiceGroup>>,
    pub count: Patch<i64>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(TenantServiceGroupListResponse);

impl TenantServiceGroupListResponse {
    pub fn items(&self) -> &[TenantServiceGroup] {
        match &self.items {
            Patch::Value(items) => items.as_slice(),
            Patch::Unset | Patch::Null => &[],
        }
    }
}

impl<'de> Deserialize<'de> for TenantServiceGroupListResponse {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let items = match raw.remove("items") {
            None => Patch::Unset,
            Some(Value::Null) => Patch::Null,
            Some(Value::Array(elements)) => {
                let mut parsed = Vec::with_capacity(elements.len());
                for element in elements {
                    parsed.push(
                        crate::json_decode::from_value::<TenantServiceGroup>(element)
                            .map_err(|_| D::Error::custom("invalid tenant service group item"))?,
                    );
                }
                Patch::Value(parsed)
            }
            Some(_) => return Err(D::Error::custom("expected array or null for items")),
        };
        let count = take_patch_i64_or_string(&mut raw, "count");
        Ok(Self {
            items,
            count,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for TenantServiceGroupListResponse {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("items", !self.items.is_unset()),
                ("count", !self.count.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.items.is_unset() {
            map.serialize_entry("items", &self.items)?;
        }
        if !self.count.is_unset() {
            map.serialize_entry("count", &self.count)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

#[cfg(feature = "tenancy")]
const TSG_CREATE_KNOWN: &[&str] = &["display_name", "parent_id", "support_contact", "vertical"];

/// Request body for `POST /tenancy/v1/tenant_service_groups`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TenantServiceGroupCreateRequest {
    pub display_name: String,
    #[serde(default)]
    pub parent_id: Optional<String>,
    #[serde(default)]
    pub support_contact: Optional<String>,
    #[serde(default)]
    pub vertical: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(TenantServiceGroupCreateRequest);

impl TenantServiceGroupCreateRequest {
    pub fn new(display_name: impl Into<String>) -> Self {
        Self {
            display_name: display_name.into(),
            parent_id: Optional::Unset,
            support_contact: Optional::Unset,
            vertical: Optional::Unset,
            extensions: Extensions::new(),
        }
    }

    pub fn with_parent_id(mut self, parent_id: impl Into<String>) -> Self {
        self.parent_id = Optional::Value(parent_id.into());
        self
    }

    pub fn with_support_contact(mut self, support_contact: impl Into<String>) -> Self {
        self.support_contact = Optional::Value(support_contact.into());
        self
    }

    pub fn with_vertical(mut self, vertical: impl Into<String>) -> Self {
        self.vertical = Optional::Value(vertical.into());
        self
    }

    pub fn with_extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }

    #[cfg(feature = "tenancy")]
    fn validate(&self) -> Result<()> {
        validate_nonblank(&self.display_name)?;
        if let Optional::Value(parent_id) = &self.parent_id {
            validate_tsg_id(parent_id)?;
        }
        if let Optional::Value(contact) = &self.support_contact {
            validate_nonblank(contact)?;
        }
        if self
            .extensions
            .keys()
            .any(|k| TSG_CREATE_KNOWN.contains(&k.as_str()))
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        Ok(())
    }
}

impl Serialize for TenantServiceGroupCreateRequest {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("display_name", true),
                ("parent_id", !self.parent_id.is_unset()),
                ("support_contact", !self.support_contact.is_unset()),
                ("vertical", !self.vertical.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("display_name", &self.display_name)?;
        if !self.parent_id.is_unset() {
            map.serialize_entry("parent_id", &self.parent_id)?;
        }
        if !self.support_contact.is_unset() {
            map.serialize_entry("support_contact", &self.support_contact)?;
        }
        if !self.vertical.is_unset() {
            map.serialize_entry("vertical", &self.vertical)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Request body for `PUT /tenancy/v1/tenant_service_groups/{tsg_id}`.
#[derive(Clone, Default, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TenantServiceGroupUpdateRequest {
    #[serde(default)]
    pub display_name: Patch<String>,
    #[serde(default)]
    pub support_contact: Patch<String>,
    #[serde(default)]
    pub vertical: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(TenantServiceGroupUpdateRequest);

impl TenantServiceGroupUpdateRequest {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_display_name(mut self, display_name: impl Into<String>) -> Self {
        self.display_name = Patch::Value(display_name.into());
        self
    }

    pub fn with_support_contact(mut self, support_contact: impl Into<String>) -> Self {
        self.support_contact = Patch::Value(support_contact.into());
        self
    }

    pub fn with_vertical(mut self, vertical: impl Into<String>) -> Self {
        self.vertical = Patch::Value(vertical.into());
        self
    }

    pub fn with_extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }

    #[cfg(feature = "tenancy")]
    fn validate(&self) -> Result<()> {
        if let Patch::Value(name) = &self.display_name {
            validate_nonblank(name)?;
        }
        if let Patch::Value(contact) = &self.support_contact {
            validate_nonblank(contact)?;
        }
        if (!self.display_name.is_unset() && self.extensions.get("display_name").is_some())
            || (!self.support_contact.is_unset()
                && self.extensions.get("support_contact").is_some())
            || (!self.vertical.is_unset() && self.extensions.get("vertical").is_some())
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        Ok(())
    }
}

impl Serialize for TenantServiceGroupUpdateRequest {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("display_name", !self.display_name.is_unset()),
                ("support_contact", !self.support_contact.is_unset()),
                ("vertical", !self.vertical.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.display_name.is_unset() {
            map.serialize_entry("display_name", &self.display_name)?;
        }
        if !self.support_contact.is_unset() {
            map.serialize_entry("support_contact", &self.support_contact)?;
        }
        if !self.vertical.is_unset() {
            map.serialize_entry("vertical", &self.vertical)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Client for SCM Tenant Service Groups (`/tenancy/v1/tenant_service_groups`).
///
/// Configure the underlying [`Client`] with `https://api.sase.paloaltonetworks.com`
/// (or `https://api.apps.paloaltonetworks.com`) using OAuth2 or caller-managed
/// bearer authentication.
#[cfg(feature = "tenancy")]
#[derive(Clone, Debug)]
pub struct TenantServiceGroupsClient {
    client: Client,
}

#[cfg(feature = "tenancy")]
impl TenantServiceGroupsClient {
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        let client = if client.oauth_context().is_some() {
            client.with_tsg_header(false)?
        } else {
            client
        };
        Ok(Self { client })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// List tenant service groups (`GET /tenancy/v1/tenant_service_groups`).
    pub async fn list(
        &self,
        hierarchy: Option<bool>,
        options: Option<&RequestOptions>,
    ) -> Result<TenantServiceGroupListResponse> {
        let mut request = RawRequest::read("/tenancy/v1/tenant_service_groups")
            .named("shared.tenancy.tenant_service_groups.list");
        if let Some(hierarchy) = hierarchy {
            request = request.query(vec![("hierarchy".into(), hierarchy.to_string())]);
        }
        self.client.send_json(request, options).await
    }

    /// Fetch a tenant service group by numeric TSG ID (`GET /tenancy/v1/tenant_service_groups/{tsg_id}`).
    pub async fn get(
        &self,
        tsg_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<TenantServiceGroup> {
        validate_tsg_id(tsg_id)?;
        let request = RawRequest::read("/tenancy/v1/tenant_service_groups")
            .segment(tsg_id)?
            .named("shared.tenancy.tenant_service_groups.get");
        self.client.send_json(request, options).await
    }

    /// Create a tenant service group (`POST /tenancy/v1/tenant_service_groups`).
    ///
    /// Non-replayable mutation.
    pub async fn create(
        &self,
        body: &TenantServiceGroupCreateRequest,
        options: Option<&RequestOptions>,
    ) -> Result<TenantServiceGroup> {
        body.validate()?;
        let request = RawRequest::new(Method::POST, "/tenancy/v1/tenant_service_groups")
            .named("shared.tenancy.tenant_service_groups.create")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(request, options).await
    }

    /// Update a tenant service group (`PUT /tenancy/v1/tenant_service_groups/{tsg_id}`).
    ///
    /// Non-replayable mutation.
    pub async fn update(
        &self,
        tsg_id: &str,
        body: &TenantServiceGroupUpdateRequest,
        options: Option<&RequestOptions>,
    ) -> Result<TenantServiceGroup> {
        validate_tsg_id(tsg_id)?;
        body.validate()?;
        let request = RawRequest::new(Method::PUT, "/tenancy/v1/tenant_service_groups")
            .segment(tsg_id)?
            .named("shared.tenancy.tenant_service_groups.update")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(request, options).await
    }

    /// Delete a tenant service group (`DELETE /tenancy/v1/tenant_service_groups/{tsg_id}`).
    ///
    /// Non-replayable mutation.
    pub async fn delete(
        &self,
        tsg_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<TenantServiceGroup> {
        validate_tsg_id(tsg_id)?;
        let request = RawRequest::new(Method::DELETE, "/tenancy/v1/tenant_service_groups")
            .segment(tsg_id)?
            .named("shared.tenancy.tenant_service_groups.delete");
        self.client.send_json(request, options).await
    }

    /// List ancestor TSGs (`POST /tenancy/v1/tenant_service_groups/{tsg_id}/operations/list_ancestors`).
    pub async fn list_ancestors(
        &self,
        tsg_id: &str,
        query: &TsgAncestorsOptions,
        options: Option<&RequestOptions>,
    ) -> Result<TenantServiceGroupListResponse> {
        validate_tsg_id(tsg_id)?;
        let params = query.to_query()?;
        let mut request = RawRequest::new(Method::POST, "/tenancy/v1/tenant_service_groups")
            .segment(tsg_id)?
            .segment("operations")?
            .segment("list_ancestors")?
            .named("shared.tenancy.tenant_service_groups.list_ancestors");
        if !params.is_empty() {
            request = request.query(params);
        }
        self.client.send_json(request, options).await
    }

    /// List descendant TSGs (`POST /tenancy/v1/tenant_service_groups/{tsg_id}/operations/list_children`).
    pub async fn list_children(
        &self,
        tsg_id: &str,
        query: &TsgChildrenOptions,
        options: Option<&RequestOptions>,
    ) -> Result<TenantServiceGroupListResponse> {
        validate_tsg_id(tsg_id)?;
        let params = query.to_query();
        let mut request = RawRequest::new(Method::POST, "/tenancy/v1/tenant_service_groups")
            .segment(tsg_id)?
            .segment("operations")?
            .segment("list_children")?
            .named("shared.tenancy.tenant_service_groups.list_children");
        if !params.is_empty() {
            request = request.query(params);
        }
        self.client.send_json(request, options).await
    }
}
