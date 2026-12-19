#![cfg(feature = "prisma-access-deployment")]

use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, ErrorKind, Limits, OriginPolicy, RemoteOutcome, Result, Secret,
    data::{FiniteNumber, Nullable, Patch},
    prisma_access::{
        Container, DEFAULT_SASE_ENDPOINT, DEFAULT_STRATA_ENDPOINT, ListOptions, PrismaAccessClient,
        deployment::models::{
            bandwidth_allocations::{
                BandwidthAllocationCreateModel, BandwidthAllocationUpdateModel,
            },
            bgp_routing::BGPRoutingUpdateModel,
            internal_dns_servers::{InternalDnsServersCreateModel, InternalDnsServersUpdateModel},
            remote_networks::{RemoteNetworkCreateModel, RemoteNetworkUpdateModel},
            service_connections::{ServiceConnectionCreateModel, ServiceConnectionUpdateModel},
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
    fn count(&self) -> usize {
        self.requests.lock().unwrap().len()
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

fn prisma_access_client(
    transport: Arc<MockTransport>,
    with_sase: bool,
    max_retries: u32,
) -> PrismaAccessClient {
    let strata = Endpoint::parse(DEFAULT_STRATA_ENDPOINT).unwrap();
    let sase = Endpoint::parse(DEFAULT_SASE_ENDPOINT).unwrap();
    let mut admitted = vec![strata.clone()];
    if with_sase {
        admitted.push(sase.clone());
    }
    let mut limits = Limits::default();
    limits.max_retries = max_retries;
    let client = Client::builder(strata)
        .bearer_token(Secret::new("synthetic-pa-token-999").unwrap())
        .transport(transport)
        .destination_policy(Arc::new(OriginPolicy::new(admitted)))
        .limits(limits)
        .build()
        .unwrap();
    let pa = PrismaAccessClient::new(client).unwrap();
    if with_sase {
        pa.with_sase_endpoint(sase).unwrap()
    } else {
        pa
    }
}

#[tokio::test]
async fn remote_networks_requires_explicit_sase_endpoint_and_supports_full_crud() {
    let transport = MockTransport::new(vec![
        (
            StatusCode::CREATED,
            r#"{"id":"550e8400-e29b-41d4-a716-446655440001","name":"branch-nyc","region":"us-east-1","license_type":"FWAAS-AGGREGATE","folder":"Remote Networks","spn_name":"us-east-spn","extra_wire_field":true}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"550e8400-e29b-41d4-a716-446655440001","name":"branch-nyc","region":"us-east-1","license_type":"FWAAS-AGGREGATE","folder":"Remote Networks","spn_name":"us-east-spn"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"550e8400-e29b-41d4-a716-446655440001","name":"branch-nyc","region":"us-east-1","license_type":"FWAAS-AGGREGATE","folder":"Remote Networks","spn_name":"us-east-spn"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"550e8400-e29b-41d4-a716-446655440001","name":"branch-nyc","region":"us-east-1","license_type":"FWAAS-AGGREGATE","folder":"Remote Networks","spn_name":"us-east-spn"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"550e8400-e29b-41d4-a716-446655440001","name":"branch-nyc","region":"us-east-1","license_type":"FWAAS-AGGREGATE","folder":"Remote Networks","spn_name":"us-east-spn"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
        (StatusCode::SERVICE_UNAVAILABLE, r#"{"error":"transient"}"#),
    ]);

    // Without explicit SASE endpoint opt-in, remote_networks() refuses with Configuration error.
    let no_sase = prisma_access_client(transport.clone(), false, 0);
    assert_eq!(
        no_sase.remote_networks().unwrap_err().kind(),
        ErrorKind::Configuration
    );

    // With explicit SASE endpoint admitted, CRUD routes to api.sase.paloaltonetworks.com/sse/config/v1/remote-networks.
    let pa = prisma_access_client(transport.clone(), true, 3);
    let rn = pa.remote_networks().unwrap();

    let create_req = RemoteNetworkCreateModel::builder()
        .name("branch-nyc".into())
        .region("us-east-1".into())
        .folder(Patch::Value("Remote Networks".into()))
        .spn_name(Patch::Value("us-east-spn".into()))
        .build()
        .unwrap();
    let created = rn.create(&create_req, None).await.unwrap();
    assert_eq!(created.name, "branch-nyc");
    assert!(created.extensions.get("extra_wire_field").is_some());

    let fetched = rn
        .get("550e8400-e29b-41d4-a716-446655440001", None)
        .await
        .unwrap();
    assert_eq!(fetched.id, "550e8400-e29b-41d4-a716-446655440001");

    let update_req = RemoteNetworkUpdateModel::builder()
        .id(Nullable::Value(
            "550e8400-e29b-41d4-a716-446655440001".into(),
        ))
        .name("branch-nyc".into())
        .region("us-east-1".into())
        .spn_name(Patch::Value("us-east-spn".into()))
        .build()
        .unwrap();
    let updated = rn
        .update("550e8400-e29b-41d4-a716-446655440001", &update_req, None)
        .await
        .unwrap();
    assert_eq!(updated.name, "branch-nyc");
    assert!(format!("{created:?}").contains("REDACTED"));

    let page = rn
        .list(
            &ListOptions::new().container(Container::folder("Remote Networks").unwrap()),
            None,
        )
        .await
        .unwrap();
    assert_eq!(page.data.len(), 1);

    let by_name = rn
        .fetch(
            "branch-nyc",
            &Container::folder("Remote Networks").unwrap(),
            None,
        )
        .await
        .unwrap();
    assert_eq!(by_name.unwrap().name, "branch-nyc");

    rn.delete("550e8400-e29b-41d4-a716-446655440001", None)
        .await
        .unwrap();

    // Non-replayable mutation check on POST create (503 with max_retries=3 -> 1 attempt + RemoteOutcome::Unknown).
    let before = transport.count();
    let err = rn.create(&create_req, None).await.unwrap_err();
    assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);
    assert_eq!(transport.count(), before + 1);

    // Confirm SASE host, path, and that PUT strips read-only `id` from request body.
    let reqs = transport.requests.lock().unwrap();
    assert_eq!(
        reqs[0].url().host_str(),
        Some("api.sase.paloaltonetworks.com")
    );
    assert_eq!(reqs[0].url().path(), "/sse/config/v1/remote-networks");
    assert_eq!(reqs[0].method(), &Method::POST);
    let put_body: serde_json::Value = serde_json::from_slice(reqs[2].body()).unwrap();
    assert!(put_body.get("id").is_none());
    assert_eq!(put_body["name"], "branch-nyc");
}

#[tokio::test]
async fn bandwidth_allocations_bgp_routing_service_connections_dns_and_locations_contracts() {
    let transport = MockTransport::new(vec![
        // BandwidthAllocations: create, update (PUT without /{id}), get (?name=), delete (?name=&spn_name_list=)
        (
            StatusCode::CREATED,
            r#"{"name":"us-east","allocated_bandwidth":1000,"spn_name_list":["spn-1","spn-2"]}"#,
        ),
        (
            StatusCode::OK,
            r#"{"name":"us-east","allocated_bandwidth":2000,"spn_name_list":["spn-1","spn-2"]}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"name":"us-east","allocated_bandwidth":2000,"spn_name_list":["spn-1","spn-2"]}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
        // BgpRouting: get, update (PUT), delete (PUT default reset)
        (
            StatusCode::OK,
            r#"{"backbone_routing":"no-asymmetric-routing","accept_route_over_SC":false}"#,
        ),
        (
            StatusCode::OK,
            r#"{"backbone_routing":"asymmetric-routing-only","accept_route_over_SC":true}"#,
        ),
        (StatusCode::OK, "{}"),
        // ServiceConnections: list (always folder=Service Connections), create, get, update, delete
        (
            StatusCode::OK,
            r#"{"data":[{"id":"sc-1","name":"corp-sc","region":"us-west-1","ipsec_tunnel":"tun-1","folder":"Service Connections"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (
            StatusCode::CREATED,
            r#"{"id":"sc-1","name":"corp-sc","region":"us-west-1","ipsec_tunnel":"tun-1","folder":"Service Connections"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"sc-1","name":"corp-sc","region":"us-west-1","ipsec_tunnel":"tun-1","folder":"Service Connections"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"sc-1","name":"corp-sc","region":"us-west-1","ipsec_tunnel":"tun-1","folder":"Service Connections"}"#,
        ),
        (StatusCode::OK, ""),
        // InternalDnsServers: create, get, update, list, delete
        (
            StatusCode::CREATED,
            r#"{"id":"dns-1","name":"corp-dns","domain_name":["corp.local"],"primary":"10.0.0.1"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"dns-1","name":"corp-dns","domain_name":["corp.local"],"primary":"10.0.0.1"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"dns-1","name":"corp-dns","domain_name":["corp.local"],"primary":"10.0.0.2"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"dns-1","name":"corp-dns","domain_name":["corp.local"],"primary":"10.0.0.2"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
        // NetworkLocations: list (direct JSON array!), fetch
        (
            StatusCode::OK,
            r#"[{"value":"us-east-1","display":"US East","continent":"North America","region":"us-east"}]"#,
        ),
        (
            StatusCode::OK,
            r#"[{"value":"us-east-1","display":"US East","continent":"North America","region":"us-east"}]"#,
        ),
    ]);

    let pa = prisma_access_client(transport.clone(), false, 0);

    // 1. BandwidthAllocations
    let bw = pa.bandwidth_allocations();
    assert_eq!(
        bw.delete("", "spn-1", None).await.unwrap_err().kind(),
        ErrorKind::Validation
    );
    assert_eq!(
        bw.delete("us-east", "spn-1, ", None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );
    let bw_create = BandwidthAllocationCreateModel::builder()
        .name("us-east".into())
        .allocated_bandwidth(FiniteNumber::from(1000))
        .spn_name_list(Patch::Value(vec!["spn-1".into(), "spn-2".into()]))
        .build()
        .unwrap();
    let created_bw = bw.create(&bw_create, None).await.unwrap();
    assert_eq!(created_bw.allocated_bandwidth, FiniteNumber::from(1000));

    let bw_update = BandwidthAllocationUpdateModel::builder()
        .name("us-east".into())
        .allocated_bandwidth(FiniteNumber::from(2000))
        .spn_name_list(Patch::Value(vec!["spn-1".into(), "spn-2".into()]))
        .build()
        .unwrap();
    let updated_bw = bw.update(&bw_update, None).await.unwrap();
    assert_eq!(updated_bw.allocated_bandwidth, FiniteNumber::from(2000));
    let got_bw = bw.get("us-east", None).await.unwrap();
    assert_eq!(got_bw.unwrap().name, "us-east");
    bw.delete("us-east", "spn-1,spn-2", None).await.unwrap();

    // 2. BgpRouting (singleton)
    let bgp = pa.bgp_routing();
    let empty_bgp = BGPRoutingUpdateModel::builder().build().unwrap();
    let empty_err = bgp.update(&empty_bgp, None).await.unwrap_err();
    assert_eq!(empty_err.kind(), ErrorKind::Validation);
    assert_eq!(empty_err.remote_outcome(), RemoteOutcome::NotSent);
    let cur = bgp.get(None).await.unwrap();
    assert_eq!(cur.accept_route_over_sc, Patch::Value(false));
    let bgp_upd = BGPRoutingUpdateModel::builder()
        .accept_route_over_sc(Patch::Value(true))
        .build()
        .unwrap();
    let upd = bgp.update(&bgp_upd, None).await.unwrap();
    assert_eq!(upd.accept_route_over_sc, Patch::Value(true));
    bgp.delete(None).await.unwrap();

    // 3. ServiceConnections (fixed folder="Service Connections")
    let sc = pa.service_connections();
    let wrong_folder_err = sc
        .list(
            &ListOptions::new().container(Container::folder("Shared").unwrap()),
            None,
        )
        .await
        .unwrap_err();
    assert_eq!(wrong_folder_err.kind(), ErrorKind::Validation);
    assert_eq!(wrong_folder_err.remote_outcome(), RemoteOutcome::NotSent);
    let sc_list = sc.list(&ListOptions::new(), None).await.unwrap();
    assert_eq!(sc_list.data.len(), 1);
    let sc_create = ServiceConnectionCreateModel::builder()
        .name("corp-sc".into())
        .ipsec_tunnel("tun-1".into())
        .region("us-west-1".into())
        .build()
        .unwrap();
    let sc_created = sc.create(&sc_create, None).await.unwrap();
    assert_eq!(sc_created.id, "sc-1");
    let _ = sc.get("sc-1", None).await.unwrap();
    let sc_upd = ServiceConnectionUpdateModel::builder()
        .id("sc-1".into())
        .name("corp-sc".into())
        .ipsec_tunnel("tun-1".into())
        .region("us-west-1".into())
        .build()
        .unwrap();
    let _ = sc.update("sc-1", &sc_upd, None).await.unwrap();
    sc.delete("sc-1", None).await.unwrap();

    // 4. InternalDnsServers
    let dns = pa.internal_dns_servers();
    let dns_create = InternalDnsServersCreateModel::builder()
        .name("corp-dns".into())
        .domain_name(vec!["corp.local".into()])
        .primary("10.0.0.1".into())
        .build()
        .unwrap();
    let dns_created = dns.create(&dns_create, None).await.unwrap();
    assert_eq!(dns_created.id, "dns-1");
    let _ = dns.get("dns-1", None).await.unwrap();
    let dns_upd = InternalDnsServersUpdateModel::builder()
        .id("dns-1".into())
        .name(Patch::Value("corp-dns".into()))
        .domain_name(Patch::Value(vec!["corp.local".into()]))
        .primary(Patch::Value("10.0.0.2".into()))
        .build()
        .unwrap();
    let _ = dns.update("dns-1", &dns_upd, None).await.unwrap();
    let dns_page = dns.list(&ListOptions::new(), None).await.unwrap();
    assert_eq!(dns_page.data.len(), 1);
    dns.delete("dns-1", None).await.unwrap();

    // 5. NetworkLocations (direct JSON array)
    let locs = pa.network_locations();
    let all_locs = locs.list(None).await.unwrap();
    assert_eq!(all_locs.len(), 1);
    assert_eq!(all_locs[0].value, "us-east-1");
    let fetched_loc = locs.fetch("US-EAST-1", None).await.unwrap();
    assert_eq!(fetched_loc.unwrap().display, "US East");

    // Verify exact wire URLs for special endpoints.
    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs[1].method(), &Method::PUT);
    assert_eq!(
        reqs[1].url().path(),
        "/config/deployment/v1/bandwidth-allocations"
    );
    assert_eq!(reqs[3].method(), &Method::DELETE);
    assert!(
        reqs[3]
            .url()
            .query()
            .unwrap()
            .contains("spn_name_list=spn-1%2Cspn-2")
    );
    assert_eq!(reqs[6].method(), &Method::PUT);
    assert_eq!(reqs[6].url().path(), "/config/deployment/v1/bgp-routing");
    assert_eq!(
        reqs[7].url().path(),
        "/config/deployment/v1/service-connections"
    );
    assert!(
        reqs[7]
            .url()
            .query()
            .unwrap()
            .contains("folder=Service+Connections")
    );
    assert_eq!(
        reqs[12].url().path(),
        "/config/deployment/v1/internal-dns-servers"
    );
    assert_eq!(reqs[17].url().path(), "/config/deployment/v1/locations");
}

#[tokio::test]
async fn remote_networks_paginates_list_all_and_accepts_direct_fetch_response() {
    let transport = MockTransport::new(vec![
        (
            StatusCode::OK,
            r#"{"data":[{"id":"rn-1","name":"site-1","region":"us-east-1"},{"id":"rn-2","name":"site-2","region":"us-east-1"}],"limit":2,"offset":0,"total":3}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"rn-3","name":"site-3","region":"us-west-1"}],"limit":2,"offset":2,"total":3}"#,
        ),
        // Direct single-object fetch response (non-envelope variant returned by SCM)
        (
            StatusCode::OK,
            r#"{"id":"rn-3","name":"site-3","region":"us-west-1","folder":"Remote Networks"}"#,
        ),
    ]);

    let pa = prisma_access_client(transport.clone(), true, 0);
    let rn = pa
        .remote_networks_at(Endpoint::parse(DEFAULT_SASE_ENDPOINT).unwrap())
        .unwrap();

    let all = rn
        .list_all(
            &ListOptions::new()
                .container(Container::folder("Remote Networks").unwrap())
                .limit(2),
            None,
        )
        .await
        .unwrap();
    assert_eq!(all.len(), 3);
    assert_eq!(all[2].id, "rn-3");

    let fetched = rn
        .fetch(
            "site-3",
            &Container::folder("Remote Networks").unwrap(),
            None,
        )
        .await
        .unwrap()
        .unwrap();
    assert_eq!(fetched.id, "rn-3");

    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs.len(), 3);
    assert!(reqs[0].url().query().unwrap().contains("offset=0"));
    assert!(reqs[1].url().query().unwrap().contains("offset=2"));
}
