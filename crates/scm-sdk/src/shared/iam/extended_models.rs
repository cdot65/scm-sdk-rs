//! Typed lossless redacted models for extended SCM IAM and OAuth UserInfo APIs.
//!
//! Backed by pinned `PaloAltoNetworks/pan.dev` (`fdd6556`) OpenAPI specs:
//! `ServiceAccounts.yaml`, `UserAccounts.yaml`, `Roles.yaml`, `CustomRoles.yaml`,
//! `Permissions.yaml`, `PermissionSets.yaml`, and `AuthService.yaml`, reconciled
//! against live SCM wire observations.

#[cfg(feature = "iam")]
use crate::{Error, ErrorKind, Result};
use crate::{
    Secret,
    data::{Extensions, FiniteNumber, JsonValue, Optional, Patch},
};
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{DeserializeOwned, Error as _},
    ser::{Error as _, SerializeMap},
};
use serde_json::{Map, Value};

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

fn remaining_extensions(raw: Map<String, Value>) -> Extensions<JsonValue> {
    raw.into_iter()
        .map(|(key, value)| (key, JsonValue::new(value)))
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

#[cfg(feature = "iam")]
pub(super) fn validate_nonblank(value: &str) -> Result<()> {
    if value.is_empty() || value.trim() != value || value.chars().any(char::is_control) {
        return Err(Error::new(ErrorKind::Validation));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Service Accounts (/iam/v1/service_accounts)
// ---------------------------------------------------------------------------

/// IAM service account returned by `/iam/v1/service_accounts`.
///
/// On `create` and `reset`, `client_secret` contains the one-time generated
/// secret wrapped in [`Secret`] (zeroized on drop, never printed in `Debug`).
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct IamServiceAccount {
    pub id: Optional<String>,
    pub name: Optional<String>,
    pub client_id: Optional<String>,
    pub client_secret: Optional<Secret>,
    pub tsg_id: Optional<String>,
    pub contact_email: Patch<String>,
    pub description: Patch<String>,
    pub account_type: Patch<String>,
    pub inherited_from: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamServiceAccount);

impl IamServiceAccount {
    /// Borrow the one-time generated client secret returned by `create` or `reset`, if present.
    pub fn client_secret(&self) -> Option<&Secret> {
        match &self.client_secret {
            Optional::Value(secret) => Some(secret),
            Optional::Unset => None,
        }
    }
}

impl PartialEq for IamServiceAccount {
    fn eq(&self, other: &Self) -> bool {
        let secret_eq = match (&self.client_secret, &other.client_secret) {
            (Optional::Unset, Optional::Unset) => true,
            (Optional::Value(a), Optional::Value(b)) => a.expose() == b.expose(),
            _ => false,
        };
        secret_eq
            && self.id == other.id
            && self.name == other.name
            && self.client_id == other.client_id
            && self.tsg_id == other.tsg_id
            && self.contact_email == other.contact_email
            && self.description == other.description
            && self.account_type == other.account_type
            && self.inherited_from == other.inherited_from
            && self.extensions == other.extensions
    }
}

impl<'de> Deserialize<'de> for IamServiceAccount {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let id = take_optional(&mut raw, "id");
        let name = take_optional(&mut raw, "name");
        let client_id = take_optional(&mut raw, "client_id");
        let client_secret = match raw.remove("client_secret") {
            None => Optional::Unset,
            Some(Value::String(s)) if !s.is_empty() => match Secret::new(s.clone()) {
                Ok(secret) => Optional::Value(secret),
                Err(_) => {
                    raw.insert("client_secret".into(), Value::String(s));
                    Optional::Unset
                }
            },
            Some(other) => {
                raw.insert("client_secret".into(), other);
                Optional::Unset
            }
        };
        let tsg_id = take_optional(&mut raw, "tsg_id");
        let contact_email = take_patch(&mut raw, "contact_email");
        let description = take_patch(&mut raw, "description");
        let account_type = take_patch(&mut raw, "type");
        let inherited_from = take_patch(&mut raw, "inherited_from");
        Ok(Self {
            id,
            name,
            client_id,
            client_secret,
            tsg_id,
            contact_email,
            description,
            account_type,
            inherited_from,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for IamServiceAccount {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("id", !self.id.is_unset()),
                ("name", !self.name.is_unset()),
                ("client_id", !self.client_id.is_unset()),
                ("client_secret", !self.client_secret.is_unset()),
                ("tsg_id", !self.tsg_id.is_unset()),
                ("contact_email", !self.contact_email.is_unset()),
                ("description", !self.description.is_unset()),
                ("type", !self.account_type.is_unset()),
                ("inherited_from", !self.inherited_from.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.client_id.is_unset() {
            map.serialize_entry("client_id", &self.client_id)?;
        }
        if let Optional::Value(secret) = &self.client_secret {
            map.serialize_entry("client_secret", secret.expose())?;
        }
        if !self.tsg_id.is_unset() {
            map.serialize_entry("tsg_id", &self.tsg_id)?;
        }
        if !self.contact_email.is_unset() {
            map.serialize_entry("contact_email", &self.contact_email)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.account_type.is_unset() {
            map.serialize_entry("type", &self.account_type)?;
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

/// Collection response returned by `GET /iam/v1/service_accounts`.
///
/// Accepts both the live SCM envelope (`{"count": N, "items": [...]}`) and the
/// raw JSON array shape documented in `ServiceAccounts.yaml`.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct IamServiceAccountListResponse {
    pub items: Patch<Vec<IamServiceAccount>>,
    pub count: Patch<FiniteNumber>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamServiceAccountListResponse);

impl IamServiceAccountListResponse {
    pub fn items(&self) -> &[IamServiceAccount] {
        match &self.items {
            Patch::Value(items) => items.as_slice(),
            Patch::Unset | Patch::Null => &[],
        }
    }
}

impl<'de> Deserialize<'de> for IamServiceAccountListResponse {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        match value {
            Value::Array(elements) => {
                let mut parsed = Vec::with_capacity(elements.len());
                for element in elements {
                    parsed.push(
                        crate::json_decode::from_value::<IamServiceAccount>(element)
                            .map_err(|_| D::Error::custom("invalid service account item"))?,
                    );
                }
                Ok(Self {
                    items: Patch::Value(parsed),
                    count: Patch::Unset,
                    extensions: Extensions::new(),
                })
            }
            Value::Object(mut raw) => {
                let items = match raw.remove("items") {
                    None => Patch::Unset,
                    Some(Value::Null) => Patch::Null,
                    Some(Value::Array(elements)) => {
                        let mut parsed = Vec::with_capacity(elements.len());
                        for element in elements {
                            parsed.push(
                                crate::json_decode::from_value::<IamServiceAccount>(element)
                                    .map_err(|_| {
                                        D::Error::custom("invalid service account item")
                                    })?,
                            );
                        }
                        Patch::Value(parsed)
                    }
                    Some(_) => return Err(D::Error::custom("expected array or null for items")),
                };
                let count = take_patch(&mut raw, "count");
                Ok(Self {
                    items,
                    count,
                    extensions: remaining_extensions(raw),
                })
            }
            _ => Err(D::Error::custom(
                "expected object or array for service account list",
            )),
        }
    }
}

impl Serialize for IamServiceAccountListResponse {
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

#[cfg(feature = "iam")]
const SA_CREATE_KNOWN: &[&str] = &["name", "contact_email", "description"];

/// Request body for `POST /iam/v1/service_accounts`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IamServiceAccountCreateRequest {
    pub name: String,
    #[serde(default)]
    pub contact_email: Optional<String>,
    #[serde(default)]
    pub description: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamServiceAccountCreateRequest);

impl IamServiceAccountCreateRequest {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            contact_email: Optional::Unset,
            description: Optional::Unset,
            extensions: Extensions::new(),
        }
    }

    pub fn with_contact_email(mut self, contact_email: impl Into<String>) -> Self {
        self.contact_email = Optional::Value(contact_email.into());
        self
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Optional::Value(description.into());
        self
    }

    pub fn with_extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }

    #[cfg(feature = "iam")]
    pub(super) fn validate(&self) -> Result<()> {
        validate_nonblank(&self.name)?;
        if let Optional::Value(email) = &self.contact_email {
            validate_nonblank(email)?;
        }
        if self
            .extensions
            .keys()
            .any(|k| SA_CREATE_KNOWN.contains(&k.as_str()))
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        Ok(())
    }
}

impl Serialize for IamServiceAccountCreateRequest {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("name", true),
                ("contact_email", !self.contact_email.is_unset()),
                ("description", !self.description.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("name", &self.name)?;
        if !self.contact_email.is_unset() {
            map.serialize_entry("contact_email", &self.contact_email)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Request body for `PUT /iam/v1/service_accounts/{id}`.
#[derive(Clone, Default, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IamServiceAccountUpdateRequest {
    #[serde(default)]
    pub contact_email: Patch<String>,
    #[serde(default)]
    pub description: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamServiceAccountUpdateRequest);

impl IamServiceAccountUpdateRequest {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_contact_email(mut self, contact_email: impl Into<String>) -> Self {
        self.contact_email = Patch::Value(contact_email.into());
        self
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Patch::Value(description.into());
        self
    }

    pub fn with_extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }

    #[cfg(feature = "iam")]
    pub(super) fn validate(&self) -> Result<()> {
        if let Patch::Value(email) = &self.contact_email {
            validate_nonblank(email)?;
        }
        if (!self.contact_email.is_unset() && self.extensions.get("contact_email").is_some())
            || (!self.description.is_unset() && self.extensions.get("description").is_some())
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        Ok(())
    }
}

impl Serialize for IamServiceAccountUpdateRequest {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("contact_email", !self.contact_email.is_unset()),
                ("description", !self.description.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.contact_email.is_unset() {
            map.serialize_entry("contact_email", &self.contact_email)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

// ---------------------------------------------------------------------------
// SSO Users (/iam/v1/sso_users)
// ---------------------------------------------------------------------------

/// Response from `GET /iam/v1/sso_users?email=...`.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct IamSsoUserStatus {
    pub profile_exists: Optional<bool>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamSsoUserStatus);

impl IamSsoUserStatus {
    pub fn profile_exists(&self) -> bool {
        matches!(self.profile_exists, Optional::Value(true))
    }
}

impl<'de> Deserialize<'de> for IamSsoUserStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let profile_exists = take_optional(&mut raw, "profile_exists");
        Ok(Self {
            profile_exists,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for IamSsoUserStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[("profile_exists", !self.profile_exists.is_unset())],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.profile_exists.is_unset() {
            map.serialize_entry("profile_exists", &self.profile_exists)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

#[cfg(feature = "iam")]
const SSO_USER_KNOWN: &[&str] = &["email", "firstname", "lastname"];

/// Request body for `POST /iam/v1/sso_users`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IamSsoUserCreateRequest {
    pub email: String,
    pub firstname: String,
    pub lastname: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamSsoUserCreateRequest);

impl IamSsoUserCreateRequest {
    pub fn new(
        email: impl Into<String>,
        firstname: impl Into<String>,
        lastname: impl Into<String>,
    ) -> Self {
        Self {
            email: email.into(),
            firstname: firstname.into(),
            lastname: lastname.into(),
            extensions: Extensions::new(),
        }
    }

    pub fn with_extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }

    #[cfg(feature = "iam")]
    pub(super) fn validate(&self) -> Result<()> {
        validate_nonblank(&self.email)?;
        validate_nonblank(&self.firstname)?;
        validate_nonblank(&self.lastname)?;
        if self
            .extensions
            .keys()
            .any(|k| SSO_USER_KNOWN.contains(&k.as_str()))
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        Ok(())
    }
}

impl Serialize for IamSsoUserCreateRequest {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[("email", true), ("firstname", true), ("lastname", true)],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("email", &self.email)?;
        map.serialize_entry("firstname", &self.firstname)?;
        map.serialize_entry("lastname", &self.lastname)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Response from `POST /iam/v1/sso_users`.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct IamSsoUser {
    pub email: Optional<String>,
    pub firstname: Patch<String>,
    pub lastname: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamSsoUser);

impl<'de> Deserialize<'de> for IamSsoUser {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let email = take_optional(&mut raw, "email");
        let firstname = take_patch(&mut raw, "firstname");
        let lastname = take_patch(&mut raw, "lastname");
        Ok(Self {
            email,
            firstname,
            lastname,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for IamSsoUser {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("email", !self.email.is_unset()),
                ("firstname", !self.firstname.is_unset()),
                ("lastname", !self.lastname.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.email.is_unset() {
            map.serialize_entry("email", &self.email)?;
        }
        if !self.firstname.is_unset() {
            map.serialize_entry("firstname", &self.firstname)?;
        }
        if !self.lastname.is_unset() {
            map.serialize_entry("lastname", &self.lastname)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

// ---------------------------------------------------------------------------
// Roles & Custom Roles (/iam/v1/roles, /iam/v1/custom_roles)
// ---------------------------------------------------------------------------

/// Permission set grant entry used by built-in and custom IAM roles.
///
/// Accepts both the live plural array `"access_types": ["read"]` and the
/// singular `"access_type": "read"` shape present in `Roles.yaml` examples.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct IamPermissionSetAccess {
    pub id: Optional<String>,
    pub access_types: Patch<Vec<String>>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamPermissionSetAccess);

impl IamPermissionSetAccess {
    pub fn new(id: impl Into<String>, access_types: Vec<String>) -> Self {
        Self {
            id: Optional::Value(id.into()),
            access_types: Patch::Value(access_types),
            extensions: Extensions::new(),
        }
    }
}

impl<'de> Deserialize<'de> for IamPermissionSetAccess {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let id = take_optional(&mut raw, "id");
        let mut access_types = take_patch::<Vec<String>>(&mut raw, "access_types");
        if access_types.is_unset()
            && let Some(Value::String(single)) = raw.remove("access_type")
        {
            access_types = Patch::Value(vec![single]);
        }
        Ok(Self {
            id,
            access_types,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for IamPermissionSetAccess {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("id", !self.id.is_unset()),
                ("access_types", !self.access_types.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.access_types.is_unset() {
            map.serialize_entry("access_types", &self.access_types)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Built-in IAM role returned by `/iam/v1/roles`.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct IamRole {
    pub name: Optional<String>,
    pub label: Optional<String>,
    pub description: Patch<String>,
    pub app_id: Patch<String>,
    pub schema_id: Patch<String>,
    pub permissions: Patch<Vec<String>>,
    pub aggregated_permissions: Patch<Vec<String>>,
    pub permission_sets: Patch<Vec<IamPermissionSetAccess>>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamRole);

impl<'de> Deserialize<'de> for IamRole {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let name = take_optional(&mut raw, "name");
        let label = take_optional(&mut raw, "label");
        let description = take_patch(&mut raw, "description");
        let app_id = take_patch(&mut raw, "app_id");
        let schema_id = take_patch(&mut raw, "schema_id");
        let permissions = take_patch(&mut raw, "permissions");
        let aggregated_permissions = take_patch(&mut raw, "aggregated_permissions");
        let permission_sets = take_patch(&mut raw, "permission_sets");
        Ok(Self {
            name,
            label,
            description,
            app_id,
            schema_id,
            permissions,
            aggregated_permissions,
            permission_sets,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for IamRole {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("name", !self.name.is_unset()),
                ("label", !self.label.is_unset()),
                ("description", !self.description.is_unset()),
                ("app_id", !self.app_id.is_unset()),
                ("schema_id", !self.schema_id.is_unset()),
                ("permissions", !self.permissions.is_unset()),
                (
                    "aggregated_permissions",
                    !self.aggregated_permissions.is_unset(),
                ),
                ("permission_sets", !self.permission_sets.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.label.is_unset() {
            map.serialize_entry("label", &self.label)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.app_id.is_unset() {
            map.serialize_entry("app_id", &self.app_id)?;
        }
        if !self.schema_id.is_unset() {
            map.serialize_entry("schema_id", &self.schema_id)?;
        }
        if !self.permissions.is_unset() {
            map.serialize_entry("permissions", &self.permissions)?;
        }
        if !self.aggregated_permissions.is_unset() {
            map.serialize_entry("aggregated_permissions", &self.aggregated_permissions)?;
        }
        if !self.permission_sets.is_unset() {
            map.serialize_entry("permission_sets", &self.permission_sets)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

macro_rules! iam_list_envelope {
    ($name:ident, $item:ty, $doc:literal, $err_msg:literal) => {
        #[doc = $doc]
        #[derive(Clone, Default, PartialEq)]
        #[non_exhaustive]
        pub struct $name {
            pub items: Patch<Vec<$item>>,
            pub count: Patch<FiniteNumber>,
            pub extensions: Extensions<JsonValue>,
        }
        crate::redaction::redacted_debug!($name);

        impl $name {
            pub fn items(&self) -> &[$item] {
                match &self.items {
                    Patch::Value(items) => items.as_slice(),
                    Patch::Unset | Patch::Null => &[],
                }
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(
                deserializer: D,
            ) -> std::result::Result<Self, D::Error> {
                let mut raw = Map::<String, Value>::deserialize(deserializer)?;
                let items = match raw.remove("items") {
                    None => Patch::Unset,
                    Some(Value::Null) => Patch::Null,
                    Some(Value::Array(elements)) => {
                        let mut parsed = Vec::with_capacity(elements.len());
                        for element in elements {
                            parsed.push(
                                crate::json_decode::from_value::<$item>(element)
                                    .map_err(|_| D::Error::custom($err_msg))?,
                            );
                        }
                        Patch::Value(parsed)
                    }
                    Some(_) => return Err(D::Error::custom("expected array or null for items")),
                };
                let count = take_patch(&mut raw, "count");
                Ok(Self {
                    items,
                    count,
                    extensions: remaining_extensions(raw),
                })
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(
                &self,
                serializer: S,
            ) -> std::result::Result<S::Ok, S::Error> {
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
    };
}

iam_list_envelope!(
    IamRoleListResponse,
    IamRole,
    "Collection response returned by `GET /iam/v1/roles`.",
    "invalid role item"
);

/// Custom IAM role returned by `/iam/v1/custom_roles`.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct IamCustomRole {
    pub id: Optional<String>,
    pub name: Optional<String>,
    pub label: Patch<String>,
    pub description: Patch<String>,
    pub tsg_id: Patch<String>,
    pub permissions: Patch<Vec<String>>,
    pub aggregated_permissions: Patch<Vec<String>>,
    pub permission_sets: Patch<Vec<IamPermissionSetAccess>>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamCustomRole);

impl<'de> Deserialize<'de> for IamCustomRole {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let id = take_optional(&mut raw, "id");
        let name = take_optional(&mut raw, "name");
        let label = take_patch(&mut raw, "label");
        let description = take_patch(&mut raw, "description");
        let tsg_id = take_patch(&mut raw, "tsg_id");
        let permissions = take_patch(&mut raw, "permissions");
        let aggregated_permissions = take_patch(&mut raw, "aggregated_permissions");
        let permission_sets = take_patch(&mut raw, "permission_sets");
        Ok(Self {
            id,
            name,
            label,
            description,
            tsg_id,
            permissions,
            aggregated_permissions,
            permission_sets,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for IamCustomRole {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("id", !self.id.is_unset()),
                ("name", !self.name.is_unset()),
                ("label", !self.label.is_unset()),
                ("description", !self.description.is_unset()),
                ("tsg_id", !self.tsg_id.is_unset()),
                ("permissions", !self.permissions.is_unset()),
                (
                    "aggregated_permissions",
                    !self.aggregated_permissions.is_unset(),
                ),
                ("permission_sets", !self.permission_sets.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.label.is_unset() {
            map.serialize_entry("label", &self.label)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.tsg_id.is_unset() {
            map.serialize_entry("tsg_id", &self.tsg_id)?;
        }
        if !self.permissions.is_unset() {
            map.serialize_entry("permissions", &self.permissions)?;
        }
        if !self.aggregated_permissions.is_unset() {
            map.serialize_entry("aggregated_permissions", &self.aggregated_permissions)?;
        }
        if !self.permission_sets.is_unset() {
            map.serialize_entry("permission_sets", &self.permission_sets)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

iam_list_envelope!(
    IamCustomRoleListResponse,
    IamCustomRole,
    "Collection response returned by `GET /iam/v1/custom_roles`.",
    "invalid custom role item"
);

#[cfg(feature = "iam")]
const CUSTOM_ROLE_CREATE_KNOWN: &[&str] = &[
    "name",
    "description",
    "label",
    "permissions",
    "permission_sets",
];

/// Request body for `POST /iam/v1/custom_roles`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IamCustomRoleCreateRequest {
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub label: Optional<String>,
    #[serde(default)]
    pub permissions: Optional<Vec<String>>,
    #[serde(default)]
    pub permission_sets: Optional<Vec<IamPermissionSetAccess>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamCustomRoleCreateRequest);

impl IamCustomRoleCreateRequest {
    pub fn new(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            label: Optional::Unset,
            permissions: Optional::Unset,
            permission_sets: Optional::Unset,
            extensions: Extensions::new(),
        }
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Optional::Value(label.into());
        self
    }

    pub fn with_permissions(mut self, permissions: Vec<String>) -> Self {
        self.permissions = Optional::Value(permissions);
        self
    }

    pub fn with_permission_sets(mut self, permission_sets: Vec<IamPermissionSetAccess>) -> Self {
        self.permission_sets = Optional::Value(permission_sets);
        self
    }

    pub fn with_extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }

    #[cfg(feature = "iam")]
    pub(super) fn validate(&self) -> Result<()> {
        super::check_scope_name(&self.name)?;
        if self
            .extensions
            .keys()
            .any(|k| CUSTOM_ROLE_CREATE_KNOWN.contains(&k.as_str()))
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        Ok(())
    }
}

impl Serialize for IamCustomRoleCreateRequest {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("name", true),
                ("description", true),
                ("label", !self.label.is_unset()),
                ("permissions", !self.permissions.is_unset()),
                ("permission_sets", !self.permission_sets.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("description", &self.description)?;
        if !self.label.is_unset() {
            map.serialize_entry("label", &self.label)?;
        }
        if !self.permissions.is_unset() {
            map.serialize_entry("permissions", &self.permissions)?;
        }
        if !self.permission_sets.is_unset() {
            map.serialize_entry("permission_sets", &self.permission_sets)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Request body for `PUT /iam/v1/custom_roles/{name}`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IamCustomRoleUpdateRequest {
    pub description: String,
    #[serde(default)]
    pub label: Patch<String>,
    #[serde(default)]
    pub permissions: Patch<Vec<String>>,
    #[serde(default)]
    pub permission_sets: Patch<Vec<IamPermissionSetAccess>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamCustomRoleUpdateRequest);

impl IamCustomRoleUpdateRequest {
    pub fn new(description: impl Into<String>) -> Self {
        Self {
            description: description.into(),
            label: Patch::Unset,
            permissions: Patch::Unset,
            permission_sets: Patch::Unset,
            extensions: Extensions::new(),
        }
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Patch::Value(label.into());
        self
    }

    pub fn with_permissions(mut self, permissions: Vec<String>) -> Self {
        self.permissions = Patch::Value(permissions);
        self
    }

    pub fn with_permission_sets(mut self, permission_sets: Vec<IamPermissionSetAccess>) -> Self {
        self.permission_sets = Patch::Value(permission_sets);
        self
    }

    pub fn with_extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }

    #[cfg(feature = "iam")]
    pub(super) fn validate(&self) -> Result<()> {
        if self.extensions.get("description").is_some()
            || (!self.label.is_unset() && self.extensions.get("label").is_some())
            || (!self.permissions.is_unset() && self.extensions.get("permissions").is_some())
            || (!self.permission_sets.is_unset()
                && self.extensions.get("permission_sets").is_some())
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        Ok(())
    }
}

impl Serialize for IamCustomRoleUpdateRequest {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("description", true),
                ("label", !self.label.is_unset()),
                ("permissions", !self.permissions.is_unset()),
                ("permission_sets", !self.permission_sets.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("description", &self.description)?;
        if !self.label.is_unset() {
            map.serialize_entry("label", &self.label)?;
        }
        if !self.permissions.is_unset() {
            map.serialize_entry("permissions", &self.permissions)?;
        }
        if !self.permission_sets.is_unset() {
            map.serialize_entry("permission_sets", &self.permission_sets)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

// ---------------------------------------------------------------------------
// Permissions & Permission Sets (/iam/v1/permissions, /iam/v1/permission_sets)
// ---------------------------------------------------------------------------

/// Single API route authorized by an [`IamPermission`].
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct IamAllowedApi {
    pub method: Optional<String>,
    pub path: Optional<String>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamAllowedApi);

impl<'de> Deserialize<'de> for IamAllowedApi {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let method = take_optional(&mut raw, "method");
        let path = take_optional(&mut raw, "path");
        Ok(Self {
            method,
            path,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for IamAllowedApi {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("method", !self.method.is_unset()),
                ("path", !self.path.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.method.is_unset() {
            map.serialize_entry("method", &self.method)?;
        }
        if !self.path.is_unset() {
            map.serialize_entry("path", &self.path)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Permission entity returned by `/iam/v1/permissions`.
///
/// Accepts both live `"access_types"` and the `Permissions.yaml` typo `"accessTypes"`.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct IamPermission {
    pub name: Optional<String>,
    pub description: Patch<String>,
    pub access_types: Patch<Vec<String>>,
    pub allowed_apis: Patch<Vec<IamAllowedApi>>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamPermission);

impl<'de> Deserialize<'de> for IamPermission {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let name = take_optional(&mut raw, "name");
        let description = take_patch(&mut raw, "description");
        let mut access_types = take_patch(&mut raw, "access_types");
        if access_types.is_unset() {
            access_types = take_patch(&mut raw, "accessTypes");
        }
        let allowed_apis = take_patch(&mut raw, "allowed_apis");
        Ok(Self {
            name,
            description,
            access_types,
            allowed_apis,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for IamPermission {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("name", !self.name.is_unset()),
                ("description", !self.description.is_unset()),
                ("access_types", !self.access_types.is_unset()),
                ("allowed_apis", !self.allowed_apis.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.access_types.is_unset() {
            map.serialize_entry("access_types", &self.access_types)?;
        }
        if !self.allowed_apis.is_unset() {
            map.serialize_entry("allowed_apis", &self.allowed_apis)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Optional query filters for `GET /iam/v1/permissions`.
#[derive(Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct IamPermissionListOptions {
    pub service: Option<String>,
    pub resource: Option<String>,
    pub action: Option<String>,
}
crate::redaction::redacted_debug!(IamPermissionListOptions);

impl IamPermissionListOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_service(mut self, service: impl Into<String>) -> Self {
        self.service = Some(service.into());
        self
    }

    pub fn with_resource(mut self, resource: impl Into<String>) -> Self {
        self.resource = Some(resource.into());
        self
    }

    pub fn with_action(mut self, action: impl Into<String>) -> Self {
        self.action = Some(action.into());
        self
    }

    #[cfg(feature = "iam")]
    pub(super) fn to_query(&self) -> Result<Vec<(String, String)>> {
        let mut pairs = Vec::new();
        if let Some(service) = &self.service {
            validate_nonblank(service)?;
            pairs.push(("service".into(), service.clone()));
        }
        if let Some(resource) = &self.resource {
            validate_nonblank(resource)?;
            pairs.push(("resource".into(), resource.clone()));
        }
        if let Some(action) = &self.action {
            validate_nonblank(action)?;
            pairs.push(("action".into(), action.clone()));
        }
        Ok(pairs)
    }
}

iam_list_envelope!(
    IamPermissionListResponse,
    IamPermission,
    "Collection response returned by `GET /iam/v1/permissions`.",
    "invalid permission item"
);

/// UI permission set returned by `/iam/v1/permission_sets`.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct IamPermissionSet {
    pub name: Optional<String>,
    pub display_name: Patch<String>,
    pub description: Patch<String>,
    pub parent: Patch<String>,
    pub children: Patch<Vec<String>>,
    pub permissions: Patch<Vec<String>>,
    pub aggregated_permissions: Patch<Vec<String>>,
    pub supports_custom_roles: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(IamPermissionSet);

impl<'de> Deserialize<'de> for IamPermissionSet {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let name = take_optional(&mut raw, "name");
        let display_name = take_patch(&mut raw, "display_name");
        let description = take_patch(&mut raw, "description");
        let parent = take_patch(&mut raw, "parent");
        let children = take_patch(&mut raw, "children");
        let permissions = take_patch(&mut raw, "permissions");
        let aggregated_permissions = take_patch(&mut raw, "aggregated_permissions");
        let supports_custom_roles = take_patch(&mut raw, "supports_custom_roles");
        Ok(Self {
            name,
            display_name,
            description,
            parent,
            children,
            permissions,
            aggregated_permissions,
            supports_custom_roles,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for IamPermissionSet {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("name", !self.name.is_unset()),
                ("display_name", !self.display_name.is_unset()),
                ("description", !self.description.is_unset()),
                ("parent", !self.parent.is_unset()),
                ("children", !self.children.is_unset()),
                ("permissions", !self.permissions.is_unset()),
                (
                    "aggregated_permissions",
                    !self.aggregated_permissions.is_unset(),
                ),
                (
                    "supports_custom_roles",
                    !self.supports_custom_roles.is_unset(),
                ),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.display_name.is_unset() {
            map.serialize_entry("display_name", &self.display_name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.parent.is_unset() {
            map.serialize_entry("parent", &self.parent)?;
        }
        if !self.children.is_unset() {
            map.serialize_entry("children", &self.children)?;
        }
        if !self.permissions.is_unset() {
            map.serialize_entry("permissions", &self.permissions)?;
        }
        if !self.aggregated_permissions.is_unset() {
            map.serialize_entry("aggregated_permissions", &self.aggregated_permissions)?;
        }
        if !self.supports_custom_roles.is_unset() {
            map.serialize_entry("supports_custom_roles", &self.supports_custom_roles)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

iam_list_envelope!(
    IamPermissionSetListResponse,
    IamPermissionSet,
    "Collection response returned by `GET /iam/v1/permission_sets`.",
    "invalid permission set item"
);

// ---------------------------------------------------------------------------
// OAuth UserInfo (/auth/v1/oauth2/userinfo)
// ---------------------------------------------------------------------------

/// Authenticated principal claims returned by `GET /auth/v1/oauth2/userinfo`.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct OAuthUserInfo {
    pub sub: Optional<String>,
    pub subname: Patch<String>,
    pub name: Patch<String>,
    pub given_name: Patch<String>,
    pub family_name: Patch<String>,
    pub email: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(OAuthUserInfo);

impl<'de> Deserialize<'de> for OAuthUserInfo {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let sub = take_optional(&mut raw, "sub");
        let subname = take_patch(&mut raw, "subname");
        let name = take_patch(&mut raw, "name");
        let given_name = take_patch(&mut raw, "given_name");
        let family_name = take_patch(&mut raw, "family_name");
        let email = take_patch(&mut raw, "email");
        Ok(Self {
            sub,
            subname,
            name,
            given_name,
            family_name,
            email,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for OAuthUserInfo {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("sub", !self.sub.is_unset()),
                ("subname", !self.subname.is_unset()),
                ("name", !self.name.is_unset()),
                ("given_name", !self.given_name.is_unset()),
                ("family_name", !self.family_name.is_unset()),
                ("email", !self.email.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.sub.is_unset() {
            map.serialize_entry("sub", &self.sub)?;
        }
        if !self.subname.is_unset() {
            map.serialize_entry("subname", &self.subname)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.given_name.is_unset() {
            map.serialize_entry("given_name", &self.given_name)?;
        }
        if !self.family_name.is_unset() {
            map.serialize_entry("family_name", &self.family_name)?;
        }
        if !self.email.is_unset() {
            map.serialize_entry("email", &self.email)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
