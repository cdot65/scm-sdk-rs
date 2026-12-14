//! Wire, validation, redaction, and workspace-header contracts for AIRS exception patterns.
#![cfg(feature = "management")]
use bytes::Bytes;
use futures_util::future::BoxFuture;
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, Error, ErrorKind, OriginPolicy, RemoteOutcome, RequestOptions, Result,
    Secret,
    airs::management::{
        CreateExceptionPatternRequest, DEFAULT_WORKSPACE_ID, ExceptionPattern,
        ExceptionPatternsClient, ManagementClient, models,
    },
    auth::{AuthContext, Authentication, TokenLease, TokenProvider},
    data::{FiniteNumber, JsonValue, Optional, Patch},
    transport::{Transport, TransportRequest, TransportResponse},
};
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

const MANAGEMENT: &str = "https://management.example/aisec";
const HEADER: &str = "x-workspace-id";

struct Token {
    context: AuthContext,
    calls: AtomicUsize,
}
impl Token {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            context: AuthContext::new(
                Endpoint::parse("https://issuer.example/token").unwrap(),
                "fixture-client",
                1,
                "123456789",
            )
            .unwrap(),
            calls: AtomicUsize::new(0),
        })
    }
    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}
impl TokenProvider for Token {
    fn token<'a>(&'a self, _: &'a RequestOptions) -> BoxFuture<'a, Result<TokenLease>> {
        Box::pin(async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            TokenLease::new(
                Secret::new("fixture-bearer").unwrap(),
                1,
                Duration::from_secs(3600),
            )
        })
    }
    fn context(&self) -> &AuthContext {
        &self.context
    }
    fn invalidate(&self, _: u64) -> bool {
        false
    }
}

struct Fixture {
    workspace: String,
    tenant: bool,
    body: Value,
    reply: Option<Value>,
    raw_reply: Option<Bytes>,
    fail_transport: bool,
}

#[derive(Default)]
struct Wire {
    fixtures: Mutex<VecDeque<Fixture>>,
    calls: AtomicUsize,
}
impl Wire {
    fn expect(&self, workspace: &str, tenant: bool, body: Value, reply: Value) {
        self.fixtures.lock().unwrap().push_back(Fixture {
            workspace: workspace.into(),
            tenant,
            body,
            reply: Some(reply),
            raw_reply: None,
            fail_transport: false,
        });
    }
    fn expect_raw(&self, workspace: &str, tenant: bool, body: Value, raw: Bytes) {
        self.fixtures.lock().unwrap().push_back(Fixture {
            workspace: workspace.into(),
            tenant,
            body,
            reply: None,
            raw_reply: Some(raw),
            fail_transport: false,
        });
    }
    fn expect_failure(&self, workspace: &str, tenant: bool, body: Value) {
        self.fixtures.lock().unwrap().push_back(Fixture {
            workspace: workspace.into(),
            tenant,
            body,
            reply: None,
            raw_reply: None,
            fail_transport: true,
        });
    }
    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
    fn done(&self) {
        assert!(
            self.fixtures.lock().unwrap().is_empty(),
            "unconsumed exception pattern fixture"
        );
    }
}
impl Transport for Wire {
    fn send<'a>(&'a self, request: TransportRequest) -> BoxFuture<'a, Result<TransportResponse>> {
        Box::pin(async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let expected = self
                .fixtures
                .lock()
                .unwrap()
                .pop_front()
                .expect("unexpected transport call or mutation replay");
            assert_eq!(request.method(), Method::POST);
            assert_eq!(
                request.url().as_str(),
                format!("{MANAGEMENT}/v1/mgmt/exceptionpattern")
            );
            let headers = request.headers();
            let mut names: Vec<_> = headers.keys().map(|name| name.as_str()).collect();
            names.sort_unstable();
            let mut wanted = vec![
                "authorization",
                "content-type",
                "service-name",
                "user-agent",
                HEADER,
            ];
            if expected.tenant {
                wanted.push("x-tsg-id");
                assert_eq!(headers["x-tsg-id"], "123456789");
            }
            wanted.sort_unstable();
            assert_eq!(names, wanted);
            assert_eq!(headers["authorization"], "Bearer fixture-bearer");
            assert_eq!(headers["content-type"], "application/json");
            assert_eq!(headers["service-name"], "api");
            assert_eq!(headers[HEADER], expected.workspace.as_str());
            assert!(headers[HEADER].is_sensitive());
            assert_eq!(
                serde_json::from_slice::<Value>(request.body()).unwrap(),
                expected.body
            );
            if expected.fail_transport {
                return Err(Error::new(ErrorKind::Transport));
            }
            let body = match (expected.raw_reply, expected.reply) {
                (Some(raw), _) => raw,
                (None, Some(value)) => Bytes::from(serde_json::to_vec(&value).unwrap()),
                (None, None) => Bytes::new(),
            };
            let mut response_headers = HeaderMap::new();
            response_headers.insert("content-type", HeaderValue::from_static("application/json"));
            Ok(TransportResponse::from_bytes(
                StatusCode::OK,
                response_headers,
                body,
            ))
        })
    }
}

fn raw(wire: &Arc<Wire>, token: &Arc<Token>, tsg_header: bool) -> Client {
    Client::builder(Endpoint::parse(MANAGEMENT).unwrap())
        .transport(wire.clone())
        .destination_policy(Arc::new(OriginPolicy::new([
            Endpoint::parse(MANAGEMENT).unwrap()
        ])))
        .authentication(Authentication::oauth(token.clone(), tsg_header))
        .build()
        .unwrap()
}

fn full_reply() -> Value {
    json!({
        "created_by": "operator@example.test",
        "created_ts": "2026-12-14T15:56:42.428021146Z",
        "description": "Allow synthetic fixture string",
        "label": "fixture-label",
        "last_modified_ts": "2026-12-14T15:56:42.428021146Z",
        "match_type": "exact",
        "pattern": "fixture-pattern-value",
        "pattern_id": "550e8400-e29b-41d4-a716-446655440000",
        "updated_by": "operator@example.test",
        "used_by": [],
        "used_by_profiles": 0
    })
}

#[tokio::test]
async fn create_matches_observed_wire_contract_and_workspace_scoping() {
    let wire = Arc::new(Wire::default());
    let token = Token::new();
    let management = ManagementClient::new(raw(&wire, &token, true)).unwrap();

    // Models are re-exported under both `airs::management` and `airs::management::models`.
    let request: models::CreateExceptionPatternRequest =
        CreateExceptionPatternRequest::new("fixture-label", "fixture-pattern-value", "exact")
            .with_description("Allow synthetic fixture string")
            .with_performed_by("operator@example.test");
    let expected_body = json!({
        "label": "fixture-label",
        "pattern": "fixture-pattern-value",
        "description": "Allow synthetic fixture string",
        "match_type": "exact",
        "performed_by": "operator@example.test"
    });
    let reply = full_reply();

    // Default ManagementClient sends `x-workspace-id: workspace_default`.
    assert_eq!(
        management.exception_patterns().workspace_id(),
        DEFAULT_WORKSPACE_ID
    );
    wire.expect(
        DEFAULT_WORKSPACE_ID,
        true,
        expected_body.clone(),
        reply.clone(),
    );
    let created: models::ExceptionPattern = management
        .exception_patterns()
        .create(&request, None)
        .await
        .unwrap();
    assert_eq!(
        created.pattern_id,
        Optional::Value("550e8400-e29b-41d4-a716-446655440000".into())
    );
    assert_eq!(created.label, Optional::Value("fixture-label".into()));
    assert_eq!(
        created.pattern,
        Optional::Value("fixture-pattern-value".into())
    );
    assert_eq!(
        created.description,
        Patch::Value("Allow synthetic fixture string".into())
    );
    assert_eq!(created.match_type, Optional::Value("exact".into()));
    assert_eq!(
        created.created_by,
        Patch::Value("operator@example.test".into())
    );
    assert_eq!(
        created.updated_by,
        Patch::Value("operator@example.test".into())
    );
    assert_eq!(created.used_by, Patch::Value(vec![]));
    assert_eq!(
        created.used_by_profiles,
        Patch::Value(FiniteNumber::from(0u32))
    );
    assert_eq!(serde_json::to_value(&created).unwrap(), reply);

    // Custom workspace propagates from ManagementClient and resets cleanly.
    let custom = "ws_fixture_patterns";
    let scoped = management.with_workspace(custom).unwrap();
    assert_eq!(scoped.exception_patterns().workspace_id(), custom);
    wire.expect(custom, true, expected_body.clone(), reply.clone());
    scoped
        .exception_patterns()
        .create(&request, None)
        .await
        .unwrap();

    // Standalone ExceptionPatternsClient defaults, overrides, and resets independently.
    let standalone = ExceptionPatternsClient::new(raw(&wire, &token, false)).unwrap();
    assert_eq!(standalone.workspace_id(), DEFAULT_WORKSPACE_ID);
    let standalone_scoped = standalone.with_workspace(custom).unwrap();
    assert_eq!(standalone_scoped.workspace_id(), custom);
    assert_eq!(standalone.workspace_id(), DEFAULT_WORKSPACE_ID);
    wire.expect(custom, false, expected_body.clone(), reply.clone());
    standalone_scoped.create(&request, None).await.unwrap();
    wire.expect(DEFAULT_WORKSPACE_ID, false, expected_body, reply);
    standalone_scoped
        .with_default_workspace()
        .create(&request, None)
        .await
        .unwrap();

    // Redaction: Debug never leaks sensitive request/response fields or custom workspace ID.
    let debug = format!("{request:?} {created:?} {scoped:?} {standalone_scoped:?}");
    for secret in [
        "fixture-label",
        "fixture-pattern-value",
        "Allow synthetic fixture string",
        "operator@example.test",
        custom,
    ] {
        assert!(!debug.contains(secret), "debug leaked {secret}: {debug}");
    }

    wire.done();
}

#[tokio::test]
async fn optional_fields_extensions_nulls_and_unknown_shapes_round_trip_losslessly() {
    let wire = Arc::new(Wire::default());
    let token = Token::new();
    let client = ExceptionPatternsClient::new(raw(&wire, &token, false)).unwrap();

    // Minimal request omits optional `description` and `performed_by` and passes extensions.
    let minimal = CreateExceptionPatternRequest::new("minimal-label", "regex-.*", "regex")
        .with_extension("future_flag", JsonValue::new(json!(true)));
    let expected_body = json!({
        "label": "minimal-label",
        "pattern": "regex-.*",
        "match_type": "regex",
        "future_flag": true
    });
    let exotic_reply = json!({
        "pattern_id": "550e8400-e29b-41d4-a716-446655440000",
        "label": "minimal-label",
        "pattern": "regex-.*",
        "description": null,
        "match_type": "regex",
        "used_by": [{"profile_id": "p-1", "profile_name": "alpha"}, "legacy-ref"],
        "used_by_profiles": 2,
        "updated_by": 42,
        "future_server_field": {"nested": [1, 2, 3]}
    });
    wire.expect(
        DEFAULT_WORKSPACE_ID,
        false,
        expected_body,
        exotic_reply.clone(),
    );
    let response: ExceptionPattern = client.create(&minimal, None).await.unwrap();
    assert_eq!(response.description, Patch::Null);
    assert_eq!(response.created_by, Patch::Unset);
    assert_eq!(response.created_ts, Patch::Unset);
    assert_eq!(response.updated_by, Patch::Unset);
    assert_eq!(
        response
            .extensions
            .get("updated_by")
            .map(JsonValue::as_value),
        Some(&json!(42))
    );
    assert_eq!(
        response
            .extensions
            .get("future_server_field")
            .map(JsonValue::as_value),
        Some(&json!({"nested": [1, 2, 3]}))
    );
    assert_eq!(
        response.used_by,
        Patch::Value(vec![
            JsonValue::new(json!({"profile_id": "p-1", "profile_name": "alpha"})),
            JsonValue::new(json!("legacy-ref")),
        ])
    );
    assert_eq!(
        response.used_by_profiles,
        Patch::Value(FiniteNumber::from(2u32))
    );
    assert_eq!(serde_json::to_value(&response).unwrap(), exotic_reply);
    wire.done();
}

#[tokio::test]
async fn validation_auth_and_non_retried_mutation_uncertainty_hold() {
    let wire = Arc::new(Wire::default());
    let token = Token::new();
    let client = ExceptionPatternsClient::new(raw(&wire, &token, false)).unwrap();

    // Non-OAuth client is rejected.
    let unauth = Client::builder(Endpoint::parse(MANAGEMENT).unwrap())
        .transport(wire.clone())
        .build()
        .unwrap();
    assert_eq!(
        ExceptionPatternsClient::new(unauth).unwrap_err().kind(),
        ErrorKind::Configuration
    );

    // Invalid workspace IDs fail before auth or transport.
    for invalid_ws in ["", " ", "ws space", "ws\n", "wörkspace", &"w".repeat(257)] {
        assert_eq!(
            client.with_workspace(invalid_ws).unwrap_err().kind(),
            ErrorKind::Validation
        );
    }

    // Invalid request fields fail locally with Validation + NotSent before auth/transport.
    let invalid_requests = [
        CreateExceptionPatternRequest::new("  ", "pattern", "exact"),
        CreateExceptionPatternRequest::new("label", "", "exact"),
        CreateExceptionPatternRequest::new("label", "pattern", "\t"),
        CreateExceptionPatternRequest::new("label", "pattern", "exact").with_performed_by("   "),
        CreateExceptionPatternRequest::new("label", "pattern", "exact")
            .with_extension("label", JsonValue::new(json!("shadow"))),
        CreateExceptionPatternRequest::new("label", "pattern", "exact")
            .with_extension("match_type", JsonValue::new(json!("shadow"))),
    ];
    for request in &invalid_requests {
        let error = client.create(request, None).await.unwrap_err();
        assert_eq!(
            (error.kind(), error.remote_outcome()),
            (ErrorKind::Validation, RemoteOutcome::NotSent)
        );
    }
    assert_eq!(token.calls(), 0);
    assert_eq!(wire.calls(), 0);

    // Transport failure on POST reports Unknown outcome without automatic retry.
    let valid = CreateExceptionPatternRequest::new("label", "pattern", "exact");
    let expected_body = json!({"label": "label", "pattern": "pattern", "match_type": "exact"});
    wire.expect_failure(DEFAULT_WORKSPACE_ID, false, expected_body.clone());
    let error = client.create(&valid, None).await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Transport);
    assert_eq!(error.remote_outcome(), RemoteOutcome::Unknown);
    assert_eq!(wire.calls(), 1);

    // Non-object JSON response fails decode with Unknown outcome.
    wire.expect_raw(
        DEFAULT_WORKSPACE_ID,
        false,
        expected_body,
        Bytes::from_static(b"[]"),
    );
    let error = client.create(&valid, None).await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Decode);
    assert_eq!(error.remote_outcome(), RemoteOutcome::Unknown);
    assert_eq!(wire.calls(), 2);

    wire.done();
}
