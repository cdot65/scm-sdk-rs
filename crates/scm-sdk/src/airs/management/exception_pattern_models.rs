//! Typed AIRS management exception-pattern contracts with redacted formatting.
use crate::data::{Extensions, FiniteNumber, JsonValue, Optional, Patch};
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::DeserializeOwned,
    ser::{Error as _, SerializeMap},
};
use serde_json::{Map, Value};

#[cfg(feature = "management")]
use crate::{Error, ErrorKind, Result};

const CREATE_KNOWN: &[&str] = &[
    "label",
    "pattern",
    "description",
    "match_type",
    "performed_by",
];

/// Request payload for `POST /v1/mgmt/exceptionpattern`.
///
/// Ordinary `Debug` formatting is redacted so labels, patterns, descriptions,
/// actor identities, and extension values are never printed implicitly.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CreateExceptionPatternRequest {
    pub label: String,
    pub pattern: String,
    #[serde(default)]
    pub description: Optional<String>,
    pub match_type: String,
    #[serde(default)]
    pub performed_by: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(CreateExceptionPatternRequest);

impl CreateExceptionPatternRequest {
    /// Construct a request with the required `label`, `pattern`, and open-ended `match_type`
    /// (for example `"exact"`).
    pub fn new(
        label: impl Into<String>,
        pattern: impl Into<String>,
        match_type: impl Into<String>,
    ) -> Self {
        Self {
            label: label.into(),
            pattern: pattern.into(),
            description: Optional::Unset,
            match_type: match_type.into(),
            performed_by: Optional::Unset,
            extensions: Extensions::new(),
        }
    }
    /// Set the optional human-readable description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Optional::Value(description.into());
        self
    }
    /// Set the optional audit actor identifier (`performed_by`).
    pub fn with_performed_by(mut self, performed_by: impl Into<String>) -> Self {
        self.performed_by = Optional::Value(performed_by.into());
        self
    }
    /// Attach an additional forward-compatible wire field that does not collide with known keys.
    pub fn with_extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    #[cfg(feature = "management")]
    pub(super) fn validate(&self) -> Result<()> {
        super::nonblank(&self.label)?;
        super::nonblank(&self.pattern)?;
        super::nonblank(&self.match_type)?;
        if let Optional::Value(actor) = &self.performed_by {
            super::nonblank(actor)?;
        }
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

impl Serialize for CreateExceptionPatternRequest {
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
        map.serialize_entry("label", &self.label)?;
        map.serialize_entry("pattern", &self.pattern)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("match_type", &self.match_type)?;
        if !self.performed_by.is_unset() {
            map.serialize_entry("performed_by", &self.performed_by)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Exception pattern returned by AIRS management (`POST /v1/mgmt/exceptionpattern`).
///
/// Preserves omission, explicit `null`, unknown fields, and unfamiliar future field
/// shapes losslessly across round-trips. Ordinary `Debug` formatting is redacted.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ExceptionPattern {
    pub pattern_id: Optional<String>,
    pub label: Optional<String>,
    pub pattern: Optional<String>,
    pub description: Patch<String>,
    pub match_type: Optional<String>,
    pub created_by: Patch<String>,
    pub created_ts: Patch<String>,
    pub updated_by: Patch<String>,
    pub last_modified_ts: Patch<String>,
    pub used_by: Patch<Vec<JsonValue>>,
    pub used_by_profiles: Patch<FiniteNumber>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ExceptionPattern);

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

impl<'de> Deserialize<'de> for ExceptionPattern {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let pattern_id = take_optional(&mut raw, "pattern_id");
        let label = take_optional(&mut raw, "label");
        let pattern = take_optional(&mut raw, "pattern");
        let description = take_patch(&mut raw, "description");
        let match_type = take_optional(&mut raw, "match_type");
        let created_by = take_patch(&mut raw, "created_by");
        let created_ts = take_patch(&mut raw, "created_ts");
        let updated_by = take_patch(&mut raw, "updated_by");
        let last_modified_ts = take_patch(&mut raw, "last_modified_ts");
        let used_by = take_patch(&mut raw, "used_by");
        let used_by_profiles = take_patch(&mut raw, "used_by_profiles");
        let extensions = raw
            .into_iter()
            .map(|(key, value)| (key, JsonValue::new(value)))
            .collect();
        Ok(Self {
            pattern_id,
            label,
            pattern,
            description,
            match_type,
            created_by,
            created_ts,
            updated_by,
            last_modified_ts,
            used_by,
            used_by_profiles,
            extensions,
        })
    }
}

impl Serialize for ExceptionPattern {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        let present = [
            ("pattern_id", !self.pattern_id.is_unset()),
            ("label", !self.label.is_unset()),
            ("pattern", !self.pattern.is_unset()),
            ("description", !self.description.is_unset()),
            ("match_type", !self.match_type.is_unset()),
            ("created_by", !self.created_by.is_unset()),
            ("created_ts", !self.created_ts.is_unset()),
            ("updated_by", !self.updated_by.is_unset()),
            ("last_modified_ts", !self.last_modified_ts.is_unset()),
            ("used_by", !self.used_by.is_unset()),
            ("used_by_profiles", !self.used_by_profiles.is_unset()),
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
        if !self.pattern_id.is_unset() {
            map.serialize_entry("pattern_id", &self.pattern_id)?;
        }
        if !self.label.is_unset() {
            map.serialize_entry("label", &self.label)?;
        }
        if !self.pattern.is_unset() {
            map.serialize_entry("pattern", &self.pattern)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.match_type.is_unset() {
            map.serialize_entry("match_type", &self.match_type)?;
        }
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.created_ts.is_unset() {
            map.serialize_entry("created_ts", &self.created_ts)?;
        }
        if !self.updated_by.is_unset() {
            map.serialize_entry("updated_by", &self.updated_by)?;
        }
        if !self.last_modified_ts.is_unset() {
            map.serialize_entry("last_modified_ts", &self.last_modified_ts)?;
        }
        if !self.used_by.is_unset() {
            map.serialize_entry("used_by", &self.used_by)?;
        }
        if !self.used_by_profiles.is_unset() {
            map.serialize_entry("used_by_profiles", &self.used_by_profiles)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
