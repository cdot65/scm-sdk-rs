//! Offline TDD contract tests for extended `shared::iam` clients and models (Issue #50).
#![cfg(feature = "iam")]

use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, Error, ErrorKind, Limits, OriginPolicy, RemoteOutcome, RequestOptions,
    Result, Secret,
    auth::{AuthContext, Authentication, TokenLease, TokenProvider},
    data::{JsonValue, Optional, Patch},
    shared::iam::{
        DEFAULT_AUTH_ENDPOINT, DEFAULT_SASE_IAM_ENDPOINT, IamAccessPoliciesClient, IamAccessPolicy,
        IamClient, IamCustomRoleCreateRequest, IamCustomRoleUpdateRequest,
        IamPermissionListOptions, IamPermissionSetAccess, IamServiceAccountCreateRequest,
        IamServiceAccountListResponse, IamServiceAccountUpdateRequest, IamSsoUserCreateRequest,
        OAuthUserInfoClient, custom_role_id, models,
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
const AUTH_ENDPOINT: &str = "https://auth.example";

enum Reply {
    Json(Value),
    Http(u16, Value),
    Empty(StatusCode),
    Failure,
}

#[derive(Clone)]
struct RecordedRequest {
    method: Method,
    url: url::Url,
    headers: HeaderMap,
    body: Bytes,
}

struct Wire {
    requests: Mutex<Vec<RecordedRequest>>,
    replies: Mutex<VecDeque<Reply>>,
}

impl Wire {
    fn new(replies: Vec<Reply>) -> Arc<Self> {
        Arc::new(Self {
            requests: Mutex::new(Vec::new()),
            replies: Mutex::new(replies.into()),
        })
    }

    fn requests(&self) -> Vec<RecordedRequest> {
        self.requests.lock().unwrap().clone()
    }

    fn count(&self) -> usize {
        self.requests.lock().unwrap().len()
    }

    fn done(&self) {
        assert!(
            self.replies.lock().unwrap().is_empty(),
            "unconsumed synthetic IAM reply"
        );
    }
}

impl Transport for Wire {
    fn send<'a>(&'a self, request: TransportRequest) -> BoxFuture<'a, Result<TransportResponse>> {
        Box::pin(async move {
            self.requests.lock().unwrap().push(RecordedRequest {
                method: request.method().clone(),
                url: request.url().clone(),
                headers: request.headers().clone(),
                body: request.body().clone(),
            });
            let reply = self
                .replies
                .lock()
                .unwrap()
                .pop_front()
                .expect("unexpected transport call or mutation replay");
            let (status, body) = match reply {
                Reply::Json(v) => (StatusCode::OK, Bytes::from(serde_json::to_vec(&v).unwrap())),
                Reply::Http(code, v) => (
                    StatusCode::from_u16(code).unwrap(),
                    Bytes::from(serde_json::to_vec(&v).unwrap()),
                ),
                Reply::Empty(code) => (code, Bytes::new()),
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
                "1234567890",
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
                Secret::new("synthetic-iam-oauth-token").unwrap(),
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

fn oauth_client(wire: Arc<Wire>, provider: Arc<Provider>, extra_origins: Vec<Endpoint>) -> Client {
    let iam_ep = Endpoint::parse(IAM_ENDPOINT).unwrap();
    let mut origins = vec![iam_ep.clone()];
    origins.extend(extra_origins);
    let mut limits = Limits::default();
    limits.max_retries = 2;
    limits.retry_base_delay = Duration::from_millis(1);
    Client::builder(iam_ep)
        .transport(wire)
        .authentication(Authentication::oauth(provider, false))
        .destination_policy(Arc::new(OriginPolicy::new(origins)))
        .limits(limits)
        .build()
        .unwrap()
}

fn bearer_client(wire: Arc<Wire>, extra_origins: Vec<Endpoint>) -> Client {
    let iam_ep = Endpoint::parse(IAM_ENDPOINT).unwrap();
    let mut origins = vec![iam_ep.clone()];
    origins.extend(extra_origins);
    let mut limits = Limits::default();
    limits.max_retries = 2;
    limits.retry_base_delay = Duration::from_millis(1);
    Client::builder(iam_ep)
        .transport(wire)
        .bearer_token(Secret::new("synthetic-iam-bearer-token").unwrap())
        .destination_policy(Arc::new(OriginPolicy::new(origins)))
        .limits(limits)
        .build()
        .unwrap()
}

#[test]
fn constants_and_custom_role_id_helper_contracts() {
    assert_eq!(
        DEFAULT_SASE_IAM_ENDPOINT,
        "https://api.sase.paloaltonetworks.com/iam/v1"
    );
    assert_eq!(
        DEFAULT_AUTH_ENDPOINT,
        "https://auth.apps.paloaltonetworks.com"
    );
    assert_eq!(
        custom_role_id("log_viewer", "1234567890").unwrap(),
        "log_viewer:1234567890"
    );
    assert_eq!(
        custom_role_id("", "1234567890").unwrap_err().kind(),
        ErrorKind::Validation
    );
    assert_eq!(
        custom_role_id("../bad", "1234567890").unwrap_err().kind(),
        ErrorKind::Validation
    );
    assert_eq!(
        custom_role_id("log_viewer", "not-numeric")
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );
}

#[tokio::test]
async fn access_policy_inherited_from_and_bearer_assign_scope_for_tenant() {
    let wire = Wire::new(vec![
        Reply::Json(json!({
            "count": 1,
            "items": [{
                "id": "550e8400-e29b-41d4-a716-446655440001",
                "role": "superuser",
                "principal": "user@example.test",
                "principal_display_name": "Test User",
                "principal_type": "user",
                "resource": "prn:1234567890::::ws_demo",
                "inherited_from": "1234567890"
            }]
        })),
        Reply::Http(
            201,
            json!({
                "id": "550e8400-e29b-41d4-a716-446655440002",
                "role": "log_viewer:1234567890",
                "principal": "user@example.test",
                "resource": "prn:1234567890::::ws_demo",
                "principal_type": "user"
            }),
        ),
    ]);

    let iam = IamClient::new(bearer_client(wire.clone(), vec![])).unwrap();
    let policies: IamAccessPoliciesClient = iam.access_policies();

    let listed = policies.list(&Default::default(), None).await.unwrap();
    assert_eq!(listed.items().len(), 1);
    let policy: &IamAccessPolicy = &listed.items()[0];
    assert_eq!(policy.inherited_from, Patch::Value("1234567890".to_owned()));
    // Round-trip preserves inherited_from cleanly.
    let roundtrip = serde_json::to_value(policy).unwrap();
    assert_eq!(roundtrip["inherited_from"], "1234567890");

    // Bearer token has no OAuth context so assign_scope fails locally with Configuration.
    assert_eq!(
        policies
            .assign_scope("user@example.test", "superuser", "ws_demo", None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Configuration
    );

    // assign_scope_for_tenant works with caller-managed Bearer token.
    let role_id = custom_role_id("log_viewer", "1234567890").unwrap();
    let created = policies
        .assign_scope_for_tenant("1234567890", "user@example.test", &role_id, "ws_demo", None)
        .await
        .unwrap();
    assert_eq!(
        created.role,
        Optional::Value("log_viewer:1234567890".to_owned())
    );

    let reqs = wire.requests();
    assert_eq!(reqs.len(), 2);
    assert!(reqs[0].headers.get("x-tsg-id").is_none());
    assert_eq!(
        reqs[0].headers.get("authorization").unwrap(),
        "Bearer synthetic-iam-bearer-token"
    );
    let body: Value = serde_json::from_slice(&reqs[1].body).unwrap();
    assert_eq!(body["resource"], "prn:1234567890::::ws_demo");
    assert_eq!(body["role"], "log_viewer:1234567890");
    wire.done();
}

#[tokio::test]
async fn service_accounts_crud_reset_dual_list_shapes_and_secret_redaction() {
    let wire = Wire::new(vec![
        // Live SCM envelope shape: {count, items} with undocumented type + inherited_from.
        Reply::Json(json!({
            "count": 1,
            "items": [{
                "id": "sa-uuid-001",
                "name": "ci-bot",
                "client_id": "ci-bot@1234567890.iam.panserviceaccount.com",
                "tsg_id": "1234567890",
                "type": "service_account",
                "inherited_from": "1234567890",
                "extra_live_field": true
            }]
        })),
        // Spec raw array shape fallback.
        Reply::Json(json!([{
            "id": "sa-uuid-002",
            "name": "spec-bot",
            "client_id": "spec-bot@1234567890.iam.panserviceaccount.com",
            "tsg_id": "1234567890"
        }])),
        // GET /service_accounts/{id}
        Reply::Json(json!({
            "id": "sa-uuid-001",
            "name": "ci-bot",
            "client_id": "ci-bot@1234567890.iam.panserviceaccount.com",
            "tsg_id": "1234567890",
            "contact_email": "ops@example.test",
            "description": "Automation client"
        })),
        // POST /service_accounts (201 with one-time client_secret)
        Reply::Http(
            201,
            json!({
                "id": "sa-uuid-003",
                "name": "new-bot",
                "client_id": "new-bot@1234567890.iam.panserviceaccount.com",
                "client_secret": "super-secret-initial-value",
                "tsg_id": "1234567890",
                "contact_email": "ops@example.test",
                "description": "Created client"
            }),
        ),
        // PUT /service_accounts/{id} (202 Accepted per spec)
        Reply::Http(
            202,
            json!({
                "id": "sa-uuid-003",
                "name": "new-bot",
                "client_id": "new-bot@1234567890.iam.panserviceaccount.com",
                "tsg_id": "1234567890",
                "contact_email": "secops@example.test",
                "description": "Updated client"
            }),
        ),
        // POST /service_accounts/{id}/operations/reset (201 with rotated client_secret)
        Reply::Http(
            201,
            json!({
                "id": "sa-uuid-003",
                "name": "new-bot",
                "client_id": "new-bot@1234567890.iam.panserviceaccount.com",
                "client_secret": "super-secret-rotated-value",
                "tsg_id": "1234567890"
            }),
        ),
        // DELETE /service_accounts/{id} (204 No Content)
        Reply::Empty(StatusCode::NO_CONTENT),
    ]);

    let provider = Provider::new();
    let iam = IamClient::new(oauth_client(wire.clone(), provider.clone(), vec![])).unwrap();
    let sa = iam.service_accounts();

    let list1: IamServiceAccountListResponse = sa.list(None).await.unwrap();
    assert_eq!(list1.items().len(), 1);
    assert_eq!(
        list1.items()[0].account_type,
        Patch::Value("service_account".to_owned())
    );
    assert_eq!(
        list1.items()[0].inherited_from,
        Patch::Value("1234567890".to_owned())
    );
    assert_eq!(
        list1.items()[0].extensions.get("extra_live_field"),
        Some(&JsonValue::new(json!(true)))
    );

    let list2 = sa.list(None).await.unwrap();
    assert_eq!(list2.items().len(), 1);
    assert_eq!(
        list2.items()[0].name,
        Optional::Value("spec-bot".to_owned())
    );

    let fetched = sa.get("sa-uuid-001", None).await.unwrap();
    assert_eq!(fetched.id, Optional::Value("sa-uuid-001".to_owned()));
    assert!(fetched.client_secret.is_unset());

    let create_req = IamServiceAccountCreateRequest::new("new-bot")
        .with_contact_email("ops@example.test")
        .with_description("Created client");
    let created = sa.create(&create_req, None).await.unwrap();
    let initial_secret = created
        .client_secret()
        .expect("create response must expose Secret");
    assert_eq!(initial_secret.expose(), "super-secret-initial-value");
    let dbg_created = format!("{created:?} {create_req:?}");
    assert!(!dbg_created.contains("super-secret-initial-value"));
    assert!(!dbg_created.contains("ops@example.test"));

    let update_req = IamServiceAccountUpdateRequest::new()
        .with_contact_email("secops@example.test")
        .with_description("Updated client");
    let updated = sa.update("sa-uuid-003", &update_req, None).await.unwrap();
    assert_eq!(
        updated.description,
        Patch::Value("Updated client".to_owned())
    );

    let reset = sa.reset("sa-uuid-003", None).await.unwrap();
    assert_eq!(
        reset.client_secret().unwrap().expose(),
        "super-secret-rotated-value"
    );
    assert!(!format!("{reset:?}").contains("super-secret-rotated-value"));

    sa.delete("sa-uuid-003", None).await.unwrap();

    let reqs = wire.requests();
    assert_eq!(reqs.len(), 7);
    assert_eq!(reqs[0].headers.get("x-tsg-id").unwrap(), "1234567890");
    assert_eq!(reqs[0].url.path(), "/iam/v1/service_accounts");
    assert_eq!(reqs[2].url.path(), "/iam/v1/service_accounts/sa-uuid-001");
    assert_eq!(reqs[3].method, Method::POST);
    assert_eq!(reqs[4].method, Method::PUT);
    assert_eq!(reqs[5].method, Method::POST);
    assert_eq!(
        reqs[5].url.path(),
        "/iam/v1/service_accounts/sa-uuid-003/operations/reset"
    );
    assert_eq!(reqs[6].method, Method::DELETE);
    wire.done();
}

#[tokio::test]
async fn sso_users_verify_and_create_contracts() {
    let wire = Wire::new(vec![
        Reply::Json(json!({"profile_exists": true})),
        Reply::Json(json!({"profile_exists": false})),
        Reply::Json(json!({
            "email": "alice@example.test",
            "firstname": "Alice",
            "lastname": "Example"
        })),
    ]);

    let iam = IamClient::new(bearer_client(wire.clone(), vec![])).unwrap();
    let users = iam.users();

    let exists = users.verify("alice@example.test", None).await.unwrap();
    assert!(exists.profile_exists());
    let missing = users.verify("bob@example.test", None).await.unwrap();
    assert!(!missing.profile_exists());

    let req = IamSsoUserCreateRequest::new("alice@example.test", "Alice", "Example");
    let created = users.create(&req, None).await.unwrap();
    assert_eq!(
        created.email,
        Optional::Value("alice@example.test".to_owned())
    );
    assert!(!format!("{req:?} {created:?} {exists:?}").contains("alice@example.test"));

    let reqs = wire.requests();
    assert_eq!(reqs[0].method, Method::GET);
    assert_eq!(reqs[0].url.path(), "/iam/v1/sso_users");
    assert_eq!(reqs[0].url.query(), Some("email=alice%40example.test"));
    assert_eq!(reqs[2].method, Method::POST);
    assert_eq!(reqs[2].url.path(), "/iam/v1/sso_users");

    // Local validation blocks blank fields before dispatch.
    assert_eq!(
        users.verify("   ", None).await.unwrap_err().kind(),
        ErrorKind::Validation
    );
    assert_eq!(
        users
            .create(&IamSsoUserCreateRequest::new("", "A", "B"), None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );
    assert_eq!(wire.count(), 3);
    wire.done();
}

#[tokio::test]
async fn roles_custom_roles_permissions_and_permission_sets_contracts() {
    let wire = Wire::new(vec![
        // GET /roles
        Reply::Json(json!({
            "count": 1,
            "items": [{
                "name": "superuser",
                "label": "Superuser",
                "description": "Full access",
                "app_id": "prisma_access",
                "schema_id": "v1",
                "permissions": ["iam.role.list"],
                "aggregated_permissions": ["iam.role.list"],
                "permission_sets": [
                    {"id": "iam.management", "access_types": ["read", "write"]},
                    {"id": "legacy.example", "access_type": "read"}
                ],
                "app_descriptions": {"logging_service": "SLS"}
            }]
        })),
        // GET /roles/{name}
        Reply::Json(json!({
            "name": "superuser",
            "label": "Superuser",
            "permissions": ["iam.role.list"]
        })),
        // GET /custom_roles
        Reply::Json(json!({
            "count": 1,
            "items": [{
                "id": "log_viewer:1234567890",
                "name": "log_viewer",
                "label": "Log Viewer",
                "description": "Read logs",
                "tsg_id": "1234567890",
                "permissions": ["iam.role.list"]
            }]
        })),
        // POST /custom_roles
        Reply::Http(
            201,
            json!({
                "id": "audit_bot:1234567890",
                "name": "audit_bot",
                "label": "Audit Bot",
                "description": "Read-only audit role",
                "tsg_id": "1234567890",
                "permissions": ["iam.role.list"]
            }),
        ),
        // GET /custom_roles/{name}
        Reply::Json(json!({
            "id": "audit_bot:1234567890",
            "name": "audit_bot",
            "description": "Read-only audit role"
        })),
        // PUT /custom_roles/{name}
        Reply::Http(
            202,
            json!({
                "id": "audit_bot:1234567890",
                "name": "audit_bot",
                "label": "Audit Bot v2",
                "description": "Updated audit role"
            }),
        ),
        // DELETE /custom_roles/{name}
        Reply::Empty(StatusCode::NO_CONTENT),
        // GET /permissions?service=iam&resource=role&action=list (both live access_types and spec typo accessTypes)
        Reply::Json(json!({
            "count": 2,
            "items": [
                {
                    "name": "iam.role.list",
                    "description": "List roles",
                    "access_types": ["read"],
                    "allowed_apis": [{"method": "get", "path": "/iam/v1/roles"}]
                },
                {
                    "name": "iam.role.get",
                    "description": "Get role",
                    "accessTypes": ["read"],
                    "allowed_apis": [{"method": "get", "path": "/iam/v1/roles/*"}]
                }
            ]
        })),
        // GET /permissions/{name}
        Reply::Json(json!({
            "name": "iam.role.list",
            "description": "List roles",
            "access_types": ["read"],
            "allowed_apis": [{"method": "get", "path": "/iam/v1/roles"}]
        })),
        // GET /permission_sets
        Reply::Json(json!({
            "count": 1,
            "items": [{
                "name": "iam.management",
                "display_name": "IAM",
                "description": "IAM UI",
                "parent": "common_services",
                "children": ["iam.access_policy"],
                "permissions": ["iam.role.list"],
                "aggregated_permissions": ["iam.role.list"],
                "supports_custom_roles": "true"
            }]
        })),
        // GET /permission_sets/{name}
        Reply::Json(json!({
            "name": "iam.management",
            "display_name": "IAM",
            "supports_custom_roles": "true"
        })),
    ]);

    let iam = IamClient::new(bearer_client(wire.clone(), vec![])).unwrap();

    let roles = iam.roles().list(None).await.unwrap();
    assert_eq!(roles.items().len(), 1);
    let r = &roles.items()[0];
    assert_eq!(r.app_id, Patch::Value("prisma_access".to_owned()));
    assert_eq!(r.schema_id, Patch::Value("v1".to_owned()));
    let psets = match &r.permission_sets {
        Patch::Value(v) => v,
        _ => panic!("expected permission_sets"),
    };
    assert_eq!(psets.len(), 2);
    assert_eq!(
        psets[0].access_types,
        Patch::Value(vec!["read".to_owned(), "write".to_owned()])
    );
    assert_eq!(psets[1].access_types, Patch::Value(vec!["read".to_owned()]));
    assert!(r.extensions.get("app_descriptions").is_some());

    let single_role = iam.roles().get("superuser", None).await.unwrap();
    assert_eq!(single_role.name, Optional::Value("superuser".to_owned()));

    let custom_roles = iam.custom_roles();
    assert_eq!(custom_roles.list(None).await.unwrap().items().len(), 1);
    let create_cr = IamCustomRoleCreateRequest::new("audit_bot", "Read-only audit role")
        .with_label("Audit Bot")
        .with_permissions(vec!["iam.role.list".to_owned()])
        .with_permission_sets(vec![IamPermissionSetAccess::new(
            "iam.management",
            vec!["read".to_owned()],
        )]);
    let created_cr = custom_roles.create(&create_cr, None).await.unwrap();
    assert_eq!(
        created_cr.id,
        Optional::Value("audit_bot:1234567890".to_owned())
    );
    let got_cr = custom_roles.get("audit_bot", None).await.unwrap();
    assert_eq!(got_cr.name, Optional::Value("audit_bot".to_owned()));
    let update_cr =
        IamCustomRoleUpdateRequest::new("Updated audit role").with_label("Audit Bot v2");
    let updated_cr = custom_roles
        .update("audit_bot", &update_cr, None)
        .await
        .unwrap();
    assert_eq!(updated_cr.label, Patch::Value("Audit Bot v2".to_owned()));
    custom_roles.delete("audit_bot", None).await.unwrap();

    let perm_opts = IamPermissionListOptions::new()
        .with_service("iam")
        .with_resource("role")
        .with_action("list");
    let perms = iam.permissions().list(&perm_opts, None).await.unwrap();
    assert_eq!(perms.items().len(), 2);
    assert_eq!(
        perms.items()[0].access_types,
        Patch::Value(vec!["read".to_owned()])
    );
    assert_eq!(
        perms.items()[1].access_types,
        Patch::Value(vec!["read".to_owned()])
    );
    let single_perm = iam.permissions().get("iam.role.list", None).await.unwrap();
    assert_eq!(
        single_perm.name,
        Optional::Value("iam.role.list".to_owned())
    );

    let pset_list = iam.permission_sets().list(None).await.unwrap();
    assert_eq!(pset_list.items().len(), 1);
    assert_eq!(
        pset_list.items()[0].supports_custom_roles,
        Patch::Value("true".to_owned())
    );
    let single_pset = iam
        .permission_sets()
        .get("iam.management", None)
        .await
        .unwrap();
    assert_eq!(single_pset.display_name, Patch::Value("IAM".to_owned()));

    let reqs = wire.requests();
    assert_eq!(reqs.len(), 11);
    assert_eq!(
        reqs[7].url.query(),
        Some("service=iam&resource=role&action=list")
    );
    wire.done();
}

#[tokio::test]
async fn userinfo_enforces_destination_policy_and_decodes_claims() {
    let auth_ep = Endpoint::parse(AUTH_ENDPOINT).unwrap();
    let wire = Wire::new(vec![Reply::Json(json!({
        "sub": "sub-123",
        "subname": "subname-123",
        "name": "Service Account",
        "given_name": "Service",
        "family_name": "Account",
        "email": "bot@1234567890.iam.panserviceaccount.com"
    }))]);

    // Unadmitted auth origin is rejected before any network call.
    let unadmitted = IamClient::new(bearer_client(wire.clone(), vec![])).unwrap();
    assert_eq!(
        unadmitted.userinfo(auth_ep.clone()).unwrap_err().kind(),
        ErrorKind::Destination
    );
    assert_eq!(wire.count(), 0);

    // Explicitly admitted auth origin succeeds.
    let admitted = IamClient::new(bearer_client(wire.clone(), vec![auth_ep.clone()])).unwrap();
    let userinfo: OAuthUserInfoClient = admitted.userinfo(auth_ep).unwrap();
    let claims = userinfo.get(None).await.unwrap();
    assert_eq!(claims.sub, Optional::Value("sub-123".to_owned()));
    assert_eq!(claims.subname, Patch::Value("subname-123".to_owned()));
    assert_eq!(
        claims.email,
        Patch::Value("bot@1234567890.iam.panserviceaccount.com".to_owned())
    );
    assert!(!format!("{claims:?} {userinfo:?}").contains("bot@1234567890"));
    assert_eq!(wire.requests()[0].url.path(), "/auth/v1/oauth2/userinfo");
    wire.done();
}

#[tokio::test]
async fn extended_mutations_never_replay_and_reject_invalid_inputs_locally() {
    let wire = Wire::new(vec![
        Reply::Failure,
        Reply::Failure,
        Reply::Failure,
        Reply::Failure,
        Reply::Failure,
        Reply::Failure,
        Reply::Failure,
        Reply::Failure,
    ]);
    let provider = Provider::new();
    let iam = IamClient::new(oauth_client(wire.clone(), provider.clone(), vec![])).unwrap();

    // Local validation rejects invalid path IDs before auth or transport.
    assert_eq!(
        iam.service_accounts()
            .get("../etc", None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );
    assert_eq!(
        iam.custom_roles()
            .delete("../bad", None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );
    assert_eq!(
        iam.roles().get("", None).await.unwrap_err().kind(),
        ErrorKind::Validation
    );
    assert_eq!(provider.calls(), 0);
    assert_eq!(wire.count(), 0);

    // Every mutating operation fails with RemoteOutcome::Unknown and NEVER replays (max_retries=2).
    let sa_create = IamServiceAccountCreateRequest::new("bot");
    let sa_update = IamServiceAccountUpdateRequest::new().with_description("desc");
    let user_create = IamSsoUserCreateRequest::new("u@example.test", "U", "Test");
    let cr_create = IamCustomRoleCreateRequest::new("role_a", "desc");
    let cr_update = IamCustomRoleUpdateRequest::new("desc2");

    let mut errs = Vec::new();
    errs.push(
        iam.service_accounts()
            .create(&sa_create, None)
            .await
            .unwrap_err(),
    );
    errs.push(
        iam.service_accounts()
            .update("sa-1", &sa_update, None)
            .await
            .unwrap_err(),
    );
    errs.push(
        iam.service_accounts()
            .reset("sa-1", None)
            .await
            .unwrap_err(),
    );
    errs.push(
        iam.service_accounts()
            .delete("sa-1", None)
            .await
            .unwrap_err(),
    );
    errs.push(iam.users().create(&user_create, None).await.unwrap_err());
    errs.push(
        iam.custom_roles()
            .create(&cr_create, None)
            .await
            .unwrap_err(),
    );
    errs.push(
        iam.custom_roles()
            .update("role_a", &cr_update, None)
            .await
            .unwrap_err(),
    );
    errs.push(iam.custom_roles().delete("role_a", None).await.unwrap_err());

    for err in errs {
        assert_eq!(err.kind(), ErrorKind::Transport);
        assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);
    }
    assert_eq!(wire.count(), 8);
    wire.done();

    // Re-exported model types are accessible via shared::iam::models.
    let _: models::IamServiceAccount = Default::default();
    let _: models::IamRole = Default::default();
    let _: models::IamCustomRole = Default::default();
    let _: models::IamPermission = Default::default();
    let _: models::IamPermissionSet = Default::default();
    let _: models::IamSsoUser = Default::default();
    let _: models::IamSsoUserStatus = Default::default();
    let _: models::OAuthUserInfo = Default::default();
}
