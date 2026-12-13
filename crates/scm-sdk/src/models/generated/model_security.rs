//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s009778`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BatchAssignCustomRuleRequest {
    #[serde(rename = "assignments")]
    pub assignments: Vec<CustomRuleAssignment>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BatchAssignCustomRuleRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["assignments"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("assignments", &self.assignments)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BatchAssignCustomRuleRequest {
    pub fn builder() -> BatchAssignCustomRuleRequestBuilder {
        BatchAssignCustomRuleRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009778";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct BatchAssignCustomRuleRequestBuilder {
    assignments: Option<Vec<CustomRuleAssignment>>,
    extensions: Extensions<JsonValue>,
}
impl BatchAssignCustomRuleRequestBuilder {
    pub fn assignments(mut self, value: Vec<CustomRuleAssignment>) -> Self {
        self.assignments = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BatchAssignCustomRuleRequest> {
        Ok(BatchAssignCustomRuleRequest {
            assignments: self
                .assignments
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<BatchAssignCustomRuleRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        BatchAssignCustomRuleRequest::parse(value, mode)
    }
}
impl fmt::Debug for BatchAssignCustomRuleRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BatchAssignCustomRuleRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for BatchAssignCustomRuleRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BatchAssignCustomRuleRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009791`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BatchAssignCustomRuleResponse {
    #[serde(rename = "results")]
    pub results: Vec<CustomRuleAssignmentResult>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BatchAssignCustomRuleResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["results"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("results", &self.results)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BatchAssignCustomRuleResponse {
    pub fn builder() -> BatchAssignCustomRuleResponseBuilder {
        BatchAssignCustomRuleResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009791";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct BatchAssignCustomRuleResponseBuilder {
    results: Option<Vec<CustomRuleAssignmentResult>>,
    extensions: Extensions<JsonValue>,
}
impl BatchAssignCustomRuleResponseBuilder {
    pub fn results(mut self, value: Vec<CustomRuleAssignmentResult>) -> Self {
        self.results = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BatchAssignCustomRuleResponse> {
        Ok(BatchAssignCustomRuleResponse {
            results: self
                .results
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<BatchAssignCustomRuleResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        BatchAssignCustomRuleResponse::parse(value, mode)
    }
}
impl fmt::Debug for BatchAssignCustomRuleResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BatchAssignCustomRuleResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for BatchAssignCustomRuleResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BatchAssignCustomRuleResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009687`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ConditionGroup {
    #[serde(rename = "operator")]
    pub operator: ConditionGroupOperator,
    #[serde(rename = "conditions")]
    pub conditions: Vec<CustomRuleCondition>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ConditionGroup {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["operator", "conditions"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("operator", &self.operator)?;
        map.serialize_entry("conditions", &self.conditions)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ConditionGroup {
    pub fn builder() -> ConditionGroupBuilder {
        ConditionGroupBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009687";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ConditionGroupBuilder {
    operator: Option<ConditionGroupOperator>,
    conditions: Option<Vec<CustomRuleCondition>>,
    extensions: Extensions<JsonValue>,
}
impl ConditionGroupBuilder {
    pub fn operator(mut self, value: ConditionGroupOperator) -> Self {
        self.operator = Some(value);
        self
    }
    pub fn conditions(mut self, value: Vec<CustomRuleCondition>) -> Self {
        self.conditions = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ConditionGroup> {
        Ok(ConditionGroup {
            operator: self
                .operator
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            conditions: self
                .conditions
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ConditionGroup> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ConditionGroup::parse(value, mode)
    }
}
impl fmt::Debug for ConditionGroupBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConditionGroupBuilder([REDACTED])")
    }
}
impl fmt::Debug for ConditionGroup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConditionGroup([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009690`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConditionGroupOperator {
    And,
    Or,
    Unknown(String),
}
impl ConditionGroupOperator {
    pub fn as_str(&self) -> &str {
        match self {
            Self::And => "and",
            Self::Or => "or",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ConditionGroupOperator {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ConditionGroupOperator {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "and" => Self::And,
            "or" => Self::Or,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ConditionGroupOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConditionGroupOperator([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009794`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CursorPagination {
    #[serde(rename = "next_token", default)]
    pub next_token: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CursorPagination {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["next_token"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.next_token.is_unset() {
            map.serialize_entry("next_token", &self.next_token)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CursorPagination {
    pub fn builder() -> CursorPaginationBuilder {
        CursorPaginationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009794";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CursorPaginationBuilder {
    next_token: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CursorPaginationBuilder {
    pub fn next_token(mut self, value: Patch<String>) -> Self {
        self.next_token = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CursorPagination> {
        Ok(CursorPagination {
            next_token: self.next_token,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<CursorPagination> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CursorPagination::parse(value, mode)
    }
}
impl fmt::Debug for CursorPaginationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CursorPaginationBuilder([REDACTED])")
    }
}
impl fmt::Debug for CursorPagination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CursorPagination([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009775`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomRuleAssignment {
    #[serde(rename = "security_group_uuid")]
    pub security_group_uuid: String,
    #[serde(rename = "state")]
    pub state: CustomRuleState,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomRuleAssignment {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["security_group_uuid", "state"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("security_group_uuid", &self.security_group_uuid)?;
        map.serialize_entry("state", &self.state)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomRuleAssignment {
    pub fn builder() -> CustomRuleAssignmentBuilder {
        CustomRuleAssignmentBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009775";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomRuleAssignmentBuilder {
    security_group_uuid: Option<String>,
    state: Option<CustomRuleState>,
    extensions: Extensions<JsonValue>,
}
impl CustomRuleAssignmentBuilder {
    pub fn security_group_uuid(mut self, value: String) -> Self {
        self.security_group_uuid = Some(value);
        self
    }
    pub fn state(mut self, value: CustomRuleState) -> Self {
        self.state = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomRuleAssignment> {
        Ok(CustomRuleAssignment {
            security_group_uuid: self
                .security_group_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            state: self
                .state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomRuleAssignment> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomRuleAssignment::parse(value, mode)
    }
}
impl fmt::Debug for CustomRuleAssignmentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleAssignmentBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomRuleAssignment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleAssignment([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009781`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomRuleAssignmentResult {
    #[serde(rename = "security_group_uuid")]
    pub security_group_uuid: String,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "error", default)]
    pub error: Patch<String>,
    #[serde(rename = "rule_instance_uuid", default)]
    pub rule_instance_uuid: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomRuleAssignmentResult {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "security_group_uuid",
            "status",
            "error",
            "rule_instance_uuid",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("security_group_uuid", &self.security_group_uuid)?;
        map.serialize_entry("status", &self.status)?;
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        if !self.rule_instance_uuid.is_unset() {
            map.serialize_entry("rule_instance_uuid", &self.rule_instance_uuid)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomRuleAssignmentResult {
    pub fn builder() -> CustomRuleAssignmentResultBuilder {
        CustomRuleAssignmentResultBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009781";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomRuleAssignmentResultBuilder {
    security_group_uuid: Option<String>,
    status: Option<String>,
    error: Patch<String>,
    rule_instance_uuid: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomRuleAssignmentResultBuilder {
    pub fn security_group_uuid(mut self, value: String) -> Self {
        self.security_group_uuid = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn error(mut self, value: Patch<String>) -> Self {
        self.error = value;
        self
    }
    pub fn rule_instance_uuid(mut self, value: Patch<String>) -> Self {
        self.rule_instance_uuid = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomRuleAssignmentResult> {
        Ok(CustomRuleAssignmentResult {
            security_group_uuid: self
                .security_group_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            error: self.error,
            rule_instance_uuid: self.rule_instance_uuid,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomRuleAssignmentResult> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomRuleAssignmentResult::parse(value, mode)
    }
}
impl fmt::Debug for CustomRuleAssignmentResultBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleAssignmentResultBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomRuleAssignmentResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleAssignmentResult([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009692`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum CustomRuleCondition {
    Variant1(LabelCondition),
    Variant2(RuleResultCondition),
    Variant3(Box<ConditionGroup>),
    Unknown(JsonValue),
}
impl fmt::Debug for CustomRuleCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleCondition([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009696`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct CustomRuleCreateRequest {
    pub name: String,
    pub description: Optional<String>,
    pub compatible_sources: Vec<CustomRuleSourceType>,
    pub condition: CustomRuleCondition,
    pub violation_message: String,
    pub remediation_message: Patch<String>,
    pub rule_action: Optional<CustomRuleCreateRequestRuleAction>,
    pub artifact_type: Optional<super::model_security_management::SupplyChainArtifactType>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for CustomRuleCreateRequest {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut artifact_type: Optional<super::model_security_management::SupplyChainArtifactType> =
            Default::default();
        if let Some(value) = raw.remove("artifact_type") {
            match crate::json_decode::from_value::<
                Optional<super::model_security_management::SupplyChainArtifactType>,
            >(value.clone())
            {
                Ok(value) => artifact_type = value,
                Err(_) => {
                    raw.insert("artifact_type".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "name")]
            name: String,
            #[serde(rename = "description", default)]
            description: Optional<String>,
            #[serde(rename = "compatible_sources")]
            compatible_sources: Vec<CustomRuleSourceType>,
            #[serde(rename = "condition")]
            condition: CustomRuleCondition,
            #[serde(rename = "violation_message")]
            violation_message: String,
            #[serde(rename = "remediation_message", default)]
            remediation_message: Patch<String>,
            #[serde(rename = "rule_action", default)]
            rule_action: Optional<CustomRuleCreateRequestRuleAction>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            name: baseline.name,
            description: baseline.description,
            compatible_sources: baseline.compatible_sources,
            condition: baseline.condition,
            violation_message: baseline.violation_message,
            remediation_message: baseline.remediation_message,
            rule_action: baseline.rule_action,
            artifact_type,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for CustomRuleCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "compatible_sources",
            "condition",
            "violation_message",
            "remediation_message",
            "rule_action",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("name", &self.name)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("compatible_sources", &self.compatible_sources)?;
        map.serialize_entry("condition", &self.condition)?;
        map.serialize_entry("violation_message", &self.violation_message)?;
        if !self.remediation_message.is_unset() {
            map.serialize_entry("remediation_message", &self.remediation_message)?;
        }
        if !self.rule_action.is_unset() {
            map.serialize_entry("rule_action", &self.rule_action)?;
        }
        if !self.artifact_type.is_unset() {
            map.serialize_entry("artifact_type", &self.artifact_type)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "artifact_type" && !self.artifact_type.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomRuleCreateRequest {
    pub fn builder() -> CustomRuleCreateRequestBuilder {
        CustomRuleCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_adopt2612_s009696";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomRuleCreateRequestBuilder {
    name: Option<String>,
    description: Optional<String>,
    compatible_sources: Option<Vec<CustomRuleSourceType>>,
    condition: Option<CustomRuleCondition>,
    violation_message: Option<String>,
    remediation_message: Patch<String>,
    rule_action: Optional<CustomRuleCreateRequestRuleAction>,
    artifact_type: Optional<super::model_security_management::SupplyChainArtifactType>,
    extensions: Extensions<JsonValue>,
}
impl CustomRuleCreateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn compatible_sources(mut self, value: Vec<CustomRuleSourceType>) -> Self {
        self.compatible_sources = Some(value);
        self
    }
    pub fn condition(mut self, value: CustomRuleCondition) -> Self {
        self.condition = Some(value);
        self
    }
    pub fn violation_message(mut self, value: String) -> Self {
        self.violation_message = Some(value);
        self
    }
    pub fn remediation_message(mut self, value: Patch<String>) -> Self {
        self.remediation_message = value;
        self
    }
    pub fn rule_action(mut self, value: Optional<CustomRuleCreateRequestRuleAction>) -> Self {
        self.rule_action = value;
        self
    }
    pub fn artifact_type(
        mut self,
        value: Optional<super::model_security_management::SupplyChainArtifactType>,
    ) -> Self {
        self.artifact_type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomRuleCreateRequest> {
        Ok(CustomRuleCreateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            compatible_sources: self
                .compatible_sources
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            condition: self
                .condition
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            violation_message: self
                .violation_message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            remediation_message: self.remediation_message,
            rule_action: self.rule_action,
            artifact_type: self.artifact_type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomRuleCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomRuleCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for CustomRuleCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomRuleCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009707`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CustomRuleCreateRequestRuleAction {
    FAIL,
    PASS,
    Unknown(String),
}
impl CustomRuleCreateRequestRuleAction {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FAIL => "FAIL",
            Self::PASS => "PASS",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for CustomRuleCreateRequestRuleAction {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for CustomRuleCreateRequestRuleAction {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "FAIL" => Self::FAIL,
            "PASS" => Self::PASS,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for CustomRuleCreateRequestRuleAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleCreateRequestRuleAction([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009754`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct CustomRuleListItem {
    pub uuid: String,
    pub tsg_id: String,
    pub name: String,
    pub description: String,
    pub compatible_sources: Vec<String>,
    pub condition: Patch<CustomRuleCondition>,
    pub violation_message: String,
    pub remediation_message: Nullable<String>,
    pub is_archived: bool,
    pub created_by: Nullable<String>,
    pub updated_by: Nullable<String>,
    pub created_at: Patch<String>,
    pub updated_at: Patch<String>,
    pub rule_action: Patch<String>,
    pub enabled_security_group_count: Patch<FiniteNumber>,
    pub artifact_type: Optional<super::model_security_management::SupplyChainArtifactType>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for CustomRuleListItem {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut artifact_type: Optional<super::model_security_management::SupplyChainArtifactType> =
            Default::default();
        if let Some(value) = raw.remove("artifact_type") {
            match crate::json_decode::from_value::<
                Optional<super::model_security_management::SupplyChainArtifactType>,
            >(value.clone())
            {
                Ok(value) => artifact_type = value,
                Err(_) => {
                    raw.insert("artifact_type".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "uuid")]
            uuid: String,
            #[serde(rename = "tsg_id")]
            tsg_id: String,
            #[serde(rename = "name")]
            name: String,
            #[serde(rename = "description")]
            description: String,
            #[serde(rename = "compatible_sources")]
            compatible_sources: Vec<String>,
            #[serde(rename = "condition", default)]
            condition: Patch<CustomRuleCondition>,
            #[serde(rename = "violation_message")]
            violation_message: String,
            #[serde(rename = "remediation_message")]
            remediation_message: Nullable<String>,
            #[serde(rename = "is_archived")]
            is_archived: bool,
            #[serde(rename = "created_by")]
            created_by: Nullable<String>,
            #[serde(rename = "updated_by")]
            updated_by: Nullable<String>,
            #[serde(rename = "created_at", default)]
            created_at: Patch<String>,
            #[serde(rename = "updated_at", default)]
            updated_at: Patch<String>,
            #[serde(rename = "rule_action", default)]
            rule_action: Patch<String>,
            #[serde(rename = "enabled_security_group_count", default)]
            enabled_security_group_count: Patch<FiniteNumber>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            uuid: baseline.uuid,
            tsg_id: baseline.tsg_id,
            name: baseline.name,
            description: baseline.description,
            compatible_sources: baseline.compatible_sources,
            condition: baseline.condition,
            violation_message: baseline.violation_message,
            remediation_message: baseline.remediation_message,
            is_archived: baseline.is_archived,
            created_by: baseline.created_by,
            updated_by: baseline.updated_by,
            created_at: baseline.created_at,
            updated_at: baseline.updated_at,
            rule_action: baseline.rule_action,
            enabled_security_group_count: baseline.enabled_security_group_count,
            artifact_type,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for CustomRuleListItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "uuid",
            "tsg_id",
            "name",
            "description",
            "compatible_sources",
            "condition",
            "violation_message",
            "remediation_message",
            "is_archived",
            "created_by",
            "updated_by",
            "created_at",
            "updated_at",
            "rule_action",
            "enabled_security_group_count",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("compatible_sources", &self.compatible_sources)?;
        if !self.condition.is_unset() {
            map.serialize_entry("condition", &self.condition)?;
        }
        map.serialize_entry("violation_message", &self.violation_message)?;
        map.serialize_entry("remediation_message", &self.remediation_message)?;
        map.serialize_entry("is_archived", &self.is_archived)?;
        map.serialize_entry("created_by", &self.created_by)?;
        map.serialize_entry("updated_by", &self.updated_by)?;
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.updated_at.is_unset() {
            map.serialize_entry("updated_at", &self.updated_at)?;
        }
        if !self.rule_action.is_unset() {
            map.serialize_entry("rule_action", &self.rule_action)?;
        }
        if !self.enabled_security_group_count.is_unset() {
            map.serialize_entry(
                "enabled_security_group_count",
                &self.enabled_security_group_count,
            )?;
        }
        if !self.artifact_type.is_unset() {
            map.serialize_entry("artifact_type", &self.artifact_type)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "artifact_type" && !self.artifact_type.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomRuleListItem {
    pub fn builder() -> CustomRuleListItemBuilder {
        CustomRuleListItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009754";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomRuleListItemBuilder {
    uuid: Option<String>,
    tsg_id: Option<String>,
    name: Option<String>,
    description: Option<String>,
    compatible_sources: Option<Vec<String>>,
    condition: Patch<CustomRuleCondition>,
    violation_message: Option<String>,
    remediation_message: Option<Nullable<String>>,
    is_archived: Option<bool>,
    created_by: Option<Nullable<String>>,
    updated_by: Option<Nullable<String>>,
    created_at: Patch<String>,
    updated_at: Patch<String>,
    rule_action: Patch<String>,
    enabled_security_group_count: Patch<FiniteNumber>,
    artifact_type: Optional<super::model_security_management::SupplyChainArtifactType>,
    extensions: Extensions<JsonValue>,
}
impl CustomRuleListItemBuilder {
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn compatible_sources(mut self, value: Vec<String>) -> Self {
        self.compatible_sources = Some(value);
        self
    }
    pub fn condition(mut self, value: Patch<CustomRuleCondition>) -> Self {
        self.condition = value;
        self
    }
    pub fn violation_message(mut self, value: String) -> Self {
        self.violation_message = Some(value);
        self
    }
    pub fn remediation_message(mut self, value: Nullable<String>) -> Self {
        self.remediation_message = Some(value);
        self
    }
    pub fn is_archived(mut self, value: bool) -> Self {
        self.is_archived = Some(value);
        self
    }
    pub fn created_by(mut self, value: Nullable<String>) -> Self {
        self.created_by = Some(value);
        self
    }
    pub fn updated_by(mut self, value: Nullable<String>) -> Self {
        self.updated_by = Some(value);
        self
    }
    pub fn created_at(mut self, value: Patch<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn updated_at(mut self, value: Patch<String>) -> Self {
        self.updated_at = value;
        self
    }
    pub fn rule_action(mut self, value: Patch<String>) -> Self {
        self.rule_action = value;
        self
    }
    pub fn enabled_security_group_count(mut self, value: Patch<FiniteNumber>) -> Self {
        self.enabled_security_group_count = value;
        self
    }
    pub fn artifact_type(
        mut self,
        value: Optional<super::model_security_management::SupplyChainArtifactType>,
    ) -> Self {
        self.artifact_type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomRuleListItem> {
        Ok(CustomRuleListItem {
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            compatible_sources: self
                .compatible_sources
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            condition: self.condition,
            violation_message: self
                .violation_message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            remediation_message: self
                .remediation_message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_archived: self
                .is_archived
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_by: self
                .created_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_by: self
                .updated_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self.created_at,
            updated_at: self.updated_at,
            rule_action: self.rule_action,
            enabled_security_group_count: self.enabled_security_group_count,
            artifact_type: self.artifact_type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomRuleListItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomRuleListItem::parse(value, mode)
    }
}
impl fmt::Debug for CustomRuleListItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleListItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomRuleListItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleListItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009727`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct CustomRuleResponse {
    pub uuid: String,
    pub tsg_id: String,
    pub name: String,
    pub description: String,
    pub compatible_sources: Vec<String>,
    pub condition: Patch<CustomRuleCondition>,
    pub violation_message: String,
    pub remediation_message: Nullable<String>,
    pub is_archived: bool,
    pub created_by: Nullable<String>,
    pub updated_by: Nullable<String>,
    pub created_at: Patch<String>,
    pub updated_at: Patch<String>,
    pub rule_action: Patch<String>,
    pub artifact_type: Optional<super::model_security_management::SupplyChainArtifactType>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for CustomRuleResponse {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut artifact_type: Optional<super::model_security_management::SupplyChainArtifactType> =
            Default::default();
        if let Some(value) = raw.remove("artifact_type") {
            match crate::json_decode::from_value::<
                Optional<super::model_security_management::SupplyChainArtifactType>,
            >(value.clone())
            {
                Ok(value) => artifact_type = value,
                Err(_) => {
                    raw.insert("artifact_type".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "uuid")]
            uuid: String,
            #[serde(rename = "tsg_id")]
            tsg_id: String,
            #[serde(rename = "name")]
            name: String,
            #[serde(rename = "description")]
            description: String,
            #[serde(rename = "compatible_sources")]
            compatible_sources: Vec<String>,
            #[serde(rename = "condition", default)]
            condition: Patch<CustomRuleCondition>,
            #[serde(rename = "violation_message")]
            violation_message: String,
            #[serde(rename = "remediation_message")]
            remediation_message: Nullable<String>,
            #[serde(rename = "is_archived")]
            is_archived: bool,
            #[serde(rename = "created_by")]
            created_by: Nullable<String>,
            #[serde(rename = "updated_by")]
            updated_by: Nullable<String>,
            #[serde(rename = "created_at", default)]
            created_at: Patch<String>,
            #[serde(rename = "updated_at", default)]
            updated_at: Patch<String>,
            #[serde(rename = "rule_action", default)]
            rule_action: Patch<String>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            uuid: baseline.uuid,
            tsg_id: baseline.tsg_id,
            name: baseline.name,
            description: baseline.description,
            compatible_sources: baseline.compatible_sources,
            condition: baseline.condition,
            violation_message: baseline.violation_message,
            remediation_message: baseline.remediation_message,
            is_archived: baseline.is_archived,
            created_by: baseline.created_by,
            updated_by: baseline.updated_by,
            created_at: baseline.created_at,
            updated_at: baseline.updated_at,
            rule_action: baseline.rule_action,
            artifact_type,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for CustomRuleResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "uuid",
            "tsg_id",
            "name",
            "description",
            "compatible_sources",
            "condition",
            "violation_message",
            "remediation_message",
            "is_archived",
            "created_by",
            "updated_by",
            "created_at",
            "updated_at",
            "rule_action",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("compatible_sources", &self.compatible_sources)?;
        if !self.condition.is_unset() {
            map.serialize_entry("condition", &self.condition)?;
        }
        map.serialize_entry("violation_message", &self.violation_message)?;
        map.serialize_entry("remediation_message", &self.remediation_message)?;
        map.serialize_entry("is_archived", &self.is_archived)?;
        map.serialize_entry("created_by", &self.created_by)?;
        map.serialize_entry("updated_by", &self.updated_by)?;
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.updated_at.is_unset() {
            map.serialize_entry("updated_at", &self.updated_at)?;
        }
        if !self.rule_action.is_unset() {
            map.serialize_entry("rule_action", &self.rule_action)?;
        }
        if !self.artifact_type.is_unset() {
            map.serialize_entry("artifact_type", &self.artifact_type)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "artifact_type" && !self.artifact_type.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomRuleResponse {
    pub fn builder() -> CustomRuleResponseBuilder {
        CustomRuleResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009727";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomRuleResponseBuilder {
    uuid: Option<String>,
    tsg_id: Option<String>,
    name: Option<String>,
    description: Option<String>,
    compatible_sources: Option<Vec<String>>,
    condition: Patch<CustomRuleCondition>,
    violation_message: Option<String>,
    remediation_message: Option<Nullable<String>>,
    is_archived: Option<bool>,
    created_by: Option<Nullable<String>>,
    updated_by: Option<Nullable<String>>,
    created_at: Patch<String>,
    updated_at: Patch<String>,
    rule_action: Patch<String>,
    artifact_type: Optional<super::model_security_management::SupplyChainArtifactType>,
    extensions: Extensions<JsonValue>,
}
impl CustomRuleResponseBuilder {
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn compatible_sources(mut self, value: Vec<String>) -> Self {
        self.compatible_sources = Some(value);
        self
    }
    pub fn condition(mut self, value: Patch<CustomRuleCondition>) -> Self {
        self.condition = value;
        self
    }
    pub fn violation_message(mut self, value: String) -> Self {
        self.violation_message = Some(value);
        self
    }
    pub fn remediation_message(mut self, value: Nullable<String>) -> Self {
        self.remediation_message = Some(value);
        self
    }
    pub fn is_archived(mut self, value: bool) -> Self {
        self.is_archived = Some(value);
        self
    }
    pub fn created_by(mut self, value: Nullable<String>) -> Self {
        self.created_by = Some(value);
        self
    }
    pub fn updated_by(mut self, value: Nullable<String>) -> Self {
        self.updated_by = Some(value);
        self
    }
    pub fn created_at(mut self, value: Patch<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn updated_at(mut self, value: Patch<String>) -> Self {
        self.updated_at = value;
        self
    }
    pub fn rule_action(mut self, value: Patch<String>) -> Self {
        self.rule_action = value;
        self
    }
    pub fn artifact_type(
        mut self,
        value: Optional<super::model_security_management::SupplyChainArtifactType>,
    ) -> Self {
        self.artifact_type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomRuleResponse> {
        Ok(CustomRuleResponse {
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            compatible_sources: self
                .compatible_sources
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            condition: self.condition,
            violation_message: self
                .violation_message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            remediation_message: self
                .remediation_message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_archived: self
                .is_archived
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_by: self
                .created_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_by: self
                .updated_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self.created_at,
            updated_at: self.updated_at,
            rule_action: self.rule_action,
            artifact_type: self.artifact_type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomRuleResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomRuleResponse::parse(value, mode)
    }
}
impl fmt::Debug for CustomRuleResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomRuleResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009766`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomRuleSecurityGroup {
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "source_type")]
    pub source_type: String,
    #[serde(rename = "rule_state")]
    pub rule_state: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomRuleSecurityGroup {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["uuid", "name", "source_type", "rule_state"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("source_type", &self.source_type)?;
        map.serialize_entry("rule_state", &self.rule_state)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomRuleSecurityGroup {
    pub fn builder() -> CustomRuleSecurityGroupBuilder {
        CustomRuleSecurityGroupBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009766";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomRuleSecurityGroupBuilder {
    uuid: Option<String>,
    name: Option<String>,
    source_type: Option<String>,
    rule_state: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomRuleSecurityGroupBuilder {
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn source_type(mut self, value: String) -> Self {
        self.source_type = Some(value);
        self
    }
    pub fn rule_state(mut self, value: String) -> Self {
        self.rule_state = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomRuleSecurityGroup> {
        Ok(CustomRuleSecurityGroup {
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source_type: self
                .source_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_state: self
                .rule_state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomRuleSecurityGroup> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomRuleSecurityGroup::parse(value, mode)
    }
}
impl fmt::Debug for CustomRuleSecurityGroupBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleSecurityGroupBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomRuleSecurityGroup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleSecurityGroup([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009694`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CustomRuleSourceType {
    LOCAL,
    HUGGINGFACE,
    S3,
    GCS,
    AZURE,
    ARTIFACTORY,
    GITLAB,
    ALL,
    Unknown(String),
}
impl CustomRuleSourceType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::LOCAL => "LOCAL",
            Self::HUGGINGFACE => "HUGGING_FACE",
            Self::S3 => "S3",
            Self::GCS => "GCS",
            Self::AZURE => "AZURE",
            Self::ARTIFACTORY => "ARTIFACTORY",
            Self::GITLAB => "GITLAB",
            Self::ALL => "ALL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for CustomRuleSourceType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for CustomRuleSourceType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "LOCAL" => Self::LOCAL,
            "HUGGING_FACE" => Self::HUGGINGFACE,
            "S3" => Self::S3,
            "GCS" => Self::GCS,
            "AZURE" => Self::AZURE,
            "ARTIFACTORY" => Self::ARTIFACTORY,
            "GITLAB" => Self::GITLAB,
            "ALL" => Self::ALL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for CustomRuleSourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleSourceType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009695`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CustomRuleState {
    DISABLED,
    ALLOWING,
    BLOCKING,
    Unknown(String),
}
impl CustomRuleState {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DISABLED => "DISABLED",
            Self::ALLOWING => "ALLOWING",
            Self::BLOCKING => "BLOCKING",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for CustomRuleState {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for CustomRuleState {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "DISABLED" => Self::DISABLED,
            "ALLOWING" => Self::ALLOWING,
            "BLOCKING" => Self::BLOCKING,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for CustomRuleState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleState([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009708`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomRuleUpdateRequest {
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "condition", default)]
    pub condition: Patch<CustomRuleCondition>,
    #[serde(rename = "violation_message", default)]
    pub violation_message: Patch<String>,
    #[serde(rename = "remediation_message", default)]
    pub remediation_message: Patch<String>,
    #[serde(rename = "rule_action", default)]
    pub rule_action: Patch<CustomRuleUpdateRequestRuleAction>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomRuleUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "condition",
            "violation_message",
            "remediation_message",
            "rule_action",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.condition.is_unset() {
            map.serialize_entry("condition", &self.condition)?;
        }
        if !self.violation_message.is_unset() {
            map.serialize_entry("violation_message", &self.violation_message)?;
        }
        if !self.remediation_message.is_unset() {
            map.serialize_entry("remediation_message", &self.remediation_message)?;
        }
        if !self.rule_action.is_unset() {
            map.serialize_entry("rule_action", &self.rule_action)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomRuleUpdateRequest {
    pub fn builder() -> CustomRuleUpdateRequestBuilder {
        CustomRuleUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009708";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomRuleUpdateRequestBuilder {
    name: Patch<String>,
    description: Patch<String>,
    condition: Patch<CustomRuleCondition>,
    violation_message: Patch<String>,
    remediation_message: Patch<String>,
    rule_action: Patch<CustomRuleUpdateRequestRuleAction>,
    extensions: Extensions<JsonValue>,
}
impl CustomRuleUpdateRequestBuilder {
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn condition(mut self, value: Patch<CustomRuleCondition>) -> Self {
        self.condition = value;
        self
    }
    pub fn violation_message(mut self, value: Patch<String>) -> Self {
        self.violation_message = value;
        self
    }
    pub fn remediation_message(mut self, value: Patch<String>) -> Self {
        self.remediation_message = value;
        self
    }
    pub fn rule_action(mut self, value: Patch<CustomRuleUpdateRequestRuleAction>) -> Self {
        self.rule_action = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomRuleUpdateRequest> {
        Ok(CustomRuleUpdateRequest {
            name: self.name,
            description: self.description,
            condition: self.condition,
            violation_message: self.violation_message,
            remediation_message: self.remediation_message,
            rule_action: self.rule_action,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomRuleUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomRuleUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for CustomRuleUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomRuleUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009726`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CustomRuleUpdateRequestRuleAction {
    FAIL,
    PASS,
    Unknown(String),
}
impl CustomRuleUpdateRequestRuleAction {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FAIL => "FAIL",
            Self::PASS => "PASS",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for CustomRuleUpdateRequestRuleAction {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for CustomRuleUpdateRequestRuleAction {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "FAIL" => Self::FAIL,
            "PASS" => Self::PASS,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for CustomRuleUpdateRequestRuleAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleUpdateRequestRuleAction([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorCodes {
    UNKNOWNERROR,
    SCANERROR,
    INVALIDRESPONSE,
    ACCESSDENIED,
    MISSINGCREDENTIALS,
    NOSUCHKEY,
    NOSUCHBUCKET,
    INVALIDBUCKETNAME,
    INTERNALERROR,
    SERVICEUNAVAILABLE,
    INVALIDOBJECTSTATE,
    UNKNOWNREMOTESERVICEERROR,
    UNSUPPORTEDREMOTESTORAGE,
    MISSINGARTIFACTS,
    WORKERERROR,
    POLICYEVALERROR,
    RESOURCENOTFOUND,
    SCANDATAPENDING,
    Unknown(String),
}
impl ErrorCodes {
    pub fn as_str(&self) -> &str {
        match self {
            Self::UNKNOWNERROR => "UNKNOWN_ERROR",
            Self::SCANERROR => "SCAN_ERROR",
            Self::INVALIDRESPONSE => "INVALID_RESPONSE",
            Self::ACCESSDENIED => "ACCESS_DENIED",
            Self::MISSINGCREDENTIALS => "MISSING_CREDENTIALS",
            Self::NOSUCHKEY => "NO_SUCH_KEY",
            Self::NOSUCHBUCKET => "NO_SUCH_BUCKET",
            Self::INVALIDBUCKETNAME => "INVALID_BUCKET_NAME",
            Self::INTERNALERROR => "INTERNAL_ERROR",
            Self::SERVICEUNAVAILABLE => "SERVICE_UNAVAILABLE",
            Self::INVALIDOBJECTSTATE => "INVALID_OBJECT_STATE",
            Self::UNKNOWNREMOTESERVICEERROR => "UNKNOWN_REMOTE_SERVICE_ERROR",
            Self::UNSUPPORTEDREMOTESTORAGE => "UNSUPPORTED_REMOTE_STORAGE",
            Self::MISSINGARTIFACTS => "MISSING_ARTIFACTS",
            Self::WORKERERROR => "WORKER_ERROR",
            Self::POLICYEVALERROR => "POLICY_EVAL_ERROR",
            Self::RESOURCENOTFOUND => "RESOURCE_NOT_FOUND",
            Self::SCANDATAPENDING => "SCAN_DATA_PENDING",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ErrorCodes {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ErrorCodes {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "UNKNOWN_ERROR" => Self::UNKNOWNERROR,
            "SCAN_ERROR" => Self::SCANERROR,
            "INVALID_RESPONSE" => Self::INVALIDRESPONSE,
            "ACCESS_DENIED" => Self::ACCESSDENIED,
            "MISSING_CREDENTIALS" => Self::MISSINGCREDENTIALS,
            "NO_SUCH_KEY" => Self::NOSUCHKEY,
            "NO_SUCH_BUCKET" => Self::NOSUCHBUCKET,
            "INVALID_BUCKET_NAME" => Self::INVALIDBUCKETNAME,
            "INTERNAL_ERROR" => Self::INTERNALERROR,
            "SERVICE_UNAVAILABLE" => Self::SERVICEUNAVAILABLE,
            "INVALID_OBJECT_STATE" => Self::INVALIDOBJECTSTATE,
            "UNKNOWN_REMOTE_SERVICE_ERROR" => Self::UNKNOWNREMOTESERVICEERROR,
            "UNSUPPORTED_REMOTE_STORAGE" => Self::UNSUPPORTEDREMOTESTORAGE,
            "MISSING_ARTIFACTS" => Self::MISSINGARTIFACTS,
            "WORKER_ERROR" => Self::WORKERERROR,
            "POLICY_EVAL_ERROR" => Self::POLICYEVALERROR,
            "RESOURCE_NOT_FOUND" => Self::RESOURCENOTFOUND,
            "SCAN_DATA_PENDING" => Self::SCANDATAPENDING,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ErrorCodes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorCodes([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EvalOutcome {
    PENDING,
    ALLOWED,
    BLOCKED,
    ERROR,
    Unknown(String),
}
impl EvalOutcome {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PENDING => "PENDING",
            Self::ALLOWED => "ALLOWED",
            Self::BLOCKED => "BLOCKED",
            Self::ERROR => "ERROR",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for EvalOutcome {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EvalOutcome {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "PENDING" => Self::PENDING,
            "ALLOWED" => Self::ALLOWED,
            "BLOCKED" => Self::BLOCKED,
            "ERROR" => Self::ERROR,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EvalOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EvalOutcome([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009823`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EvalSummary {
    #[serde(rename = "rules_failed", default)]
    pub rules_failed: Optional<FiniteNumber>,
    #[serde(rename = "rules_passed", default)]
    pub rules_passed: Optional<FiniteNumber>,
    #[serde(rename = "total_rules", default)]
    pub total_rules: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EvalSummary {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["rules_failed", "rules_passed", "total_rules"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.rules_failed.is_unset() {
            map.serialize_entry("rules_failed", &self.rules_failed)?;
        }
        if !self.rules_passed.is_unset() {
            map.serialize_entry("rules_passed", &self.rules_passed)?;
        }
        if !self.total_rules.is_unset() {
            map.serialize_entry("total_rules", &self.total_rules)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EvalSummary {
    pub fn builder() -> EvalSummaryBuilder {
        EvalSummaryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009823";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct EvalSummaryBuilder {
    rules_failed: Optional<FiniteNumber>,
    rules_passed: Optional<FiniteNumber>,
    total_rules: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl EvalSummaryBuilder {
    pub fn rules_failed(mut self, value: Optional<FiniteNumber>) -> Self {
        self.rules_failed = value;
        self
    }
    pub fn rules_passed(mut self, value: Optional<FiniteNumber>) -> Self {
        self.rules_passed = value;
        self
    }
    pub fn total_rules(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_rules = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EvalSummary> {
        Ok(EvalSummary {
            rules_failed: self.rules_failed,
            rules_passed: self.rules_passed,
            total_rules: self.total_rules,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<EvalSummary> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        EvalSummary::parse(value, mode)
    }
}
impl fmt::Debug for EvalSummaryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EvalSummaryBuilder([REDACTED])")
    }
}
impl fmt::Debug for EvalSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EvalSummary([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009992`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FileList {
    #[serde(rename = "pagination")]
    pub pagination: ModelSecurityPagination,
    #[serde(rename = "files")]
    pub files: Vec<FileResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FileList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "files"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("files", &self.files)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FileList {
    pub fn builder() -> FileListBuilder {
        FileListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009992";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct FileListBuilder {
    pagination: Option<ModelSecurityPagination>,
    files: Option<Vec<FileResponse>>,
    extensions: Extensions<JsonValue>,
}
impl FileListBuilder {
    pub fn pagination(mut self, value: ModelSecurityPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn files(mut self, value: Vec<FileResponse>) -> Self {
        self.files = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FileList> {
        Ok(FileList {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            files: self
                .files
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<FileList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        FileList::parse(value, mode)
    }
}
impl fmt::Debug for FileListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileListBuilder([REDACTED])")
    }
}
impl fmt::Debug for FileList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009971`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FileResponse {
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "path")]
    pub path: String,
    #[serde(rename = "parent_path")]
    pub parent_path: String,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "result")]
    pub result: String,
    #[serde(rename = "model_version_uuid")]
    pub model_version_uuid: String,
    #[serde(rename = "blob_id", default)]
    pub blob_id: Patch<String>,
    #[serde(rename = "formats", default)]
    pub formats: Patch<Vec<String>>,
    #[serde(rename = "scan_uuid", default)]
    pub scan_uuid: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FileResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "uuid",
            "tsg_id",
            "created_at",
            "updated_at",
            "path",
            "parent_path",
            "type",
            "result",
            "model_version_uuid",
            "blob_id",
            "formats",
            "scan_uuid",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("path", &self.path)?;
        map.serialize_entry("parent_path", &self.parent_path)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("result", &self.result)?;
        map.serialize_entry("model_version_uuid", &self.model_version_uuid)?;
        if !self.blob_id.is_unset() {
            map.serialize_entry("blob_id", &self.blob_id)?;
        }
        if !self.formats.is_unset() {
            map.serialize_entry("formats", &self.formats)?;
        }
        if !self.scan_uuid.is_unset() {
            map.serialize_entry("scan_uuid", &self.scan_uuid)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FileResponse {
    pub fn builder() -> FileResponseBuilder {
        FileResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009971";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct FileResponseBuilder {
    uuid: Option<String>,
    tsg_id: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    path: Option<String>,
    parent_path: Option<String>,
    r#type: Option<String>,
    result: Option<String>,
    model_version_uuid: Option<String>,
    blob_id: Patch<String>,
    formats: Patch<Vec<String>>,
    scan_uuid: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl FileResponseBuilder {
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn path(mut self, value: String) -> Self {
        self.path = Some(value);
        self
    }
    pub fn parent_path(mut self, value: String) -> Self {
        self.parent_path = Some(value);
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn result(mut self, value: String) -> Self {
        self.result = Some(value);
        self
    }
    pub fn model_version_uuid(mut self, value: String) -> Self {
        self.model_version_uuid = Some(value);
        self
    }
    pub fn blob_id(mut self, value: Patch<String>) -> Self {
        self.blob_id = value;
        self
    }
    pub fn formats(mut self, value: Patch<Vec<String>>) -> Self {
        self.formats = value;
        self
    }
    pub fn scan_uuid(mut self, value: Patch<String>) -> Self {
        self.scan_uuid = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FileResponse> {
        Ok(FileResponse {
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            path: self
                .path
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parent_path: self
                .parent_path
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            result: self
                .result
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_version_uuid: self
                .model_version_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            blob_id: self.blob_id,
            formats: self.formats,
            scan_uuid: self.scan_uuid,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<FileResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        FileResponse::parse(value, mode)
    }
}
impl fmt::Debug for FileResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for FileResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009847`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FileScanData {
    #[serde(rename = "sha256", default)]
    pub sha256: Patch<String>,
    #[serde(rename = "size_bytes", default)]
    pub size_bytes: Patch<FiniteNumber>,
    #[serde(rename = "file_path")]
    pub file_path: String,
    #[serde(rename = "modelscan_status")]
    pub modelscan_status: FileScanDataModelscanStatus,
    #[serde(rename = "blob_id")]
    pub blob_id: String,
    #[serde(rename = "error_message", default)]
    pub error_message: Patch<String>,
    #[serde(rename = "formats", default)]
    pub formats: Patch<Vec<String>>,
    #[serde(rename = "issues_detected", default)]
    pub issues_detected: Patch<Vec<ModelScanIssue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FileScanData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "sha256",
            "size_bytes",
            "file_path",
            "modelscan_status",
            "blob_id",
            "error_message",
            "formats",
            "issues_detected",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.sha256.is_unset() {
            map.serialize_entry("sha256", &self.sha256)?;
        }
        if !self.size_bytes.is_unset() {
            map.serialize_entry("size_bytes", &self.size_bytes)?;
        }
        map.serialize_entry("file_path", &self.file_path)?;
        map.serialize_entry("modelscan_status", &self.modelscan_status)?;
        map.serialize_entry("blob_id", &self.blob_id)?;
        if !self.error_message.is_unset() {
            map.serialize_entry("error_message", &self.error_message)?;
        }
        if !self.formats.is_unset() {
            map.serialize_entry("formats", &self.formats)?;
        }
        if !self.issues_detected.is_unset() {
            map.serialize_entry("issues_detected", &self.issues_detected)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FileScanData {
    pub fn builder() -> FileScanDataBuilder {
        FileScanDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009847";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct FileScanDataBuilder {
    sha256: Patch<String>,
    size_bytes: Patch<FiniteNumber>,
    file_path: Option<String>,
    modelscan_status: Option<FileScanDataModelscanStatus>,
    blob_id: Option<String>,
    error_message: Patch<String>,
    formats: Patch<Vec<String>>,
    issues_detected: Patch<Vec<ModelScanIssue>>,
    extensions: Extensions<JsonValue>,
}
impl FileScanDataBuilder {
    pub fn sha256(mut self, value: Patch<String>) -> Self {
        self.sha256 = value;
        self
    }
    pub fn size_bytes(mut self, value: Patch<FiniteNumber>) -> Self {
        self.size_bytes = value;
        self
    }
    pub fn file_path(mut self, value: String) -> Self {
        self.file_path = Some(value);
        self
    }
    pub fn modelscan_status(mut self, value: FileScanDataModelscanStatus) -> Self {
        self.modelscan_status = Some(value);
        self
    }
    pub fn blob_id(mut self, value: String) -> Self {
        self.blob_id = Some(value);
        self
    }
    pub fn error_message(mut self, value: Patch<String>) -> Self {
        self.error_message = value;
        self
    }
    pub fn formats(mut self, value: Patch<Vec<String>>) -> Self {
        self.formats = value;
        self
    }
    pub fn issues_detected(mut self, value: Patch<Vec<ModelScanIssue>>) -> Self {
        self.issues_detected = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FileScanData> {
        Ok(FileScanData {
            sha256: self.sha256,
            size_bytes: self.size_bytes,
            file_path: self
                .file_path
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            modelscan_status: self
                .modelscan_status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            blob_id: self
                .blob_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            error_message: self.error_message,
            formats: self.formats,
            issues_detected: self.issues_detected,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<FileScanData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        FileScanData::parse(value, mode)
    }
}
impl fmt::Debug for FileScanDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileScanDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for FileScanData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileScanData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009856`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileScanDataModelscanStatus {
    SCANNED,
    SKIPPED,
    ERROR,
    Unknown(String),
}
impl FileScanDataModelscanStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::SCANNED => "SCANNED",
            Self::SKIPPED => "SKIPPED",
            Self::ERROR => "ERROR",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for FileScanDataModelscanStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for FileScanDataModelscanStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "SCANNED" => Self::SCANNED,
            "SKIPPED" => Self::SKIPPED,
            "ERROR" => Self::ERROR,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for FileScanDataModelscanStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileScanDataModelscanStatus([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileScanResult {
    SKIPPED,
    SUCCESS,
    ERROR,
    FAILED,
    Unknown(String),
}
impl FileScanResult {
    pub fn as_str(&self) -> &str {
        match self {
            Self::SKIPPED => "SKIPPED",
            Self::SUCCESS => "SUCCESS",
            Self::ERROR => "ERROR",
            Self::FAILED => "FAILED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for FileScanResult {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for FileScanResult {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "SKIPPED" => Self::SKIPPED,
            "SUCCESS" => Self::SUCCESS,
            "ERROR" => Self::ERROR,
            "FAILED" => Self::FAILED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for FileScanResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileScanResult([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileType {
    DIRECTORY,
    FILE,
    Unknown(String),
}
impl FileType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DIRECTORY => "DIRECTORY",
            Self::FILE => "FILE",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for FileType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for FileType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "DIRECTORY" => Self::DIRECTORY,
            "FILE" => Self::FILE,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for FileType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009806`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Label {
    #[serde(rename = "key")]
    pub key: String,
    #[serde(rename = "value")]
    pub value: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Label {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["key", "value"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("key", &self.key)?;
        map.serialize_entry("value", &self.value)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Label {
    pub fn builder() -> LabelBuilder {
        LabelBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009806";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct LabelBuilder {
    key: Option<String>,
    value: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl LabelBuilder {
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }
    pub fn value(mut self, value: String) -> Self {
        self.value = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Label> {
        Ok(Label {
            key: self
                .key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<Label> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        Label::parse(value, mode)
    }
}
impl fmt::Debug for LabelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelBuilder([REDACTED])")
    }
}
impl fmt::Debug for Label {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Label([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009673`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LabelCondition {
    #[serde(rename = "type")]
    pub r#type: LabelConditionType,
    #[serde(rename = "key")]
    pub key: String,
    #[serde(rename = "operator")]
    pub operator: LabelConditionOperator,
    #[serde(rename = "value", default)]
    pub value: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LabelCondition {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "key", "operator", "value"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("key", &self.key)?;
        map.serialize_entry("operator", &self.operator)?;
        if !self.value.is_unset() {
            map.serialize_entry("value", &self.value)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LabelCondition {
    pub fn builder() -> LabelConditionBuilder {
        LabelConditionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009673";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct LabelConditionBuilder {
    r#type: Option<LabelConditionType>,
    key: Option<String>,
    operator: Option<LabelConditionOperator>,
    value: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl LabelConditionBuilder {
    pub fn r#type(mut self, value: LabelConditionType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }
    pub fn operator(mut self, value: LabelConditionOperator) -> Self {
        self.operator = Some(value);
        self
    }
    pub fn value(mut self, value: Patch<String>) -> Self {
        self.value = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LabelCondition> {
        Ok(LabelCondition {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            key: self
                .key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            operator: self
                .operator
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value: self.value,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<LabelCondition> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        LabelCondition::parse(value, mode)
    }
}
impl fmt::Debug for LabelConditionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelConditionBuilder([REDACTED])")
    }
}
impl fmt::Debug for LabelCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelCondition([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009677`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LabelConditionOperator {
    Equals,
    NotEquals,
    Exists,
    NotExists,
    Unknown(String),
}
impl LabelConditionOperator {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Equals => "equals",
            Self::NotEquals => "not_equals",
            Self::Exists => "exists",
            Self::NotExists => "not_exists",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for LabelConditionOperator {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for LabelConditionOperator {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "equals" => Self::Equals,
            "not_equals" => Self::NotEquals,
            "exists" => Self::Exists,
            "not_exists" => Self::NotExists,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for LabelConditionOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelConditionOperator([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009675`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LabelConditionType {
    Label,
}
impl LabelConditionType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Label => "label",
        }
    }
}
impl Serialize for LabelConditionType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for LabelConditionType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "label" => Ok(Self::Label),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for LabelConditionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelConditionType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009815`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LabelKeyList {
    #[serde(rename = "pagination")]
    pub pagination: ModelSecurityPagination,
    #[serde(rename = "keys")]
    pub keys: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LabelKeyList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "keys"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("keys", &self.keys)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LabelKeyList {
    pub fn builder() -> LabelKeyListBuilder {
        LabelKeyListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009815";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct LabelKeyListBuilder {
    pagination: Option<ModelSecurityPagination>,
    keys: Option<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl LabelKeyListBuilder {
    pub fn pagination(mut self, value: ModelSecurityPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn keys(mut self, value: Vec<String>) -> Self {
        self.keys = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LabelKeyList> {
        Ok(LabelKeyList {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            keys: self
                .keys
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<LabelKeyList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        LabelKeyList::parse(value, mode)
    }
}
impl fmt::Debug for LabelKeyListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelKeyListBuilder([REDACTED])")
    }
}
impl fmt::Debug for LabelKeyList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelKeyList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009819`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LabelValueList {
    #[serde(rename = "pagination")]
    pub pagination: ModelSecurityPagination,
    #[serde(rename = "values")]
    pub values: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LabelValueList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "values"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("values", &self.values)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LabelValueList {
    pub fn builder() -> LabelValueListBuilder {
        LabelValueListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009819";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct LabelValueListBuilder {
    pagination: Option<ModelSecurityPagination>,
    values: Option<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl LabelValueListBuilder {
    pub fn pagination(mut self, value: ModelSecurityPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn values(mut self, value: Vec<String>) -> Self {
        self.values = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LabelValueList> {
        Ok(LabelValueList {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            values: self
                .values
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<LabelValueList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        LabelValueList::parse(value, mode)
    }
}
impl fmt::Debug for LabelValueListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelValueListBuilder([REDACTED])")
    }
}
impl fmt::Debug for LabelValueList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelValueList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009810`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LabelsCreateRequest {
    #[serde(rename = "labels")]
    pub labels: Vec<Label>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LabelsCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["labels"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("labels", &self.labels)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LabelsCreateRequest {
    pub fn builder() -> LabelsCreateRequestBuilder {
        LabelsCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009810";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct LabelsCreateRequestBuilder {
    labels: Option<Vec<Label>>,
    extensions: Extensions<JsonValue>,
}
impl LabelsCreateRequestBuilder {
    pub fn labels(mut self, value: Vec<Label>) -> Self {
        self.labels = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LabelsCreateRequest> {
        Ok(LabelsCreateRequest {
            labels: self
                .labels
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<LabelsCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        LabelsCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for LabelsCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelsCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for LabelsCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelsCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009813`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LabelsResponse {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LabelsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LabelsResponse {
    pub fn builder() -> LabelsResponseBuilder {
        LabelsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009813";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct LabelsResponseBuilder {
    extensions: Extensions<JsonValue>,
}
impl LabelsResponseBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LabelsResponse> {
        Ok(LabelsResponse {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<LabelsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        LabelsResponse::parse(value, mode)
    }
}
impl fmt::Debug for LabelsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for LabelsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009772`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListCustomRuleSecurityGroupsResponse {
    #[serde(rename = "pagination")]
    pub pagination: ModelSecurityPagination,
    #[serde(rename = "security_groups")]
    pub security_groups: Vec<CustomRuleSecurityGroup>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListCustomRuleSecurityGroupsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "security_groups"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("security_groups", &self.security_groups)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListCustomRuleSecurityGroupsResponse {
    pub fn builder() -> ListCustomRuleSecurityGroupsResponseBuilder {
        ListCustomRuleSecurityGroupsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009772";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListCustomRuleSecurityGroupsResponseBuilder {
    pagination: Option<ModelSecurityPagination>,
    security_groups: Option<Vec<CustomRuleSecurityGroup>>,
    extensions: Extensions<JsonValue>,
}
impl ListCustomRuleSecurityGroupsResponseBuilder {
    pub fn pagination(mut self, value: ModelSecurityPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn security_groups(mut self, value: Vec<CustomRuleSecurityGroup>) -> Self {
        self.security_groups = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListCustomRuleSecurityGroupsResponse> {
        Ok(ListCustomRuleSecurityGroupsResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            security_groups: self
                .security_groups
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListCustomRuleSecurityGroupsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListCustomRuleSecurityGroupsResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListCustomRuleSecurityGroupsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListCustomRuleSecurityGroupsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListCustomRuleSecurityGroupsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListCustomRuleSecurityGroupsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009758`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListCustomRulesResponse {
    #[serde(rename = "pagination")]
    pub pagination: ModelSecurityPagination,
    #[serde(rename = "custom_rules")]
    pub custom_rules: Vec<CustomRuleListItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListCustomRulesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "custom_rules"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("custom_rules", &self.custom_rules)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListCustomRulesResponse {
    pub fn builder() -> ListCustomRulesResponseBuilder {
        ListCustomRulesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009758";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListCustomRulesResponseBuilder {
    pagination: Option<ModelSecurityPagination>,
    custom_rules: Option<Vec<CustomRuleListItem>>,
    extensions: Extensions<JsonValue>,
}
impl ListCustomRulesResponseBuilder {
    pub fn pagination(mut self, value: ModelSecurityPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn custom_rules(mut self, value: Vec<CustomRuleListItem>) -> Self {
        self.custom_rules = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListCustomRulesResponse> {
        Ok(ListCustomRulesResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            custom_rules: self
                .custom_rules
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListCustomRulesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListCustomRulesResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListCustomRulesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListCustomRulesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListCustomRulesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListCustomRulesResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010292`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListModelSecurityGroupsResponse {
    #[serde(rename = "pagination")]
    pub pagination: ModelSecurityPagination,
    #[serde(rename = "security_groups")]
    pub security_groups: Vec<ModelSecurityGroupResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListModelSecurityGroupsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "security_groups"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("security_groups", &self.security_groups)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListModelSecurityGroupsResponse {
    pub fn builder() -> ListModelSecurityGroupsResponseBuilder {
        ListModelSecurityGroupsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010292";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListModelSecurityGroupsResponseBuilder {
    pagination: Option<ModelSecurityPagination>,
    security_groups: Option<Vec<ModelSecurityGroupResponse>>,
    extensions: Extensions<JsonValue>,
}
impl ListModelSecurityGroupsResponseBuilder {
    pub fn pagination(mut self, value: ModelSecurityPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn security_groups(mut self, value: Vec<ModelSecurityGroupResponse>) -> Self {
        self.security_groups = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListModelSecurityGroupsResponse> {
        Ok(ListModelSecurityGroupsResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            security_groups: self
                .security_groups
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListModelSecurityGroupsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListModelSecurityGroupsResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListModelSecurityGroupsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListModelSecurityGroupsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListModelSecurityGroupsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListModelSecurityGroupsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010258`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListModelSecurityRuleInstancesResponse {
    #[serde(rename = "pagination")]
    pub pagination: ModelSecurityPagination,
    #[serde(rename = "rule_instances")]
    pub rule_instances: Vec<ModelSecurityRuleInstanceResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListModelSecurityRuleInstancesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "rule_instances"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("rule_instances", &self.rule_instances)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListModelSecurityRuleInstancesResponse {
    pub fn builder() -> ListModelSecurityRuleInstancesResponseBuilder {
        ListModelSecurityRuleInstancesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010258";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListModelSecurityRuleInstancesResponseBuilder {
    pagination: Option<ModelSecurityPagination>,
    rule_instances: Option<Vec<ModelSecurityRuleInstanceResponse>>,
    extensions: Extensions<JsonValue>,
}
impl ListModelSecurityRuleInstancesResponseBuilder {
    pub fn pagination(mut self, value: ModelSecurityPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn rule_instances(mut self, value: Vec<ModelSecurityRuleInstanceResponse>) -> Self {
        self.rule_instances = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListModelSecurityRuleInstancesResponse> {
        Ok(ListModelSecurityRuleInstancesResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_instances: self
                .rule_instances
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListModelSecurityRuleInstancesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListModelSecurityRuleInstancesResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListModelSecurityRuleInstancesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListModelSecurityRuleInstancesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListModelSecurityRuleInstancesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListModelSecurityRuleInstancesResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010203`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListModelSecurityRulesResponse {
    #[serde(rename = "pagination")]
    pub pagination: ModelSecurityPagination,
    #[serde(rename = "rules")]
    pub rules: Vec<ModelSecurityRuleResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListModelSecurityRulesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "rules"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("rules", &self.rules)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListModelSecurityRulesResponse {
    pub fn builder() -> ListModelSecurityRulesResponseBuilder {
        ListModelSecurityRulesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010203";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListModelSecurityRulesResponseBuilder {
    pagination: Option<ModelSecurityPagination>,
    rules: Option<Vec<ModelSecurityRuleResponse>>,
    extensions: Extensions<JsonValue>,
}
impl ListModelSecurityRulesResponseBuilder {
    pub fn pagination(mut self, value: ModelSecurityPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn rules(mut self, value: Vec<ModelSecurityRuleResponse>) -> Self {
        self.rules = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListModelSecurityRulesResponse> {
        Ok(ListModelSecurityRulesResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rules: self
                .rules
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListModelSecurityRulesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListModelSecurityRulesResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListModelSecurityRulesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListModelSecurityRulesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListModelSecurityRulesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListModelSecurityRulesResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010028`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelList {
    #[serde(rename = "pagination")]
    pub pagination: ModelSecurityPagination,
    #[serde(rename = "models")]
    pub models: Vec<ModelResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "models"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("models", &self.models)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelList {
    pub fn builder() -> ModelListBuilder {
        ModelListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010028";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelListBuilder {
    pagination: Option<ModelSecurityPagination>,
    models: Option<Vec<ModelResponse>>,
    extensions: Extensions<JsonValue>,
}
impl ModelListBuilder {
    pub fn pagination(mut self, value: ModelSecurityPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn models(mut self, value: Vec<ModelResponse>) -> Self {
        self.models = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelList> {
        Ok(ModelList {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            models: self
                .models
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ModelList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelList::parse(value, mode)
    }
}
impl fmt::Debug for ModelListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelListBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009834`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelScanIssue {
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "source")]
    pub source: String,
    #[serde(rename = "threat", default)]
    pub threat: Patch<ModelScanIssueThreat>,
    #[serde(rename = "module", default)]
    pub module: Patch<String>,
    #[serde(rename = "operator", default)]
    pub operator: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelScanIssue {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "source", "threat", "module", "operator"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("source", &self.source)?;
        if !self.threat.is_unset() {
            map.serialize_entry("threat", &self.threat)?;
        }
        if !self.module.is_unset() {
            map.serialize_entry("module", &self.module)?;
        }
        if !self.operator.is_unset() {
            map.serialize_entry("operator", &self.operator)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelScanIssue {
    pub fn builder() -> ModelScanIssueBuilder {
        ModelScanIssueBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009834";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelScanIssueBuilder {
    description: Option<String>,
    source: Option<String>,
    threat: Patch<ModelScanIssueThreat>,
    module: Patch<String>,
    operator: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ModelScanIssueBuilder {
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn source(mut self, value: String) -> Self {
        self.source = Some(value);
        self
    }
    pub fn threat(mut self, value: Patch<ModelScanIssueThreat>) -> Self {
        self.threat = value;
        self
    }
    pub fn module(mut self, value: Patch<String>) -> Self {
        self.module = value;
        self
    }
    pub fn operator(mut self, value: Patch<String>) -> Self {
        self.operator = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelScanIssue> {
        Ok(ModelScanIssue {
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source: self
                .source
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            threat: self.threat,
            module: self.module,
            operator: self.operator,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ModelScanIssue> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelScanIssue::parse(value, mode)
    }
}
impl fmt::Debug for ModelScanIssueBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelScanIssueBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelScanIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelScanIssue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009840`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ModelScanIssueThreat {
    PAITARV100,
    PAITGGUF100,
    PAITGGUF101,
    PAITKERAS100,
    PAITKERAS101,
    PAITKERAS102,
    PAITJOBLIB100,
    PAITJOBLIB101,
    PAITPKL100,
    PAITPKL101,
    PAITPYTCH100,
    PAITPYTCH101,
    PAITEXDIR100,
    PAITEXDIR101,
    PAITONNX200,
    PAITTF200,
    PAITLMAFL300,
    PAITLITERT300,
    PAITLITERT301,
    PAITLITERT302,
    PAITKERAS300,
    PAITKERAS301,
    PAITTCHST300,
    PAITTCHST301,
    PAITTF300,
    PAITTF301,
    PAITTF302,
    PAITTMT300,
    PAITTMT301,
    UNAPPROVEDFORMATS,
    Unknown(String),
}
impl ModelScanIssueThreat {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PAITARV100 => "PAIT-ARV-100",
            Self::PAITGGUF100 => "PAIT-GGUF-100",
            Self::PAITGGUF101 => "PAIT-GGUF-101",
            Self::PAITKERAS100 => "PAIT-KERAS-100",
            Self::PAITKERAS101 => "PAIT-KERAS-101",
            Self::PAITKERAS102 => "PAIT-KERAS-102",
            Self::PAITJOBLIB100 => "PAIT-JOBLIB-100",
            Self::PAITJOBLIB101 => "PAIT-JOBLIB-101",
            Self::PAITPKL100 => "PAIT-PKL-100",
            Self::PAITPKL101 => "PAIT-PKL-101",
            Self::PAITPYTCH100 => "PAIT-PYTCH-100",
            Self::PAITPYTCH101 => "PAIT-PYTCH-101",
            Self::PAITEXDIR100 => "PAIT-EXDIR-100",
            Self::PAITEXDIR101 => "PAIT-EXDIR-101",
            Self::PAITONNX200 => "PAIT-ONNX-200",
            Self::PAITTF200 => "PAIT-TF-200",
            Self::PAITLMAFL300 => "PAIT-LMAFL-300",
            Self::PAITLITERT300 => "PAIT-LITERT-300",
            Self::PAITLITERT301 => "PAIT-LITERT-301",
            Self::PAITLITERT302 => "PAIT-LITERT-302",
            Self::PAITKERAS300 => "PAIT-KERAS-300",
            Self::PAITKERAS301 => "PAIT-KERAS-301",
            Self::PAITTCHST300 => "PAIT-TCHST-300",
            Self::PAITTCHST301 => "PAIT-TCHST-301",
            Self::PAITTF300 => "PAIT-TF-300",
            Self::PAITTF301 => "PAIT-TF-301",
            Self::PAITTF302 => "PAIT-TF-302",
            Self::PAITTMT300 => "PAIT-TMT-300",
            Self::PAITTMT301 => "PAIT-TMT-301",
            Self::UNAPPROVEDFORMATS => "UNAPPROVED_FORMATS",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ModelScanIssueThreat {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ModelScanIssueThreat {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "PAIT-ARV-100" => Self::PAITARV100,
            "PAIT-GGUF-100" => Self::PAITGGUF100,
            "PAIT-GGUF-101" => Self::PAITGGUF101,
            "PAIT-KERAS-100" => Self::PAITKERAS100,
            "PAIT-KERAS-101" => Self::PAITKERAS101,
            "PAIT-KERAS-102" => Self::PAITKERAS102,
            "PAIT-JOBLIB-100" => Self::PAITJOBLIB100,
            "PAIT-JOBLIB-101" => Self::PAITJOBLIB101,
            "PAIT-PKL-100" => Self::PAITPKL100,
            "PAIT-PKL-101" => Self::PAITPKL101,
            "PAIT-PYTCH-100" => Self::PAITPYTCH100,
            "PAIT-PYTCH-101" => Self::PAITPYTCH101,
            "PAIT-EXDIR-100" => Self::PAITEXDIR100,
            "PAIT-EXDIR-101" => Self::PAITEXDIR101,
            "PAIT-ONNX-200" => Self::PAITONNX200,
            "PAIT-TF-200" => Self::PAITTF200,
            "PAIT-LMAFL-300" => Self::PAITLMAFL300,
            "PAIT-LITERT-300" => Self::PAITLITERT300,
            "PAIT-LITERT-301" => Self::PAITLITERT301,
            "PAIT-LITERT-302" => Self::PAITLITERT302,
            "PAIT-KERAS-300" => Self::PAITKERAS300,
            "PAIT-KERAS-301" => Self::PAITKERAS301,
            "PAIT-TCHST-300" => Self::PAITTCHST300,
            "PAIT-TCHST-301" => Self::PAITTCHST301,
            "PAIT-TF-300" => Self::PAITTF300,
            "PAIT-TF-301" => Self::PAITTF301,
            "PAIT-TF-302" => Self::PAITTF302,
            "PAIT-TMT-300" => Self::PAITTMT300,
            "PAIT-TMT-301" => Self::PAITTMT301,
            "UNAPPROVED_FORMATS" => Self::UNAPPROVEDFORMATS,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ModelScanIssueThreat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelScanIssueThreat([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ModelScanStatus {
    SCANNED,
    SKIPPED,
    ERROR,
    Unknown(String),
}
impl ModelScanStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::SCANNED => "SCANNED",
            Self::SKIPPED => "SKIPPED",
            Self::ERROR => "ERROR",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ModelScanStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ModelScanStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "SCANNED" => Self::SCANNED,
            "SKIPPED" => Self::SKIPPED,
            "ERROR" => Self::ERROR,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ModelScanStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelScanStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010261`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelSecurityGroupCreateRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "source_type")]
    pub source_type: ModelSecurityGroupCreateRequestSourceType,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "rule_configurations", default)]
    pub rule_configurations: Optional<TypedMap<RuleConfiguration>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelSecurityGroupCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "source_type", "description", "rule_configurations"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("source_type", &self.source_type)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.rule_configurations.is_unset() {
            map.serialize_entry("rule_configurations", &self.rule_configurations)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelSecurityGroupCreateRequest {
    pub fn builder() -> ModelSecurityGroupCreateRequestBuilder {
        ModelSecurityGroupCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010261";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelSecurityGroupCreateRequestBuilder {
    name: Option<String>,
    source_type: Option<ModelSecurityGroupCreateRequestSourceType>,
    description: Optional<String>,
    rule_configurations: Optional<TypedMap<RuleConfiguration>>,
    extensions: Extensions<JsonValue>,
}
impl ModelSecurityGroupCreateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn source_type(mut self, value: ModelSecurityGroupCreateRequestSourceType) -> Self {
        self.source_type = Some(value);
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn rule_configurations(mut self, value: Optional<TypedMap<RuleConfiguration>>) -> Self {
        self.rule_configurations = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelSecurityGroupCreateRequest> {
        Ok(ModelSecurityGroupCreateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source_type: self
                .source_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            rule_configurations: self.rule_configurations,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelSecurityGroupCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelSecurityGroupCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for ModelSecurityGroupCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelSecurityGroupCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010264`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ModelSecurityGroupCreateRequestSourceType {
    LOCAL,
    HUGGINGFACE,
    S3,
    GCS,
    AZURE,
    ARTIFACTORY,
    GITLAB,
    ALL,
    Unknown(String),
}
impl ModelSecurityGroupCreateRequestSourceType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::LOCAL => "LOCAL",
            Self::HUGGINGFACE => "HUGGING_FACE",
            Self::S3 => "S3",
            Self::GCS => "GCS",
            Self::AZURE => "AZURE",
            Self::ARTIFACTORY => "ARTIFACTORY",
            Self::GITLAB => "GITLAB",
            Self::ALL => "ALL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ModelSecurityGroupCreateRequestSourceType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ModelSecurityGroupCreateRequestSourceType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "LOCAL" => Self::LOCAL,
            "HUGGING_FACE" => Self::HUGGINGFACE,
            "S3" => Self::S3,
            "GCS" => Self::GCS,
            "AZURE" => Self::AZURE,
            "ARTIFACTORY" => Self::ARTIFACTORY,
            "GITLAB" => Self::GITLAB,
            "ALL" => Self::ALL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ModelSecurityGroupCreateRequestSourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupCreateRequestSourceType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010271`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct ModelSecurityGroupResponse {
    pub enabled_rule_count: Optional<FiniteNumber>,
    pub uuid: String,
    pub tsg_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub name: String,
    pub description: String,
    pub source_type: String,
    pub state: String,
    pub is_tombstone: bool,
    pub artifact_type: Optional<super::model_security_management::SupplyChainArtifactType>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for ModelSecurityGroupResponse {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut artifact_type: Optional<super::model_security_management::SupplyChainArtifactType> =
            Default::default();
        if let Some(value) = raw.remove("artifact_type") {
            match crate::json_decode::from_value::<
                Optional<super::model_security_management::SupplyChainArtifactType>,
            >(value.clone())
            {
                Ok(value) => artifact_type = value,
                Err(_) => {
                    raw.insert("artifact_type".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "enabled_rule_count", default)]
            enabled_rule_count: Optional<FiniteNumber>,
            #[serde(rename = "uuid")]
            uuid: String,
            #[serde(rename = "tsg_id")]
            tsg_id: String,
            #[serde(rename = "created_at")]
            created_at: String,
            #[serde(rename = "updated_at")]
            updated_at: String,
            #[serde(rename = "name")]
            name: String,
            #[serde(rename = "description")]
            description: String,
            #[serde(rename = "source_type")]
            source_type: String,
            #[serde(rename = "state")]
            state: String,
            #[serde(rename = "is_tombstone")]
            is_tombstone: bool,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            enabled_rule_count: baseline.enabled_rule_count,
            uuid: baseline.uuid,
            tsg_id: baseline.tsg_id,
            created_at: baseline.created_at,
            updated_at: baseline.updated_at,
            name: baseline.name,
            description: baseline.description,
            source_type: baseline.source_type,
            state: baseline.state,
            is_tombstone: baseline.is_tombstone,
            artifact_type,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for ModelSecurityGroupResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "enabled_rule_count",
            "uuid",
            "tsg_id",
            "created_at",
            "updated_at",
            "name",
            "description",
            "source_type",
            "state",
            "is_tombstone",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.enabled_rule_count.is_unset() {
            map.serialize_entry("enabled_rule_count", &self.enabled_rule_count)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("source_type", &self.source_type)?;
        map.serialize_entry("state", &self.state)?;
        map.serialize_entry("is_tombstone", &self.is_tombstone)?;
        if !self.artifact_type.is_unset() {
            map.serialize_entry("artifact_type", &self.artifact_type)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "artifact_type" && !self.artifact_type.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelSecurityGroupResponse {
    pub fn builder() -> ModelSecurityGroupResponseBuilder {
        ModelSecurityGroupResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010271";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelSecurityGroupResponseBuilder {
    enabled_rule_count: Optional<FiniteNumber>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    name: Option<String>,
    description: Option<String>,
    source_type: Option<String>,
    state: Option<String>,
    is_tombstone: Option<bool>,
    artifact_type: Optional<super::model_security_management::SupplyChainArtifactType>,
    extensions: Extensions<JsonValue>,
}
impl ModelSecurityGroupResponseBuilder {
    pub fn enabled_rule_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.enabled_rule_count = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn source_type(mut self, value: String) -> Self {
        self.source_type = Some(value);
        self
    }
    pub fn state(mut self, value: String) -> Self {
        self.state = Some(value);
        self
    }
    pub fn is_tombstone(mut self, value: bool) -> Self {
        self.is_tombstone = Some(value);
        self
    }
    pub fn artifact_type(
        mut self,
        value: Optional<super::model_security_management::SupplyChainArtifactType>,
    ) -> Self {
        self.artifact_type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelSecurityGroupResponse> {
        Ok(ModelSecurityGroupResponse {
            enabled_rule_count: self.enabled_rule_count,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source_type: self
                .source_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            state: self
                .state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_tombstone: self
                .is_tombstone
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            artifact_type: self.artifact_type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelSecurityGroupResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelSecurityGroupResponse::parse(value, mode)
    }
}
impl fmt::Debug for ModelSecurityGroupResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelSecurityGroupResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupResponse([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ModelSecurityGroupState {
    PENDING,
    ACTIVE,
    Unknown(String),
}
impl ModelSecurityGroupState {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PENDING => "PENDING",
            Self::ACTIVE => "ACTIVE",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ModelSecurityGroupState {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ModelSecurityGroupState {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "PENDING" => Self::PENDING,
            "ACTIVE" => Self::ACTIVE,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ModelSecurityGroupState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupState([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010284`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelSecurityGroupUpdateRequest {
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelSecurityGroupUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "description"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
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
impl ModelSecurityGroupUpdateRequest {
    pub fn builder() -> ModelSecurityGroupUpdateRequestBuilder {
        ModelSecurityGroupUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010284";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelSecurityGroupUpdateRequestBuilder {
    name: Patch<String>,
    description: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ModelSecurityGroupUpdateRequestBuilder {
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelSecurityGroupUpdateRequest> {
        Ok(ModelSecurityGroupUpdateRequest {
            name: self.name,
            description: self.description,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelSecurityGroupUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelSecurityGroupUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for ModelSecurityGroupUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelSecurityGroupUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009760`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelSecurityPagination {
    #[serde(rename = "total_items", default)]
    pub total_items: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelSecurityPagination {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["total_items"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.total_items.is_unset() {
            map.serialize_entry("total_items", &self.total_items)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelSecurityPagination {
    pub fn builder() -> ModelSecurityPaginationBuilder {
        ModelSecurityPaginationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009760";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelSecurityPaginationBuilder {
    total_items: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ModelSecurityPaginationBuilder {
    pub fn total_items(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_items = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelSecurityPagination> {
        Ok(ModelSecurityPagination {
            total_items: self.total_items,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelSecurityPagination> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelSecurityPagination::parse(value, mode)
    }
}
impl fmt::Debug for ModelSecurityPaginationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityPaginationBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelSecurityPagination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityPagination([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010206`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelSecurityRuleInstanceResponse {
    #[serde(rename = "created_by", default)]
    pub created_by: Patch<String>,
    #[serde(rename = "custom_rule", default)]
    pub custom_rule: Patch<ModelSecurityRuleInstanceResponseCustomRule>,
    #[serde(rename = "custom_rule_uuid", default)]
    pub custom_rule_uuid: Patch<String>,
    #[serde(rename = "updated_by", default)]
    pub updated_by: Patch<String>,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "created_at", default)]
    pub created_at: Patch<String>,
    #[serde(rename = "updated_at", default)]
    pub updated_at: Patch<String>,
    #[serde(rename = "security_group_uuid")]
    pub security_group_uuid: String,
    #[serde(rename = "security_rule_uuid", default)]
    pub security_rule_uuid: Patch<String>,
    #[serde(rename = "state")]
    pub state: String,
    #[serde(rename = "rule", default)]
    pub rule: Patch<ModelSecurityRuleResponse>,
    #[serde(rename = "field_values", default)]
    pub field_values: Optional<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelSecurityRuleInstanceResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "created_by",
            "custom_rule",
            "custom_rule_uuid",
            "updated_by",
            "uuid",
            "tsg_id",
            "created_at",
            "updated_at",
            "security_group_uuid",
            "security_rule_uuid",
            "state",
            "rule",
            "field_values",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.custom_rule.is_unset() {
            map.serialize_entry("custom_rule", &self.custom_rule)?;
        }
        if !self.custom_rule_uuid.is_unset() {
            map.serialize_entry("custom_rule_uuid", &self.custom_rule_uuid)?;
        }
        if !self.updated_by.is_unset() {
            map.serialize_entry("updated_by", &self.updated_by)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.updated_at.is_unset() {
            map.serialize_entry("updated_at", &self.updated_at)?;
        }
        map.serialize_entry("security_group_uuid", &self.security_group_uuid)?;
        if !self.security_rule_uuid.is_unset() {
            map.serialize_entry("security_rule_uuid", &self.security_rule_uuid)?;
        }
        map.serialize_entry("state", &self.state)?;
        if !self.rule.is_unset() {
            map.serialize_entry("rule", &self.rule)?;
        }
        if !self.field_values.is_unset() {
            map.serialize_entry("field_values", &self.field_values)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelSecurityRuleInstanceResponse {
    pub fn builder() -> ModelSecurityRuleInstanceResponseBuilder {
        ModelSecurityRuleInstanceResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010206";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelSecurityRuleInstanceResponseBuilder {
    created_by: Patch<String>,
    custom_rule: Patch<ModelSecurityRuleInstanceResponseCustomRule>,
    custom_rule_uuid: Patch<String>,
    updated_by: Patch<String>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    created_at: Patch<String>,
    updated_at: Patch<String>,
    security_group_uuid: Option<String>,
    security_rule_uuid: Patch<String>,
    state: Option<String>,
    rule: Patch<ModelSecurityRuleResponse>,
    field_values: Optional<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl ModelSecurityRuleInstanceResponseBuilder {
    pub fn created_by(mut self, value: Patch<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn custom_rule(
        mut self,
        value: Patch<ModelSecurityRuleInstanceResponseCustomRule>,
    ) -> Self {
        self.custom_rule = value;
        self
    }
    pub fn custom_rule_uuid(mut self, value: Patch<String>) -> Self {
        self.custom_rule_uuid = value;
        self
    }
    pub fn updated_by(mut self, value: Patch<String>) -> Self {
        self.updated_by = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn created_at(mut self, value: Patch<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn updated_at(mut self, value: Patch<String>) -> Self {
        self.updated_at = value;
        self
    }
    pub fn security_group_uuid(mut self, value: String) -> Self {
        self.security_group_uuid = Some(value);
        self
    }
    pub fn security_rule_uuid(mut self, value: Patch<String>) -> Self {
        self.security_rule_uuid = value;
        self
    }
    pub fn state(mut self, value: String) -> Self {
        self.state = Some(value);
        self
    }
    pub fn rule(mut self, value: Patch<ModelSecurityRuleResponse>) -> Self {
        self.rule = value;
        self
    }
    pub fn field_values(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.field_values = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelSecurityRuleInstanceResponse> {
        Ok(ModelSecurityRuleInstanceResponse {
            created_by: self.created_by,
            custom_rule: self.custom_rule,
            custom_rule_uuid: self.custom_rule_uuid,
            updated_by: self.updated_by,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self.created_at,
            updated_at: self.updated_at,
            security_group_uuid: self
                .security_group_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            security_rule_uuid: self.security_rule_uuid,
            state: self
                .state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule: self.rule,
            field_values: self.field_values,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelSecurityRuleInstanceResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelSecurityRuleInstanceResponse::parse(value, mode)
    }
}
impl fmt::Debug for ModelSecurityRuleInstanceResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleInstanceResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelSecurityRuleInstanceResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleInstanceResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010214`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelSecurityRuleInstanceResponseCustomRule {
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelSecurityRuleInstanceResponseCustomRule {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "name", "uuid"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("uuid", &self.uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelSecurityRuleInstanceResponseCustomRule {
    pub fn builder() -> ModelSecurityRuleInstanceResponseCustomRuleBuilder {
        ModelSecurityRuleInstanceResponseCustomRuleBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010214";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelSecurityRuleInstanceResponseCustomRuleBuilder {
    description: Option<String>,
    name: Option<String>,
    uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ModelSecurityRuleInstanceResponseCustomRuleBuilder {
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelSecurityRuleInstanceResponseCustomRule> {
        Ok(ModelSecurityRuleInstanceResponseCustomRule {
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelSecurityRuleInstanceResponseCustomRule> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelSecurityRuleInstanceResponseCustomRule::parse(value, mode)
    }
}
impl fmt::Debug for ModelSecurityRuleInstanceResponseCustomRuleBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleInstanceResponseCustomRuleBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelSecurityRuleInstanceResponseCustomRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleInstanceResponseCustomRule([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010247`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelSecurityRuleInstanceUpdateRequest {
    #[serde(rename = "security_group_uuid")]
    pub security_group_uuid: String,
    #[serde(rename = "state", default)]
    pub state: Patch<ModelSecurityRuleInstanceUpdateRequestState>,
    #[serde(rename = "field_values", default)]
    pub field_values: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelSecurityRuleInstanceUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["security_group_uuid", "state", "field_values"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("security_group_uuid", &self.security_group_uuid)?;
        if !self.state.is_unset() {
            map.serialize_entry("state", &self.state)?;
        }
        if !self.field_values.is_unset() {
            map.serialize_entry("field_values", &self.field_values)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelSecurityRuleInstanceUpdateRequest {
    pub fn builder() -> ModelSecurityRuleInstanceUpdateRequestBuilder {
        ModelSecurityRuleInstanceUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010247";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelSecurityRuleInstanceUpdateRequestBuilder {
    security_group_uuid: Option<String>,
    state: Patch<ModelSecurityRuleInstanceUpdateRequestState>,
    field_values: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl ModelSecurityRuleInstanceUpdateRequestBuilder {
    pub fn security_group_uuid(mut self, value: String) -> Self {
        self.security_group_uuid = Some(value);
        self
    }
    pub fn state(mut self, value: Patch<ModelSecurityRuleInstanceUpdateRequestState>) -> Self {
        self.state = value;
        self
    }
    pub fn field_values(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.field_values = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelSecurityRuleInstanceUpdateRequest> {
        Ok(ModelSecurityRuleInstanceUpdateRequest {
            security_group_uuid: self
                .security_group_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            state: self.state,
            field_values: self.field_values,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelSecurityRuleInstanceUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelSecurityRuleInstanceUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for ModelSecurityRuleInstanceUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleInstanceUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelSecurityRuleInstanceUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleInstanceUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010252`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ModelSecurityRuleInstanceUpdateRequestState {
    DISABLED,
    ALLOWING,
    BLOCKING,
    Unknown(String),
}
impl ModelSecurityRuleInstanceUpdateRequestState {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DISABLED => "DISABLED",
            Self::ALLOWING => "ALLOWING",
            Self::BLOCKING => "BLOCKING",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ModelSecurityRuleInstanceUpdateRequestState {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ModelSecurityRuleInstanceUpdateRequestState {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "DISABLED" => Self::DISABLED,
            "ALLOWING" => Self::ALLOWING,
            "BLOCKING" => Self::BLOCKING,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ModelSecurityRuleInstanceUpdateRequestState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleInstanceUpdateRequestState([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010183`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct ModelSecurityRuleResponse {
    pub enabled_security_group_count: Patch<FiniteNumber>,
    pub uuid: String,
    pub name: String,
    pub description: String,
    pub rule_type: String,
    pub compatible_sources: Vec<String>,
    pub default_state: String,
    pub remediation: RuleRemediation,
    pub editable_fields: Vec<RuleEditableField>,
    pub constant_values: TypedMap<JsonValue>,
    pub default_values: TypedMap<JsonValue>,
    pub analysis_type: Optional<super::model_security_management::AnalysisType>,
    pub artifact_type: Optional<super::model_security_management::SupplyChainArtifactType>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for ModelSecurityRuleResponse {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut analysis_type: Optional<super::model_security_management::AnalysisType> =
            Default::default();
        if let Some(value) = raw.remove("analysis_type") {
            match crate::json_decode::from_value::<
                Optional<super::model_security_management::AnalysisType>,
            >(value.clone())
            {
                Ok(value) => analysis_type = value,
                Err(_) => {
                    raw.insert("analysis_type".into(), value);
                }
            }
        }
        let mut artifact_type: Optional<super::model_security_management::SupplyChainArtifactType> =
            Default::default();
        if let Some(value) = raw.remove("artifact_type") {
            match crate::json_decode::from_value::<
                Optional<super::model_security_management::SupplyChainArtifactType>,
            >(value.clone())
            {
                Ok(value) => artifact_type = value,
                Err(_) => {
                    raw.insert("artifact_type".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "enabled_security_group_count", default)]
            enabled_security_group_count: Patch<FiniteNumber>,
            #[serde(rename = "uuid")]
            uuid: String,
            #[serde(rename = "name")]
            name: String,
            #[serde(rename = "description")]
            description: String,
            #[serde(rename = "rule_type")]
            rule_type: String,
            #[serde(rename = "compatible_sources")]
            compatible_sources: Vec<String>,
            #[serde(rename = "default_state")]
            default_state: String,
            #[serde(rename = "remediation")]
            remediation: RuleRemediation,
            #[serde(rename = "editable_fields", default)]
            editable_fields: Vec<RuleEditableField>,
            #[serde(rename = "constant_values", default)]
            constant_values: TypedMap<JsonValue>,
            #[serde(rename = "default_values", default)]
            default_values: TypedMap<JsonValue>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            enabled_security_group_count: baseline.enabled_security_group_count,
            uuid: baseline.uuid,
            name: baseline.name,
            description: baseline.description,
            rule_type: baseline.rule_type,
            compatible_sources: baseline.compatible_sources,
            default_state: baseline.default_state,
            remediation: baseline.remediation,
            editable_fields: baseline.editable_fields,
            constant_values: baseline.constant_values,
            default_values: baseline.default_values,
            analysis_type,
            artifact_type,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for ModelSecurityRuleResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "enabled_security_group_count",
            "uuid",
            "name",
            "description",
            "rule_type",
            "compatible_sources",
            "default_state",
            "remediation",
            "editable_fields",
            "constant_values",
            "default_values",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.enabled_security_group_count.is_unset() {
            map.serialize_entry(
                "enabled_security_group_count",
                &self.enabled_security_group_count,
            )?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("rule_type", &self.rule_type)?;
        map.serialize_entry("compatible_sources", &self.compatible_sources)?;
        map.serialize_entry("default_state", &self.default_state)?;
        map.serialize_entry("remediation", &self.remediation)?;
        map.serialize_entry("editable_fields", &self.editable_fields)?;
        map.serialize_entry("constant_values", &self.constant_values)?;
        map.serialize_entry("default_values", &self.default_values)?;
        if !self.analysis_type.is_unset() {
            map.serialize_entry("analysis_type", &self.analysis_type)?;
        }
        if !self.artifact_type.is_unset() {
            map.serialize_entry("artifact_type", &self.artifact_type)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "analysis_type" && !self.analysis_type.is_unset() {
                continue;
            }
            if key == "artifact_type" && !self.artifact_type.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelSecurityRuleResponse {
    pub fn builder() -> ModelSecurityRuleResponseBuilder {
        ModelSecurityRuleResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_adopt2612_s010183";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelSecurityRuleResponseBuilder {
    enabled_security_group_count: Patch<FiniteNumber>,
    uuid: Option<String>,
    name: Option<String>,
    description: Option<String>,
    rule_type: Option<String>,
    compatible_sources: Option<Vec<String>>,
    default_state: Option<String>,
    remediation: Option<RuleRemediation>,
    editable_fields: Option<Vec<RuleEditableField>>,
    constant_values: Option<TypedMap<JsonValue>>,
    default_values: Option<TypedMap<JsonValue>>,
    analysis_type: Optional<super::model_security_management::AnalysisType>,
    artifact_type: Optional<super::model_security_management::SupplyChainArtifactType>,
    extensions: Extensions<JsonValue>,
}
impl ModelSecurityRuleResponseBuilder {
    pub fn enabled_security_group_count(mut self, value: Patch<FiniteNumber>) -> Self {
        self.enabled_security_group_count = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn rule_type(mut self, value: String) -> Self {
        self.rule_type = Some(value);
        self
    }
    pub fn compatible_sources(mut self, value: Vec<String>) -> Self {
        self.compatible_sources = Some(value);
        self
    }
    pub fn default_state(mut self, value: String) -> Self {
        self.default_state = Some(value);
        self
    }
    pub fn remediation(mut self, value: RuleRemediation) -> Self {
        self.remediation = Some(value);
        self
    }
    pub fn editable_fields(mut self, value: Vec<RuleEditableField>) -> Self {
        self.editable_fields = Some(value);
        self
    }
    pub fn constant_values(mut self, value: TypedMap<JsonValue>) -> Self {
        self.constant_values = Some(value);
        self
    }
    pub fn default_values(mut self, value: TypedMap<JsonValue>) -> Self {
        self.default_values = Some(value);
        self
    }
    pub fn analysis_type(
        mut self,
        value: Optional<super::model_security_management::AnalysisType>,
    ) -> Self {
        self.analysis_type = value;
        self
    }
    pub fn artifact_type(
        mut self,
        value: Optional<super::model_security_management::SupplyChainArtifactType>,
    ) -> Self {
        self.artifact_type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelSecurityRuleResponse> {
        Ok(ModelSecurityRuleResponse {
            enabled_security_group_count: self.enabled_security_group_count,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_type: self
                .rule_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            compatible_sources: self
                .compatible_sources
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            default_state: self
                .default_state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            remediation: self
                .remediation
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            editable_fields: self
                .editable_fields
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            constant_values: self
                .constant_values
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            default_values: self
                .default_values
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            analysis_type: self.analysis_type,
            artifact_type: self.artifact_type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelSecurityRuleResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelSecurityRuleResponse::parse(value, mode)
    }
}
impl fmt::Debug for ModelSecurityRuleResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelSecurityRuleResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010080`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelVersionList {
    #[serde(rename = "pagination")]
    pub pagination: ModelSecurityPagination,
    #[serde(rename = "model_versions")]
    pub model_versions: Vec<ModelVersionResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelVersionList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "model_versions"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("model_versions", &self.model_versions)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelVersionList {
    pub fn builder() -> ModelVersionListBuilder {
        ModelVersionListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010080";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelVersionListBuilder {
    pagination: Option<ModelSecurityPagination>,
    model_versions: Option<Vec<ModelVersionResponse>>,
    extensions: Extensions<JsonValue>,
}
impl ModelVersionListBuilder {
    pub fn pagination(mut self, value: ModelSecurityPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn model_versions(mut self, value: Vec<ModelVersionResponse>) -> Self {
        self.model_versions = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelVersionList> {
        Ok(ModelVersionList {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_versions: self
                .model_versions
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ModelVersionList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelVersionList::parse(value, mode)
    }
}
impl fmt::Debug for ModelVersionListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelVersionListBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelVersionList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelVersionList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010031`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelVersionResponse {
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "revision")]
    pub revision: String,
    #[serde(rename = "model_uuid")]
    pub model_uuid: String,
    #[serde(rename = "fingerprint", default)]
    pub fingerprint: Patch<String>,
    #[serde(rename = "file_count", default)]
    pub file_count: Patch<FiniteNumber>,
    #[serde(rename = "license", default)]
    pub license: Patch<String>,
    #[serde(rename = "latest_scan_time", default)]
    pub latest_scan_time: Patch<String>,
    #[serde(rename = "hf_commit_sha", default)]
    pub hf_commit_sha: Patch<String>,
    #[serde(rename = "hf_commit_title", default)]
    pub hf_commit_title: Patch<String>,
    #[serde(rename = "hf_commit_authors", default)]
    pub hf_commit_authors: Patch<Vec<String>>,
    #[serde(rename = "hf_model_name", default)]
    pub hf_model_name: Patch<String>,
    #[serde(rename = "hf_organization", default)]
    pub hf_organization: Patch<String>,
    #[serde(rename = "model_formats", default)]
    pub model_formats: Patch<Vec<String>>,
    #[serde(rename = "source_types", default)]
    pub source_types: Patch<Vec<String>>,
    #[serde(rename = "last_eval_outcome", default)]
    pub last_eval_outcome: Patch<String>,
    #[serde(rename = "last_eval_summary", default)]
    pub last_eval_summary: Patch<EvalSummary>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelVersionResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "uuid",
            "tsg_id",
            "created_at",
            "updated_at",
            "revision",
            "model_uuid",
            "fingerprint",
            "file_count",
            "license",
            "latest_scan_time",
            "hf_commit_sha",
            "hf_commit_title",
            "hf_commit_authors",
            "hf_model_name",
            "hf_organization",
            "model_formats",
            "source_types",
            "last_eval_outcome",
            "last_eval_summary",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("revision", &self.revision)?;
        map.serialize_entry("model_uuid", &self.model_uuid)?;
        if !self.fingerprint.is_unset() {
            map.serialize_entry("fingerprint", &self.fingerprint)?;
        }
        if !self.file_count.is_unset() {
            map.serialize_entry("file_count", &self.file_count)?;
        }
        if !self.license.is_unset() {
            map.serialize_entry("license", &self.license)?;
        }
        if !self.latest_scan_time.is_unset() {
            map.serialize_entry("latest_scan_time", &self.latest_scan_time)?;
        }
        if !self.hf_commit_sha.is_unset() {
            map.serialize_entry("hf_commit_sha", &self.hf_commit_sha)?;
        }
        if !self.hf_commit_title.is_unset() {
            map.serialize_entry("hf_commit_title", &self.hf_commit_title)?;
        }
        if !self.hf_commit_authors.is_unset() {
            map.serialize_entry("hf_commit_authors", &self.hf_commit_authors)?;
        }
        if !self.hf_model_name.is_unset() {
            map.serialize_entry("hf_model_name", &self.hf_model_name)?;
        }
        if !self.hf_organization.is_unset() {
            map.serialize_entry("hf_organization", &self.hf_organization)?;
        }
        if !self.model_formats.is_unset() {
            map.serialize_entry("model_formats", &self.model_formats)?;
        }
        if !self.source_types.is_unset() {
            map.serialize_entry("source_types", &self.source_types)?;
        }
        if !self.last_eval_outcome.is_unset() {
            map.serialize_entry("last_eval_outcome", &self.last_eval_outcome)?;
        }
        if !self.last_eval_summary.is_unset() {
            map.serialize_entry("last_eval_summary", &self.last_eval_summary)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelVersionResponse {
    pub fn builder() -> ModelVersionResponseBuilder {
        ModelVersionResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010031";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelVersionResponseBuilder {
    uuid: Option<String>,
    tsg_id: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    revision: Option<String>,
    model_uuid: Option<String>,
    fingerprint: Patch<String>,
    file_count: Patch<FiniteNumber>,
    license: Patch<String>,
    latest_scan_time: Patch<String>,
    hf_commit_sha: Patch<String>,
    hf_commit_title: Patch<String>,
    hf_commit_authors: Patch<Vec<String>>,
    hf_model_name: Patch<String>,
    hf_organization: Patch<String>,
    model_formats: Patch<Vec<String>>,
    source_types: Patch<Vec<String>>,
    last_eval_outcome: Patch<String>,
    last_eval_summary: Patch<EvalSummary>,
    extensions: Extensions<JsonValue>,
}
impl ModelVersionResponseBuilder {
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn revision(mut self, value: String) -> Self {
        self.revision = Some(value);
        self
    }
    pub fn model_uuid(mut self, value: String) -> Self {
        self.model_uuid = Some(value);
        self
    }
    pub fn fingerprint(mut self, value: Patch<String>) -> Self {
        self.fingerprint = value;
        self
    }
    pub fn file_count(mut self, value: Patch<FiniteNumber>) -> Self {
        self.file_count = value;
        self
    }
    pub fn license(mut self, value: Patch<String>) -> Self {
        self.license = value;
        self
    }
    pub fn latest_scan_time(mut self, value: Patch<String>) -> Self {
        self.latest_scan_time = value;
        self
    }
    pub fn hf_commit_sha(mut self, value: Patch<String>) -> Self {
        self.hf_commit_sha = value;
        self
    }
    pub fn hf_commit_title(mut self, value: Patch<String>) -> Self {
        self.hf_commit_title = value;
        self
    }
    pub fn hf_commit_authors(mut self, value: Patch<Vec<String>>) -> Self {
        self.hf_commit_authors = value;
        self
    }
    pub fn hf_model_name(mut self, value: Patch<String>) -> Self {
        self.hf_model_name = value;
        self
    }
    pub fn hf_organization(mut self, value: Patch<String>) -> Self {
        self.hf_organization = value;
        self
    }
    pub fn model_formats(mut self, value: Patch<Vec<String>>) -> Self {
        self.model_formats = value;
        self
    }
    pub fn source_types(mut self, value: Patch<Vec<String>>) -> Self {
        self.source_types = value;
        self
    }
    pub fn last_eval_outcome(mut self, value: Patch<String>) -> Self {
        self.last_eval_outcome = value;
        self
    }
    pub fn last_eval_summary(mut self, value: Patch<EvalSummary>) -> Self {
        self.last_eval_summary = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelVersionResponse> {
        Ok(ModelVersionResponse {
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            revision: self
                .revision
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_uuid: self
                .model_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            fingerprint: self.fingerprint,
            file_count: self.file_count,
            license: self.license,
            latest_scan_time: self.latest_scan_time,
            hf_commit_sha: self.hf_commit_sha,
            hf_commit_title: self.hf_commit_title,
            hf_commit_authors: self.hf_commit_authors,
            hf_model_name: self.hf_model_name,
            hf_organization: self.hf_organization,
            model_formats: self.model_formats,
            source_types: self.source_types,
            last_eval_outcome: self.last_eval_outcome,
            last_eval_summary: self.last_eval_summary,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelVersionResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelVersionResponse::parse(value, mode)
    }
}
impl fmt::Debug for ModelVersionResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelVersionResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelVersionResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelVersionResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010295`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PyPIAuthResponse {
    #[serde(rename = "url")]
    pub url: String,
    #[serde(rename = "expires_at")]
    pub expires_at: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PyPIAuthResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["url", "expires_at"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("url", &self.url)?;
        map.serialize_entry("expires_at", &self.expires_at)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PyPIAuthResponse {
    pub fn builder() -> PyPIAuthResponseBuilder {
        PyPIAuthResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010295";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PyPIAuthResponseBuilder {
    url: Option<String>,
    expires_at: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl PyPIAuthResponseBuilder {
    pub fn url(mut self, value: String) -> Self {
        self.url = Some(value);
        self
    }
    pub fn expires_at(mut self, value: String) -> Self {
        self.expires_at = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PyPIAuthResponse> {
        Ok(PyPIAuthResponse {
            url: self
                .url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            expires_at: self
                .expires_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<PyPIAuthResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PyPIAuthResponse::parse(value, mode)
    }
}
impl fmt::Debug for PyPIAuthResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PyPIAuthResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for PyPIAuthResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PyPIAuthResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010174`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuleConfiguration {
    #[serde(rename = "field_values", default)]
    pub field_values: Optional<TypedMap<JsonValue>>,
    #[serde(rename = "state", default)]
    pub state: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RuleConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["field_values", "state"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.field_values.is_unset() {
            map.serialize_entry("field_values", &self.field_values)?;
        }
        if !self.state.is_unset() {
            map.serialize_entry("state", &self.state)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuleConfiguration {
    pub fn builder() -> RuleConfigurationBuilder {
        RuleConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010174";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuleConfigurationBuilder {
    field_values: Optional<TypedMap<JsonValue>>,
    state: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl RuleConfigurationBuilder {
    pub fn field_values(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.field_values = value;
        self
    }
    pub fn state(mut self, value: Patch<String>) -> Self {
        self.state = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RuleConfiguration> {
        Ok(RuleConfiguration {
            field_values: self.field_values,
            state: self.state,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RuleConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuleConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for RuleConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuleConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010156`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuleEditableField {
    #[serde(rename = "attribute_name")]
    pub attribute_name: String,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "display_name")]
    pub display_name: String,
    #[serde(rename = "display_type")]
    pub display_type: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "dropdown_values", default)]
    pub dropdown_values: Patch<Vec<RuleEditableFieldDropdown>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RuleEditableField {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "attribute_name",
            "type",
            "display_name",
            "display_type",
            "description",
            "dropdown_values",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("attribute_name", &self.attribute_name)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("display_name", &self.display_name)?;
        map.serialize_entry("display_type", &self.display_type)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.dropdown_values.is_unset() {
            map.serialize_entry("dropdown_values", &self.dropdown_values)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuleEditableField {
    pub fn builder() -> RuleEditableFieldBuilder {
        RuleEditableFieldBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010156";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuleEditableFieldBuilder {
    attribute_name: Option<String>,
    r#type: Option<String>,
    display_name: Option<String>,
    display_type: Option<String>,
    description: Patch<String>,
    dropdown_values: Patch<Vec<RuleEditableFieldDropdown>>,
    extensions: Extensions<JsonValue>,
}
impl RuleEditableFieldBuilder {
    pub fn attribute_name(mut self, value: String) -> Self {
        self.attribute_name = Some(value);
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn display_name(mut self, value: String) -> Self {
        self.display_name = Some(value);
        self
    }
    pub fn display_type(mut self, value: String) -> Self {
        self.display_type = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn dropdown_values(mut self, value: Patch<Vec<RuleEditableFieldDropdown>>) -> Self {
        self.dropdown_values = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RuleEditableField> {
        Ok(RuleEditableField {
            attribute_name: self
                .attribute_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            display_name: self
                .display_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            display_type: self
                .display_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            dropdown_values: self.dropdown_values,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RuleEditableField> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuleEditableField::parse(value, mode)
    }
}
impl fmt::Debug for RuleEditableFieldBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEditableFieldBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuleEditableField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEditableField([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010152`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuleEditableFieldDropdown {
    #[serde(rename = "value")]
    pub value: String,
    #[serde(rename = "label")]
    pub label: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RuleEditableFieldDropdown {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["value", "label"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("value", &self.value)?;
        map.serialize_entry("label", &self.label)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuleEditableFieldDropdown {
    pub fn builder() -> RuleEditableFieldDropdownBuilder {
        RuleEditableFieldDropdownBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010152";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuleEditableFieldDropdownBuilder {
    value: Option<String>,
    label: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl RuleEditableFieldDropdownBuilder {
    pub fn value(mut self, value: String) -> Self {
        self.value = Some(value);
        self
    }
    pub fn label(mut self, value: String) -> Self {
        self.label = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RuleEditableFieldDropdown> {
        Ok(RuleEditableFieldDropdown {
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            label: self
                .label
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RuleEditableFieldDropdown> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuleEditableFieldDropdown::parse(value, mode)
    }
}
impl fmt::Debug for RuleEditableFieldDropdownBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEditableFieldDropdownBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuleEditableFieldDropdown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEditableFieldDropdown([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleEditableFieldType {
    SELECT,
    LIST,
    Unknown(String),
}
impl RuleEditableFieldType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::SELECT => "SELECT",
            Self::LIST => "LIST",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleEditableFieldType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleEditableFieldType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "SELECT" => Self::SELECT,
            "LIST" => Self::LIST,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleEditableFieldType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEditableFieldType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010098`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuleEvaluationList {
    #[serde(rename = "pagination")]
    pub pagination: ModelSecurityPagination,
    #[serde(rename = "evaluations")]
    pub evaluations: Vec<RuleEvaluationResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RuleEvaluationList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "evaluations"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("evaluations", &self.evaluations)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuleEvaluationList {
    pub fn builder() -> RuleEvaluationListBuilder {
        RuleEvaluationListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010098";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuleEvaluationListBuilder {
    pagination: Option<ModelSecurityPagination>,
    evaluations: Option<Vec<RuleEvaluationResponse>>,
    extensions: Extensions<JsonValue>,
}
impl RuleEvaluationListBuilder {
    pub fn pagination(mut self, value: ModelSecurityPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn evaluations(mut self, value: Vec<RuleEvaluationResponse>) -> Self {
        self.evaluations = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RuleEvaluationList> {
        Ok(RuleEvaluationList {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            evaluations: self
                .evaluations
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RuleEvaluationList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuleEvaluationList::parse(value, mode)
    }
}
impl fmt::Debug for RuleEvaluationListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEvaluationListBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuleEvaluationList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEvaluationList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010083`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct RuleEvaluationResponse {
    pub rule_origin: Optional<String>,
    pub uuid: String,
    pub tsg_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub result: String,
    pub violation_count: FiniteNumber,
    pub rule_instance_uuid: String,
    pub scan_uuid: String,
    pub rule_name: String,
    pub rule_description: String,
    pub rule_instance_state: String,
    pub analysis_type: Optional<super::model_security_data_plane::AnalysisType>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for RuleEvaluationResponse {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut analysis_type: Optional<super::model_security_data_plane::AnalysisType> =
            Default::default();
        if let Some(value) = raw.remove("analysis_type") {
            match crate::json_decode::from_value::<
                Optional<super::model_security_data_plane::AnalysisType>,
            >(value.clone())
            {
                Ok(value) => analysis_type = value,
                Err(_) => {
                    raw.insert("analysis_type".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "rule_origin", default)]
            rule_origin: Optional<String>,
            #[serde(rename = "uuid")]
            uuid: String,
            #[serde(rename = "tsg_id")]
            tsg_id: String,
            #[serde(rename = "created_at")]
            created_at: String,
            #[serde(rename = "updated_at")]
            updated_at: String,
            #[serde(rename = "result")]
            result: String,
            #[serde(rename = "violation_count")]
            violation_count: FiniteNumber,
            #[serde(rename = "rule_instance_uuid")]
            rule_instance_uuid: String,
            #[serde(rename = "scan_uuid")]
            scan_uuid: String,
            #[serde(rename = "rule_name")]
            rule_name: String,
            #[serde(rename = "rule_description")]
            rule_description: String,
            #[serde(rename = "rule_instance_state")]
            rule_instance_state: String,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            rule_origin: baseline.rule_origin,
            uuid: baseline.uuid,
            tsg_id: baseline.tsg_id,
            created_at: baseline.created_at,
            updated_at: baseline.updated_at,
            result: baseline.result,
            violation_count: baseline.violation_count,
            rule_instance_uuid: baseline.rule_instance_uuid,
            scan_uuid: baseline.scan_uuid,
            rule_name: baseline.rule_name,
            rule_description: baseline.rule_description,
            rule_instance_state: baseline.rule_instance_state,
            analysis_type,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for RuleEvaluationResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "rule_origin",
            "uuid",
            "tsg_id",
            "created_at",
            "updated_at",
            "result",
            "violation_count",
            "rule_instance_uuid",
            "scan_uuid",
            "rule_name",
            "rule_description",
            "rule_instance_state",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.rule_origin.is_unset() {
            map.serialize_entry("rule_origin", &self.rule_origin)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("result", &self.result)?;
        map.serialize_entry("violation_count", &self.violation_count)?;
        map.serialize_entry("rule_instance_uuid", &self.rule_instance_uuid)?;
        map.serialize_entry("scan_uuid", &self.scan_uuid)?;
        map.serialize_entry("rule_name", &self.rule_name)?;
        map.serialize_entry("rule_description", &self.rule_description)?;
        map.serialize_entry("rule_instance_state", &self.rule_instance_state)?;
        if !self.analysis_type.is_unset() {
            map.serialize_entry("analysis_type", &self.analysis_type)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "analysis_type" && !self.analysis_type.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuleEvaluationResponse {
    pub fn builder() -> RuleEvaluationResponseBuilder {
        RuleEvaluationResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010083";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuleEvaluationResponseBuilder {
    rule_origin: Optional<String>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    result: Option<String>,
    violation_count: Option<FiniteNumber>,
    rule_instance_uuid: Option<String>,
    scan_uuid: Option<String>,
    rule_name: Option<String>,
    rule_description: Option<String>,
    rule_instance_state: Option<String>,
    analysis_type: Optional<super::model_security_data_plane::AnalysisType>,
    extensions: Extensions<JsonValue>,
}
impl RuleEvaluationResponseBuilder {
    pub fn rule_origin(mut self, value: Optional<String>) -> Self {
        self.rule_origin = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn result(mut self, value: String) -> Self {
        self.result = Some(value);
        self
    }
    pub fn violation_count(mut self, value: FiniteNumber) -> Self {
        self.violation_count = Some(value);
        self
    }
    pub fn rule_instance_uuid(mut self, value: String) -> Self {
        self.rule_instance_uuid = Some(value);
        self
    }
    pub fn scan_uuid(mut self, value: String) -> Self {
        self.scan_uuid = Some(value);
        self
    }
    pub fn rule_name(mut self, value: String) -> Self {
        self.rule_name = Some(value);
        self
    }
    pub fn rule_description(mut self, value: String) -> Self {
        self.rule_description = Some(value);
        self
    }
    pub fn rule_instance_state(mut self, value: String) -> Self {
        self.rule_instance_state = Some(value);
        self
    }
    pub fn analysis_type(
        mut self,
        value: Optional<super::model_security_data_plane::AnalysisType>,
    ) -> Self {
        self.analysis_type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RuleEvaluationResponse> {
        Ok(RuleEvaluationResponse {
            rule_origin: self.rule_origin,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            result: self
                .result
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            violation_count: self
                .violation_count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_instance_uuid: self
                .rule_instance_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_uuid: self
                .scan_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_name: self
                .rule_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_description: self
                .rule_description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_instance_state: self
                .rule_instance_state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            analysis_type: self.analysis_type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RuleEvaluationResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuleEvaluationResponse::parse(value, mode)
    }
}
impl fmt::Debug for RuleEvaluationResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEvaluationResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuleEvaluationResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEvaluationResponse([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleEvaluationResult {
    PASSED,
    FAILED,
    ERROR,
    Unknown(String),
}
impl RuleEvaluationResult {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PASSED => "PASSED",
            Self::FAILED => "FAILED",
            Self::ERROR => "ERROR",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleEvaluationResult {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleEvaluationResult {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "PASSED" => Self::PASSED,
            "FAILED" => Self::FAILED,
            "ERROR" => Self::ERROR,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleEvaluationResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEvaluationResult([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleFieldValueKey {
    ApprovedFormats,
    ApprovedLocations,
    ApprovedLicenses,
    DenyOrgs,
    DeniedOrgModels,
    ApprovedOrgModels,
    Unknown(String),
}
impl RuleFieldValueKey {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ApprovedFormats => "approved_formats",
            Self::ApprovedLocations => "approved_locations",
            Self::ApprovedLicenses => "approved_licenses",
            Self::DenyOrgs => "deny_orgs",
            Self::DeniedOrgModels => "denied_org_models",
            Self::ApprovedOrgModels => "approved_org_models",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleFieldValueKey {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleFieldValueKey {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "approved_formats" => Self::ApprovedFormats,
            "approved_locations" => Self::ApprovedLocations,
            "approved_licenses" => Self::ApprovedLicenses,
            "deny_orgs" => Self::DenyOrgs,
            "denied_org_models" => Self::DeniedOrgModels,
            "approved_org_models" => Self::ApprovedOrgModels,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleFieldValueKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleFieldValueKey([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleOrigin {
    PANWMANAGED,
    CUSTOM,
    Unknown(String),
}
impl RuleOrigin {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PANWMANAGED => "PANW_MANAGED",
            Self::CUSTOM => "CUSTOM",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleOrigin {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleOrigin {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "PANW_MANAGED" => Self::PANWMANAGED,
            "CUSTOM" => Self::CUSTOM,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleOrigin([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010168`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuleRemediation {
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "steps")]
    pub steps: Vec<String>,
    #[serde(rename = "url")]
    pub url: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RuleRemediation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "steps", "url"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("steps", &self.steps)?;
        map.serialize_entry("url", &self.url)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuleRemediation {
    pub fn builder() -> RuleRemediationBuilder {
        RuleRemediationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010168";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuleRemediationBuilder {
    description: Option<String>,
    steps: Option<Vec<String>>,
    url: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl RuleRemediationBuilder {
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn steps(mut self, value: Vec<String>) -> Self {
        self.steps = Some(value);
        self
    }
    pub fn url(mut self, value: String) -> Self {
        self.url = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RuleRemediation> {
        Ok(RuleRemediation {
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            steps: self
                .steps
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            url: self
                .url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<RuleRemediation> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuleRemediation::parse(value, mode)
    }
}
impl fmt::Debug for RuleRemediationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleRemediationBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuleRemediation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleRemediation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009681`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuleResultCondition {
    #[serde(rename = "type")]
    pub r#type: RuleResultConditionType,
    #[serde(rename = "rule_uuid")]
    pub rule_uuid: String,
    #[serde(rename = "operator")]
    pub operator: RuleResultConditionOperator,
    #[serde(rename = "value")]
    pub value: RuleResultConditionValue,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RuleResultCondition {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "rule_uuid", "operator", "value"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("rule_uuid", &self.rule_uuid)?;
        map.serialize_entry("operator", &self.operator)?;
        map.serialize_entry("value", &self.value)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuleResultCondition {
    pub fn builder() -> RuleResultConditionBuilder {
        RuleResultConditionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009681";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuleResultConditionBuilder {
    r#type: Option<RuleResultConditionType>,
    rule_uuid: Option<String>,
    operator: Option<RuleResultConditionOperator>,
    value: Option<RuleResultConditionValue>,
    extensions: Extensions<JsonValue>,
}
impl RuleResultConditionBuilder {
    pub fn r#type(mut self, value: RuleResultConditionType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn rule_uuid(mut self, value: String) -> Self {
        self.rule_uuid = Some(value);
        self
    }
    pub fn operator(mut self, value: RuleResultConditionOperator) -> Self {
        self.operator = Some(value);
        self
    }
    pub fn value(mut self, value: RuleResultConditionValue) -> Self {
        self.value = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RuleResultCondition> {
        Ok(RuleResultCondition {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_uuid: self
                .rule_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            operator: self
                .operator
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RuleResultCondition> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuleResultCondition::parse(value, mode)
    }
}
impl fmt::Debug for RuleResultConditionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleResultConditionBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuleResultCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleResultCondition([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009685`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleResultConditionOperator {
    Equals,
}
impl RuleResultConditionOperator {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Equals => "equals",
        }
    }
}
impl Serialize for RuleResultConditionOperator {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleResultConditionOperator {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "equals" => Ok(Self::Equals),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for RuleResultConditionOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleResultConditionOperator([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009683`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleResultConditionType {
    RuleResult,
}
impl RuleResultConditionType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::RuleResult => "rule_result",
        }
    }
}
impl Serialize for RuleResultConditionType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleResultConditionType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "rule_result" => Ok(Self::RuleResult),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for RuleResultConditionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleResultConditionType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009686`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleResultConditionValue {
    PASSED,
    FAILED,
    Unknown(String),
}
impl RuleResultConditionValue {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PASSED => "PASSED",
            Self::FAILED => "FAILED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleResultConditionValue {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleResultConditionValue {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "PASSED" => Self::PASSED,
            "FAILED" => Self::FAILED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleResultConditionValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleResultConditionValue([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleState {
    DISABLED,
    ALLOWING,
    BLOCKING,
    Unknown(String),
}
impl RuleState {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DISABLED => "DISABLED",
            Self::ALLOWING => "ALLOWING",
            Self::BLOCKING => "BLOCKING",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleState {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleState {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "DISABLED" => Self::DISABLED,
            "ALLOWING" => Self::ALLOWING,
            "BLOCKING" => Self::BLOCKING,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleState([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleType {
    METADATA,
    ARTIFACT,
    Unknown(String),
}
impl RuleType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::METADATA => "METADATA",
            Self::ARTIFACT => "ARTIFACT",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "METADATA" => Self::METADATA,
            "ARTIFACT" => Self::ARTIFACT,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009914`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct ScanBaseResponse {
    pub sdk_version: Patch<String>,
    pub uuid: String,
    pub tsg_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub model_uri: String,
    pub owner: String,
    pub scan_origin: String,
    pub security_group_uuid: String,
    pub security_group_name: String,
    pub model_version_uuid: Patch<String>,
    pub eval_outcome: String,
    pub source_type: String,
    pub created_by: Patch<String>,
    pub enabled_rule_count_snapshot: Patch<FiniteNumber>,
    pub error_code: Patch<String>,
    pub error_message: Patch<String>,
    pub eval_summary: Patch<EvalSummary>,
    pub labels: Optional<Vec<Label>>,
    pub model_formats: Patch<Vec<String>>,
    pub scanner_version: Patch<String>,
    pub time_started: Patch<String>,
    pub total_files_scanned: Patch<FiniteNumber>,
    pub total_files_skipped: Patch<FiniteNumber>,
    pub channel: Patch<super::model_security_data_plane::Channel>,
    pub model_uuid: Patch<String>,
    pub supply_chain_security_group_uuid: Patch<String>,
    pub supply_chain_security_group_name: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for ScanBaseResponse {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut channel: Patch<super::model_security_data_plane::Channel> = Default::default();
        if let Some(value) = raw.remove("channel") {
            match crate::json_decode::from_value::<Patch<super::model_security_data_plane::Channel>>(
                value.clone(),
            ) {
                Ok(value) => channel = value,
                Err(_) => {
                    raw.insert("channel".into(), value);
                }
            }
        }
        let mut model_uuid: Patch<String> = Default::default();
        if let Some(value) = raw.remove("model_uuid") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => model_uuid = value,
                Err(_) => {
                    raw.insert("model_uuid".into(), value);
                }
            }
        }
        let mut supply_chain_security_group_uuid: Patch<String> = Default::default();
        if let Some(value) = raw.remove("supply_chain_security_group_uuid") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => supply_chain_security_group_uuid = value,
                Err(_) => {
                    raw.insert("supply_chain_security_group_uuid".into(), value);
                }
            }
        }
        let mut supply_chain_security_group_name: Patch<String> = Default::default();
        if let Some(value) = raw.remove("supply_chain_security_group_name") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => supply_chain_security_group_name = value,
                Err(_) => {
                    raw.insert("supply_chain_security_group_name".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "sdk_version", default)]
            sdk_version: Patch<String>,
            #[serde(rename = "uuid")]
            uuid: String,
            #[serde(rename = "tsg_id")]
            tsg_id: String,
            #[serde(rename = "created_at")]
            created_at: String,
            #[serde(rename = "updated_at")]
            updated_at: String,
            #[serde(rename = "model_uri")]
            model_uri: String,
            #[serde(rename = "owner")]
            owner: String,
            #[serde(rename = "scan_origin")]
            scan_origin: String,
            #[serde(rename = "security_group_uuid")]
            security_group_uuid: String,
            #[serde(rename = "security_group_name")]
            security_group_name: String,
            #[serde(rename = "model_version_uuid", default)]
            model_version_uuid: Patch<String>,
            #[serde(rename = "eval_outcome")]
            eval_outcome: String,
            #[serde(rename = "source_type")]
            source_type: String,
            #[serde(rename = "created_by", default)]
            created_by: Patch<String>,
            #[serde(rename = "enabled_rule_count_snapshot", default)]
            enabled_rule_count_snapshot: Patch<FiniteNumber>,
            #[serde(rename = "error_code", default)]
            error_code: Patch<String>,
            #[serde(rename = "error_message", default)]
            error_message: Patch<String>,
            #[serde(rename = "eval_summary", default)]
            eval_summary: Patch<EvalSummary>,
            #[serde(rename = "labels", default)]
            labels: Optional<Vec<Label>>,
            #[serde(rename = "model_formats", default)]
            model_formats: Patch<Vec<String>>,
            #[serde(rename = "scanner_version", default)]
            scanner_version: Patch<String>,
            #[serde(rename = "time_started", default)]
            time_started: Patch<String>,
            #[serde(rename = "total_files_scanned", default)]
            total_files_scanned: Patch<FiniteNumber>,
            #[serde(rename = "total_files_skipped", default)]
            total_files_skipped: Patch<FiniteNumber>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            sdk_version: baseline.sdk_version,
            uuid: baseline.uuid,
            tsg_id: baseline.tsg_id,
            created_at: baseline.created_at,
            updated_at: baseline.updated_at,
            model_uri: baseline.model_uri,
            owner: baseline.owner,
            scan_origin: baseline.scan_origin,
            security_group_uuid: baseline.security_group_uuid,
            security_group_name: baseline.security_group_name,
            model_version_uuid: baseline.model_version_uuid,
            eval_outcome: baseline.eval_outcome,
            source_type: baseline.source_type,
            created_by: baseline.created_by,
            enabled_rule_count_snapshot: baseline.enabled_rule_count_snapshot,
            error_code: baseline.error_code,
            error_message: baseline.error_message,
            eval_summary: baseline.eval_summary,
            labels: baseline.labels,
            model_formats: baseline.model_formats,
            scanner_version: baseline.scanner_version,
            time_started: baseline.time_started,
            total_files_scanned: baseline.total_files_scanned,
            total_files_skipped: baseline.total_files_skipped,
            channel,
            model_uuid,
            supply_chain_security_group_uuid,
            supply_chain_security_group_name,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for ScanBaseResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "sdk_version",
            "uuid",
            "tsg_id",
            "created_at",
            "updated_at",
            "model_uri",
            "owner",
            "scan_origin",
            "security_group_uuid",
            "security_group_name",
            "model_version_uuid",
            "eval_outcome",
            "source_type",
            "created_by",
            "enabled_rule_count_snapshot",
            "error_code",
            "error_message",
            "eval_summary",
            "labels",
            "model_formats",
            "scanner_version",
            "time_started",
            "total_files_scanned",
            "total_files_skipped",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.sdk_version.is_unset() {
            map.serialize_entry("sdk_version", &self.sdk_version)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("model_uri", &self.model_uri)?;
        map.serialize_entry("owner", &self.owner)?;
        map.serialize_entry("scan_origin", &self.scan_origin)?;
        map.serialize_entry("security_group_uuid", &self.security_group_uuid)?;
        map.serialize_entry("security_group_name", &self.security_group_name)?;
        if !self.model_version_uuid.is_unset() {
            map.serialize_entry("model_version_uuid", &self.model_version_uuid)?;
        }
        map.serialize_entry("eval_outcome", &self.eval_outcome)?;
        map.serialize_entry("source_type", &self.source_type)?;
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.enabled_rule_count_snapshot.is_unset() {
            map.serialize_entry(
                "enabled_rule_count_snapshot",
                &self.enabled_rule_count_snapshot,
            )?;
        }
        if !self.error_code.is_unset() {
            map.serialize_entry("error_code", &self.error_code)?;
        }
        if !self.error_message.is_unset() {
            map.serialize_entry("error_message", &self.error_message)?;
        }
        if !self.eval_summary.is_unset() {
            map.serialize_entry("eval_summary", &self.eval_summary)?;
        }
        if !self.labels.is_unset() {
            map.serialize_entry("labels", &self.labels)?;
        }
        if !self.model_formats.is_unset() {
            map.serialize_entry("model_formats", &self.model_formats)?;
        }
        if !self.scanner_version.is_unset() {
            map.serialize_entry("scanner_version", &self.scanner_version)?;
        }
        if !self.time_started.is_unset() {
            map.serialize_entry("time_started", &self.time_started)?;
        }
        if !self.total_files_scanned.is_unset() {
            map.serialize_entry("total_files_scanned", &self.total_files_scanned)?;
        }
        if !self.total_files_skipped.is_unset() {
            map.serialize_entry("total_files_skipped", &self.total_files_skipped)?;
        }
        if !self.channel.is_unset() {
            map.serialize_entry("channel", &self.channel)?;
        }
        if !self.model_uuid.is_unset() {
            map.serialize_entry("model_uuid", &self.model_uuid)?;
        }
        if !self.supply_chain_security_group_uuid.is_unset() {
            map.serialize_entry(
                "supply_chain_security_group_uuid",
                &self.supply_chain_security_group_uuid,
            )?;
        }
        if !self.supply_chain_security_group_name.is_unset() {
            map.serialize_entry(
                "supply_chain_security_group_name",
                &self.supply_chain_security_group_name,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "channel" && !self.channel.is_unset() {
                continue;
            }
            if key == "model_uuid" && !self.model_uuid.is_unset() {
                continue;
            }
            if key == "supply_chain_security_group_uuid"
                && !self.supply_chain_security_group_uuid.is_unset()
            {
                continue;
            }
            if key == "supply_chain_security_group_name"
                && !self.supply_chain_security_group_name.is_unset()
            {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanBaseResponse {
    pub fn builder() -> ScanBaseResponseBuilder {
        ScanBaseResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009914";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanBaseResponseBuilder {
    sdk_version: Patch<String>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    model_uri: Option<String>,
    owner: Option<String>,
    scan_origin: Option<String>,
    security_group_uuid: Option<String>,
    security_group_name: Option<String>,
    model_version_uuid: Patch<String>,
    eval_outcome: Option<String>,
    source_type: Option<String>,
    created_by: Patch<String>,
    enabled_rule_count_snapshot: Patch<FiniteNumber>,
    error_code: Patch<String>,
    error_message: Patch<String>,
    eval_summary: Patch<EvalSummary>,
    labels: Optional<Vec<Label>>,
    model_formats: Patch<Vec<String>>,
    scanner_version: Patch<String>,
    time_started: Patch<String>,
    total_files_scanned: Patch<FiniteNumber>,
    total_files_skipped: Patch<FiniteNumber>,
    channel: Patch<super::model_security_data_plane::Channel>,
    model_uuid: Patch<String>,
    supply_chain_security_group_uuid: Patch<String>,
    supply_chain_security_group_name: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ScanBaseResponseBuilder {
    pub fn sdk_version(mut self, value: Patch<String>) -> Self {
        self.sdk_version = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn model_uri(mut self, value: String) -> Self {
        self.model_uri = Some(value);
        self
    }
    pub fn owner(mut self, value: String) -> Self {
        self.owner = Some(value);
        self
    }
    pub fn scan_origin(mut self, value: String) -> Self {
        self.scan_origin = Some(value);
        self
    }
    pub fn security_group_uuid(mut self, value: String) -> Self {
        self.security_group_uuid = Some(value);
        self
    }
    pub fn security_group_name(mut self, value: String) -> Self {
        self.security_group_name = Some(value);
        self
    }
    pub fn model_version_uuid(mut self, value: Patch<String>) -> Self {
        self.model_version_uuid = value;
        self
    }
    pub fn eval_outcome(mut self, value: String) -> Self {
        self.eval_outcome = Some(value);
        self
    }
    pub fn source_type(mut self, value: String) -> Self {
        self.source_type = Some(value);
        self
    }
    pub fn created_by(mut self, value: Patch<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn enabled_rule_count_snapshot(mut self, value: Patch<FiniteNumber>) -> Self {
        self.enabled_rule_count_snapshot = value;
        self
    }
    pub fn error_code(mut self, value: Patch<String>) -> Self {
        self.error_code = value;
        self
    }
    pub fn error_message(mut self, value: Patch<String>) -> Self {
        self.error_message = value;
        self
    }
    pub fn eval_summary(mut self, value: Patch<EvalSummary>) -> Self {
        self.eval_summary = value;
        self
    }
    pub fn labels(mut self, value: Optional<Vec<Label>>) -> Self {
        self.labels = value;
        self
    }
    pub fn model_formats(mut self, value: Patch<Vec<String>>) -> Self {
        self.model_formats = value;
        self
    }
    pub fn scanner_version(mut self, value: Patch<String>) -> Self {
        self.scanner_version = value;
        self
    }
    pub fn time_started(mut self, value: Patch<String>) -> Self {
        self.time_started = value;
        self
    }
    pub fn total_files_scanned(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_files_scanned = value;
        self
    }
    pub fn total_files_skipped(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_files_skipped = value;
        self
    }
    pub fn channel(mut self, value: Patch<super::model_security_data_plane::Channel>) -> Self {
        self.channel = value;
        self
    }
    pub fn model_uuid(mut self, value: Patch<String>) -> Self {
        self.model_uuid = value;
        self
    }
    pub fn supply_chain_security_group_uuid(mut self, value: Patch<String>) -> Self {
        self.supply_chain_security_group_uuid = value;
        self
    }
    pub fn supply_chain_security_group_name(mut self, value: Patch<String>) -> Self {
        self.supply_chain_security_group_name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanBaseResponse> {
        Ok(ScanBaseResponse {
            sdk_version: self.sdk_version,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_uri: self
                .model_uri
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            owner: self
                .owner
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_origin: self
                .scan_origin
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            security_group_uuid: self
                .security_group_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            security_group_name: self
                .security_group_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_version_uuid: self.model_version_uuid,
            eval_outcome: self
                .eval_outcome
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source_type: self
                .source_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_by: self.created_by,
            enabled_rule_count_snapshot: self.enabled_rule_count_snapshot,
            error_code: self.error_code,
            error_message: self.error_message,
            eval_summary: self.eval_summary,
            labels: self.labels,
            model_formats: self.model_formats,
            scanner_version: self.scanner_version,
            time_started: self.time_started,
            total_files_scanned: self.total_files_scanned,
            total_files_skipped: self.total_files_skipped,
            channel: self.channel,
            model_uuid: self.model_uuid,
            supply_chain_security_group_uuid: self.supply_chain_security_group_uuid,
            supply_chain_security_group_name: self.supply_chain_security_group_name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ScanBaseResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanBaseResponse::parse(value, mode)
    }
}
impl fmt::Debug for ScanBaseResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanBaseResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanBaseResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanBaseResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009885`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanCreateRequest {
    #[serde(rename = "model_uri")]
    pub model_uri: String,
    #[serde(rename = "security_group_uuid")]
    pub security_group_uuid: String,
    #[serde(rename = "scan_origin", default)]
    pub scan_origin: Patch<ScanCreateRequestScanOrigin>,
    #[serde(rename = "allow_patterns", default)]
    pub allow_patterns: Patch<Vec<String>>,
    #[serde(rename = "ignore_patterns", default)]
    pub ignore_patterns: Patch<Vec<String>>,
    #[serde(rename = "labels", default)]
    pub labels: Patch<Vec<Label>>,
    #[serde(rename = "model_author", default)]
    pub model_author: Patch<String>,
    #[serde(rename = "model_name", default)]
    pub model_name: Patch<String>,
    #[serde(rename = "model_version", default)]
    pub model_version: Patch<String>,
    #[serde(rename = "scan_details", default)]
    pub scan_details: Patch<ScanDetails>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "model_uri",
            "security_group_uuid",
            "scan_origin",
            "allow_patterns",
            "ignore_patterns",
            "labels",
            "model_author",
            "model_name",
            "model_version",
            "scan_details",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("model_uri", &self.model_uri)?;
        map.serialize_entry("security_group_uuid", &self.security_group_uuid)?;
        if !self.scan_origin.is_unset() {
            map.serialize_entry("scan_origin", &self.scan_origin)?;
        }
        if !self.allow_patterns.is_unset() {
            map.serialize_entry("allow_patterns", &self.allow_patterns)?;
        }
        if !self.ignore_patterns.is_unset() {
            map.serialize_entry("ignore_patterns", &self.ignore_patterns)?;
        }
        if !self.labels.is_unset() {
            map.serialize_entry("labels", &self.labels)?;
        }
        if !self.model_author.is_unset() {
            map.serialize_entry("model_author", &self.model_author)?;
        }
        if !self.model_name.is_unset() {
            map.serialize_entry("model_name", &self.model_name)?;
        }
        if !self.model_version.is_unset() {
            map.serialize_entry("model_version", &self.model_version)?;
        }
        if !self.scan_details.is_unset() {
            map.serialize_entry("scan_details", &self.scan_details)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanCreateRequest {
    pub fn builder() -> ScanCreateRequestBuilder {
        ScanCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009885";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanCreateRequestBuilder {
    model_uri: Option<String>,
    security_group_uuid: Option<String>,
    scan_origin: Patch<ScanCreateRequestScanOrigin>,
    allow_patterns: Patch<Vec<String>>,
    ignore_patterns: Patch<Vec<String>>,
    labels: Patch<Vec<Label>>,
    model_author: Patch<String>,
    model_name: Patch<String>,
    model_version: Patch<String>,
    scan_details: Patch<ScanDetails>,
    extensions: Extensions<JsonValue>,
}
impl ScanCreateRequestBuilder {
    pub fn model_uri(mut self, value: String) -> Self {
        self.model_uri = Some(value);
        self
    }
    pub fn security_group_uuid(mut self, value: String) -> Self {
        self.security_group_uuid = Some(value);
        self
    }
    pub fn scan_origin(mut self, value: Patch<ScanCreateRequestScanOrigin>) -> Self {
        self.scan_origin = value;
        self
    }
    pub fn allow_patterns(mut self, value: Patch<Vec<String>>) -> Self {
        self.allow_patterns = value;
        self
    }
    pub fn ignore_patterns(mut self, value: Patch<Vec<String>>) -> Self {
        self.ignore_patterns = value;
        self
    }
    pub fn labels(mut self, value: Patch<Vec<Label>>) -> Self {
        self.labels = value;
        self
    }
    pub fn model_author(mut self, value: Patch<String>) -> Self {
        self.model_author = value;
        self
    }
    pub fn model_name(mut self, value: Patch<String>) -> Self {
        self.model_name = value;
        self
    }
    pub fn model_version(mut self, value: Patch<String>) -> Self {
        self.model_version = value;
        self
    }
    pub fn scan_details(mut self, value: Patch<ScanDetails>) -> Self {
        self.scan_details = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanCreateRequest> {
        Ok(ScanCreateRequest {
            model_uri: self
                .model_uri
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            security_group_uuid: self
                .security_group_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_origin: self.scan_origin,
            allow_patterns: self.allow_patterns,
            ignore_patterns: self.ignore_patterns,
            labels: self.labels,
            model_author: self.model_author,
            model_name: self.model_name,
            model_version: self.model_version,
            scan_details: self.scan_details,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ScanCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for ScanCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009891`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScanCreateRequestScanOrigin {
    MODELSECURITYSDK,
    MODELSECURITYAPI,
    MODELSECURITYFRONTEND,
    HUGGINGFACE,
    Unknown(String),
}
impl ScanCreateRequestScanOrigin {
    pub fn as_str(&self) -> &str {
        match self {
            Self::MODELSECURITYSDK => "MODEL_SECURITY_SDK",
            Self::MODELSECURITYAPI => "MODEL_SECURITY_API",
            Self::MODELSECURITYFRONTEND => "MODEL_SECURITY_FRONTEND",
            Self::HUGGINGFACE => "HUGGING_FACE",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ScanCreateRequestScanOrigin {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ScanCreateRequestScanOrigin {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "MODEL_SECURITY_SDK" => Self::MODELSECURITYSDK,
            "MODEL_SECURITY_API" => Self::MODELSECURITYAPI,
            "MODEL_SECURITY_FRONTEND" => Self::MODELSECURITYFRONTEND,
            "HUGGING_FACE" => Self::HUGGINGFACE,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ScanCreateRequestScanOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanCreateRequestScanOrigin([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009868`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanDetails {
    #[serde(rename = "scanner_version")]
    pub scanner_version: String,
    #[serde(rename = "time_started")]
    pub time_started: String,
    #[serde(rename = "files")]
    pub files: Vec<FileScanData>,
    #[serde(rename = "total_files_scanned")]
    pub total_files_scanned: FiniteNumber,
    #[serde(rename = "total_files_skipped")]
    pub total_files_skipped: FiniteNumber,
    #[serde(rename = "model_formats")]
    pub model_formats: Vec<String>,
    #[serde(rename = "model_size_bytes")]
    pub model_size_bytes: FiniteNumber,
    #[serde(rename = "scan_duration_ms")]
    pub scan_duration_ms: FiniteNumber,
    #[serde(rename = "error_code", default)]
    pub error_code: Patch<ScanDetailsErrorCode>,
    #[serde(rename = "error_message", default)]
    pub error_message: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "scanner_version",
            "time_started",
            "files",
            "total_files_scanned",
            "total_files_skipped",
            "model_formats",
            "model_size_bytes",
            "scan_duration_ms",
            "error_code",
            "error_message",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("scanner_version", &self.scanner_version)?;
        map.serialize_entry("time_started", &self.time_started)?;
        map.serialize_entry("files", &self.files)?;
        map.serialize_entry("total_files_scanned", &self.total_files_scanned)?;
        map.serialize_entry("total_files_skipped", &self.total_files_skipped)?;
        map.serialize_entry("model_formats", &self.model_formats)?;
        map.serialize_entry("model_size_bytes", &self.model_size_bytes)?;
        map.serialize_entry("scan_duration_ms", &self.scan_duration_ms)?;
        if !self.error_code.is_unset() {
            map.serialize_entry("error_code", &self.error_code)?;
        }
        if !self.error_message.is_unset() {
            map.serialize_entry("error_message", &self.error_message)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanDetails {
    pub fn builder() -> ScanDetailsBuilder {
        ScanDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009868";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanDetailsBuilder {
    scanner_version: Option<String>,
    time_started: Option<String>,
    files: Option<Vec<FileScanData>>,
    total_files_scanned: Option<FiniteNumber>,
    total_files_skipped: Option<FiniteNumber>,
    model_formats: Option<Vec<String>>,
    model_size_bytes: Option<FiniteNumber>,
    scan_duration_ms: Option<FiniteNumber>,
    error_code: Patch<ScanDetailsErrorCode>,
    error_message: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ScanDetailsBuilder {
    pub fn scanner_version(mut self, value: String) -> Self {
        self.scanner_version = Some(value);
        self
    }
    pub fn time_started(mut self, value: String) -> Self {
        self.time_started = Some(value);
        self
    }
    pub fn files(mut self, value: Vec<FileScanData>) -> Self {
        self.files = Some(value);
        self
    }
    pub fn total_files_scanned(mut self, value: FiniteNumber) -> Self {
        self.total_files_scanned = Some(value);
        self
    }
    pub fn total_files_skipped(mut self, value: FiniteNumber) -> Self {
        self.total_files_skipped = Some(value);
        self
    }
    pub fn model_formats(mut self, value: Vec<String>) -> Self {
        self.model_formats = Some(value);
        self
    }
    pub fn model_size_bytes(mut self, value: FiniteNumber) -> Self {
        self.model_size_bytes = Some(value);
        self
    }
    pub fn scan_duration_ms(mut self, value: FiniteNumber) -> Self {
        self.scan_duration_ms = Some(value);
        self
    }
    pub fn error_code(mut self, value: Patch<ScanDetailsErrorCode>) -> Self {
        self.error_code = value;
        self
    }
    pub fn error_message(mut self, value: Patch<String>) -> Self {
        self.error_message = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanDetails> {
        Ok(ScanDetails {
            scanner_version: self
                .scanner_version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            time_started: self
                .time_started
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            files: self
                .files
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_files_scanned: self
                .total_files_scanned
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_files_skipped: self
                .total_files_skipped
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_formats: self
                .model_formats
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_size_bytes: self
                .model_size_bytes
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_duration_ms: self
                .scan_duration_ms
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            error_code: self.error_code,
            error_message: self.error_message,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ScanDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanDetails::parse(value, mode)
    }
}
impl fmt::Debug for ScanDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009881`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScanDetailsErrorCode {
    UNKNOWNERROR,
    SCANERROR,
    INVALIDRESPONSE,
    ACCESSDENIED,
    MISSINGCREDENTIALS,
    NOSUCHKEY,
    NOSUCHBUCKET,
    INVALIDBUCKETNAME,
    INTERNALERROR,
    SERVICEUNAVAILABLE,
    INVALIDOBJECTSTATE,
    UNKNOWNREMOTESERVICEERROR,
    UNSUPPORTEDREMOTESTORAGE,
    MISSINGARTIFACTS,
    WORKERERROR,
    POLICYEVALERROR,
    RESOURCENOTFOUND,
    SCANDATAPENDING,
    Unknown(String),
}
impl ScanDetailsErrorCode {
    pub fn as_str(&self) -> &str {
        match self {
            Self::UNKNOWNERROR => "UNKNOWN_ERROR",
            Self::SCANERROR => "SCAN_ERROR",
            Self::INVALIDRESPONSE => "INVALID_RESPONSE",
            Self::ACCESSDENIED => "ACCESS_DENIED",
            Self::MISSINGCREDENTIALS => "MISSING_CREDENTIALS",
            Self::NOSUCHKEY => "NO_SUCH_KEY",
            Self::NOSUCHBUCKET => "NO_SUCH_BUCKET",
            Self::INVALIDBUCKETNAME => "INVALID_BUCKET_NAME",
            Self::INTERNALERROR => "INTERNAL_ERROR",
            Self::SERVICEUNAVAILABLE => "SERVICE_UNAVAILABLE",
            Self::INVALIDOBJECTSTATE => "INVALID_OBJECT_STATE",
            Self::UNKNOWNREMOTESERVICEERROR => "UNKNOWN_REMOTE_SERVICE_ERROR",
            Self::UNSUPPORTEDREMOTESTORAGE => "UNSUPPORTED_REMOTE_STORAGE",
            Self::MISSINGARTIFACTS => "MISSING_ARTIFACTS",
            Self::WORKERERROR => "WORKER_ERROR",
            Self::POLICYEVALERROR => "POLICY_EVAL_ERROR",
            Self::RESOURCENOTFOUND => "RESOURCE_NOT_FOUND",
            Self::SCANDATAPENDING => "SCAN_DATA_PENDING",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ScanDetailsErrorCode {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ScanDetailsErrorCode {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "UNKNOWN_ERROR" => Self::UNKNOWNERROR,
            "SCAN_ERROR" => Self::SCANERROR,
            "INVALID_RESPONSE" => Self::INVALIDRESPONSE,
            "ACCESS_DENIED" => Self::ACCESSDENIED,
            "MISSING_CREDENTIALS" => Self::MISSINGCREDENTIALS,
            "NO_SUCH_KEY" => Self::NOSUCHKEY,
            "NO_SUCH_BUCKET" => Self::NOSUCHBUCKET,
            "INVALID_BUCKET_NAME" => Self::INVALIDBUCKETNAME,
            "INTERNAL_ERROR" => Self::INTERNALERROR,
            "SERVICE_UNAVAILABLE" => Self::SERVICEUNAVAILABLE,
            "INVALID_OBJECT_STATE" => Self::INVALIDOBJECTSTATE,
            "UNKNOWN_REMOTE_SERVICE_ERROR" => Self::UNKNOWNREMOTESERVICEERROR,
            "UNSUPPORTED_REMOTE_STORAGE" => Self::UNSUPPORTEDREMOTESTORAGE,
            "MISSING_ARTIFACTS" => Self::MISSINGARTIFACTS,
            "WORKER_ERROR" => Self::WORKERERROR,
            "POLICY_EVAL_ERROR" => Self::POLICYEVALERROR,
            "RESOURCE_NOT_FOUND" => Self::RESOURCENOTFOUND,
            "SCAN_DATA_PENDING" => Self::SCANDATAPENDING,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ScanDetailsErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanDetailsErrorCode([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009966`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanList {
    #[serde(rename = "count_capped", default)]
    pub count_capped: Optional<bool>,
    #[serde(rename = "pagination")]
    pub pagination: ModelSecurityPagination,
    #[serde(rename = "scans")]
    pub scans: Vec<ScanBaseResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["count_capped", "pagination", "scans"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.count_capped.is_unset() {
            map.serialize_entry("count_capped", &self.count_capped)?;
        }
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("scans", &self.scans)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanList {
    pub fn builder() -> ScanListBuilder {
        ScanListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009966";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanListBuilder {
    count_capped: Optional<bool>,
    pagination: Option<ModelSecurityPagination>,
    scans: Option<Vec<ScanBaseResponse>>,
    extensions: Extensions<JsonValue>,
}
impl ScanListBuilder {
    pub fn count_capped(mut self, value: Optional<bool>) -> Self {
        self.count_capped = value;
        self
    }
    pub fn pagination(mut self, value: ModelSecurityPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn scans(mut self, value: Vec<ScanBaseResponse>) -> Self {
        self.scans = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanList> {
        Ok(ScanList {
            count_capped: self.count_capped,
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scans: self
                .scans
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ScanList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanList::parse(value, mode)
    }
}
impl fmt::Debug for ScanListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanListBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanList([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScanOrigin {
    MODELSECURITYSDK,
    MODELSECURITYAPI,
    MODELSECURITYFRONTEND,
    HUGGINGFACE,
    Unknown(String),
}
impl ScanOrigin {
    pub fn as_str(&self) -> &str {
        match self {
            Self::MODELSECURITYSDK => "MODEL_SECURITY_SDK",
            Self::MODELSECURITYAPI => "MODEL_SECURITY_API",
            Self::MODELSECURITYFRONTEND => "MODEL_SECURITY_FRONTEND",
            Self::HUGGINGFACE => "HUGGING_FACE",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ScanOrigin {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ScanOrigin {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "MODEL_SECURITY_SDK" => Self::MODELSECURITYSDK,
            "MODEL_SECURITY_API" => Self::MODELSECURITYAPI,
            "MODEL_SECURITY_FRONTEND" => Self::MODELSECURITYFRONTEND,
            "HUGGING_FACE" => Self::HUGGINGFACE,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ScanOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanOrigin([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009799`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SnapshotVersion {
    #[serde(rename = "generation")]
    pub generation: FiniteNumber,
    #[serde(rename = "timestamp")]
    pub timestamp: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SnapshotVersion {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["generation", "timestamp"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("generation", &self.generation)?;
        map.serialize_entry("timestamp", &self.timestamp)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SnapshotVersion {
    pub fn builder() -> SnapshotVersionBuilder {
        SnapshotVersionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009799";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SnapshotVersionBuilder {
    generation: Option<FiniteNumber>,
    timestamp: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl SnapshotVersionBuilder {
    pub fn generation(mut self, value: FiniteNumber) -> Self {
        self.generation = Some(value);
        self
    }
    pub fn timestamp(mut self, value: String) -> Self {
        self.timestamp = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SnapshotVersion> {
        Ok(SnapshotVersion {
            generation: self
                .generation
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<SnapshotVersion> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SnapshotVersion::parse(value, mode)
    }
}
impl fmt::Debug for SnapshotVersionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnapshotVersionBuilder([REDACTED])")
    }
}
impl fmt::Debug for SnapshotVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnapshotVersion([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009803`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SnapshotVersionListResponse {
    #[serde(rename = "versions")]
    pub versions: Vec<SnapshotVersion>,
    #[serde(rename = "pagination")]
    pub pagination: CursorPagination,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SnapshotVersionListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["versions", "pagination"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("versions", &self.versions)?;
        map.serialize_entry("pagination", &self.pagination)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SnapshotVersionListResponse {
    pub fn builder() -> SnapshotVersionListResponseBuilder {
        SnapshotVersionListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009803";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SnapshotVersionListResponseBuilder {
    versions: Option<Vec<SnapshotVersion>>,
    pagination: Option<CursorPagination>,
    extensions: Extensions<JsonValue>,
}
impl SnapshotVersionListResponseBuilder {
    pub fn versions(mut self, value: Vec<SnapshotVersion>) -> Self {
        self.versions = Some(value);
        self
    }
    pub fn pagination(mut self, value: CursorPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SnapshotVersionListResponse> {
        Ok(SnapshotVersionListResponse {
            versions: self
                .versions
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<SnapshotVersionListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SnapshotVersionListResponse::parse(value, mode)
    }
}
impl fmt::Debug for SnapshotVersionListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnapshotVersionListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for SnapshotVersionListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnapshotVersionListResponse([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SortByDateField {
    CreatedAt,
    UpdatedAt,
    Unknown(String),
}
impl SortByDateField {
    pub fn as_str(&self) -> &str {
        match self {
            Self::CreatedAt => "created_at",
            Self::UpdatedAt => "updated_at",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for SortByDateField {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SortByDateField {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "created_at" => Self::CreatedAt,
            "updated_at" => Self::UpdatedAt,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SortByDateField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SortByDateField([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SortByFileField {
    Path,
    Type,
    Unknown(String),
}
impl SortByFileField {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Path => "path",
            Self::Type => "type",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for SortByFileField {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SortByFileField {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "path" => Self::Path,
            "type" => Self::Type,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SortByFileField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SortByFileField([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SortDirection {
    Asc,
    Desc,
    Unknown(String),
}
impl SortDirection {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for SortDirection {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SortDirection {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "asc" => Self::Asc,
            "desc" => Self::Desc,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SortDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SortDirection([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceType {
    LOCAL,
    HUGGINGFACE,
    S3,
    GCS,
    AZURE,
    ARTIFACTORY,
    GITLAB,
    ALL,
    Unknown(String),
}
impl SourceType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::LOCAL => "LOCAL",
            Self::HUGGINGFACE => "HUGGING_FACE",
            Self::S3 => "S3",
            Self::GCS => "GCS",
            Self::AZURE => "AZURE",
            Self::ARTIFACTORY => "ARTIFACTORY",
            Self::GITLAB => "GITLAB",
            Self::ALL => "ALL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for SourceType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SourceType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "LOCAL" => Self::LOCAL,
            "HUGGING_FACE" => Self::HUGGINGFACE,
            "S3" => Self::S3,
            "GCS" => Self::GCS,
            "AZURE" => Self::AZURE,
            "ARTIFACTORY" => Self::ARTIFACTORY,
            "GITLAB" => Self::GITLAB,
            "ALL" => Self::ALL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SourceType([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ThreatCategory {
    PAITARV100,
    PAITGGUF100,
    PAITGGUF101,
    PAITKERAS100,
    PAITKERAS101,
    PAITKERAS102,
    PAITJOBLIB100,
    PAITJOBLIB101,
    PAITPKL100,
    PAITPKL101,
    PAITPYTCH100,
    PAITPYTCH101,
    PAITEXDIR100,
    PAITEXDIR101,
    PAITONNX200,
    PAITTF200,
    PAITLMAFL300,
    PAITLITERT300,
    PAITLITERT301,
    PAITLITERT302,
    PAITKERAS300,
    PAITKERAS301,
    PAITTCHST300,
    PAITTCHST301,
    PAITTF300,
    PAITTF301,
    PAITTF302,
    PAITTMT300,
    PAITTMT301,
    UNAPPROVEDFORMATS,
    Unknown(String),
}
impl ThreatCategory {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PAITARV100 => "PAIT-ARV-100",
            Self::PAITGGUF100 => "PAIT-GGUF-100",
            Self::PAITGGUF101 => "PAIT-GGUF-101",
            Self::PAITKERAS100 => "PAIT-KERAS-100",
            Self::PAITKERAS101 => "PAIT-KERAS-101",
            Self::PAITKERAS102 => "PAIT-KERAS-102",
            Self::PAITJOBLIB100 => "PAIT-JOBLIB-100",
            Self::PAITJOBLIB101 => "PAIT-JOBLIB-101",
            Self::PAITPKL100 => "PAIT-PKL-100",
            Self::PAITPKL101 => "PAIT-PKL-101",
            Self::PAITPYTCH100 => "PAIT-PYTCH-100",
            Self::PAITPYTCH101 => "PAIT-PYTCH-101",
            Self::PAITEXDIR100 => "PAIT-EXDIR-100",
            Self::PAITEXDIR101 => "PAIT-EXDIR-101",
            Self::PAITONNX200 => "PAIT-ONNX-200",
            Self::PAITTF200 => "PAIT-TF-200",
            Self::PAITLMAFL300 => "PAIT-LMAFL-300",
            Self::PAITLITERT300 => "PAIT-LITERT-300",
            Self::PAITLITERT301 => "PAIT-LITERT-301",
            Self::PAITLITERT302 => "PAIT-LITERT-302",
            Self::PAITKERAS300 => "PAIT-KERAS-300",
            Self::PAITKERAS301 => "PAIT-KERAS-301",
            Self::PAITTCHST300 => "PAIT-TCHST-300",
            Self::PAITTCHST301 => "PAIT-TCHST-301",
            Self::PAITTF300 => "PAIT-TF-300",
            Self::PAITTF301 => "PAIT-TF-301",
            Self::PAITTF302 => "PAIT-TF-302",
            Self::PAITTMT300 => "PAIT-TMT-300",
            Self::PAITTMT301 => "PAIT-TMT-301",
            Self::UNAPPROVEDFORMATS => "UNAPPROVED_FORMATS",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ThreatCategory {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ThreatCategory {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "PAIT-ARV-100" => Self::PAITARV100,
            "PAIT-GGUF-100" => Self::PAITGGUF100,
            "PAIT-GGUF-101" => Self::PAITGGUF101,
            "PAIT-KERAS-100" => Self::PAITKERAS100,
            "PAIT-KERAS-101" => Self::PAITKERAS101,
            "PAIT-KERAS-102" => Self::PAITKERAS102,
            "PAIT-JOBLIB-100" => Self::PAITJOBLIB100,
            "PAIT-JOBLIB-101" => Self::PAITJOBLIB101,
            "PAIT-PKL-100" => Self::PAITPKL100,
            "PAIT-PKL-101" => Self::PAITPKL101,
            "PAIT-PYTCH-100" => Self::PAITPYTCH100,
            "PAIT-PYTCH-101" => Self::PAITPYTCH101,
            "PAIT-EXDIR-100" => Self::PAITEXDIR100,
            "PAIT-EXDIR-101" => Self::PAITEXDIR101,
            "PAIT-ONNX-200" => Self::PAITONNX200,
            "PAIT-TF-200" => Self::PAITTF200,
            "PAIT-LMAFL-300" => Self::PAITLMAFL300,
            "PAIT-LITERT-300" => Self::PAITLITERT300,
            "PAIT-LITERT-301" => Self::PAITLITERT301,
            "PAIT-LITERT-302" => Self::PAITLITERT302,
            "PAIT-KERAS-300" => Self::PAITKERAS300,
            "PAIT-KERAS-301" => Self::PAITKERAS301,
            "PAIT-TCHST-300" => Self::PAITTCHST300,
            "PAIT-TCHST-301" => Self::PAITTCHST301,
            "PAIT-TF-300" => Self::PAITTF300,
            "PAIT-TF-301" => Self::PAITTF301,
            "PAIT-TF-302" => Self::PAITTF302,
            "PAIT-TMT-300" => Self::PAITTMT300,
            "PAIT-TMT-301" => Self::PAITTMT301,
            "UNAPPROVED_FORMATS" => Self::UNAPPROVEDFORMATS,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ThreatCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ThreatCategory([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010149`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ViolationList {
    #[serde(rename = "pagination")]
    pub pagination: ModelSecurityPagination,
    #[serde(rename = "violations")]
    pub violations: Vec<ViolationResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ViolationList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "violations"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("violations", &self.violations)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ViolationList {
    pub fn builder() -> ViolationListBuilder {
        ViolationListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010149";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ViolationListBuilder {
    pagination: Option<ModelSecurityPagination>,
    violations: Option<Vec<ViolationResponse>>,
    extensions: Extensions<JsonValue>,
}
impl ViolationListBuilder {
    pub fn pagination(mut self, value: ModelSecurityPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn violations(mut self, value: Vec<ViolationResponse>) -> Self {
        self.violations = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ViolationList> {
        Ok(ViolationList {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            violations: self
                .violations
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ViolationList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ViolationList::parse(value, mode)
    }
}
impl fmt::Debug for ViolationListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ViolationListBuilder([REDACTED])")
    }
}
impl fmt::Debug for ViolationList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ViolationList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010101`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ViolationRemediation {
    #[serde(rename = "steps")]
    pub steps: Vec<String>,
    #[serde(rename = "url", default)]
    pub url: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ViolationRemediation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["steps", "url"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("steps", &self.steps)?;
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ViolationRemediation {
    pub fn builder() -> ViolationRemediationBuilder {
        ViolationRemediationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010101";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ViolationRemediationBuilder {
    steps: Option<Vec<String>>,
    url: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ViolationRemediationBuilder {
    pub fn steps(mut self, value: Vec<String>) -> Self {
        self.steps = Some(value);
        self
    }
    pub fn url(mut self, value: Patch<String>) -> Self {
        self.url = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ViolationRemediation> {
        Ok(ViolationRemediation {
            steps: self
                .steps
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            url: self.url,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ViolationRemediation> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ViolationRemediation::parse(value, mode)
    }
}
impl fmt::Debug for ViolationRemediationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ViolationRemediationBuilder([REDACTED])")
    }
}
impl fmt::Debug for ViolationRemediation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ViolationRemediation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010108`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ViolationResponse {
    #[serde(rename = "insights_url", default)]
    pub insights_url: Patch<String>,
    #[serde(rename = "rule_origin", default)]
    pub rule_origin: Optional<String>,
    #[serde(rename = "threat_kb_url", default)]
    pub threat_kb_url: Patch<String>,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "rule_instance_uuid")]
    pub rule_instance_uuid: String,
    #[serde(rename = "rule_name")]
    pub rule_name: String,
    #[serde(rename = "rule_description")]
    pub rule_description: String,
    #[serde(rename = "rule_instance_state")]
    pub rule_instance_state: String,
    #[serde(rename = "remediation", default)]
    pub remediation: Patch<ViolationRemediation>,
    #[serde(rename = "file", default)]
    pub file: Patch<String>,
    #[serde(rename = "hash", default)]
    pub hash: Patch<String>,
    #[serde(rename = "module", default)]
    pub module: Patch<String>,
    #[serde(rename = "operator", default)]
    pub operator: Patch<String>,
    #[serde(rename = "threat", default)]
    pub threat: Patch<String>,
    #[serde(rename = "threat_description", default)]
    pub threat_description: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ViolationResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "insights_url",
            "rule_origin",
            "threat_kb_url",
            "uuid",
            "tsg_id",
            "created_at",
            "updated_at",
            "description",
            "rule_instance_uuid",
            "rule_name",
            "rule_description",
            "rule_instance_state",
            "remediation",
            "file",
            "hash",
            "module",
            "operator",
            "threat",
            "threat_description",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.insights_url.is_unset() {
            map.serialize_entry("insights_url", &self.insights_url)?;
        }
        if !self.rule_origin.is_unset() {
            map.serialize_entry("rule_origin", &self.rule_origin)?;
        }
        if !self.threat_kb_url.is_unset() {
            map.serialize_entry("threat_kb_url", &self.threat_kb_url)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("rule_instance_uuid", &self.rule_instance_uuid)?;
        map.serialize_entry("rule_name", &self.rule_name)?;
        map.serialize_entry("rule_description", &self.rule_description)?;
        map.serialize_entry("rule_instance_state", &self.rule_instance_state)?;
        if !self.remediation.is_unset() {
            map.serialize_entry("remediation", &self.remediation)?;
        }
        if !self.file.is_unset() {
            map.serialize_entry("file", &self.file)?;
        }
        if !self.hash.is_unset() {
            map.serialize_entry("hash", &self.hash)?;
        }
        if !self.module.is_unset() {
            map.serialize_entry("module", &self.module)?;
        }
        if !self.operator.is_unset() {
            map.serialize_entry("operator", &self.operator)?;
        }
        if !self.threat.is_unset() {
            map.serialize_entry("threat", &self.threat)?;
        }
        if !self.threat_description.is_unset() {
            map.serialize_entry("threat_description", &self.threat_description)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ViolationResponse {
    pub fn builder() -> ViolationResponseBuilder {
        ViolationResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010108";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ViolationResponseBuilder {
    insights_url: Patch<String>,
    rule_origin: Optional<String>,
    threat_kb_url: Patch<String>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    description: Option<String>,
    rule_instance_uuid: Option<String>,
    rule_name: Option<String>,
    rule_description: Option<String>,
    rule_instance_state: Option<String>,
    remediation: Patch<ViolationRemediation>,
    file: Patch<String>,
    hash: Patch<String>,
    module: Patch<String>,
    operator: Patch<String>,
    threat: Patch<String>,
    threat_description: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ViolationResponseBuilder {
    pub fn insights_url(mut self, value: Patch<String>) -> Self {
        self.insights_url = value;
        self
    }
    pub fn rule_origin(mut self, value: Optional<String>) -> Self {
        self.rule_origin = value;
        self
    }
    pub fn threat_kb_url(mut self, value: Patch<String>) -> Self {
        self.threat_kb_url = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn rule_instance_uuid(mut self, value: String) -> Self {
        self.rule_instance_uuid = Some(value);
        self
    }
    pub fn rule_name(mut self, value: String) -> Self {
        self.rule_name = Some(value);
        self
    }
    pub fn rule_description(mut self, value: String) -> Self {
        self.rule_description = Some(value);
        self
    }
    pub fn rule_instance_state(mut self, value: String) -> Self {
        self.rule_instance_state = Some(value);
        self
    }
    pub fn remediation(mut self, value: Patch<ViolationRemediation>) -> Self {
        self.remediation = value;
        self
    }
    pub fn file(mut self, value: Patch<String>) -> Self {
        self.file = value;
        self
    }
    pub fn hash(mut self, value: Patch<String>) -> Self {
        self.hash = value;
        self
    }
    pub fn module(mut self, value: Patch<String>) -> Self {
        self.module = value;
        self
    }
    pub fn operator(mut self, value: Patch<String>) -> Self {
        self.operator = value;
        self
    }
    pub fn threat(mut self, value: Patch<String>) -> Self {
        self.threat = value;
        self
    }
    pub fn threat_description(mut self, value: Patch<String>) -> Self {
        self.threat_description = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ViolationResponse> {
        Ok(ViolationResponse {
            insights_url: self.insights_url,
            rule_origin: self.rule_origin,
            threat_kb_url: self.threat_kb_url,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_instance_uuid: self
                .rule_instance_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_name: self
                .rule_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_description: self
                .rule_description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_instance_state: self
                .rule_instance_state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            remediation: self.remediation,
            file: self.file,
            hash: self.hash,
            module: self.module,
            operator: self.operator,
            threat: self.threat,
            threat_description: self.threat_description,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ViolationResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ViolationResponse::parse(value, mode)
    }
}
impl fmt::Debug for ViolationResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ViolationResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ViolationResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ViolationResponse([REDACTED])")
    }
}

/// Capability-preserving alias of the canonical native model.
pub type ModelVersion = ModelVersionResponse;
