//! Value-free diagnostics produced by the native contract interpreter.

use serde_json::Value;
use std::fmt;

/// The operation stage that failed, independent of HTTP status or remote outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DiagnosticStage {
    RequestValidation,
    ResponseJson,
    ResponseValidation,
    ResponseModel,
}

impl DiagnosticStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RequestValidation => "request_validation",
            Self::ResponseJson => "response_json",
            Self::ResponseValidation => "response_validation",
            Self::ResponseModel => "response_model",
        }
    }
}

/// JSON kinds only; neither scalar values nor input object keys are retained.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum JsonKind {
    Missing,
    Null,
    Boolean,
    Number,
    String,
    Array,
    Object,
}

impl JsonKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Null => "null",
            Self::Boolean => "boolean",
            Self::Number => "number",
            Self::String => "string",
            Self::Array => "array",
            Self::Object => "object",
        }
    }

    pub(crate) fn of(value: Option<&Value>) -> Self {
        match value {
            None => Self::Missing,
            Some(Value::Null) => Self::Null,
            Some(Value::Bool(_)) => Self::Boolean,
            Some(Value::Number(_)) => Self::Number,
            Some(Value::String(_)) => Self::String,
            Some(Value::Array(_)) => Self::Array,
            Some(Value::Object(_)) => Self::Object,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DiagnosticReason {
    Required,
    WrongType,
    UnexpectedField,
    Constraint,
}

impl DiagnosticReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Required => "required",
            Self::WrongType => "wrong_type",
            Self::UnexpectedField => "unexpected_field",
            Self::Constraint => "constraint",
        }
    }
}

/// Fields come exclusively from the embedded schema. Arbitrary input keys are
/// represented by `MapMember`; they must never be copied into a diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DiagnosticPathSegment {
    Field(String),
    Index(usize),
    MapMember,
}

/// The first decisive validation issue, or a stage-only decoding diagnostic.
///
/// Access is explicit. Ordinary formatting remains redacted, just like SDK
/// errors. Paths are capped at 64 segments and schema field names at 128 bytes.
/// Diagnostics never change validation acceptance or the primary error kind.
#[derive(Clone, PartialEq, Eq)]
pub struct ValidationDiagnostic {
    stage: DiagnosticStage,
    schema: Option<String>,
    path: Vec<DiagnosticPathSegment>,
    reason: Option<DiagnosticReason>,
    expected: Option<JsonKind>,
    received: Option<JsonKind>,
    truncated: bool,
}

impl ValidationDiagnostic {
    pub fn stage(&self) -> DiagnosticStage {
        self.stage
    }

    /// The canonical embedded node identifier, never an unrecognized caller name.
    pub fn schema(&self) -> Option<&str> {
        self.schema.as_deref()
    }

    pub fn path(&self) -> &[DiagnosticPathSegment] {
        &self.path
    }

    pub fn reason(&self) -> Option<DiagnosticReason> {
        self.reason
    }

    pub fn expected(&self) -> Option<JsonKind> {
        self.expected
    }

    pub fn received(&self) -> Option<JsonKind> {
        self.received
    }

    pub fn truncated(&self) -> bool {
        self.truncated
    }

    pub(crate) fn at_stage(stage: DiagnosticStage) -> Self {
        Self {
            stage,
            schema: None,
            path: Vec::new(),
            reason: None,
            expected: None,
            received: None,
            truncated: false,
        }
    }

    pub(crate) fn issue(
        stage: DiagnosticStage,
        schema: Option<&str>,
        reason: DiagnosticReason,
        expected: Option<JsonKind>,
        received: JsonKind,
    ) -> Self {
        Self {
            schema: schema.map(str::to_owned),
            reason: Some(reason),
            expected,
            received: Some(received),
            ..Self::at_stage(stage)
        }
    }

    #[cfg(any(feature = "models-core", test))]
    pub(crate) fn set_stage(&mut self, stage: DiagnosticStage) {
        self.stage = stage;
    }

    pub(crate) fn prepend(&mut self, segment: DiagnosticPathSegment) {
        self.path.insert(0, segment);
        if self.path.len() > 64 {
            self.path.pop();
            self.truncated = true;
        }
    }

    pub(crate) fn prepend_field(&mut self, field: &str) {
        if field.len() > 128 {
            self.truncated = true;
            self.prepend(DiagnosticPathSegment::MapMember);
        } else {
            self.prepend(DiagnosticPathSegment::Field(field.to_owned()));
        }
    }
}

impl fmt::Debug for ValidationDiagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ValidationDiagnostic([REDACTED])")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Error, ErrorKind, RemoteOutcome};

    #[test]
    fn path_storage_and_field_copying_are_bounded() {
        let mut diagnostic = ValidationDiagnostic::issue(
            DiagnosticStage::RequestValidation,
            None,
            DiagnosticReason::Required,
            Some(JsonKind::String),
            JsonKind::Missing,
        );
        diagnostic.prepend_field(&"x".repeat(129));
        assert_eq!(diagnostic.path(), [DiagnosticPathSegment::MapMember]);
        for index in 0..100 {
            diagnostic.prepend(DiagnosticPathSegment::Index(index));
        }
        assert_eq!(diagnostic.path().len(), 64);
        assert_eq!(diagnostic.path()[0], DiagnosticPathSegment::Index(99));
        assert_eq!(diagnostic.path()[63], DiagnosticPathSegment::Index(36));
        assert!(diagnostic.truncated());
    }

    #[test]
    fn remapping_the_stage_preserves_metadata_and_error_clones() {
        let original = Error::new(ErrorKind::Validation)
            .with_diagnostic(ValidationDiagnostic::issue(
                DiagnosticStage::ResponseValidation,
                Some("s000637"),
                DiagnosticReason::Required,
                None,
                JsonKind::Missing,
            ))
            .with_status(201)
            .with_outcome(RemoteOutcome::Unknown);
        let remapped = original
            .clone()
            .with_diagnostic_stage(DiagnosticStage::ResponseModel);
        assert_eq!(remapped.status(), Some(201));
        assert_eq!(remapped.remote_outcome(), RemoteOutcome::Unknown);
        assert_eq!(remapped.diagnostic().unwrap().schema(), Some("s000637"));
        assert_eq!(
            original.diagnostic().unwrap().stage(),
            DiagnosticStage::ResponseValidation
        );
        assert_eq!(
            remapped.diagnostic().unwrap().stage(),
            DiagnosticStage::ResponseModel
        );
    }
}
