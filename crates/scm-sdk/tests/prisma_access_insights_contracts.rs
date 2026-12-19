#![cfg(feature = "prisma-access-insights")]

use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, ErrorKind, OriginPolicy, RemoteOutcome, Result, Secret,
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
        "raised_time": 1700000000,
        "updated_time": 1700000100,
        "state": "Raised",
        "category": "Network",
        "code": "TUNNEL_DOWN",
        "age": 100
    }"#;
    let list_body = format!(
        r#"{{"header":{{"createdAt":"2026-12-19T00:00:00Z","dataCount":1,"requestId":"req-1","status":{{"success":true}}}},"data":[{alert_row}]}}"#
    );
    let empty_body = r#"{"header":{"createdAt":"2026-12-19T00:00:00Z","dataCount":0,"requestId":"req-2","status":{"success":true}},"data":[]}"#;
    let stats_body = r#"{"header":{"createdAt":"2026-12-19T00:00:00Z","dataCount":1,"requestId":"req-3","status":{"success":true}},"data":[{"severity":"critical","count":7}]}"#;
    let timeline_body = r#"{"header":{"createdAt":"2026-12-19T00:00:00Z","dataCount":1,"requestId":"req-4","status":{"success":true}},"data":[{"timestamp":1700000000,"count":3}]}"#;

    let transport = MockTransport::new(vec![
        (StatusCode::OK, &list_body),
        (StatusCode::OK, &list_body),
        (StatusCode::OK, empty_body),
        (StatusCode::OK, stats_body),
        (StatusCode::OK, timeline_body),
        (StatusCode::OK, empty_body),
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
    assert_eq!(rows[0].alert_id, "alert-001");

    // 2. get (found & not found)
    let found = alerts.get("alert-001", None).await.unwrap();
    assert_eq!(found.unwrap().alert_id, "alert-001");
    let missing = alerts.get("alert-999", None).await.unwrap();
    assert!(missing.is_none());

    // 3. get_statistics
    let stats = alerts
        .get_statistics(&AlertStatisticsOptions::new().time_range(30), None)
        .await
        .unwrap();
    assert_eq!(stats.len(), 1);

    // 4. get_timeline
    let timeline = alerts
        .get_timeline(&AlertTimelineOptions::new().time_range(7).interval("hour"), None)
        .await
        .unwrap();
    assert_eq!(timeline.len(), 1);

    // 5. generic query_resource for any Insights v3.0 resource path
    let raw = alerts
        .query_resource("sites/site_count", &InsightsQueryRequest::new().count(10), None)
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
}
