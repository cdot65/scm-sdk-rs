#![cfg(feature = "prisma-access-insights")]

use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, ErrorKind, OriginPolicy, RemoteOutcome, Result, Secret,
    data::{Optional, Patch},
    prisma_access::{
        DEFAULT_STRATA_ENDPOINT, HEADER_PANW_REGION, HEADER_PRISMA_TENANT, PrismaAccessClient,
        insights::{
            AlertListOptions, AlertStatisticsOptions, AlertTimelineOptions, InsightsQueryRequest,
        },
    },
    transport::{Transport, TransportRequest, TransportResponse},
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

struct MockTransport {
    requests: Mutex<Vec<TransportRequest>>,
    responses: Mutex<VecDeque<(StatusCode, Bytes)>>,
}

impl MockTransport {
    fn new(responses: Vec<(StatusCode, &str)>) -> Arc<Self> {
        Arc::new(Self {
            requests: Mutex::new(Vec::new()),
            responses: Mutex::new(
                responses
                    .into_iter()
                    .map(|(status, body)| (status, Bytes::from(body.to_owned())))
                    .collect(),
            ),
        })
    }
}

impl Transport for MockTransport {
    fn send<'a>(&'a self, request: TransportRequest) -> BoxFuture<'a, Result<TransportResponse>> {
        Box::pin(async move {
            self.requests.lock().unwrap().push(request);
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

#[tokio::test]
async fn alerts_client_sends_region_tenant_headers_and_supports_list_get_stats_timeline() {
    let alert_row = r#"{
        "alert_id": "alert-001",
        "severity": "critical",
        "severity_id": 4,
        "name": "Tunnel down",
        "raised_time": "2026-12-19T00:00:00Z",
        "updated_time": "2026-12-19T00:01:40Z",
        "state": "Raised",
        "category": "Network",
        "code": "TUNNEL_DOWN",
        "age": 100
    }"#;
    let header_json = |count: u32, req_id: &str| {
        format!(
            r#"{{"createdAt":"2026-12-19T00:00:00Z","dataCount":{count},"fieldList":[],"isResourceDataOverridden":false,"name":"prisma_sase_external_alerts_current","queryInput":{{}},"requestId":"{req_id}","status":{{"success":true}}}}"#
        )
    };
    let list_body = format!(
        r#"{{"header":{},"data":[{alert_row}]}}"#,
        header_json(1, "req-1")
    );
    let empty_body = format!(r#"{{"header":{},"data":[]}}"#, header_json(0, "req-2"));
    let stats_body = format!(
        r#"{{"header":{},"data":[{{"severity":"critical","count":7}}]}}"#,
        header_json(1, "req-3")
    );
    let timeline_body = format!(
        r#"{{"header":{},"data":[{{"timestamp":1700000000,"count":3}}]}}"#,
        header_json(1, "req-4")
    );

    let transport = MockTransport::new(vec![
        (StatusCode::OK, &list_body),
        (StatusCode::OK, &list_body),
        (StatusCode::OK, &empty_body),
        (StatusCode::OK, &stats_body),
        (StatusCode::OK, &timeline_body),
        (StatusCode::OK, &empty_body),
    ]);

    let endpoint = Endpoint::parse(DEFAULT_STRATA_ENDPOINT).unwrap();
    let client = Client::builder(endpoint.clone())
        .bearer_token(Secret::new("synthetic-insights-token").unwrap())
        .transport(transport.clone())
        .destination_policy(Arc::new(OriginPolicy::new(vec![endpoint])))
        .build()
        .unwrap();
    let pa = PrismaAccessClient::new(client)
        .unwrap()
        .with_region("europe")
        .unwrap()
        .with_tenant_id("1234567890")
        .unwrap();

    let alerts = pa.alerts();

    // Validation errors fail locally before transport.
    let bad_id = alerts.get("", None).await.unwrap_err();
    assert_eq!(bad_id.kind(), ErrorKind::Validation);
    assert_eq!(bad_id.remote_outcome(), RemoteOutcome::NotSent);
    let bad_res = alerts
        .query_resource("../escape", &InsightsQueryRequest::new(), None)
        .await
        .unwrap_err();
    assert_eq!(bad_res.kind(), ErrorKind::Validation);
    assert_eq!(bad_res.remote_outcome(), RemoteOutcome::NotSent);

    // 1. list
    let list_opts = AlertListOptions::new()
        .severity(vec!["critical".into()])
        .status(vec!["Raised".into()])
        .start_time(7)
        .max_results(50);
    let rows = alerts.list(&list_opts, None).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].alert_id, Optional::Value("alert-001".into()));
    assert_eq!(rows[0].severity, Patch::Value("critical".into()));
    assert!(rows[0].extensions.get("name").is_some());

    // 2. get (found & not found)
    let found = alerts.get("alert-001", None).await.unwrap();
    assert_eq!(found.unwrap().alert_id, Optional::Value("alert-001".into()));
    let missing = alerts.get("alert-999", None).await.unwrap();
    assert!(missing.is_none());

    // 3. get_statistics
    let stats = alerts
        .get_statistics(&AlertStatisticsOptions::new().time_range(30), None)
        .await
        .unwrap();
    assert_eq!(stats.len(), 1);
    assert_eq!(stats[0].count, Patch::Value(7));

    // 4. get_timeline
    let timeline = alerts
        .get_timeline(
            &AlertTimelineOptions::new().time_range(7).interval("hour"),
            None,
        )
        .await
        .unwrap();
    assert_eq!(timeline.len(), 1);
    assert_eq!(timeline[0].count, Patch::Value(3));
    assert!(timeline[0].extensions.get("timestamp").is_some());

    // 5. generic query_resource for any Insights v3.0 resource path
    let raw = alerts
        .query_resource(
            "sites/site_count",
            &InsightsQueryRequest::new().count(10),
            None,
        )
        .await
        .unwrap();
    assert_eq!(raw.data.len(), 0);

    // Confirm exact wire path & required headers.
    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs.len(), 6);
    assert_eq!(reqs[0].method(), &Method::POST);
    assert_eq!(
        reqs[0].url().path(),
        "/insights/v3.0/resource/query/prisma_sase_external_alerts_current"
    );
    assert_eq!(reqs[0].headers().get(HEADER_PANW_REGION).unwrap(), "europe");
    assert_eq!(
        reqs[0].headers().get(HEADER_PRISMA_TENANT).unwrap(),
        "1234567890"
    );
    assert_eq!(
        reqs[5].url().path(),
        "/insights/v3.0/resource/query/sites/site_count"
    );
    assert!(format!("{:?}", list_opts).contains("REDACTED"));
}

#[tokio::test]
async fn alerts_client_rejects_colliding_extensions_locally_and_does_not_replay_post_errors() {
    let transport = MockTransport::new(vec![(
        StatusCode::SERVICE_UNAVAILABLE,
        r#"{"error":"transient"}"#,
    )]);
    let endpoint = Endpoint::parse(DEFAULT_STRATA_ENDPOINT).unwrap();
    let mut limits = scm_sdk::Limits::default();
    limits.max_retries = 3;
    let client = Client::builder(endpoint.clone())
        .bearer_token(Secret::new("synthetic-insights-token-2").unwrap())
        .transport(transport.clone())
        .destination_policy(Arc::new(OriginPolicy::new(vec![endpoint])))
        .limits(limits)
        .build()
        .unwrap();
    let pa = PrismaAccessClient::new(client).unwrap();
    let alerts = pa.alerts();

    let colliding = InsightsQueryRequest::new()
        .extension("count", scm_sdk::data::JsonValue::new(serde_json::json!(5)));
    let err = alerts.query(&colliding, None).await.unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Validation);
    assert_eq!(err.remote_outcome(), RemoteOutcome::NotSent);
    assert_eq!(transport.requests.lock().unwrap().len(), 0);

    let err = alerts
        .query(&InsightsQueryRequest::new().count(5), None)
        .await
        .unwrap_err();
    assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);
    assert_eq!(transport.requests.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn alerts_client_decodes_insights_response_when_header_omits_query_input() {
    let transport = MockTransport::new(vec![(
        StatusCode::OK,
        r#"{
            "header": {
                "cache_operation": "MISS",
                "createdAt": "2026-12-19T00:00:00Z",
                "dataCount": 0,
                "fieldList": [],
                "isResourceDataOverridden": false,
                "name": "prisma_sase_external_alerts_current",
                "requestId": "req-no-filter",
                "status": {"subCode": 200}
            },
            "data": []
        }"#,
    )]);
    let endpoint = Endpoint::parse(DEFAULT_STRATA_ENDPOINT).unwrap();
    let client = Client::builder(endpoint.clone())
        .bearer_token(Secret::new("synthetic-insights-token-3").unwrap())
        .transport(transport)
        .destination_policy(Arc::new(OriginPolicy::new(vec![endpoint])))
        .build()
        .unwrap();
    let pa = PrismaAccessClient::new(client)
        .unwrap()
        .with_tenant_id("1234567890")
        .unwrap();

    let rows = pa
        .alerts()
        .list(&AlertListOptions::new(), None)
        .await
        .unwrap();
    assert!(rows.is_empty());
}
