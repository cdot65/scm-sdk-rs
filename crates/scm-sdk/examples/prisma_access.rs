//! Offline Prisma Access consumer demonstrating Deployment, Mobile Agent, and
//! Insights clients over an injected synthetic transport (no credentials or network I/O).

use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, StatusCode};
use scm_sdk::{
    Client, Endpoint, OriginPolicy, Result, Secret,
    data::Optional,
    prisma_access::{
        Container, DEFAULT_SASE_ENDPOINT, DEFAULT_STRATA_ENDPOINT, ListOptions, PrismaAccessClient,
        insights::AlertListOptions,
    },
    transport::{Transport, TransportRequest, TransportResponse},
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

struct SyntheticTransport {
    responses: Mutex<VecDeque<(StatusCode, Bytes)>>,
}

impl SyntheticTransport {
    fn new(responses: Vec<(StatusCode, &str)>) -> Arc<Self> {
        Arc::new(Self {
            responses: Mutex::new(
                responses
                    .into_iter()
                    .map(|(status, body)| (status, Bytes::from(body.to_owned())))
                    .collect(),
            ),
        })
    }
}

impl Transport for SyntheticTransport {
    fn send<'a>(&'a self, _request: TransportRequest) -> BoxFuture<'a, Result<TransportResponse>> {
        Box::pin(async move {
            let (status, body) = self
                .responses
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or((StatusCode::INTERNAL_SERVER_ERROR, Bytes::new()));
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

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let alerts_body = r#"{
        "header": {
            "createdAt": "2026-12-19T00:00:00Z",
            "dataCount": 1,
            "fieldList": [],
            "isResourceDataOverridden": false,
            "name": "prisma_sase_external_alerts_current",
            "queryInput": {},
            "requestId": "req-demo-1",
            "status": {"success": true}
        },
        "data": [{
            "alert_id": "alert-demo-1",
            "severity": "medium",
            "severity_id": 2,
            "name": "Branch tunnel flap",
            "raised_time": "2026-12-19T00:00:00Z",
            "updated_time": "2026-12-19T00:01:00Z",
            "state": "Raised",
            "category": "Network",
            "code": "TUNNEL_FLAP",
            "age": 60
        }]
    }"#;

    let transport = SyntheticTransport::new(vec![
        (
            StatusCode::OK,
            r#"{"data":[{"id":"rn-1","name":"branch-us-east","region":"us-east-1"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (
            StatusCode::OK,
            r#"[{"value":"us-east-1","display":"US East"}]"#,
        ),
        (StatusCode::OK, r#"{"enable_hip_collection":true}"#),
        (StatusCode::OK, alerts_body),
    ]);

    let strata = Endpoint::parse(DEFAULT_STRATA_ENDPOINT)?;
    let sase = Endpoint::parse(DEFAULT_SASE_ENDPOINT)?;

    // Explicitly admit both Strata and SASE origins in the caller's DestinationPolicy.
    let base = Client::builder(strata.clone())
        .bearer_token(Secret::new("synthetic-example-token")?)
        .transport(transport)
        .destination_policy(Arc::new(OriginPolicy::new(vec![strata, sase.clone()])))
        .build()?;

    let pa = PrismaAccessClient::new(base)?
        .with_sase_endpoint(sase)?
        .with_region("americas")?
        .with_tenant_id("1234567890")?;

    let remote_networks = pa
        .remote_networks()?
        .list(
            &ListOptions::new().container(Container::folder("Remote Networks")?),
            None,
        )
        .await?;
    assert_eq!(remote_networks.data.len(), 1);
    assert_eq!(remote_networks.data[0].name, "branch-us-east");

    let locations = pa.network_locations().list(None).await?;
    assert_eq!(locations.len(), 1);
    assert_eq!(locations[0].value, "us-east-1");

    let _global_settings = pa.global_settings().get(None).await?;

    let alerts = pa.alerts().list(&AlertListOptions::new(), None).await?;
    assert_eq!(alerts.len(), 1);
    assert_eq!(
        alerts[0].alert_id,
        Optional::Value("alert-demo-1".to_owned())
    );

    println!(
        "Prisma Access offline example passed ({} remote network, {} location, {} alert).",
        remote_networks.data.len(),
        locations.len(),
        alerts.len()
    );
    Ok(())
}
