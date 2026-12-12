//! Workspace selection adopted from the pinned pan.dev 5c22b41 Red Team documents.
#![cfg(feature = "red-team")]
#[path = "adoption/mod.rs"]
mod adoption;
use adoption::{Expected, Token, Wire};
use http::Method;
use scm_sdk::{
    Client, Endpoint, Error, ErrorKind, OriginPolicy, airs::red_team::*, auth::Authentication,
};
use serde_json::{Value, json};
use std::sync::Arc;

const DATA: &str = "https://red-team-data.example/api";
const MANAGEMENT: &str = "https://red-team-management.example/api";
const BROKER: &str = "https://red-team-broker.example/api";
const ID: &str = "550e8400-e29b-41d4-a716-446655440000";
const HEADER: &str = "x-workspace-id";

fn raw(wire: &Arc<Wire>, token: &Arc<Token>, base: &str) -> Client {
    Client::builder(Endpoint::parse(base).unwrap())
        .transport(wire.clone())
        .destination_policy(Arc::new(OriginPolicy::new(
            [DATA, MANAGEMENT, BROKER].map(|url| Endpoint::parse(url).unwrap()),
        )))
        .authentication(Authentication::oauth(token.clone(), true))
        .build()
        .unwrap()
}
fn clients() -> (RedTeamClient, Arc<Wire>, Arc<Token>) {
    let wire = Arc::new(Wire::default());
    let token = Token::new();
    let client = RedTeamClient::new(
        raw(&wire, &token, DATA),
        Endpoint::parse(MANAGEMENT).unwrap(),
        Endpoint::parse(BROKER).unwrap(),
    )
    .unwrap();
    (client, wire, token)
}
fn refusal(base: &str, method: Method, path: &str, code: &str) -> Expected {
    Expected::new(
        base,
        method,
        path,
        json!({"code": code, "message": "workspace-private-detail"}),
    )
    .status(403)
}

#[tokio::test]
async fn management_and_broker_operations_carry_the_selected_workspace() {
    let (client, wire, _) = clients();
    let scoped = client.with_workspace("workspace-a").unwrap();
    // Management plane: a refusal is classified from its allowlisted code only.
    wire.push(
        refusal(
            MANAGEMENT,
            Method::GET,
            &format!("/v1/target/{ID}"),
            "missing_scope_access",
        )
        .header(HEADER, "workspace-a"),
    );
    let error = scoped.targets().get(ID, None).await.unwrap_err();
    assert_eq!(error.status(), Some(403));
    assert_eq!(
        WorkspaceScopeError::from_error(&error),
        Some(WorkspaceScopeError::MissingScopeAccess)
    );
    assert_eq!(
        WorkspaceScopeError::MissingScopeAccess.code(),
        "missing_scope_access"
    );
    assert!(!format!("{error:?} {error}").contains("workspace-private-detail"));
    assert!(!format!("{scoped:?}").contains("workspace-a"));
    // Broker plane.
    wire.push(
        refusal(
            BROKER,
            Method::GET,
            "/v1/channels/stats",
            "missing_scope_header",
        )
        .header(HEADER, "workspace-a"),
    );
    let error = scoped
        .network_broker()
        .get_channel_stats(None)
        .await
        .unwrap_err();
    assert_eq!(
        WorkspaceScopeError::from_error(&error),
        Some(WorkspaceScopeError::MissingScopeHeader)
    );
    // Data plane.
    wire.push(
        refusal(
            DATA,
            Method::GET,
            &format!("/v1/scan/{ID}"),
            "missing_scope_access",
        )
        .header(HEADER, "workspace-a"),
    );
    scoped.scans().get(ID, None).await.unwrap_err();
    // The original facade is untouched: no header without a selection.
    wire.push(
        refusal(
            MANAGEMENT,
            Method::GET,
            &format!("/v1/target/{ID}"),
            "missing_scope_header",
        )
        .without_header(HEADER),
    );
    client.targets().get(ID, None).await.unwrap_err();
    wire.done();
}

#[tokio::test]
async fn operations_that_declare_no_workspace_scope_never_carry_the_header() {
    let (client, wire, _) = clients();
    let scoped = client.with_workspace("workspace-a").unwrap();
    let plain = |base: &str, method: Method, path: &str| {
        refusal(base, method, path, "missing_scope_header").without_header(HEADER)
    };
    // The six operations the pinned documents leave unscoped.
    wire.push(plain(MANAGEMENT, Method::GET, "/v1/adapters/config"));
    scoped.adapters().get_config(None).await.unwrap_err();
    wire.push(plain(DATA, Method::GET, "/v1/categories"));
    scoped.scans().get_categories(None).await.unwrap_err();
    wire.push(plain(DATA, Method::POST, "/v1/metering/quota"));
    scoped.get_quota(None).await.unwrap_err();
    wire.push(plain(DATA, Method::GET, "/v1/languages"));
    scoped.get_languages(None).await.unwrap_err();
    wire.push(plain(MANAGEMENT, Method::GET, "/v1/languages"));
    scoped.get_management_languages(None).await.unwrap_err();
    wire.push(plain(DATA, Method::GET, "/v1/scan/scan-metadata"));
    scoped.get_scan_metadata(None).await.unwrap_err();
    // Endpoints outside the pinned documents stay unscoped as well.
    wire.push(plain(MANAGEMENT, Method::GET, "/v1/eula/status"));
    scoped.eula().get_status(None).await.unwrap_err();
    wire.push(plain(MANAGEMENT, Method::GET, "/v1/instances/tenant-a"));
    scoped
        .instances()
        .get_instance("tenant-a", None)
        .await
        .unwrap_err();
    wire.push(plain(
        MANAGEMENT,
        Method::GET,
        "/v1/template/target-templates",
    ));
    let _ = scoped.targets().get_target_templates(None).await;
    wire.done();
}

#[tokio::test]
async fn standalone_resource_clients_select_and_report_their_workspace() {
    let wire = Arc::new(Wire::default());
    let token = Token::new();
    let targets = RedTeamTargetsClient::new(raw(&wire, &token, MANAGEMENT)).unwrap();
    assert_eq!(targets.workspace_id(), None);
    let scoped = targets.with_workspace("workspace-b").unwrap();
    assert_eq!(scoped.workspace_id(), Some("workspace-b"));
    wire.push(
        refusal(
            MANAGEMENT,
            Method::GET,
            &format!("/v1/target/{ID}"),
            "missing_scope_access",
        )
        .header(HEADER, "workspace-b"),
    );
    scoped.get(ID, None).await.unwrap_err();
    wire.push(
        refusal(
            MANAGEMENT,
            Method::GET,
            &format!("/v1/target/{ID}"),
            "missing_scope_access",
        )
        .without_header(HEADER),
    );
    targets.get(ID, None).await.unwrap_err();
    let broker = RedTeamNetworkBrokerClient::new(raw(&wire, &token, BROKER))
        .unwrap()
        .with_workspace("workspace-b")
        .unwrap();
    wire.push(
        refusal(
            BROKER,
            Method::GET,
            &format!("/v1/channels/{ID}"),
            "missing_scope_access",
        )
        .header(HEADER, "workspace-b"),
    );
    broker.get_channel(ID, None).await.unwrap_err();
    wire.done();
}

#[tokio::test]
async fn invalid_workspace_identifiers_are_rejected_before_any_request() {
    let (client, wire, token) = clients();
    let long = "w".repeat(257);
    for invalid in [
        "",
        " ",
        "workspace a",
        "workspace\n",
        "wörkspace",
        long.as_str(),
    ] {
        let error = client.with_workspace(invalid).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Validation);
        assert_eq!(
            client.targets().with_workspace(invalid).unwrap_err().kind(),
            ErrorKind::Validation
        );
    }
    client.with_workspace(&"w".repeat(256)).unwrap();
    client.with_workspace(ID).unwrap();
    assert_eq!(wire.calls(), 0);
    assert_eq!(token.calls(), 0);
}

#[tokio::test]
async fn only_a_403_with_a_known_code_is_a_workspace_scope_refusal() {
    let (client, wire, _) = clients();
    let attempt = |status: u16, body: Value| {
        let wire = wire.clone();
        let client = client.clone();
        async move {
            wire.push(
                Expected::new(MANAGEMENT, Method::GET, &format!("/v1/target/{ID}"), body)
                    .status(status),
            );
            let error: Error = client.targets().get(ID, None).await.unwrap_err();
            WorkspaceScopeError::from_error(&error)
        }
    };
    assert_eq!(
        attempt(403, json!({"code":"other_code","message":"m"})).await,
        None
    );
    assert_eq!(attempt(403, json!({"message":"m"})).await, None);
    assert_eq!(
        attempt(404, json!({"code":"missing_scope_access","message":"m"})).await,
        None
    );
    assert_eq!(
        attempt(403, json!({"code":"missing_scope_header","message":"m"})).await,
        Some(WorkspaceScopeError::MissingScopeHeader)
    );
    assert_eq!(
        WorkspaceScopeError::from_error(&Error::new(ErrorKind::Validation)),
        None
    );
    wire.done();
}
