#![cfg(all(feature = "prisma-access", feature = "strata"))]

use bytes::Bytes;
use http::{HeaderMap, StatusCode};
use scm_sdk::{
    Client, Endpoint, ErrorKind, Limits, OriginPolicy, RemoteOutcome, Secret, Session,
    auth::{AuthContext, Authentication},
    prisma_access::{
        Container, DEFAULT_SASE_ENDPOINT, DEFAULT_STRATA_ENDPOINT, DEFAULT_STRATA_REGION,
        DEFAULT_STRATA_TOKEN_ENDPOINT, ListOptions, MoveDestination, PrismaAccessClient,
        RuleMoveRequest, Rulebase,
    },
    strata::{
        JobPollOptions, StrataClient,
        operations::models::candidate_push::CandidatePushRequestModel,
    },
    transport::{Transport, TransportFuture, TransportRequest, TransportResponse},
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::Duration,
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
                    .map(|(s, body)| (s, Bytes::from(body.to_owned())))
                    .collect(),
            ),
        })
    }
    fn recorded(&self) -> Vec<TransportRequest> {
        self.requests.lock().unwrap().clone()
    }
}

impl Transport for MockTransport {
    fn send(&self, request: TransportRequest) -> TransportFuture<'_> {
        self.requests.lock().unwrap().push(request);
        let next = self.responses.lock().unwrap().pop_front();
        Box::pin(async move {
            let (status, body) = next.unwrap_or((StatusCode::INTERNAL_SERVER_ERROR, Bytes::new()));
            Ok(TransportResponse::from_bytes(status, HeaderMap::new(), body))
        })
    }
}

fn bearer_client(
    endpoint: &str,
    admitted: Vec<&str>,
    transport: Arc<MockTransport>,
    max_retries: u32,
) -> Client {
    let primary = Endpoint::parse(endpoint).unwrap();
    let policy_endpoints: Vec<Endpoint> = admitted
        .into_iter()
        .map(|u| Endpoint::parse(u).unwrap())
        .collect();
    let limits = Limits {
        max_retries,
        ..Limits::default()
    };
    Client::builder(primary)
        .bearer_token(Secret::new("synthetic-bearer-token-12345").unwrap())
        .transport(transport)
        .destination_policy(Arc::new(OriginPolicy::new(policy_endpoints)))
        .limits(limits)
        .build()
        .unwrap()
}

fn oauth_client(transport: Arc<MockTransport>) -> Client {
    let issuer = Endpoint::parse(DEFAULT_STRATA_TOKEN_ENDPOINT).unwrap();
    let api = Endpoint::parse(DEFAULT_STRATA_ENDPOINT).unwrap();
    let ctx = AuthContext::new(issuer.clone(), "client-id-synthetic", 1, "1234567890").unwrap();
    Client::builder(api)
        .oauth_credentials(ctx, Secret::new("synthetic-secret").unwrap(), false)
        .transport(transport)
        .build()
        .unwrap()
}

#[test]
fn bearer_authentication_validates_locally_and_redacts_debug() {
    let ok = Authentication::bearer(Secret::new("abc.def-123_456==").unwrap()).unwrap();
    let dbg = format!("{ok:?}");
    assert!(!dbg.contains("abc.def"), "token leaked into Debug: {dbg}");
    assert!(dbg.contains("REDACTED"));

    let bad = Authentication::bearer(Secret::new("bad token with spaces").unwrap());
    assert!(bad.is_err());
}

#[tokio::test]
async fn prisma_access_and_strata_clients_enforce_auth_and_destination_policy() {
    let transport = MockTransport::new(vec![]);
    let unauth = Client::builder(Endpoint::parse(DEFAULT_STRATA_ENDPOINT).unwrap())
        .transport(transport.clone())
        .build()
        .unwrap();
    assert_eq!(
        PrismaAccessClient::new(unauth.clone()).unwrap_err().kind(),
        ErrorKind::Configuration
    );
    assert_eq!(
        StrataClient::new(unauth).unwrap_err().kind(),
        ErrorKind::Configuration
    );

    // Bearer client with only Strata origin admitted must deny SASE endpoint.
    let strata_only = bearer_client(
        DEFAULT_STRATA_ENDPOINT,
        vec![DEFAULT_STRATA_ENDPOINT],
        transport.clone(),
        0,
    );
    let pa = PrismaAccessClient::new(strata_only).unwrap();
    assert_eq!(pa.region(), DEFAULT_STRATA_REGION);
    assert_eq!(
        pa.with_sase_endpoint(Endpoint::parse(DEFAULT_SASE_ENDPOINT).unwrap())
            .unwrap_err()
            .kind(),
        ErrorKind::Destination
    );

    // When caller explicitly admits both origins, with_sase_endpoint succeeds.
    let both = bearer_client(
        DEFAULT_STRATA_ENDPOINT,
        vec![DEFAULT_STRATA_ENDPOINT, DEFAULT_SASE_ENDPOINT],
        transport.clone(),
        0,
    );
    let pa = PrismaAccessClient::new(both)
        .unwrap()
        .with_sase_endpoint(Endpoint::parse(DEFAULT_SASE_ENDPOINT).unwrap())
        .unwrap()
        .with_region("europe")
        .unwrap()
        .with_tenant_id("9876543210")
        .unwrap();
    assert!(pa.sase_client().is_some());
    assert_eq!(pa.region(), "europe");
    assert_eq!(pa.tenant_id(), Some("9876543210"));
    let dbg = format!("{pa:?}");
    assert!(!dbg.contains("9876543210"), "tenant leaked in Debug: {dbg}");

    // OAuth client automatically derives tenant_id from AuthContext.
    let oauth = oauth_client(transport);
    let strata = StrataClient::new(oauth).unwrap();
    assert_eq!(strata.tenant_id(), Some("1234567890"));
}

#[test]
fn container_list_options_and_rule_move_validate_locally() {
    assert!(Container::folder("").is_err());
    assert!(Container::snippet("bad\nname").is_err());
    assert!(Container::device("   ").is_err());

    let folder = Container::folder("Prisma Access").unwrap();
    let dbg = format!("{folder:?}");
    assert!(!dbg.contains("Prisma Access"));

    let opts = ListOptions::new()
        .container(folder)
        .limit(200)
        .offset(0)
        .position(Rulebase::Pre);
    let dbg_opts = format!("{opts:?}");
    assert!(!dbg_opts.contains("Prisma Access"));

    // Move validation: before/after require destination_rule; top/bottom forbid it.
    let top = RuleMoveRequest::top().with_rulebase(Rulebase::Pre);
    assert!(top.validate().is_ok());

    let before = RuleMoveRequest::before("rule-uuid-1").unwrap();
    assert!(before.validate().is_ok());
    assert_eq!(before.destination, MoveDestination::Before);

    assert!(RuleMoveRequest::before("").is_err());
    let mut bad_top = RuleMoveRequest::top();
    bad_top.destination_rule = Some("should-not-be-set".into());
    assert_eq!(bad_top.validate().unwrap_err().kind(), ErrorKind::Validation);
}

#[tokio::test]
async fn strata_commit_validates_locally_and_never_replays_on_ambiguous_failure() {
    let transport = MockTransport::new(vec![
        (
            StatusCode::OK,
            r#"{"success":true,"job_id":"1586","message":"CommitAndPush job enqueued with jobid 1586"}"#,
        ),
        (StatusCode::SERVICE_UNAVAILABLE, r#"{"error":"transient"}"#),
    ]);
    let client = bearer_client(
        DEFAULT_STRATA_ENDPOINT,
        vec![DEFAULT_STRATA_ENDPOINT],
        transport.clone(),
        3,
    );
    let strata = StrataClient::new(client).unwrap();

    // Empty folders rejected locally before transport.
    let bad_req = CandidatePushRequestModel::builder()
        .folders(vec![])
        .admin(vec!["admin@example.com".into()])
        .description("test commit".into())
        .build()
        .unwrap();
    let err = strata.commit(&bad_req, None).await.unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Validation);
    assert_eq!(err.remote_outcome(), RemoteOutcome::NotSent);
    assert!(transport.recorded().is_empty());

    // Valid commit hits POST /config/operations/v1/config-versions/candidate:push with Bearer header.
    let good_req = CandidatePushRequestModel::builder()
        .folders(vec!["Prisma Access".into()])
        .admin(vec!["admin@example.com".into()])
        .description("Deploy Prisma Access rules".into())
        .build()
        .unwrap();
    let resp = strata.commit(&good_req, None).await.unwrap();
    assert!(resp.success);
    assert_eq!(resp.job_id, "1586");
    let reqs = transport.recorded();
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].method, http::Method::POST);
    assert_eq!(
        reqs[0].url.path(),
        "/config/operations/v1/config-versions/candidate:push"
    );
    assert_eq!(
        reqs[0].headers.get("authorization").unwrap(),
        "Bearer synthetic-bearer-token-12345"
    );

    // 503 on POST commit must NOT replay (max_retries=3) and must retain RemoteOutcome::Unknown.
    let err = strata.commit(&good_req, None).await.unwrap_err();
    assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);
    assert_eq!(
        transport.recorded().len(),
        2,
        "POST commit must never auto-replay"
    );
}

#[tokio::test]
async fn strata_jobs_list_status_and_wait_for_job_lifecycle() {
    let job_running = r#"{
        "data": [{
            "id": "1586",
            "details": "running",
            "insert_ts": "2026-12-19T00:00:00Z",
            "job_result": "PEND",
            "job_status": "ACT",
            "job_type": "CommitAndPush",
            "last_update": "2026-12-19T00:00:01Z",
            "owner": "admin@example.com",
            "percent": "50",
            "result_i": "0",
            "result_str": "PEND",
            "start_ts": "2026-12-19T00:00:00Z",
            "status_i": "1",
            "status_str": "ACT",
            "type_i": "1",
            "type_str": "CommitAndPush",
            "uname": "admin"
        }]
    }"#;
    let job_done = job_running.replace("\"ACT\"", "\"FIN\"").replace("\"PEND\"", "\"OK\"");
    let jobs_list = r#"{
        "data": [
            {"id":"101","job_result":2,"job_status":2,"job_type":53,"parent_id":"100","status_str":"FIN","result_str":"OK","type_str":"CommitAndPush","owner":"a","uname":"a","percent":100,"details":"","start_ts":"2026-12-19T00:00:00Z","last_update":"2026-12-19T00:00:01Z","insert_ts":"2026-12-19T00:00:00Z"},
            {"id":"102","job_result":2,"job_status":2,"job_type":53,"parent_id":"999","status_str":"FIN","result_str":"OK","type_str":"CommitAndPush","owner":"a","uname":"a","percent":100,"details":"","start_ts":"2026-12-19T00:00:00Z","last_update":"2026-12-19T00:00:01Z","insert_ts":"2026-12-19T00:00:00Z"}
        ],
        "limit": 50,
        "offset": 0,
        "total": 2
    }"#;

    let transport = MockTransport::new(vec![
        (StatusCode::OK, jobs_list),
        (StatusCode::OK, job_running),
        (StatusCode::OK, &job_done),
    ]);
    let client = bearer_client(
        DEFAULT_STRATA_ENDPOINT,
        vec![DEFAULT_STRATA_ENDPOINT],
        transport.clone(),
        0,
    );
    let strata = StrataClient::new(client).unwrap();

    // Traversal job_id rejected locally before transport.
    let bad = strata.get_job_status("../escape", None).await.unwrap_err();
    assert_eq!(bad.kind(), ErrorKind::Validation);
    assert_eq!(bad.remote_outcome(), RemoteOutcome::NotSent);

    // list_jobs filters by parent_id locally and passes limit/offset query params.
    let list = strata
        .list_jobs(Some(50), Some(0), Some("100"), None)
        .await
        .unwrap();
    assert_eq!(list.data.len(), 1);
    assert_eq!(list.data[0].id, "101");

    // wait_for_job polls ACT -> FIN.
    let poll = JobPollOptions::new()
        .timeout(Duration::from_secs(5))
        .poll_interval(Duration::from_millis(1));
    let final_status = strata.wait_for_job("1586", &poll, None).await.unwrap();
    assert_eq!(final_status.data[0].status_str, "FIN");
    assert_eq!(final_status.data[0].result_str, "OK");

    // Session cancellation aborts wait_for_job before dispatching.
    let session = Session::new();
    session.cancel();
    let cancelled_client = Client::builder(Endpoint::parse(DEFAULT_STRATA_ENDPOINT).unwrap())
        .bearer_token(Secret::new("synthetic-bearer-token-12345").unwrap())
        .transport(MockTransport::new(vec![]))
        .session(session)
        .build()
        .unwrap();
    let cancelled_strata = StrataClient::new(cancelled_client).unwrap();
    let err = cancelled_strata
        .wait_for_job("1586", &poll, None)
        .await
        .unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Cancelled);
}
