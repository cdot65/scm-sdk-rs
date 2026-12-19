//! Typed SCM IAM access policy contracts with redacted formatting.
#[cfg(feature = "iam")]
use crate::{Error, ErrorKind};
use crate::{
    Result,
    data::{Extensions, FiniteNumber, JsonValue, Optional, Patch},
};
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{DeserializeOwned, Error as _},
    ser::{Error as _, SerializeMap},
};
use serde_json::{Map, Value};

const CREATE_KNOWN: &[&str] = &["principal", "role", "resource"];

/// Request payload for `POST /access_policies` (assign a role to a principal on a resource PRN).
///
/// Ordinary `Debug` formatting is redacted so principals, roles, resource PRNs,
/// and extension values are never printed implicitly.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IamAccessPolicyCreateRequest {
    pub principal: String,
    pub role: String,
    pub resource: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamAccessPolicyCreateRequest);

impl IamAccessPolicyCreateRequest {
    /// Construct a request assigning `role` to `principal` on `resource`
    /// (for example `"prn:<tsg_id>::::<scope_name>"` or `"prn:<tsg_id>::::"`).
    pub fn new(
        principal: impl Into<String>,
        role: impl Into<String>,
        resource: impl Into<String>,
    ) -> Self {
        Self {
            principal: principal.into(),
            role: role.into(),
            resource: resource.into(),
            extensions: Extensions::new(),
        }
    }
    /// Construct a request targeting a named scope (`prn:<tsg_id>::::<scope_name>`).
    pub fn for_scope(
        tsg_id: &str,
        scope_name: &str,
        principal: impl Into<String>,
        role: impl Into<String>,
    ) -> Result<Self> {
        let resource = super::format_scope_resource_prn(tsg_id, scope_name)?;
        Ok(Self::new(principal, role, resource))
    }
    /// Construct a request targeting a tenant root (`prn:<tsg_id>::::`).
    pub fn for_tenant(
        tsg_id: &str,
        principal: impl Into<String>,
        role: impl Into<String>,
    ) -> Result<Self> {
        let resource = super::format_tenant_resource_prn(tsg_id)?;
        Ok(Self::new(principal, role, resource))
    }
    /// Attach an additional forward-compatible wire field that does not collide with known keys.
    pub fn with_extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    #[cfg(feature = "iam")]
    pub(crate) fn validate(&self) -> Result<()> {
        validate_nonblank_field(&self.principal)?;
        validate_nonblank_field(&self.role)?;
        validate_nonblank_field(&self.resource)?;
        if self
            .extensions
            .keys()
            .any(|key| CREATE_KNOWN.contains(&key.as_str()))
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        Ok(())
    }
}

impl Serialize for IamAccessPolicyCreateRequest {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        if self
            .extensions
            .keys()
            .any(|key| CREATE_KNOWN.contains(&key.as_str()))
        {
            return Err(S::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("principal", &self.principal)?;
        map.serialize_entry("role", &self.role)?;
        map.serialize_entry("resource", &self.resource)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Optional query filters for `GET /access_policies`.
///
/// Ordinary `Debug` formatting is redacted so principal identities and role
/// filters are never printed implicitly.
#[derive(Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct IamAccessPolicyListOptions {
    pub role: Option<String>,
    pub principal: Option<String>,
}
crate::redaction::redacted_debug!(IamAccessPolicyListOptions);

impl IamAccessPolicyListOptions {
    /// Construct an unfiltered list query.
    pub fn new() -> Self {
        Self::default()
    }
    /// Filter listed access policies by role slug or custom role identifier.
    pub fn with_role(mut self, role: impl Into<String>) -> Self {
        self.role = Some(role.into());
        self
    }
    /// Filter listed access policies by user email or service account principal.
    pub fn with_principal(mut self, principal: impl Into<String>) -> Self {
        self.principal = Some(principal.into());
        self
    }
    #[cfg(feature = "iam")]
    pub(super) fn to_query(&self) -> Result<Vec<(String, String)>> {
        let mut pairs = Vec::new();
        if let Some(role) = &self.role {
            validate_nonblank_field(role)?;
            pairs.push(("role".into(), role.clone()));
        }
        if let Some(principal) = &self.principal {
            validate_nonblank_field(principal)?;
            pairs.push(("principal".into(), principal.clone()));
        }
        Ok(pairs)
    }
}

/// IAM access policy returned by `/access_policies`.
///
/// Preserves omission, explicit `null`, unknown fields, and unfamiliar future
/// field shapes losslessly across round-trips. Ordinary `Debug` formatting is
/// redacted.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct IamAccessPolicy {
    pub id: Optional<String>,
    pub role: Optional<String>,
    pub principal: Optional<String>,
    pub resource: Optional<String>,
    pub principal_type: Patch<String>,
    pub principal_display_name: Patch<String>,
    pub inherited_from: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamAccessPolicy);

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

impl<'de> Deserialize<'de> for IamAccessPolicy {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let id = take_optional(&mut raw, "id");
        let role = take_optional(&mut raw, "role");
        let principal = take_optional(&mut raw, "principal");
        let resource = take_optional(&mut raw, "resource");
        let principal_type = take_patch(&mut raw, "principal_type");
        let principal_display_name = take_patch(&mut raw, "principal_display_name");
        let inherited_from = take_patch(&mut raw, "inherited_from");
        let extensions = raw
            .into_iter()
            .map(|(key, value)| (key, JsonValue::new(value)))
            .collect();
        Ok(Self {
            id,
            role,
            principal,
            resource,
            principal_type,
            principal_display_name,
            inherited_from,
            extensions,
        })
    }
}

impl Serialize for IamAccessPolicy {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        let present = [
            ("id", !self.id.is_unset()),
            ("role", !self.role.is_unset()),
            ("principal", !self.principal.is_unset()),
            ("resource", !self.resource.is_unset()),
            ("principal_type", !self.principal_type.is_unset()),
            (
                "principal_display_name",
                !self.principal_display_name.is_unset(),
            ),
            ("inherited_from", !self.inherited_from.is_unset()),
        ];
        if present
            .iter()
            .any(|(key, is_set)| *is_set && self.extensions.get(key).is_some())
        {
            return Err(S::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.role.is_unset() {
            map.serialize_entry("role", &self.role)?;
        }
        if !self.principal.is_unset() {
            map.serialize_entry("principal", &self.principal)?;
        }
        if !self.resource.is_unset() {
            map.serialize_entry("resource", &self.resource)?;
        }
        if !self.principal_type.is_unset() {
            map.serialize_entry("principal_type", &self.principal_type)?;
        }
        if !self.principal_display_name.is_unset() {
            map.serialize_entry("principal_display_name", &self.principal_display_name)?;
        }
        if !self.inherited_from.is_unset() {
            map.serialize_entry("inherited_from", &self.inherited_from)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Collection response returned by `GET /access_policies`.
///
/// Preserves omission, explicit `null`, `count`, and additional server fields
/// losslessly across round-trips. Ordinary `Debug` formatting is redacted.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct IamAccessPolicyListResponse {
    pub items: Patch<Vec<IamAccessPolicy>>,
    pub count: Patch<FiniteNumber>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamAccessPolicyListResponse);

impl IamAccessPolicyListResponse {
    /// Borrow the returned access policies, or an empty slice when `items` is omitted or `null`.
    pub fn items(&self) -> &[IamAccessPolicy] {
        match &self.items {
            Patch::Value(items) => items.as_slice(),
            Patch::Unset | Patch::Null => &[],
        }
    }
}

impl<'de> Deserialize<'de> for IamAccessPolicyListResponse {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let items = match raw.remove("items") {
            None => Patch::Unset,
            Some(Value::Null) => Patch::Null,
            Some(Value::Array(elements)) => {
                let mut parsed = Vec::with_capacity(elements.len());
                for element in elements {
                    parsed.push(
                        crate::json_decode::from_value::<IamAccessPolicy>(element)
                            .map_err(|_| D::Error::custom("invalid access policy item"))?,
                    );
                }
                Patch::Value(parsed)
            }
            Some(_) => return Err(D::Error::custom("expected array or null for items")),
        };
        let count = take_patch(&mut raw, "count");
        let extensions = raw
            .into_iter()
            .map(|(key, value)| (key, JsonValue::new(value)))
            .collect();
        Ok(Self {
            items,
            count,
            extensions,
        })
    }
}

impl Serialize for IamAccessPolicyListResponse {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        let present = [
            ("items", !self.items.is_unset()),
            ("count", !self.count.is_unset()),
        ];
        if present
            .iter()
            .any(|(key, is_set)| *is_set && self.extensions.get(key).is_some())
        {
            return Err(S::Error::custom(
                "extension collides with a known model field",
            ));
        }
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

#[cfg(feature = "iam")]
fn validate_nonblank_field(value: &str) -> Result<()> {
    if value.is_empty() || value.trim() != value || value.chars().any(char::is_control) {
        return Err(Error::new(ErrorKind::Validation));
    }
    Ok(())
}
