//! Native-only diagnostic API consumer; frozen TypeScript export ledgers remain historical.
#![cfg(feature = "gateway")]

use scm_sdk::error::{
    DiagnosticPathSegment, DiagnosticReason, DiagnosticStage, JsonKind, ValidationDiagnostic,
};
use scm_sdk::{ErrorKind, RemoteOutcome};
use serde_json::json;

#[test]
fn contract_diagnostic_types_are_nameable_from_an_external_consumer() {
    let error = scm_sdk::validation::parse(
        "GatewayDeploymentUpdateRequestSchema",
        json!({"auth_settings":{"allow_all_workspaces":"SYNTHETIC-PRIVATE"}}),
        scm_sdk::validation::Mode::Request,
    )
    .unwrap_err();
    let diagnostic: &ValidationDiagnostic = error.diagnostic().unwrap();
    let path: &[DiagnosticPathSegment] = diagnostic.path();
    assert_eq!(error.kind(), ErrorKind::Validation);
    assert_eq!(error.remote_outcome(), RemoteOutcome::NotSent);
    assert_eq!(diagnostic.stage(), DiagnosticStage::RequestValidation);
    assert_eq!(diagnostic.reason(), Some(DiagnosticReason::WrongType));
    assert_eq!(diagnostic.expected(), Some(JsonKind::Boolean));
    assert_eq!(diagnostic.received(), Some(JsonKind::String));
    assert_eq!(
        path,
        [
            DiagnosticPathSegment::Field("auth_settings".into()),
            DiagnosticPathSegment::Field("allow_all_workspaces".into())
        ]
    );
    assert!(!format!("{error:?} {diagnostic:?}").contains("SYNTHETIC-PRIVATE"));
}
