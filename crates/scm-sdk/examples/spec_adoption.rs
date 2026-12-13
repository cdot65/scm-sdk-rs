//! Offline example: one operation from each product family adopted in 0.3.0.
//!
//! Every reply is synthetic and no service is contacted. Replace the transport,
//! endpoints and credentials with your own deployment before real use.
use bytes::Bytes;
use futures_util::future::BoxFuture;
use http::{HeaderMap, StatusCode};
use scm_sdk::{
    Client, Endpoint, OriginPolicy, RequestOptions, Result, Secret,
    airs::{
        gateway::{
            AIGatewayClient, EgressAllowlistListOptions, RuntimeClient,
            models::official::CountMessageTokensRequest,
        },
        model_security::{ArtifactOverrideListOptions, ModelSecurityClient},
        red_team::{RedTeamClient, WorkspaceScopeError},
    },
    auth::{AuthContext, Authentication, TokenLease, TokenProvider},
    dlp::DlpClient,
    transport::{Transport, TransportRequest, TransportResponse},
};
use serde_json::json;
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

const WORKSPACE: &str = "660e8400-e29b-41d4-a716-446655440000";
const ID: &str = "550e8400-e29b-41d4-a716-446655440000";
const OVERRIDES: &str = r#"{"artifact_overrides":[{"artifact_name":"example","artifact_type":"SKILL","created_at":"2026-12-12T00:00:00Z","created_by":"550e8400-e29b-41d4-a716-000000000007","decision":"ALLOW","fingerprint":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","original_scan_uuid":"550e8400-e29b-41d4-a716-000000000007","reason":"example","trusted_by":"example","tsg_id":"example","updated_at":"2026-12-12T00:00:00Z","uuid":"550e8400-e29b-41d4-a716-000000000007","version":0}],"pagination":{"total_items":1}}"#;
const OCR: &str = r#"{"ocr_enablement":"REQUESTED","ocr_enablement_banner":false,"service_name":"gpcs","audit_metadata":{"created_at":"2026-12-12T00:00:00Z","updated_at":"2026-12-12T00:00:00Z","created_by":"example","updated_by":"example"}}"#;
const ALLOWLIST: &str = r#"{"object":"list","total":1,"data":[{"id":"550e8400-e29b-41d4-a716-000000000007","organisation_id":"550e8400-e29b-41d4-a716-000000000007","domain":"example.com","description":"example","status":"active","created_by":"550e8400-e29b-41d4-a716-000000000007","created_at":"2026-12-12T00:00:00Z","last_updated_at":"2026-12-12T00:00:00Z","object":"egress-allowlist"}]}"#;
const REFUSAL: &str = r#"{"code":"missing_scope_access","message":"synthetic"}"#;

/// Answers each adopted route with a synthetic reply and records what was sent.
#[derive(Default)]
struct Offline {
    sent: Mutex<Vec<String>>,
}
impl Transport for Offline {
    fn send<'a>(&'a self, request: TransportRequest) -> BoxFuture<'a, Result<TransportResponse>> {
        let url = request.url();
        let workspace = request
            .headers()
            .get("x-workspace-id")
            .and_then(|value| value.to_str().ok())
            .unwrap_or("-");
        self.sent.lock().unwrap().push(format!(
            "{} {}?{} {workspace}",
            request.method(),
            url.path(),
            url.query().unwrap_or("")
        ));
        let (status, body) = match url.path() {
            "/aims/mgmt/v1/artifact-overrides" => (StatusCode::OK, OVERRIDES),
            "/v2/api/ocr" => (StatusCode::OK, OCR),
            "/ai_gw/admin/v2/egress-allowlist" => (StatusCode::OK, ALLOWLIST),
            "/v1/messages/count_tokens" => (StatusCode::OK, r#"{"input_tokens":7}"#),
            path if path.starts_with("/api/v1/target/") => (StatusCode::FORBIDDEN, REFUSAL),
            _ => (StatusCode::NOT_FOUND, "{}"),
        };
        Box::pin(async move {
            Ok(TransportResponse::from_bytes(
                status,
                HeaderMap::new(),
                Bytes::from_static(body.as_bytes()),
            ))
        })
    }
}

struct Token(AuthContext);
impl TokenProvider for Token {
    fn token<'a>(&'a self, _: &'a RequestOptions) -> BoxFuture<'a, Result<TokenLease>> {
        Box::pin(async {
            TokenLease::new(
                Secret::new("offline-fixture")?,
                1,
                Duration::from_secs(3600),
            )
        })
    }
    fn context(&self) -> &AuthContext {
        &self.0
    }
    fn invalidate(&self, _: u64) -> bool {
        false
    }
}

fn oauth(wire: &Arc<Offline>, base: &str, origins: &[&str]) -> Result<Client> {
    let token = Token(AuthContext::new(
        Endpoint::parse("https://issuer.example/token")?,
        "offline-client",
        1,
        "123456789",
    )?);
    let allowed = origins
        .iter()
        .map(|url| Endpoint::parse(url))
        .collect::<Result<Vec<_>>>()?;
    Client::builder(Endpoint::parse(base)?)
        .transport(wire.clone())
        .destination_policy(Arc::new(OriginPolicy::new(allowed)))
        .authentication(Authentication::oauth(Arc::new(token), true))
        .build()
}
/// The wire form of a typed response.
macro_rules! wire_json {
    ($value:expr) => {
        serde_json::to_value($value).expect("typed responses serialize")
    };
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let wire = Arc::new(Offline::default());
    let last = |wire: &Offline| wire.sent.lock().unwrap().last().cloned().unwrap();

    // Model Security: supply chain artifact overrides on the management plane.
    let data = "https://model-data.example/aims/data";
    let management = "https://model-management.example/aims/mgmt";
    let models = ModelSecurityClient::new(
        oauth(&wire, management, &[data, management])?,
        Endpoint::parse(data)?,
        Endpoint::parse(management)?,
    )?;
    let mut filter = ArtifactOverrideListOptions::default();
    filter.artifact_type = Some("SKILL".into());
    let overrides = models.artifact_overrides().list(&filter, None).await?;
    assert_eq!(
        wire_json!(&overrides)["artifact_overrides"][0]["decision"],
        "ALLOW"
    );
    assert_eq!(
        last(&wire),
        "GET /aims/mgmt/v1/artifact-overrides?artifact_type=SKILL -"
    );

    // DLP: the OCR setting of one target service.
    let dlp_base = "https://api.dlp.example";
    let dlp = DlpClient::new(oauth(&wire, dlp_base, &[dlp_base])?)?;
    let ocr = dlp.ocr().get(Some("prisma-access"), None).await?;
    assert_eq!(wire_json!(&ocr)["ocr_enablement"], "REQUESTED");
    assert_eq!(
        last(&wire),
        "GET /v2/api/ocr?target-service-name=prisma-access -"
    );

    // AI Gateway: the egress allowlist, and a workspace selection that adds the
    // required `workspace_id` to control-plane requests.
    let control = "https://gateway-control.example/ai_gw/v2";
    let admin = "https://gateway-admin.example/ai_gw/admin/v2";
    let iam = "https://gateway-iam.example/iam";
    let gateway = AIGatewayClient::new(
        oauth(&wire, control, &[control, admin, iam])?,
        Endpoint::parse(admin)?,
        Endpoint::parse(iam)?,
    )?;
    let allowlist = gateway
        .egress_allowlist()
        .list(&EgressAllowlistListOptions::default(), None)
        .await?;
    assert_eq!(wire_json!(&allowlist)["data"][0]["domain"], "example.com");
    let scoped = gateway.with_workspace(WORKSPACE)?;
    // The synthetic transport has no guardrail, so only the request is of interest.
    let _ = scoped.guardrails().get(ID, None).await;
    assert_eq!(
        last(&wire),
        format!("GET /ai_gw/v2/guardrails/{ID}?workspace_id={WORKSPACE} -")
    );

    // AI Gateway runtime: count the input tokens of an Anthropic-format message.
    let runtime = RuntimeClient::new(
        Client::builder(Endpoint::parse("https://gateway-runtime.example/v1")?)
            .transport(wire.clone())
            .authentication(Authentication::runtime_key(Secret::new(
                "offline-fixture",
            )?)?)
            .build()?,
    )?;
    let request: CountMessageTokensRequest = serde_json::from_value(json!({
        "model": "example-model",
        "messages": [{"role": "user", "content": "How many tokens is this?"}],
    }))
    .expect("the request is well formed");
    let count = runtime.count_message_tokens(&request, None).await?;
    assert_eq!(wire_json!(&count)["input_tokens"], 7);

    // Red Team: select a workspace and recognise a workspace scope refusal.
    let red_data = "https://red-team-data.example/api";
    let red_management = "https://red-team-management.example/api";
    let red_broker = "https://red-team-broker.example/api";
    let red_team = RedTeamClient::new(
        oauth(&wire, red_data, &[red_data, red_management, red_broker])?,
        Endpoint::parse(red_management)?,
        Endpoint::parse(red_broker)?,
    )?
    .with_workspace(WORKSPACE)?;
    let refused = red_team.targets().get(ID, None).await.unwrap_err();
    assert_eq!(
        WorkspaceScopeError::from_error(&refused),
        Some(WorkspaceScopeError::MissingScopeAccess)
    );
    assert_eq!(last(&wire), format!("GET /api/v1/target/{ID}? {WORKSPACE}"));
    Ok(())
}
