//! Workspace header (`x-workspace-id`) contracts for AIRS management clients.
#![cfg(feature = "management")]
use bytes::Bytes;
use futures_util::future::BoxFuture;
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, ErrorKind, OriginPolicy, RequestOptions, Result, Secret,
    airs::management::{models::*, *},
    auth::{AuthContext, Authentication, TokenLease, TokenProvider},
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
const DASHBOARD: &str = "https://dashboard.example/aisec";
const DLP: &str = "https://dlp.example";
const ID: &str = "550e8400-e29b-41d4-a716-446655440000";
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

struct Expected {
    method: Method,
    url: String,
    workspace: Option<String>,
    tenant: bool,
    reply: Value,
}

#[derive(Default)]
struct Wire {
    expected: Mutex<VecDeque<Expected>>,
    calls: AtomicUsize,
}
impl Wire {
    fn expect(&self, method: Method, url: String, workspace: Option<&str>, reply: Value) {
        self.expect_with_tenant(method, url, workspace, false, reply);
    }
    fn expect_with_tenant(
        &self,
        method: Method,
        url: String,
        workspace: Option<&str>,
        tenant: bool,
        reply: Value,
    ) {
        self.expected.lock().unwrap().push_back(Expected {
            method,
            url,
            workspace: workspace.map(str::to_owned),
            tenant,
            reply,
        });
    }
    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
    fn done(&self) {
        assert!(
            self.expected.lock().unwrap().is_empty(),
            "unconsumed workspace fixture"
        );
    }
}
impl Transport for Wire {
    fn send<'a>(&'a self, request: TransportRequest) -> BoxFuture<'a, Result<TransportResponse>> {
        Box::pin(async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let expected = self
                .expected
                .lock()
                .unwrap()
                .pop_front()
                .expect("unexpected transport call");
            assert_eq!(request.method(), expected.method);
            let mut url = request.url().clone();
            url.set_query(None);
            assert_eq!(url.as_str(), expected.url);
            let headers = request.headers();
            assert_eq!(
                headers.contains_key("x-tsg-id"),
                expected.tenant,
                "x-tsg-id mismatch on {}",
                expected.url
            );
            match expected.workspace {
                Some(workspace) => {
                    assert_eq!(
                        headers.get(HEADER).and_then(|value| value.to_str().ok()),
                        Some(workspace.as_str()),
                        "missing or wrong {HEADER} on {}",
                        expected.url
                    );
                    assert!(headers[HEADER].is_sensitive());
                }
                None => {
                    assert!(
                        !headers.contains_key(HEADER),
                        "unexpected {HEADER} on {}",
                        expected.url
                    );
                }
            }
            let mut response_headers = HeaderMap::new();
            response_headers.insert("content-type", HeaderValue::from_static("application/json"));
            Ok(TransportResponse::from_bytes(
                StatusCode::OK,
                response_headers,
                Bytes::from(serde_json::to_vec(&expected.reply).unwrap()),
            ))
        })
    }
}

fn raw(wire: &Arc<Wire>, token: &Arc<Token>, tsg_header: bool) -> Client {
    Client::builder(Endpoint::parse(MANAGEMENT).unwrap())
        .transport(wire.clone())
        .destination_policy(Arc::new(OriginPolicy::new(
            [MANAGEMENT, DASHBOARD, DLP].map(|url| Endpoint::parse(url).unwrap()),
        )))
        .authentication(Authentication::oauth(token.clone(), tsg_header))
        .build()
        .unwrap()
}

fn clients() -> (ManagementClient, Arc<Wire>, Arc<Token>) {
    let wire = Arc::new(Wire::default());
    let token = Token::new();
    let management = ManagementClient::new(raw(&wire, &token, false)).unwrap();
    (management, wire, token)
}

fn mgmt(path: &str) -> String {
    format!("{MANAGEMENT}{path}")
}

fn profile_request() -> CreateSecurityProfileRequest {
    CreateSecurityProfileRequest::parse(
        json!({"profile_name":"fixture","policy":{}}),
        scm_sdk::validation::Mode::Request,
    )
    .unwrap()
}

fn profile_reply(id: &str, name: &str, revision: i64) -> Value {
    json!({"profile_id":id,"profile_name":name,"revision":revision})
}

fn topic_request() -> CreateCustomTopicRequest {
    CreateCustomTopicRequest::parse(
        json!({"topic_name":"fixture"}),
        scm_sdk::validation::Mode::Request,
    )
    .unwrap()
}

fn topic_reply(id: &str, name: &str, revision: i64) -> Value {
    json!({"topic_id":id,"topic_name":name,"revision":revision,"description":"fixture","examples":[]})
}

fn api_key_request() -> ApiKeyCreateRequest {
    ApiKeyCreateRequest::parse(
        json!({
            "auth_code":"fixture-code",
            "cust_app":"fixture app",
            "revoked":false,
            "created_by":"fixture@example.test",
            "api_key_name":"fixture key",
            "rotation_time_interval":30,
            "rotation_time_unit":"days"
        }),
        scm_sdk::validation::Mode::Request,
    )
    .unwrap()
}

fn api_key_reply() -> Value {
    json!({"api_key_id":"key-id","api_key_last8":"last1234","auth_code":"fixture-code","expiration":"2030-01-01","revoked":false})
}

fn regenerate_key_request() -> ApiKeyRegenerateRequest {
    ApiKeyRegenerateRequest::parse(
        json!({"rotation_time_interval":30,"rotation_time_unit":"days"}),
        scm_sdk::validation::Mode::Request,
    )
    .unwrap()
}

fn customer_app_reply() -> Value {
    json!({"customer_appId":"app-id","tsg_id":"123456789","app_name":"fixture app","cloud_provider":"aws","environment":"prod"})
}

fn customer_app_request() -> CustomerApp {
    serde_json::from_value(customer_app_reply()).unwrap()
}

fn token_options() -> GetTokenOptions {
    let body: ClientIdAndCustomerApp =
        serde_json::from_value(json!({"client_id":"fixture","customer_app":"app"})).unwrap();
    GetTokenOptions::new(body)
}

#[tokio::test]
async fn default_workspace_header_is_sent_on_scoped_management_subclients_only() {
    let (management, wire, _) = clients();
    assert_eq!(DEFAULT_WORKSPACE_ID, "workspace_default");
    assert_eq!(management.workspace_id(), DEFAULT_WORKSPACE_ID);
    assert_eq!(management.profiles().workspace_id(), DEFAULT_WORKSPACE_ID);
    assert_eq!(management.topics().workspace_id(), DEFAULT_WORKSPACE_ID);
    assert_eq!(management.api_keys().workspace_id(), DEFAULT_WORKSPACE_ID);
    assert_eq!(
        management.customer_apps().workspace_id(),
        DEFAULT_WORKSPACE_ID
    );
    assert_eq!(management.scan_logs().workspace_id(), DEFAULT_WORKSPACE_ID);

    // Scoped subclients default to `x-workspace-id: workspace_default`.
    wire.expect(
        Method::POST,
        mgmt("/v1/mgmt/profile"),
        Some(DEFAULT_WORKSPACE_ID),
        profile_reply(ID, "fixture", 1),
    );
    management
        .profiles()
        .create(&profile_request(), None)
        .await
        .unwrap();

    wire.expect(
        Method::POST,
        mgmt("/v1/mgmt/topic"),
        Some(DEFAULT_WORKSPACE_ID),
        topic_reply(ID, "fixture", 1),
    );
    management
        .topics()
        .create(&topic_request(), None)
        .await
        .unwrap();

    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/apikeys"),
        Some(DEFAULT_WORKSPACE_ID),
        json!({}),
    );
    management
        .api_keys()
        .list_for_token(PaginationOptions::default(), None)
        .await
        .unwrap();

    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/customerapps"),
        Some(DEFAULT_WORKSPACE_ID),
        json!({}),
    );
    management
        .customer_apps()
        .list_for_token(PaginationOptions::default(), None)
        .await
        .unwrap();

    wire.expect(
        Method::POST,
        mgmt("/v1/mgmt/scanlogs"),
        Some(DEFAULT_WORKSPACE_ID),
        json!({}),
    );
    management
        .scan_logs()
        .query(&ScanLogQueryOptions::new(1, "day", 1, 10, "all"), None)
        .await
        .unwrap();

    // Unscoped subclients never send `x-workspace-id`.
    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/deploymentprofiles"),
        None,
        json!({"deployment_profiles":[],"status":"ok"}),
    );
    management
        .deployment_profiles()
        .list(DeploymentProfileListOptions::default(), None)
        .await
        .unwrap();

    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/dlpprofiles"),
        None,
        json!({"dlp_profiles":[]}),
    );
    management.dlp_profiles().list(None).await.unwrap();

    wire.expect_with_tenant(
        Method::GET,
        mgmt("/v1/mgmt/dashboard/v2/apps/appslist"),
        None,
        true,
        json!({"applications":[]}),
    );
    management
        .dashboard()
        .apps_list(&DashboardTimeRangeQuery::default(), None)
        .await
        .unwrap();

    wire.expect(
        Method::POST,
        mgmt("/v1/mgmt/oauth/client_credential/accesstoken"),
        None,
        json!({"token_type":"Bearer","issued_at":"123","client_id":"fixture","access_token":"synthetic-token","expires_in":"86400","status":"approved"}),
    );
    management
        .oauth()
        .unwrap()
        .get_access_token(&token_options(), None)
        .await
        .unwrap();

    wire.expect(
        Method::GET,
        format!("{DLP}/v2/api/data-profiles"),
        None,
        json!({"content":[]}),
    );
    management
        .dlp(Endpoint::parse(DLP).unwrap())
        .unwrap()
        .data_profiles()
        .list(&Default::default(), None)
        .await
        .unwrap();

    wire.done();
}

#[tokio::test]
async fn with_workspace_propagates_to_scoped_subclients_and_never_to_unscoped_ones() {
    let (management, wire, _) = clients();
    let custom = "ws_fixture_alpha";
    let scoped = management
        .clone()
        .with_dashboard_endpoint(Endpoint::parse(DASHBOARD).unwrap())
        .unwrap()
        .with_workspace(custom)
        .unwrap();
    let reverse = management
        .with_workspace(custom)
        .unwrap()
        .with_dashboard_endpoint(Endpoint::parse(DASHBOARD).unwrap())
        .unwrap();
    assert_eq!(reverse.workspace_id(), custom);
    assert_eq!(scoped.workspace_id(), custom);
    assert_eq!(management.workspace_id(), DEFAULT_WORKSPACE_ID);
    assert!(!format!("{scoped:?}").contains(custom));
    assert!(!format!("{:?}", scoped.profiles()).contains(custom));
    assert!(!format!("{:?}", scoped.topics()).contains(custom));
    assert!(!format!("{:?}", scoped.api_keys()).contains(custom));
    assert!(!format!("{:?}", scoped.customer_apps()).contains(custom));
    assert!(!format!("{:?}", scoped.scan_logs()).contains(custom));

    // Profiles: create, list_for_token, list, update, delete, force_delete.
    wire.expect(
        Method::POST,
        mgmt("/v1/mgmt/profile"),
        Some(custom),
        profile_reply(ID, "fixture", 1),
    );
    scoped
        .profiles()
        .create(&profile_request(), None)
        .await
        .unwrap();
    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/profiles"),
        Some(custom),
        json!({"ai_profiles":[]}),
    );
    scoped
        .profiles()
        .list_for_token(PaginationOptions::default(), None)
        .await
        .unwrap();
    wire.expect(
        Method::PUT,
        mgmt(&format!("/v1/mgmt/profile/uuid/{ID}")),
        Some(custom),
        profile_reply(ID, "fixture", 2),
    );
    scoped
        .profiles()
        .update(ID, &profile_request(), None)
        .await
        .unwrap();
    wire.expect(
        Method::DELETE,
        mgmt(&format!("/v1/mgmt/profile/{ID}")),
        Some(custom),
        json!({"message":"deleted"}),
    );
    scoped.profiles().delete(ID, None).await.unwrap();
    wire.expect(
        Method::DELETE,
        mgmt(&format!("/v1/mgmt/profile/{ID}/force")),
        Some(custom),
        json!({"message":"deleted"}),
    );
    scoped
        .profiles()
        .force_delete(ID, "fixture@example.test", None)
        .await
        .unwrap();

    // Topics: create, list_for_token, update, delete, force_delete_with_audit.
    wire.expect(
        Method::POST,
        mgmt("/v1/mgmt/topic"),
        Some(custom),
        topic_reply(ID, "fixture", 1),
    );
    scoped
        .topics()
        .create(&topic_request(), None)
        .await
        .unwrap();
    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/topics"),
        Some(custom),
        json!({"custom_topics":[]}),
    );
    scoped
        .topics()
        .list_for_token(PaginationOptions::default(), None)
        .await
        .unwrap();
    wire.expect(
        Method::PUT,
        mgmt(&format!("/v1/mgmt/topic/uuid/{ID}")),
        Some(custom),
        topic_reply(ID, "fixture", 2),
    );
    scoped
        .topics()
        .update(ID, &topic_request(), None)
        .await
        .unwrap();
    wire.expect(
        Method::DELETE,
        mgmt(&format!("/v1/mgmt/topic/{ID}")),
        Some(custom),
        json!({"message":"deleted"}),
    );
    scoped.topics().delete(ID, None).await.unwrap();
    wire.expect(
        Method::DELETE,
        mgmt(&format!("/v1/mgmt/topic/{ID}/force")),
        Some(custom),
        json!({"message":"deleted"}),
    );
    scoped
        .topics()
        .force_delete_with_audit(ID, "fixture@example.test", None)
        .await
        .unwrap();

    // API keys: create, list, regenerate, delete.
    wire.expect(
        Method::POST,
        mgmt("/v1/mgmt/apikey"),
        Some(custom),
        api_key_reply(),
    );
    scoped
        .api_keys()
        .create(&api_key_request(), None)
        .await
        .unwrap();
    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/apikeys/tsg/123456789"),
        Some(custom),
        json!({"api_keys":[]}),
    );
    scoped
        .api_keys()
        .list(PaginationOptions::default(), None)
        .await
        .unwrap();
    wire.expect(
        Method::POST,
        mgmt(&format!("/v1/mgmt/apikey/regenerate/{ID}")),
        Some(custom),
        api_key_reply(),
    );
    scoped
        .api_keys()
        .regenerate(ID, &regenerate_key_request(), None)
        .await
        .unwrap();
    wire.expect(
        Method::DELETE,
        mgmt("/v1/mgmt/apikey/delete/fixture-key"),
        Some(custom),
        json!({"message":"deleted"}),
    );
    scoped
        .api_keys()
        .delete("fixture-key", "fixture@example.test", None)
        .await
        .unwrap();

    // Customer apps: get, list, update, delete.
    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/customerapp"),
        Some(custom),
        customer_app_reply(),
    );
    scoped
        .customer_apps()
        .get("fixture app", None)
        .await
        .unwrap();
    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/customerapp/tsg/123456789"),
        Some(custom),
        json!({"customer_apps":[]}),
    );
    scoped
        .customer_apps()
        .list(PaginationOptions::default(), None)
        .await
        .unwrap();
    wire.expect(
        Method::PUT,
        mgmt("/v1/mgmt/customerapp"),
        Some(custom),
        customer_app_reply(),
    );
    scoped
        .customer_apps()
        .update("app-id", &customer_app_request(), None)
        .await
        .unwrap();
    wire.expect(
        Method::DELETE,
        mgmt("/v1/mgmt/customerapp"),
        Some(custom),
        json!({"message":"deleted"}),
    );
    scoped
        .customer_apps()
        .delete("fixture app", "fixture@example.test", None)
        .await
        .unwrap();

    // Scan logs: query.
    wire.expect(
        Method::POST,
        mgmt("/v1/mgmt/scanlogs"),
        Some(custom),
        json!({}),
    );
    scoped
        .scan_logs()
        .query(&ScanLogQueryOptions::new(1, "day", 1, 10, "all"), None)
        .await
        .unwrap();

    // Unscoped subclients stay header-free, and dashboard keeps its custom endpoint.
    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/deploymentprofiles"),
        None,
        json!({"deployment_profiles":[],"status":"ok"}),
    );
    scoped
        .deployment_profiles()
        .list(DeploymentProfileListOptions::default(), None)
        .await
        .unwrap();
    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/dlpprofiles"),
        None,
        json!({"dlp_profiles":[]}),
    );
    scoped.dlp_profiles().list(None).await.unwrap();
    wire.expect_with_tenant(
        Method::GET,
        format!("{DASHBOARD}/v1/mgmt/dashboard/v2/apps/appslist"),
        None,
        true,
        json!({"applications":[]}),
    );
    scoped
        .dashboard()
        .apps_list(&DashboardTimeRangeQuery::default(), None)
        .await
        .unwrap();
    wire.expect(
        Method::POST,
        mgmt("/v1/mgmt/oauth/client_credential/accesstoken"),
        None,
        json!({"token_type":"Bearer","issued_at":"123","client_id":"fixture","access_token":"synthetic-token","expires_in":"86400","status":"approved"}),
    );
    scoped
        .oauth()
        .unwrap()
        .get_access_token(&token_options(), None)
        .await
        .unwrap();
    wire.expect(
        Method::GET,
        format!("{DLP}/v2/api/data-profiles"),
        None,
        json!({"content":[]}),
    );
    scoped
        .dlp(Endpoint::parse(DLP).unwrap())
        .unwrap()
        .data_profiles()
        .list(&Default::default(), None)
        .await
        .unwrap();

    // Resetting returns to workspace_default while preserving dashboard endpoint override.
    let reset = scoped.with_default_workspace();
    assert_eq!(reset.workspace_id(), DEFAULT_WORKSPACE_ID);
    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/profiles"),
        Some(DEFAULT_WORKSPACE_ID),
        json!({"ai_profiles":[]}),
    );
    reset
        .profiles()
        .list_for_token(PaginationOptions::default(), None)
        .await
        .unwrap();
    wire.expect_with_tenant(
        Method::GET,
        format!("{DASHBOARD}/v1/mgmt/dashboard/v2/apps/appslist"),
        None,
        true,
        json!({"applications":[]}),
    );
    reset
        .dashboard()
        .apps_list(&DashboardTimeRangeQuery::default(), None)
        .await
        .unwrap();

    // Original management facade remains unchanged.
    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/profiles"),
        Some(DEFAULT_WORKSPACE_ID),
        json!({"ai_profiles":[]}),
    );
    management
        .profiles()
        .list_for_token(PaginationOptions::default(), None)
        .await
        .unwrap();
    wire.done();
}

#[tokio::test]
async fn standalone_scoped_subclients_default_override_and_reset_workspace() {
    let wire = Arc::new(Wire::default());
    let token = Token::new();
    let client = raw(&wire, &token, true);
    let custom = "ws_fixture_beta";

    let profiles = ProfilesClient::new(client.clone()).unwrap();
    assert_eq!(profiles.workspace_id(), DEFAULT_WORKSPACE_ID);
    let profiles_scoped = profiles.with_workspace(custom).unwrap();
    assert_eq!(profiles_scoped.workspace_id(), custom);
    assert_eq!(profiles.workspace_id(), DEFAULT_WORKSPACE_ID);
    assert!(!format!("{profiles_scoped:?}").contains(custom));
    wire.expect_with_tenant(
        Method::POST,
        mgmt("/v1/mgmt/profile"),
        Some(custom),
        true,
        profile_reply(ID, "fixture", 1),
    );
    profiles_scoped
        .create(&profile_request(), None)
        .await
        .unwrap();
    wire.expect_with_tenant(
        Method::POST,
        mgmt("/v1/mgmt/profile"),
        Some(DEFAULT_WORKSPACE_ID),
        true,
        profile_reply(ID, "fixture", 1),
    );
    profiles_scoped
        .with_default_workspace()
        .create(&profile_request(), None)
        .await
        .unwrap();

    let topics = TopicsClient::new(client.clone())
        .unwrap()
        .with_workspace(custom)
        .unwrap();
    assert_eq!(topics.workspace_id(), custom);
    wire.expect_with_tenant(
        Method::GET,
        mgmt("/v1/mgmt/topics"),
        Some(custom),
        true,
        json!({"custom_topics":[]}),
    );
    topics
        .list_for_token(PaginationOptions::default(), None)
        .await
        .unwrap();

    let api_keys = ApiKeysClient::new(client.clone())
        .unwrap()
        .with_workspace(custom)
        .unwrap();
    assert_eq!(api_keys.workspace_id(), custom);
    wire.expect_with_tenant(
        Method::GET,
        mgmt("/v1/mgmt/apikeys"),
        Some(custom),
        true,
        json!({"api_keys":[]}),
    );
    api_keys
        .list_for_token(PaginationOptions::default(), None)
        .await
        .unwrap();

    let apps = CustomerAppsClient::new(client.clone())
        .unwrap()
        .with_workspace(custom)
        .unwrap();
    assert_eq!(apps.workspace_id(), custom);
    wire.expect_with_tenant(
        Method::GET,
        mgmt("/v1/mgmt/customerapps"),
        Some(custom),
        true,
        json!({"customer_apps":[]}),
    );
    apps.list_for_token(PaginationOptions::default(), None)
        .await
        .unwrap();

    let logs = ScanLogsClient::new(client)
        .unwrap()
        .with_workspace(custom)
        .unwrap();
    assert_eq!(logs.workspace_id(), custom);
    wire.expect_with_tenant(
        Method::POST,
        mgmt("/v1/mgmt/scanlogs"),
        Some(custom),
        true,
        json!({}),
    );
    logs.query(&ScanLogQueryOptions::new(1, "day", 1, 10, "all"), None)
        .await
        .unwrap();

    wire.done();
}

#[tokio::test]
async fn pagination_and_lookup_helpers_preserve_workspace_across_every_page() {
    let (management, wire, _) = clients();
    let custom = "ws_fixture_pages";
    let scoped = management.with_workspace(custom).unwrap();

    // Multi-page profile list_all preserves workspace on every page.
    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/profiles/tsg/123456789"),
        Some(custom),
        json!({"ai_profiles":[profile_reply(ID, "fixture", 1)],"next_offset":1}),
    );
    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/profiles/tsg/123456789"),
        Some(custom),
        json!({"ai_profiles":[profile_reply("other", "fixture", 2)],"next_offset":0}),
    );
    let all = scoped
        .profiles()
        .list_all(ProfileListAllOptions::default(), None)
        .await
        .unwrap();
    assert_eq!(all.items.len(), 2);

    // Profile get / get_by_name preserve workspace.
    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/profiles/tsg/123456789"),
        Some(custom),
        json!({"ai_profiles":[profile_reply(ID, "fixture", 1)]}),
    );
    assert_eq!(
        scoped.profiles().get(ID, None).await.unwrap().profile_name,
        "fixture"
    );

    // Topic latest_only walk preserves workspace on every page.
    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/topics/tsg/123456789"),
        Some(custom),
        json!({"custom_topics":[topic_reply(ID, "fixture", 1)],"next_offset":1}),
    );
    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/topics/tsg/123456789"),
        Some(custom),
        json!({"custom_topics":[topic_reply("newer", "fixture", 2)],"next_offset":0}),
    );
    let mut topic_options = TopicListOptions::default();
    topic_options.latest_only = true;
    let latest = scoped.topics().list(topic_options, None).await.unwrap();
    assert_eq!(latest.custom_topics.into_option().unwrap().len(), 1);

    // API key and customer app collections preserve workspace.
    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/apikeys/tsg/123456789"),
        Some(custom),
        json!({"api_keys":[api_key_reply()]}),
    );
    assert_eq!(
        scoped
            .api_keys()
            .list_all(ApiKeyListAllOptions::default(), None)
            .await
            .unwrap()
            .items
            .len(),
        1
    );

    wire.expect(
        Method::GET,
        mgmt("/v1/mgmt/customerapp/tsg/123456789"),
        Some(custom),
        json!({"customer_apps":[customer_app_reply()]}),
    );
    assert_eq!(
        scoped
            .customer_apps()
            .list_all(CustomerAppListAllOptions::default(), None)
            .await
            .unwrap()
            .items
            .len(),
        1
    );

    wire.done();
}

#[tokio::test]
async fn invalid_workspace_identifiers_fail_validation_before_auth_or_transport() {
    let (management, wire, token) = clients();
    let too_long = "w".repeat(257);
    for invalid in [
        "",
        " ",
        "workspace a",
        "workspace\t",
        "workspace\n",
        "workspace\r\n",
        "wörkspace",
        too_long.as_str(),
    ] {
        let error = management.with_workspace(invalid).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Validation);
        if !invalid.trim().is_empty() {
            assert!(!format!("{error:?} {error}").contains(invalid));
        }
        assert_eq!(
            management
                .profiles()
                .with_workspace(invalid)
                .unwrap_err()
                .kind(),
            ErrorKind::Validation
        );
        assert_eq!(
            management
                .topics()
                .with_workspace(invalid)
                .unwrap_err()
                .kind(),
            ErrorKind::Validation
        );
        assert_eq!(
            management
                .api_keys()
                .with_workspace(invalid)
                .unwrap_err()
                .kind(),
            ErrorKind::Validation
        );
        assert_eq!(
            management
                .customer_apps()
                .with_workspace(invalid)
                .unwrap_err()
                .kind(),
            ErrorKind::Validation
        );
        assert_eq!(
            management
                .scan_logs()
                .with_workspace(invalid)
                .unwrap_err()
                .kind(),
            ErrorKind::Validation
        );
    }
    management.with_workspace(&"w".repeat(256)).unwrap();
    management.with_workspace(DEFAULT_WORKSPACE_ID).unwrap();
    assert_eq!(wire.calls(), 0);
    assert_eq!(token.calls(), 0);
}
