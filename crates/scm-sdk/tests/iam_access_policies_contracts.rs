//! Wire, validation, PRN helper, redaction, and mutation-safety contracts for IAM access policies.
#![cfg(feature = "iam")]
use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, Error, ErrorKind, Limits, OriginPolicy, RemoteOutcome, RequestOptions,
    Result, Secret,
    auth::{AuthContext, Authentication, TokenLease, TokenProvider},
    data::{FiniteNumber, JsonValue, Optional, Patch},
    shared::iam::{
        IamAccessPoliciesClient, IamAccessPolicy, IamAccessPolicyCreateRequest,
        IamAccessPolicyListOptions, IamAccessPolicyListResponse, models, scope_resource_prn,
        tenant_resource_prn, validate_access_policy_id,
    },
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

const IAM_ENDPOINT: &str = "https://iam.example/iam/v1";
const POLICY_ID: &str = "550e8400-e29b-41d4-a716-446655440000";

enum Reply {
    Json(Value),
    Http(u16, Value),
    Raw(StatusCode, Bytes),
    Failure,
}

struct Wire {
    requests: Mutex<Vec<TransportRequest>>,
    replies: Mutex<VecDeque<Reply>>,
}
impl Wire {
    fn new(replies: Vec<Reply>) -> Arc<Self> {
        Arc::new(Self {
            requests: Mutex::new(Vec::new()),
            replies: Mutex::new(replies.into()),
        })
    }
    fn count(&self) -> usize {
        self.requests.lock().unwrap().len()
    }
    fn done(&self) {
        assert!(
            self.replies.lock().unwrap().is_empty(),
            "unconsumed IAM access policy reply"
        );
    }
}
impl Transport for Wire {
    fn send<'a>(&'a self, request: TransportRequest) -> BoxFuture<'a, Result<TransportResponse>> {
        Box::pin(async move {
            self.requests.lock().unwrap().push(request);
            let reply = self
                .replies
                .lock()
                .unwrap()
                .pop_front()
                .expect("unexpected transport call or mutation replay");
            let (status, body) = match reply {
                Reply::Json(value) => (
                    StatusCode::OK,
                    Bytes::from(serde_json::to_vec(&value).unwrap()),
                ),
                Reply::Http(code, value) => (
                    StatusCode::from_u16(code).unwrap(),
                    Bytes::from(serde_json::to_vec(&value).unwrap()),
                ),
                Reply::Raw(status, raw) => (status, raw),
                Reply::Failure => return Err(Error::new(ErrorKind::Transport)),
            };
            let mut headers = HeaderMap::new();
            if !body.is_empty() {
                headers.insert("content-type", HeaderValue::from_static("application/json"));
            }
            Ok(TransportResponse::new(
                status,
                headers,
                Box::pin(stream::iter([Ok(body)])),
            ))
        })
    }
}

struct Provider {
    context: AuthContext,
    calls: AtomicUsize,
}
impl Provider {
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
impl TokenProvider for Provider {
    fn token<'a>(&'a self, _: &'a RequestOptions) -> BoxFuture<'a, Result<TokenLease>> {
        Box::pin(async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            TokenLease::new(
                Secret::new("synthetic-iam-bearer").unwrap(),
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

fn client(wire: Arc<Wire>, provider: Arc<Provider>, limits: Limits) -> IamAccessPoliciesClient {
    IamAccessPoliciesClient::new(
        Client::builder(Endpoint::parse(IAM_ENDPOINT).unwrap())
            .transport(wire)
            .destination_policy(Arc::new(OriginPolicy::new([
                Endpoint::parse(IAM_ENDPOINT).unwrap()
            ])))
            .authentication(Authentication::oauth(provider, false))
            .limits(limits)
            .build()
            .unwrap(),
    )
    .unwrap()
}

fn service_account_policy(scope: &str) -> Value {
    json!({
        "id": POLICY_ID,
        "role": "superuser",
        "principal": "svc-fixture@123456789.iam.panserviceaccount.com",
        "resource": format!("prn:123456789::::{scope}"),
        "principal_type": "service_account"
    })
}

fn user_policy() -> Value {
    json!({
        "id": "660e8400-e29b-41d4-a716-446655440001",
        "role": "view_only_admin",
        "principal": "user-fixture@example.test",
        "principal_display_name": "Fixture User",
        "principal_type": "user",
        "resource": "prn:123456789::::"
    })
}

fn assert_wire(
    request: &TransportRequest,
    method: Method,
    path: &str,
    expected_query: Option<&str>,
    body: Option<Value>,
) {
    assert_eq!(request.method(), method);
    assert_eq!(request.url().path(), format!("/iam/v1{path}"));
    assert_eq!(request.url().query(), expected_query);
    let mut names: Vec<_> = request
        .headers()
        .keys()
        .map(http::HeaderName::as_str)
        .collect();
    names.sort_unstable();
    let expected = if body.is_some() {
        vec![
            "authorization",
            "content-type",
            "service-name",
            "user-agent",
            "x-tsg-id",
        ]
    } else {
        vec!["authorization", "service-name", "user-agent", "x-tsg-id"]
    };
    assert_eq!(names, expected);
    assert_eq!(
        request.headers()["authorization"],
        "Bearer synthetic-iam-bearer"
    );
    assert_eq!(request.headers()["x-tsg-id"], "123456789");
    assert_eq!(request.headers()["service-name"], "api");
    assert_eq!(
        request.headers()["user-agent"],
        concat!("PAN-AIRS/", env!("CARGO_PKG_VERSION"), "-rust-sdk")
    );
    match body {
        Some(body) => {
            assert_eq!(request.headers()["content-type"], "application/json");
            assert_eq!(
                serde_json::from_slice::<Value>(request.body()).unwrap(),
                body
            );
        }
        None => assert!(request.body().is_empty()),
    }
    assert!(!format!("{request:?}").contains("synthetic-iam-bearer"));
}

#[test]
fn prn_helpers_and_policy_id_validation_enforce_strict_grammars() {
    assert_eq!(
        tenant_resource_prn("123456789").unwrap(),
        "prn:123456789::::"
    );
    assert_eq!(
        scope_resource_prn("123456789", "ws_fixture_a1b2c3").unwrap(),
        "prn:123456789::::ws_fixture_a1b2c3"
    );
    assert_eq!(
        scope_resource_prn("123456789", "workspace_default").unwrap(),
        "prn:123456789::::workspace_default"
    );
    assert_eq!(
        scope_resource_prn("123456789", "Scope.v2-1").unwrap(),
        "prn:123456789::::Scope.v2-1"
    );

    let scoped_req = IamAccessPolicyCreateRequest::for_scope(
        "123456789",
        "custom_scope",
        "svc@123456789.iam.panserviceaccount.com",
        "superuser",
    )
    .unwrap();
    assert_eq!(scoped_req.resource, "prn:123456789::::custom_scope");

    let tenant_req = IamAccessPolicyCreateRequest::for_tenant(
        "123456789",
        "user@example.test",
        "view_only_admin",
    )
    .unwrap();
    assert_eq!(tenant_req.resource, "prn:123456789::::");

    for bad_tsg in ["", "abc", "123 456", "123-456", &"9".repeat(33)] {
        assert_eq!(
            tenant_resource_prn(bad_tsg).unwrap_err().kind(),
            ErrorKind::Validation
        );
        assert_eq!(
            scope_resource_prn(bad_tsg, "good").unwrap_err().kind(),
            ErrorKind::Validation
        );
    }
    for bad_scope in [
        "",
        "..",
        "a/b",
        "a:b",
        "-leading",
        "white space",
        "%2e%2e",
        "é",
    ] {
        assert_eq!(
            scope_resource_prn("123456789", bad_scope)
                .unwrap_err()
                .kind(),
            ErrorKind::Validation
        );
    }
    for good_id in [
        POLICY_ID,
        "550E8400-E29B-41D4-A716-446655440000",
        "policy_1.v2-a",
    ] {
        validate_access_policy_id(good_id).unwrap();
    }
    for bad_id in [
        "",
        ".",
        "..",
        "-leading",
        "_leading",
        "a/b",
        "a:b",
        "white space",
        "%2e%2e",
        "é",
    ] {
        assert_eq!(
            validate_access_policy_id(bad_id).unwrap_err().kind(),
            ErrorKind::Validation
        );
    }
}

#[tokio::test]
async fn create_and_assign_scope_match_observed_wire_contract() {
    let sa_reply = service_account_policy("ws_fixture_a1b2c3");
    let custom_scope_reply = service_account_policy("custom_scope");
    let u_reply = user_policy();
    let wire = Wire::new(vec![
        Reply::Json(sa_reply.clone()),
        Reply::Json(custom_scope_reply.clone()),
        Reply::Json(u_reply.clone()),
    ]);
    let provider = Provider::new();
    let policies = client(wire.clone(), provider.clone(), Limits::default());
    assert_eq!(
        policies.client().oauth_context().unwrap().tsg_id(),
        "123456789"
    );

    // Models are re-exported under both `shared::iam` and `shared::iam::models`.
    let assigned: models::IamAccessPolicy = policies
        .assign_scope(
            "svc-fixture@123456789.iam.panserviceaccount.com",
            "superuser",
            "ws_fixture_a1b2c3",
            None,
        )
        .await
        .unwrap();
    assert_eq!(assigned.id, Optional::Value(POLICY_ID.into()));
    assert_eq!(assigned.role, Optional::Value("superuser".into()));
    assert_eq!(
        assigned.principal,
        Optional::Value("svc-fixture@123456789.iam.panserviceaccount.com".into())
    );
    assert_eq!(
        assigned.resource,
        Optional::Value("prn:123456789::::ws_fixture_a1b2c3".into())
    );
    assert_eq!(
        assigned.principal_type,
        Patch::Value("service_account".into())
    );
    assert_eq!(assigned.principal_display_name, Patch::Unset);
    assert_eq!(serde_json::to_value(&assigned).unwrap(), sa_reply);

    // Non-workspace custom scope name works identically.
    let custom_assigned: IamAccessPolicy = policies
        .assign_scope(
            "svc-fixture@123456789.iam.panserviceaccount.com",
            "superuser",
            "custom_scope",
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        serde_json::to_value(&custom_assigned).unwrap(),
        custom_scope_reply
    );

    // Explicit `create` supports tenant-level PRN and user principals with display name.
    let req: models::IamAccessPolicyCreateRequest = IamAccessPolicyCreateRequest::for_tenant(
        "123456789",
        "user-fixture@example.test",
        "view_only_admin",
    )
    .unwrap();
    let created = policies.create(&req, None).await.unwrap();
    assert_eq!(created.principal_type, Patch::Value("user".into()));
    assert_eq!(
        created.principal_display_name,
        Patch::Value("Fixture User".into())
    );
    assert_eq!(serde_json::to_value(&created).unwrap(), u_reply);

    let requests = wire.requests.lock().unwrap();
    assert_wire(
        &requests[0],
        Method::POST,
        "/access_policies",
        None,
        Some(json!({
            "principal": "svc-fixture@123456789.iam.panserviceaccount.com",
            "role": "superuser",
            "resource": "prn:123456789::::ws_fixture_a1b2c3"
        })),
    );
    assert_wire(
        &requests[1],
        Method::POST,
        "/access_policies",
        None,
        Some(json!({
            "principal": "svc-fixture@123456789.iam.panserviceaccount.com",
            "role": "superuser",
            "resource": "prn:123456789::::custom_scope"
        })),
    );
    assert_wire(
        &requests[2],
        Method::POST,
        "/access_policies",
        None,
        Some(json!({
            "principal": "user-fixture@example.test",
            "role": "view_only_admin",
            "resource": "prn:123456789::::"
        })),
    );
    assert_eq!(provider.calls(), 3);
    wire.done();
}

#[tokio::test]
async fn list_filters_get_and_delete_follow_exact_iam_routes() {
    let page = json!({
        "count": 2,
        "items": [service_account_policy("ws_fixture_a1b2c3"), user_policy()],
        "future_page": true
    });
    let single = user_policy();
    let wire = Wire::new(vec![
        Reply::Json(page.clone()),
        Reply::Json(page.clone()),
        Reply::Json(page.clone()),
        Reply::Json(page.clone()),
        Reply::Json(single.clone()),
        Reply::Raw(StatusCode::NO_CONTENT, Bytes::new()),
        Reply::Http(404, json!({"message": "synthetic-private-body"})),
    ]);
    let provider = Provider::new();
    let policies = client(wire.clone(), provider.clone(), Limits::default());
    assert_eq!(
        policies.client().oauth_context().unwrap().tsg_id(),
        "123456789"
    );

    let listed: models::IamAccessPolicyListResponse = policies
        .list(&IamAccessPolicyListOptions::default(), None)
        .await
        .unwrap();
    assert_eq!(listed.count, Patch::Value(FiniteNumber::from(2u32)));
    assert_eq!(listed.items().len(), 2);
    assert_eq!(serde_json::to_value(&listed).unwrap(), page);

    let both: models::IamAccessPolicyListOptions = IamAccessPolicyListOptions::new()
        .with_role("superuser")
        .with_principal("svc-fixture@123456789.iam.panserviceaccount.com");
    policies.list(&both, None).await.unwrap();
    policies
        .list(
            &IamAccessPolicyListOptions::new().with_role("custom:123"),
            None,
        )
        .await
        .unwrap();
    policies
        .list(
            &IamAccessPolicyListOptions::new().with_principal("user@example.test"),
            None,
        )
        .await
        .unwrap();

    let fetched = policies.get(POLICY_ID, None).await.unwrap();
    assert_eq!(serde_json::to_value(&fetched).unwrap(), single);

    policies.delete(POLICY_ID, None).await.unwrap();
    let err = policies.delete(POLICY_ID, None).await.unwrap_err();
    assert_eq!(err.status(), Some(404));
    assert_eq!(err.remote_outcome(), RemoteOutcome::Rejected);
    assert!(!format!("{err:?} {err}").contains("synthetic-private-body"));

    let requests = wire.requests.lock().unwrap();
    assert_wire(&requests[0], Method::GET, "/access_policies", None, None);
    assert_wire(
        &requests[1],
        Method::GET,
        "/access_policies",
        Some("role=superuser&principal=svc-fixture%40123456789.iam.panserviceaccount.com"),
        None,
    );
    assert_wire(
        &requests[2],
        Method::GET,
        "/access_policies",
        Some("role=custom%3A123"),
        None,
    );
    assert_wire(
        &requests[3],
        Method::GET,
        "/access_policies",
        Some("principal=user%40example.test"),
        None,
    );
    assert_wire(
        &requests[4],
        Method::GET,
        &format!("/access_policies/{POLICY_ID}"),
        None,
        None,
    );
    assert_wire(
        &requests[5],
        Method::DELETE,
        &format!("/access_policies/{POLICY_ID}"),
        None,
        None,
    );
    assert_wire(
        &requests[6],
        Method::DELETE,
        &format!("/access_policies/{POLICY_ID}"),
        None,
        None,
    );
    wire.done();
}

#[tokio::test]
async fn extensions_nulls_omissions_and_unfamiliar_shapes_round_trip_losslessly() {
    let exotic_policy = json!({
        "principal": "svc@123456789.iam.panserviceaccount.com",
        "resource": "prn:123456789::::ws_alpha",
        "role": 42,
        "principal_type": null,
        "principal_display_name": null,
        "future_meta": {"nested": [1, 2]}
    });
    let null_items_list = json!({
        "items": null,
        "count": null,
        "next_token": "opaque-cursor"
    });
    let omitted_count_list = json!({
        "items": [exotic_policy.clone()]
    });
    let wire = Wire::new(vec![
        Reply::Json(exotic_policy.clone()),
        Reply::Json(null_items_list.clone()),
        Reply::Json(omitted_count_list.clone()),
    ]);
    let policies = client(wire.clone(), Provider::new(), Limits::default());

    let request = IamAccessPolicyCreateRequest::new(
        "svc@123456789.iam.panserviceaccount.com",
        "superuser",
        "prn:123456789::::ws_alpha",
    )
    .with_extension("future_flag", JsonValue::new(json!(true)));
    let created = policies.create(&request, None).await.unwrap();
    assert_eq!(created.id, Optional::Unset);
    assert_eq!(created.role, Optional::Unset);
    assert_eq!(
        created.extensions.get("role").map(JsonValue::as_value),
        Some(&json!(42))
    );
    assert_eq!(created.principal_type, Patch::Null);
    assert_eq!(created.principal_display_name, Patch::Null);
    assert_eq!(
        created
            .extensions
            .get("future_meta")
            .map(JsonValue::as_value),
        Some(&json!({"nested": [1, 2]}))
    );
    assert_eq!(serde_json::to_value(&created).unwrap(), exotic_policy);

    let null_page = policies
        .list(&IamAccessPolicyListOptions::default(), None)
        .await
        .unwrap();
    assert_eq!(null_page.items, Patch::Null);
    assert!(null_page.items().is_empty());
    assert_eq!(null_page.count, Patch::Null);
    assert_eq!(serde_json::to_value(&null_page).unwrap(), null_items_list);

    let omitted_page: IamAccessPolicyListResponse = policies
        .list(&IamAccessPolicyListOptions::default(), None)
        .await
        .unwrap();
    assert_eq!(omitted_page.count, Patch::Unset);
    assert_eq!(omitted_page.items().len(), 1);
    assert_eq!(
        serde_json::to_value(&omitted_page).unwrap(),
        omitted_count_list
    );

    // Extension colliding with a known field fails serialization on requests and models.
    let colliding = IamAccessPolicyCreateRequest::new("p", "r", "prn:1::::")
        .with_extension("role", JsonValue::new(json!("shadow")));
    assert!(serde_json::to_value(&colliding).is_err());

    let mut colliding_policy = created.clone();
    colliding_policy
        .extensions
        .insert("principal".into(), JsonValue::new(json!("shadow")));
    assert!(serde_json::to_value(&colliding_policy).is_err());

    let mut colliding_list = omitted_page.clone();
    colliding_list
        .extensions
        .insert("items".into(), JsonValue::new(json!([])));
    assert!(serde_json::to_value(&colliding_list).is_err());

    assert_wire(
        &wire.requests.lock().unwrap()[0],
        Method::POST,
        "/access_policies",
        None,
        Some(json!({
            "principal": "svc@123456789.iam.panserviceaccount.com",
            "role": "superuser",
            "resource": "prn:123456789::::ws_alpha",
            "future_flag": true
        })),
    );
    wire.done();
}

#[tokio::test]
async fn invalid_inputs_fail_before_authentication_or_dispatch() {
    let wire = Wire::new(vec![]);
    let provider = Provider::new();
    let policies = client(wire.clone(), provider.clone(), Limits::default());
    assert_eq!(
        policies.client().oauth_context().unwrap().tsg_id(),
        "123456789"
    );

    for invalid_req in [
        IamAccessPolicyCreateRequest::new("", "superuser", "prn:123456789::::ws"),
        IamAccessPolicyCreateRequest::new("   ", "superuser", "prn:123456789::::ws"),
        IamAccessPolicyCreateRequest::new(" user@example.test", "superuser", "prn:123456789::::ws"),
        IamAccessPolicyCreateRequest::new("user@example.test ", "superuser", "prn:123456789::::ws"),
        IamAccessPolicyCreateRequest::new(
            "user\n@example.test",
            "superuser",
            "prn:123456789::::ws",
        ),
        IamAccessPolicyCreateRequest::new("user@example.test", "", "prn:123456789::::ws"),
        IamAccessPolicyCreateRequest::new("user@example.test", " superuser", "prn:123456789::::ws"),
        IamAccessPolicyCreateRequest::new("user@example.test", "role\t", "prn:123456789::::ws"),
        IamAccessPolicyCreateRequest::new("user@example.test", "superuser", ""),
        IamAccessPolicyCreateRequest::new("user@example.test", "superuser", "prn:123\r::::ws"),
        IamAccessPolicyCreateRequest::new("user@example.test", "superuser", "prn:123456789::::ws")
            .with_extension("principal", JsonValue::new(json!("shadow"))),
        IamAccessPolicyCreateRequest::new("user@example.test", "superuser", "prn:123456789::::ws")
            .with_extension("role", JsonValue::new(json!("shadow"))),
        IamAccessPolicyCreateRequest::new("user@example.test", "superuser", "prn:123456789::::ws")
            .with_extension("resource", JsonValue::new(json!("shadow"))),
    ] {
        let error = policies.create(&invalid_req, None).await.unwrap_err();
        assert_eq!(
            (error.kind(), error.remote_outcome()),
            (ErrorKind::Validation, RemoteOutcome::NotSent)
        );
    }

    for bad_scope in ["", "..", "a/b", "a:b", "-bad"] {
        let error = policies
            .assign_scope("user@example.test", "superuser", bad_scope, None)
            .await
            .unwrap_err();
        assert_eq!(
            (error.kind(), error.remote_outcome()),
            (ErrorKind::Validation, RemoteOutcome::NotSent)
        );
    }

    for bad_filter in [
        IamAccessPolicyListOptions::new().with_role(""),
        IamAccessPolicyListOptions::new().with_role("  "),
        IamAccessPolicyListOptions::new().with_role("bad\nrole"),
        IamAccessPolicyListOptions::new().with_principal(""),
        IamAccessPolicyListOptions::new().with_principal("bad\x00principal"),
    ] {
        let error = policies.list(&bad_filter, None).await.unwrap_err();
        assert_eq!(
            (error.kind(), error.remote_outcome()),
            (ErrorKind::Validation, RemoteOutcome::NotSent)
        );
    }

    for bad_id in ["", "..", "a/b", "a:b", "-bad", "%2e%2e", "space id"] {
        for error in [
            policies.get(bad_id, None).await.unwrap_err(),
            policies.delete(bad_id, None).await.unwrap_err(),
        ] {
            assert_eq!(
                (error.kind(), error.remote_outcome()),
                (ErrorKind::Validation, RemoteOutcome::NotSent)
            );
        }
    }

    assert_eq!(provider.calls(), 0);
    assert_eq!(wire.count(), 0);

    // Destination policy rejection fails before authentication or dispatch.
    let denied_client = IamAccessPoliciesClient::new(
        Client::builder(Endpoint::parse(IAM_ENDPOINT).unwrap())
            .transport(wire.clone())
            .destination_policy(Arc::new(OriginPolicy::new([Endpoint::parse(
                "https://other.example/iam/v1",
            )
            .unwrap()])))
            .authentication(Authentication::oauth(provider.clone(), false))
            .build()
            .unwrap(),
    )
    .unwrap();
    let denied = denied_client
        .assign_scope("user@example.test", "superuser", "ws_alpha", None)
        .await
        .unwrap_err();
    assert_eq!(
        (denied.kind(), denied.remote_outcome()),
        (ErrorKind::Destination, RemoteOutcome::NotSent)
    );
    assert_eq!(provider.calls(), 0);
    assert_eq!(wire.count(), 0);
}

#[tokio::test]
async fn writes_never_replay_reads_allow_safe_retries_and_conflicts_reject_cleanly() {
    for operation in ["create", "assign_scope", "delete"] {
        for reply in [
            Reply::Failure,
            Reply::Http(503, json!({"message": "synthetic-private-body"})),
        ] {
            let wire = Wire::new(vec![reply]);
            let policies = client(wire.clone(), Provider::new(), Limits::default());
            let options = RequestOptions::with_timeout(Duration::from_secs(1))
                .unwrap()
                .with_retries(5)
                .unwrap();
            let req = IamAccessPolicyCreateRequest::new(
                "user@example.test",
                "superuser",
                "prn:123456789::::ws_alpha",
            );
            let error = match operation {
                "create" => policies.create(&req, Some(&options)).await.unwrap_err(),
                "assign_scope" => policies
                    .assign_scope("user@example.test", "superuser", "ws_alpha", Some(&options))
                    .await
                    .unwrap_err(),
                _ => policies
                    .delete(POLICY_ID, Some(&options))
                    .await
                    .unwrap_err(),
            };
            assert_eq!(error.remote_outcome(), RemoteOutcome::Unknown);
            assert_eq!(wire.count(), 1, "{operation} must not replay");
            assert!(!format!("{error:?} {error}").contains("synthetic-private-body"));
        }
    }

    // 409 Conflict on duplicate assignment returns Rejected without replay.
    let conflict_wire = Wire::new(vec![Reply::Http(
        409,
        json!({"message": "duplicate-policy-secret"}),
    )]);
    let conflict_client = client(conflict_wire.clone(), Provider::new(), Limits::default());
    let retry_opts = RequestOptions::with_timeout(Duration::from_secs(1))
        .unwrap()
        .with_retries(3)
        .unwrap();
    let conflict = conflict_client
        .assign_scope(
            "user@example.test",
            "superuser",
            "ws_alpha",
            Some(&retry_opts),
        )
        .await
        .unwrap_err();
    assert_eq!(conflict.status(), Some(409));
    assert_eq!(conflict.remote_outcome(), RemoteOutcome::Rejected);
    assert_eq!(conflict_wire.count(), 1);
    assert!(!format!("{conflict:?} {conflict}").contains("duplicate-policy-secret"));

    // Reads (`list` and `get`) retry bounded transient failures cleanly.
    let mut fast_limits = Limits::default();
    fast_limits.retry_base_delay = Duration::from_millis(1);
    fast_limits.max_retry_delay = Duration::from_millis(1);
    let read_wire = Wire::new(vec![
        Reply::Http(503, json!({"message": "transient"})),
        Reply::Json(json!({"count": 1, "items": [user_policy()]})),
        Reply::Failure,
        Reply::Json(user_policy()),
    ]);
    let read_client = client(read_wire.clone(), Provider::new(), fast_limits);
    let list_result = read_client
        .list(&IamAccessPolicyListOptions::default(), Some(&retry_opts))
        .await
        .unwrap();
    assert_eq!(list_result.items().len(), 1);
    let get_result = read_client.get(POLICY_ID, Some(&retry_opts)).await.unwrap();
    assert_eq!(get_result.role, Optional::Value("view_only_admin".into()));
    assert_eq!(read_wire.count(), 4);
    read_wire.done();
}

#[tokio::test]
async fn malformed_responses_redaction_and_auth_plane_enforcement_hold() {
    let wire = Wire::new(vec![
        Reply::Raw(StatusCode::OK, Bytes::from_static(b"[]")),
        Reply::Json(json!({"items": "synthetic-private-body"})),
        Reply::Json(json!({"items": ["synthetic-private-body"]})),
        Reply::Raw(
            StatusCode::OK,
            Bytes::from_static(b"not-json-synthetic-private-body"),
        ),
    ]);
    let policies = client(wire.clone(), Provider::new(), Limits::default());

    let create_req = IamAccessPolicyCreateRequest::new(
        "secret-principal@example.test",
        "secret-role",
        "prn:123456789::::secret_scope",
    )
    .with_extension("secret_ext", JsonValue::new(json!("secret-ext-val")));
    let err = policies.create(&create_req, None).await.unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Decode);
    assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);

    for err in [
        policies
            .list(&IamAccessPolicyListOptions::default(), None)
            .await
            .unwrap_err(),
        policies
            .list(&IamAccessPolicyListOptions::default(), None)
            .await
            .unwrap_err(),
        policies.get(POLICY_ID, None).await.unwrap_err(),
    ] {
        assert_eq!(err.kind(), ErrorKind::Decode);
        assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);
        assert!(!format!("{err:?} {err}").contains("synthetic-private-body"));
    }
    wire.done();

    // Non-OAuth authentication plane is rejected at construction.
    let runtime_client = Client::builder(Endpoint::parse(IAM_ENDPOINT).unwrap())
        .transport(wire)
        .authentication(
            Authentication::runtime_key(Secret::new("synthetic-runtime-secret").unwrap()).unwrap(),
        )
        .build()
        .unwrap();
    assert_eq!(
        IamAccessPoliciesClient::new(runtime_client)
            .unwrap_err()
            .kind(),
        ErrorKind::Configuration
    );

    // Redaction: Debug never leaks sensitive values across requests, models, options, or client.
    let list_opts = IamAccessPolicyListOptions::new()
        .with_role("secret-role")
        .with_principal("secret-principal@example.test");
    let policy: IamAccessPolicy = serde_json::from_value(json!({
        "id": "550e8400-e29b-41d4-a716-446655440099",
        "principal": "secret-principal@example.test",
        "principal_display_name": "Secret Display Name",
        "principal_type": "user",
        "role": "secret-role",
        "resource": "prn:123456789::::secret_scope"
    }))
    .unwrap();
    let list_resp: IamAccessPolicyListResponse =
        serde_json::from_value(json!({"count": 1, "items": [&policy]})).unwrap();
    let debug = format!("{create_req:?} {list_opts:?} {policy:?} {list_resp:?} {policies:?}");
    for needle in [
        "secret-principal@example.test",
        "Secret Display Name",
        "secret-role",
        "secret_scope",
        "secret-ext-val",
        "550e8400-e29b-41d4-a716-446655440099",
    ] {
        assert!(!debug.contains(needle), "debug leaked {needle}: {debug}");
    }
}
