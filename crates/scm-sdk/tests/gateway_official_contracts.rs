//! Operations and contracts adopted from the official Prisma AIRS AI Gateway
//! specification (PaloAltoNetworks/openapi 22c32c3).
#![cfg(feature = "gateway")]
#[path = "adoption/mod.rs"]
mod adoption;
use adoption::{ADOPTION_WIRE as WIRE, Expected, Token, Wire, cases, number, text};
use http::Method;
use scm_sdk::{
    Client, Endpoint, ErrorKind, OriginPolicy, Result, Secret,
    airs::gateway::{models::official, models::*, *},
    auth::Authentication,
    constants::{AI_GATEWAY_SECRET_FIELDS, AIGatewaySecretOperation},
    data::Patch,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::sync::Arc;

const CONTROL: &str = "https://gateway-control.example/ai_gw/v2";
const ADMIN: &str = "https://gateway-admin.example/ai_gw/admin/v2";
const IAM: &str = "https://gateway-iam.example/iam";
const WORKSPACES: &str = "https://workspace-service.example/airs/workspace/v1";
const RUNTIME: &str = "https://gateway-runtime.example/v1";
const ID: &str = "550e8400-e29b-41d4-a716-446655440000";
const WORKSPACE: &str = "660e8400-e29b-41d4-a716-446655440000";

struct Harness {
    gateway: AIGatewayClient,
    workspaces: WorkspaceServiceClient,
    runtime: RuntimeClient,
    wire: Arc<Wire>,
    token: Arc<Token>,
}
fn harness() -> Harness {
    let wire = Arc::new(Wire::default());
    let token = Token::new();
    let endpoint = |url: &str| Endpoint::parse(url).unwrap();
    let control = Client::builder(endpoint(CONTROL))
        .transport(wire.clone())
        .destination_policy(Arc::new(OriginPolicy::new(
            [CONTROL, ADMIN, IAM, WORKSPACES].map(endpoint),
        )))
        .authentication(Authentication::oauth(token.clone(), true))
        .build()
        .unwrap();
    let gateway = AIGatewayClient::new(control, endpoint(ADMIN), endpoint(IAM)).unwrap();
    let workspaces = gateway.workspace_service(endpoint(WORKSPACES)).unwrap();
    let runtime = Client::builder(endpoint(RUNTIME))
        .transport(wire.clone())
        .authentication(
            Authentication::runtime_key(Secret::new("fixture-runtime-key").unwrap()).unwrap(),
        )
        .build()
        .unwrap();
    Harness {
        gateway,
        workspaces,
        runtime: RuntimeClient::new(runtime).unwrap(),
        wire,
        token,
    }
}
fn typed<T: DeserializeOwned>(value: &Value) -> T {
    serde_json::from_slice(&serde_json::to_vec(value).unwrap())
        .expect("fixture decodes as its typed request")
}
fn wire_value<T: Serialize>(value: Result<T>) -> Result<Value> {
    value.map(|value| serde_json::to_value(value).unwrap())
}

async fn call(h: &Harness, case: &Value) -> Result<Value> {
    let query = &case["query"];
    let ids = &case["pathParameters"];
    let id = |name: &str| ids[name].as_str().unwrap();
    let body = &case["body"];
    let class = case["call"]["className"].as_str().unwrap();
    let member = case["call"]["member"].as_str().unwrap();
    let egress = h.gateway.egress_allowlist();
    match (class, member) {
        ("AIGatewayEgressAllowlistClient", "list") => {
            let mut options = EgressAllowlistListOptions::default();
            options.search = text(query, "search");
            options.current_page = number(query, "current_page");
            options.page_size = number(query, "page_size").map(|v| v as u32);
            wire_value(egress.list(&options, None).await)
        }
        ("AIGatewayEgressAllowlistClient", "create") => {
            wire_value(egress.create(&typed(body), None).await)
        }
        ("AIGatewayEgressAllowlistClient", "get") => {
            wire_value(egress.get(id("egressAllowlistId"), None).await)
        }
        ("AIGatewayEgressAllowlistClient", "update") => wire_value(
            egress
                .update(id("egressAllowlistId"), &typed(body), None)
                .await,
        ),
        ("AIGatewayEgressAllowlistClient", "delete") => {
            wire_value(egress.delete(id("egressAllowlistId"), None).await)
        }
        ("RuntimeClient", "create_message") => {
            wire_value(h.runtime.create_message(&typed(body), None).await)
        }
        ("RuntimeClient", "count_message_tokens") => {
            wire_value(h.runtime.count_message_tokens(&typed(body), None).await)
        }
        ("RuntimeClient", "create_decisions") => {
            wire_value(h.runtime.create_decisions(&typed(body), None).await)
        }
        ("WorkspaceServiceClient", "list") => {
            let mut options = WorkspaceServiceListOptions::default();
            options.limit = number(query, "limit").map(|v| v as u32);
            options.offset = number(query, "offset");
            options.name = text(query, "name");
            options.exact_name = text(query, "exact_name");
            wire_value(h.workspaces.list(&options, None).await)
        }
        ("WorkspaceServiceClient", "create") => {
            wire_value(h.workspaces.create(&typed(body), None).await)
        }
        ("WorkspaceServiceClient", "get") => wire_value(h.workspaces.get(id("id"), None).await),
        ("WorkspaceServiceClient", "update") => {
            wire_value(h.workspaces.update(id("id"), &typed(body), None).await)
        }
        key => panic!("unbound fixture call {key:?}"),
    }
}

#[tokio::test]
async fn all_12_adopted_operations_match_their_independent_wire_fixtures() {
    let mut operations = std::collections::BTreeSet::new();
    for case in cases(WIRE, "ai-gateway") {
        let h = harness();
        let base = match case["call"]["className"].as_str().unwrap() {
            "AIGatewayEgressAllowlistClient" => ADMIN,
            "WorkspaceServiceClient" => WORKSPACES,
            _ => RUNTIME,
        };
        h.wire.push(Expected::from_case(base, &case));
        let actual = call(&h, &case)
            .await
            .unwrap_or_else(|error| panic!("{}: {error:?}", case["name"]));
        // Typed models must return exactly the wire value they received.
        assert_eq!(
            actual,
            case.get("responseBody").cloned().unwrap_or(Value::Null),
            "{}",
            case["name"]
        );
        h.wire.done();
        operations.insert(case["operationId"].as_str().unwrap().to_owned());
    }
    assert_eq!(operations.len(), 12);
}

#[tokio::test]
async fn invalid_requests_are_rejected_before_authentication() {
    let h = harness();
    let validation = |result: Result<Value>| {
        assert_eq!(result.unwrap_err().kind(), ErrorKind::Validation);
    };
    let egress = h.gateway.egress_allowlist();
    validation(wire_value(egress.get("not-a-uuid", None).await));
    validation(wire_value(egress.delete("", None).await));
    // An update must change the domain or the description.
    validation(wire_value(
        egress.update(ID, &typed(&json!({})), None).await,
    ));
    validation(wire_value(
        egress
            .create(&typed(&json!({"domain": "d".repeat(256)})), None)
            .await,
    ));
    validation(wire_value(
        egress.create(&typed(&json!({"domain": ""})), None).await,
    ));
    let mut options = WorkspaceServiceListOptions::default();
    options.limit = Some(101);
    validation(wire_value(h.workspaces.list(&options, None).await));
    validation(wire_value(h.workspaces.get("not-a-uuid", None).await));
    // The official specification documents no streaming response for messages.
    validation(wire_value(
        h.runtime
            .create_message(
                &typed(&json!({"model":"m","max_tokens":16,"stream":true,
                    "messages":[{"role":"user","content":"hello"}]})),
                None,
            )
            .await,
    ));
    validation(wire_value(
        h.runtime
            .create_message(
                &typed(&json!({"model":"m","max_tokens":16,"messages":[{"role":"narrator","content":"x"}]})),
                None,
            )
            .await,
    ));
    assert_eq!(h.wire.calls(), 0);
    assert_eq!(h.token.calls(), 0);
}

fn refused(base: &str, method: Method, path: &str) -> Expected {
    Expected::new(base, method, path, json!({"message":"refused"})).status(404)
}

#[tokio::test]
async fn a_selected_workspace_reaches_exactly_the_control_plane_routes_that_declare_it() {
    let h = harness();
    let scoped = h.gateway.with_workspace(WORKSPACE).unwrap();
    assert_eq!(scoped.workspace_id(), Some(WORKSPACE));
    assert_eq!(h.gateway.workspace_id(), None);
    let with = |expected: Expected| expected.query("workspace_id", &[WORKSPACE]);
    // Item routes that 0.2.6 could not scope.
    h.wire.push(with(refused(
        CONTROL,
        Method::GET,
        &format!("/guardrails/{ID}"),
    )));
    scoped.guardrails().get(ID, None).await.unwrap_err();
    h.wire.push(with(refused(
        CONTROL,
        Method::DELETE,
        &format!("/guardrails/{ID}"),
    )));
    scoped.guardrails().delete(ID, None).await.unwrap_err();
    h.wire.push(with(refused(
        CONTROL,
        Method::GET,
        &format!("/configs/{ID}"),
    )));
    scoped.configs().get(ID, None).await.unwrap_err();
    h.wire.push(with(refused(
        CONTROL,
        Method::DELETE,
        &format!("/configs/{ID}"),
    )));
    scoped.configs().delete(ID, None).await.unwrap_err();
    h.wire.push(with(refused(
        CONTROL,
        Method::GET,
        &format!("/providers/{ID}"),
    )));
    scoped.providers().get(ID, None).await.unwrap_err();
    h.wire
        .push(with(refused(CONTROL, Method::GET, "/mcp-servers/server-1")));
    scoped
        .mcp_servers()
        .get("server-1", None)
        .await
        .unwrap_err();
    h.wire.push(with(refused(
        CONTROL,
        Method::DELETE,
        "/policies/rate-limits/policy-1",
    )));
    scoped
        .rate_limits()
        .delete("policy-1", None)
        .await
        .unwrap_err();
    h.wire.push(with(refused(
        CONTROL,
        Method::DELETE,
        "/policies/usage-limits/policy-1",
    )));
    scoped
        .usage_limits()
        .delete("policy-1", None)
        .await
        .unwrap_err();
    // A call that names its own workspace is never given a second one.
    h.wire
        .push(refused(CONTROL, Method::GET, "/guardrails").query("workspace_id", &[ID]));
    scoped
        .guardrails()
        .list(&AIGatewayWorkspaceScopedListOptions::new(ID), None)
        .await
        .unwrap_err();
    // Admin-plane routes and routes outside the official table stay unscoped.
    h.wire
        .push(refused(ADMIN, Method::GET, &format!("/integrations/{ID}")));
    scoped.integrations().get(ID, None).await.unwrap_err();
    h.wire.push(refused(
        ADMIN,
        Method::GET,
        &format!("/egress-allowlist/{ID}"),
    ));
    scoped.egress_allowlist().get(ID, None).await.unwrap_err();
    // Without a selection the wire is exactly what 0.2.6 sent.
    h.wire
        .push(refused(CONTROL, Method::GET, &format!("/guardrails/{ID}")));
    h.gateway.guardrails().get(ID, None).await.unwrap_err();
    h.wire
        .push(refused(CONTROL, Method::GET, &format!("/configs/{ID}")));
    scoped
        .without_workspace()
        .configs()
        .get(ID, None)
        .await
        .unwrap_err();
    h.wire.done();
    for invalid in [
        "",
        "workspace",
        "not-a-uuid",
        "660e8400e29b41d4a716446655440000 ",
    ] {
        assert_eq!(
            h.gateway.with_workspace(invalid).unwrap_err().kind(),
            ErrorKind::Validation
        );
    }
    assert!(!format!("{scoped:?}").contains(WORKSPACE));
}

fn integration() -> Value {
    json!({"organisation_id":"123456789","ai_provider_id":ID,"name":"fixture","slug":"fixture"})
}

#[tokio::test]
async fn integration_tags_are_written_filtered_and_validated() {
    let h = harness();
    let integrations = h.gateway.integrations();
    // Create and update carry tags; an explicit null clears them on update.
    let mut create = integration();
    create["tags"] = json!({"env":"prod","team":"security"});
    h.wire.push(
        Expected::new(
            ADMIN,
            Method::POST,
            "/integrations",
            json!({"id":ID,"slug":"fixture"}),
        )
        .body(create.clone()),
    );
    let request: GatewayIntegrationCreateRequest = typed(&create);
    assert!(matches!(&request.tags, Patch::Value(tags) if tags.iter().count() == 2));
    integrations.create(&request, None).await.unwrap();
    for tags in [json!({"env":"dev"}), Value::Null] {
        let update = json!({"name":"renamed","tags":tags});
        h.wire.push(
            Expected::new(
                ADMIN,
                Method::PUT,
                &format!("/integrations/{ID}"),
                json!({}),
            )
            .body(update.clone()),
        );
        let request: GatewayIntegrationUpdateRequest = typed(&update);
        integrations.update(ID, &request, None).await.unwrap();
    }
    // The official list filters reach the wire; the frozen list sends none.
    let mut options = GatewayIntegrationsListOptions::default();
    options.current_page = Some(0);
    options.page_size = Some(25);
    options.workspace_id = Some(WORKSPACE.into());
    options.r#type = Some("workspace".into());
    options.tags = Some(mcp_tags_filter([("env", "prod")]).unwrap());
    let page = json!({"object":"list","total":0,"data":[]});
    h.wire.push(
        Expected::new(ADMIN, Method::GET, "/integrations", page.clone())
            .query("current_page", &["0"])
            .query("page_size", &["25"])
            .query("workspace_id", &[WORKSPACE])
            .query("type", &["workspace"])
            .query("tags", &[r#"{"env":"prod"}"#]),
    );
    integrations
        .list_with_options(&options, None)
        .await
        .unwrap();
    h.wire
        .push(Expected::new(ADMIN, Method::GET, "/integrations", page));
    integrations.list(None).await.unwrap();
    h.wire.done();
    // Invalid tags, filters and enumerations never leave the process.
    let before = (h.wire.calls(), h.token.calls());
    for invalid in [json!({"env":1}), json!(["env"]), json!("env")] {
        let mut body = integration();
        body["tags"] = invalid;
        let request: GatewayIntegrationCreateRequest = typed(&body);
        let error = integrations.create(&request, None).await.unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Validation);
    }
    // The cloned update contract keeps its frozen "at least one member" rule.
    let empty: GatewayIntegrationUpdateRequest = typed(&json!({}));
    assert_eq!(
        integrations
            .update(ID, &empty, None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );
    for (tags, kind) in [
        (Some("not json"), None),
        (Some(r#"{"env":1}"#), None),
        (None, Some("team")),
    ] {
        let mut options = GatewayIntegrationsListOptions::default();
        options.tags = tags.map(str::to_owned);
        options.r#type = kind.map(str::to_owned);
        let error = integrations
            .list_with_options(&options, None)
            .await
            .unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Validation);
    }
    assert_eq!((h.wire.calls(), h.token.calls()), before);
}

#[test]
fn oauth_client_secrets_in_provider_configurations_are_redacted() {
    let body = scm_sdk::data::JsonValue::new(json!({"key":"synthetic-key","configurations":{
        "oauth_client_id":"client","oauth_client_secret":"synthetic-secret",
        "aws_secret_access_key":"synthetic-aws"}}));
    let text = |value: &scm_sdk::data::JsonValue| value.as_value().to_string();
    for operation in [
        AIGatewaySecretOperation::IntegrationsCreate,
        AIGatewaySecretOperation::IntegrationsUpdate,
    ] {
        let redacted = redact_ai_gateway_official_secrets(operation, &body, None).unwrap();
        assert!(
            !text(&redacted).contains("synthetic-"),
            "{}",
            text(&redacted)
        );
        assert_eq!(
            redacted.as_value()["configurations"]["oauth_client_id"],
            "client"
        );
        // The frozen helper keeps exact 0.34.0 parity and leaves the new member alone.
        let frozen = redact_ai_gateway_secrets(operation, &body, None).unwrap();
        assert_eq!(
            frozen.as_value()["configurations"]["oauth_client_secret"],
            "synthetic-secret"
        );
        assert!(!text(&frozen).contains("synthetic-aws"));
    }
    let provider = redact_ai_gateway_official_secrets(
        AIGatewaySecretOperation::ProvidersGet,
        &body,
        Some(scm_sdk::constants::GatewaySecretDirection::Response),
    )
    .unwrap();
    assert!(!text(&provider).contains("synthetic-"));
    // Operations without added members behave exactly like the frozen helper.
    let other = AIGatewaySecretOperation::PluginsCreate;
    assert_eq!(
        text(&redact_ai_gateway_official_secrets(other, &body, None).unwrap()),
        text(&redact_ai_gateway_secrets(other, &body, None).unwrap())
    );
    assert_eq!(AI_GATEWAY_OFFICIAL_SECRET_FIELDS.len(), 3);
    assert_eq!(AI_GATEWAY_SECRET_FIELDS.len(), 21);
    // Typed official configuration models carry the new members.
    let config: official::AnthropicConfiguration = typed(&json!({
        "provider_auth_type":"wif","oauth_client_id":"client","oauth_client_secret":"synthetic-secret"}));
    assert!(!format!("{config:?}").contains("synthetic-secret"));
    let config: official::OpenAIConfiguration =
        typed(&json!({"provider_auth_type":"oauthClientCredentials","is_key_required":false}));
    assert!(matches!(config.is_key_required, Patch::Value(false)));
}
