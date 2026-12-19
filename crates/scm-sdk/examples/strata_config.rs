//! Offline Strata Cloud Manager consumer demonstrating Objects, Security Rules,
//! Network NAT Rules, and Commit/Jobs over an injected synthetic transport
//! (no credentials or network I/O).

use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, StatusCode};
use scm_sdk::{
    Client, Endpoint, OriginPolicy, Result, Secret,
    data::Patch,
    strata::{
        DEFAULT_STRATA_ENDPOINT, RuleMoveRequest, Rulebase, StrataClient,
        network::models::nat_rules::NatRuleCreateModel,
        objects::models::address::AddressCreateModel,
        operations::models::candidate_push::CandidatePushRequestModel,
        security::models::security_rules::SecurityRuleCreateModel,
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
    let transport = SyntheticTransport::new(vec![
        (
            StatusCode::CREATED,
            r#"{"id":"addr-1","name":"web-vip","ip_netmask":"198.51.100.10/32"}"#,
        ),
        (
            StatusCode::CREATED,
            r#"{"id":"rule-1","name":"allow-https"}"#,
        ),
        (StatusCode::OK, ""),
        (
            StatusCode::CREATED,
            r#"{"id":"nat-1","name":"egress-snat"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"success":true,"job_id":"1586","message":"Commit queued"}"#,
        ),
        (
            StatusCode::OK,
            r#"{
                "data": [{
                    "id": "1586",
                    "details": "completed",
                    "insert_ts": "2026-12-19T00:00:00Z",
                    "job_result": "OK",
                    "job_status": "FIN",
                    "job_type": "CommitAndPush",
                    "last_update": "2026-12-19T00:00:05Z",
                    "owner": "admin@example.com",
                    "percent": "100",
                    "result_i": "2",
                    "result_str": "OK",
                    "start_ts": "2026-12-19T00:00:00Z",
                    "status_i": "2",
                    "status_str": "FIN",
                    "type_i": "1",
                    "type_str": "CommitAndPush",
                    "uname": "admin"
                }]
            }"#,
        ),
    ]);

    let strata_ep = Endpoint::parse(DEFAULT_STRATA_ENDPOINT)?;
    let base = Client::builder(strata_ep.clone())
        .bearer_token(Secret::new("synthetic-example-token")?)
        .transport(transport)
        .destination_policy(Arc::new(OriginPolicy::new(vec![strata_ep])))
        .build()?;

    let strata = StrataClient::new(base)?
        .with_region("americas")?
        .with_tenant_id("1234567890")?;

    let address = strata
        .addresses()
        .create(
            &AddressCreateModel::builder()
                .name("web-vip".to_owned())
                .ip_netmask(Patch::Value("198.51.100.10/32".to_owned()))
                .folder(Patch::Value("Shared".to_owned()))
                .build()?,
            None,
        )
        .await?;
    assert_eq!(address.id, "addr-1");

    let rule = strata
        .security_rules()
        .create(
            &SecurityRuleCreateModel::builder()
                .name("allow-https".to_owned())
                .folder(Patch::Value("Shared".to_owned()))
                .build()?,
            Rulebase::Pre,
            None,
        )
        .await?;
    strata
        .security_rules()
        .move_rule(&rule.id, &RuleMoveRequest::top(), None)
        .await?;

    let nat = strata
        .nat_rules()
        .create(
            &NatRuleCreateModel::builder()
                .name("egress-snat".to_owned())
                .folder(Patch::Value("Shared".to_owned()))
                .build()?,
            Rulebase::Post,
            None,
        )
        .await?;
    assert_eq!(nat.id, "nat-1");

    let push = CandidatePushRequestModel::builder()
        .folders(vec!["Shared".to_owned()])
        .admin(vec!["admin@example.com".to_owned()])
        .description("Publish web-vip address, security rule, and NAT rule".to_owned())
        .build()?;
    let commit = strata.commit(&push, None).await?;
    let job = strata.get_job_status(&commit.job_id, None).await?;
    assert_eq!(job.data[0].status_str, "FIN");

    println!(
        "Strata config offline example passed (address {}, rule {}, nat {}, job {} -> {}).",
        address.id, rule.id, nat.id, commit.job_id, job.data[0].status_str
    );
    Ok(())
}
