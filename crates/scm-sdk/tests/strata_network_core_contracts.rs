#![cfg(feature = "strata-network")]

use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, ErrorKind, Limits, OriginPolicy, RemoteOutcome, Result, Secret,
    data::{JsonValue, Patch, TypedMap},
    strata::{
        Container, DEFAULT_STRATA_ENDPOINT, ListOptions, RuleMoveRequest, Rulebase, StrataClient,
        network::models::{
            dns_proxy::{DnsProxyCreateModel, DnsProxyUpdateModel},
            ike_crypto_profile::{
                DHGroup, EncryptionAlgorithm, HashAlgorithm, IKECryptoProfileCreateModel,
                IKECryptoProfileUpdateModel,
            },
            ike_gateway::{
                Authentication, IKEGatewayCreateModel, IKEGatewayUpdateModel, PeerAddress,
                PreSharedKey, Protocol,
            },
            ipsec_crypto_profile::{IPsecCryptoProfileCreateModel, IPsecCryptoProfileUpdateModel},
            ipsec_tunnel::{
                AutoKey, IPsecTunnelCreateModel, IPsecTunnelUpdateModel, IkeGatewayRef,
            },
            nat_rules::{NatRuleCreateModel, NatRuleUpdateModel},
            pbf_rule::{PbfRuleCreateModel, PbfRuleUpdateModel},
            qos_profile::{QosProfileCreateModel, QosProfileUpdateModel},
            qos_rule::{QosRuleCreateModel, QosRuleUpdateModel},
            security_zone::{SecurityZoneCreateModel, SecurityZoneUpdateModel},
            zone_protection_profile::{
                ZoneProtectionProfileCreateModel, ZoneProtectionProfileUpdateModel,
            },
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

fn strata_client(transport: Arc<MockTransport>, max_retries: u32) -> StrataClient {
    let ep = Endpoint::parse(DEFAULT_STRATA_ENDPOINT).unwrap();
    let mut limits = Limits::default();
    limits.max_retries = max_retries;
    let client = Client::builder(ep.clone())
        .bearer_token(Secret::new("synthetic-network-core-token").unwrap())
        .transport(transport)
        .destination_policy(Arc::new(OriginPolicy::new(vec![ep])))
        .limits(limits)
        .build()
        .unwrap();
    StrataClient::new(client).unwrap()
}

fn lifetime_hours_map(hours: i64) -> TypedMap<JsonValue> {
    let mut map = TypedMap::new();
    map.insert("hours".to_owned(), JsonValue::new(serde_json::json!(hours)));
    map
}

#[tokio::test]
async fn nat_rules_enforce_position_queries_and_no_position_on_delete() {
    let transport = MockTransport::new(vec![
        (
            StatusCode::CREATED,
            r#"{"id":"nat-1","name":"nat-egress","extra_wire":"kept"}"#,
        ),
        (StatusCode::OK, r#"{"id":"nat-1","name":"nat-egress"}"#),
        (StatusCode::OK, r#"{"id":"nat-1","name":"nat-egress"}"#),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"nat-1","name":"nat-egress"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"nat-1","name":"nat-egress"}],"limit":1,"offset":0,"total":2}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"nat-2","name":"nat-ingress"}],"limit":1,"offset":1,"total":2}"#,
        ),
        (StatusCode::OK, r#"{"id":"nat-1","name":"nat-egress"}"#),
        (StatusCode::OK, ""),
        (StatusCode::SERVICE_UNAVAILABLE, r#"{"error":"transient"}"#),
    ]);
    let strata = strata_client(transport.clone(), 3);
    let nat = strata.nat_rules();

    // Local validation rejects traversal before dispatch.
    let bad_err = nat.get("../escape", None).await.unwrap_err();
    assert_eq!(bad_err.kind(), ErrorKind::Validation);
    assert_eq!(bad_err.remote_outcome(), RemoteOutcome::NotSent);
    assert_eq!(transport.count(), 0);

    let req = NatRuleCreateModel::builder()
        .name("nat-egress".to_owned())
        .folder(Patch::Value("Shared".to_owned()))
        .build()
        .unwrap();
    let created = nat.create(&req, Rulebase::Post, None).await.unwrap();
    assert_eq!(created.id, "nat-1");
    assert_eq!(
        created
            .extensions
            .get("extra_wire")
            .and_then(|v| v.as_value().as_str()),
        Some("kept")
    );

    let fetched_by_id = nat.get("nat-1", None).await.unwrap();
    assert_eq!(fetched_by_id.name, "nat-egress");

    let upd = NatRuleUpdateModel::builder()
        .id("nat-1".to_owned())
        .name("nat-egress".to_owned())
        .build()
        .unwrap();
    nat.update("nat-1", &upd, Rulebase::Post, None)
        .await
        .unwrap();

    // List without explicit position defaults to position=pre.
    let default_page = nat
        .list(
            &ListOptions::new().container(Container::folder("Shared").unwrap()),
            None,
        )
        .await
        .unwrap();
    assert_eq!(default_page.data.len(), 1);

    // Paginate list_all across 2 pages with explicit position=post.
    let all = nat
        .list_all(
            &ListOptions::new()
                .container(Container::snippet("NetSnip").unwrap())
                .position(Rulebase::Post)
                .limit(1),
            None,
        )
        .await
        .unwrap();
    assert_eq!(all.len(), 2);

    let by_name = nat
        .fetch(
            "nat-egress",
            &Container::folder("Shared").unwrap(),
            Rulebase::Post,
            None,
        )
        .await
        .unwrap()
        .unwrap();
    assert_eq!(by_name.id, "nat-1");

    // Delete sends DELETE /{id} with NO position query parameter.
    nat.delete("nat-1", None).await.unwrap();

    // Non-replayable POST must not retry on 503.
    let err = nat.create(&req, Rulebase::Pre, None).await.unwrap_err();
    assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);

    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs.len(), 9);
    assert_eq!(reqs[0].method(), &Method::POST);
    assert_eq!(reqs[0].url().path(), "/config/network/v1/nat-rules");
    assert_eq!(reqs[0].url().query(), Some("position=post"));

    assert_eq!(reqs[1].method(), &Method::GET);
    assert_eq!(reqs[1].url().path(), "/config/network/v1/nat-rules/nat-1");

    assert_eq!(reqs[2].method(), &Method::PUT);
    assert_eq!(reqs[2].url().path(), "/config/network/v1/nat-rules/nat-1");
    assert_eq!(reqs[2].url().query(), Some("position=post"));
    let put_body: serde_json::Value = serde_json::from_slice(reqs[2].body()).unwrap();
    assert!(put_body.get("id").is_none(), "PUT body must strip id");

    assert_eq!(reqs[3].url().query(), Some("folder=Shared&position=pre"));
    assert_eq!(
        reqs[4].url().query(),
        Some("snippet=NetSnip&limit=1&offset=0&position=post")
    );
    assert_eq!(
        reqs[5].url().query(),
        Some("snippet=NetSnip&limit=1&offset=1&position=post")
    );
    assert_eq!(
        reqs[6].url().query(),
        Some("name=nat-egress&folder=Shared&position=post")
    );

    assert_eq!(reqs[7].method(), &Method::DELETE);
    assert_eq!(reqs[7].url().path(), "/config/network/v1/nat-rules/nat-1");
    assert_eq!(reqs[7].url().query(), None);

    assert_eq!(reqs[8].method(), &Method::POST);
    assert_eq!(reqs[8].url().query(), Some("position=pre"));
}

#[tokio::test]
async fn qos_rules_support_crud_and_literal_move_endpoint() {
    let transport = MockTransport::new(vec![
        (
            StatusCode::CREATED,
            r#"{"id":"qos-1","name":"voice-priority","future_flag":true}"#,
        ),
        (StatusCode::OK, r#"{"id":"qos-1","name":"voice-priority"}"#),
        (StatusCode::OK, r#"{"id":"qos-1","name":"voice-priority"}"#),
        (StatusCode::OK, ""),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"qos-1","name":"voice-priority"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, r#"{"id":"qos-1","name":"voice-priority"}"#),
        (StatusCode::OK, ""),
    ]);
    let strata = strata_client(transport.clone(), 2);
    let qos = strata.qos_rules();

    let move_req = RuleMoveRequest::before("qos-0")
        .unwrap()
        .with_rulebase(Rulebase::Pre);
    let bad_move = qos
        .move_rule("../escape", &move_req, None)
        .await
        .unwrap_err();
    assert_eq!(bad_move.kind(), ErrorKind::Validation);
    assert_eq!(bad_move.remote_outcome(), RemoteOutcome::NotSent);
    assert_eq!(transport.count(), 0);

    let req = QosRuleCreateModel::builder()
        .name("voice-priority".to_owned())
        .folder(Patch::Value("Shared".to_owned()))
        .build()
        .unwrap();
    let created = qos.create(&req, None).await.unwrap();
    assert_eq!(created.id, "qos-1");
    assert_eq!(
        created
            .extensions
            .get("future_flag")
            .and_then(|v| v.as_value().as_bool()),
        Some(true)
    );

    let got = qos.get("qos-1", None).await.unwrap();
    assert_eq!(got.name, "voice-priority");

    let upd = QosRuleUpdateModel::builder()
        .id("qos-1".to_owned())
        .name("voice-priority".to_owned())
        .build()
        .unwrap();
    qos.update("qos-1", &upd, None).await.unwrap();

    qos.move_rule("qos-1", &move_req, None).await.unwrap();

    let page = qos
        .list(
            &ListOptions::new().container(Container::folder("Shared").unwrap()),
            None,
        )
        .await
        .unwrap();
    assert_eq!(page.data.len(), 1);

    let fetched = qos
        .fetch(
            "voice-priority",
            &Container::folder("Shared").unwrap(),
            None,
        )
        .await
        .unwrap()
        .unwrap();
    assert_eq!(fetched.id, "qos-1");

    qos.delete("qos-1", None).await.unwrap();

    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs.len(), 7);
    assert_eq!(reqs[0].method(), &Method::POST);
    assert_eq!(reqs[0].url().path(), "/config/network/v1/qos-policy-rules");
    assert_eq!(reqs[0].url().query(), None);

    let put_body: serde_json::Value = serde_json::from_slice(reqs[2].body()).unwrap();
    assert!(put_body.get("id").is_none());

    // Literal `:move` suffix must not be percent-encoded.
    assert_eq!(reqs[3].method(), &Method::POST);
    assert_eq!(
        reqs[3].url().path(),
        "/config/network/v1/qos-policy-rules/qos-1:move"
    );
    let move_body: serde_json::Value = serde_json::from_slice(reqs[3].body()).unwrap();
    assert_eq!(move_body["destination"], "before");
    assert_eq!(move_body["rulebase"], "pre");
    assert_eq!(move_body["destination_rule"], "qos-0");

    assert_eq!(reqs[4].url().query(), Some("folder=Shared"));
    assert_eq!(reqs[6].method(), &Method::DELETE);
    assert_eq!(
        reqs[6].url().path(),
        "/config/network/v1/qos-policy-rules/qos-1"
    );
}

#[tokio::test]
async fn ike_and_ipsec_vpn_services_round_trip_and_redact_secrets() {
    let ike_crypto_json = r#"{"id":"ikec-1","name":"ike-aes256","hash":["sha256"],"encryption":["aes-256-cbc"],"dh_group":["group14"]}"#;
    let ike_gw_json = r#"{"id":"ikegw-1","name":"branch-gw","authentication":{"pre_shared_key":{"key":"super-secret-ike-psk"}},"protocol":{},"peer_address":{"ip":"198.51.100.10"}}"#;
    let ipsec_crypto_json = r#"{"id":"ipsecc-1","name":"ipsec-aes256","lifetime":{"hours":1}}"#;
    let ipsec_tun_json = r#"{"id":"tun-1","name":"branch-tunnel","auto_key":{"ike_gateway":[{"name":"branch-gw"}],"ipsec_crypto_profile":"ipsec-aes256"}}"#;

    let transport = MockTransport::new(vec![
        // IKE Crypto Profile: create, get, update, list, fetch, delete
        (StatusCode::CREATED, ike_crypto_json),
        (StatusCode::OK, ike_crypto_json),
        (StatusCode::OK, ike_crypto_json),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"ikec-1","name":"ike-aes256","hash":["sha256"],"encryption":["aes-256-cbc"],"dh_group":["group14"]}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ike_crypto_json),
        (StatusCode::OK, ""),
        // IKE Gateway: create, update, delete
        (StatusCode::CREATED, ike_gw_json),
        (StatusCode::OK, ike_gw_json),
        (StatusCode::OK, ""),
        // IPsec Crypto Profile: create, update, delete
        (StatusCode::CREATED, ipsec_crypto_json),
        (StatusCode::OK, ipsec_crypto_json),
        (StatusCode::OK, ""),
        // IPsec Tunnel: create, update, delete
        (StatusCode::CREATED, ipsec_tun_json),
        (StatusCode::OK, ipsec_tun_json),
        (StatusCode::OK, ""),
    ]);
    let strata = strata_client(transport.clone(), 2);

    // 1. IKE Crypto Profiles
    let ike_crypto_req = IKECryptoProfileCreateModel::builder()
        .name("ike-aes256".to_owned())
        .hash(vec![HashAlgorithm::Sha256])
        .encryption(vec![EncryptionAlgorithm::Aes256Cbc])
        .dh_group(vec![DHGroup::Group14])
        .folder(Patch::Value("Remote Networks".to_owned()))
        .build()
        .unwrap();
    let created_ikec = strata
        .ike_crypto_profiles()
        .create(&ike_crypto_req, None)
        .await
        .unwrap();
    assert_eq!(created_ikec.id, "ikec-1");
    strata
        .ike_crypto_profiles()
        .get("ikec-1", None)
        .await
        .unwrap();
    let upd_ikec = IKECryptoProfileUpdateModel::builder()
        .id("ikec-1".to_owned())
        .name("ike-aes256".to_owned())
        .hash(vec![HashAlgorithm::Sha256])
        .encryption(vec![EncryptionAlgorithm::Aes256Cbc])
        .dh_group(vec![DHGroup::Group14])
        .build()
        .unwrap();
    strata
        .ike_crypto_profiles()
        .update("ikec-1", &upd_ikec, None)
        .await
        .unwrap();
    let list_ikec = strata
        .ike_crypto_profiles()
        .list(
            &ListOptions::new().container(Container::folder("Remote Networks").unwrap()),
            None,
        )
        .await
        .unwrap();
    assert_eq!(list_ikec.data.len(), 1);
    strata
        .ike_crypto_profiles()
        .fetch(
            "ike-aes256",
            &Container::folder("Remote Networks").unwrap(),
            None,
        )
        .await
        .unwrap()
        .unwrap();
    strata
        .ike_crypto_profiles()
        .delete("ikec-1", None)
        .await
        .unwrap();

    // 2. IKE Gateways (including PSK Debug redaction)
    let psk = PreSharedKey::builder()
        .key("super-secret-ike-psk".to_owned())
        .build()
        .unwrap();
    let auth = Authentication::builder()
        .pre_shared_key(Patch::Value(psk))
        .build()
        .unwrap();
    let proto = Protocol::builder().build().unwrap();
    let peer = PeerAddress::builder()
        .ip(Patch::Value("198.51.100.10".to_owned()))
        .build()
        .unwrap();
    let ike_gw_req = IKEGatewayCreateModel::builder()
        .name("branch-gw".to_owned())
        .authentication(auth.clone())
        .protocol(proto.clone())
        .peer_address(peer.clone())
        .folder(Patch::Value("Remote Networks".to_owned()))
        .build()
        .unwrap();
    assert!(
        !format!("{ike_gw_req:?}").contains("super-secret-ike-psk"),
        "IKE gateway request Debug must redact PSK"
    );
    let created_gw = strata
        .ike_gateways()
        .create(&ike_gw_req, None)
        .await
        .unwrap();
    assert_eq!(created_gw.id, "ikegw-1");
    assert!(
        !format!("{created_gw:?}").contains("super-secret-ike-psk"),
        "IKE gateway response Debug must redact PSK"
    );
    let upd_gw = IKEGatewayUpdateModel::builder()
        .id("ikegw-1".to_owned())
        .name("branch-gw".to_owned())
        .authentication(auth)
        .protocol(proto)
        .peer_address(peer)
        .build()
        .unwrap();
    strata
        .ike_gateways()
        .update("ikegw-1", &upd_gw, None)
        .await
        .unwrap();
    strata.ike_gateways().delete("ikegw-1", None).await.unwrap();

    // 3. IPsec Crypto Profiles
    let ipsec_crypto_req = IPsecCryptoProfileCreateModel::builder()
        .name("ipsec-aes256".to_owned())
        .lifetime(lifetime_hours_map(1))
        .build()
        .unwrap();
    let created_ic = strata
        .ipsec_crypto_profiles()
        .create(&ipsec_crypto_req, None)
        .await
        .unwrap();
    assert_eq!(created_ic.id, "ipsecc-1");
    let upd_ic = IPsecCryptoProfileUpdateModel::builder()
        .id("ipsecc-1".to_owned())
        .name("ipsec-aes256".to_owned())
        .lifetime(lifetime_hours_map(2))
        .build()
        .unwrap();
    strata
        .ipsec_crypto_profiles()
        .update("ipsecc-1", &upd_ic, None)
        .await
        .unwrap();
    strata
        .ipsec_crypto_profiles()
        .delete("ipsecc-1", None)
        .await
        .unwrap();

    // 4. IPsec Tunnels
    let auto_key = AutoKey::builder()
        .ike_gateway(vec![
            IkeGatewayRef::builder()
                .name("branch-gw".to_owned())
                .build()
                .unwrap(),
        ])
        .ipsec_crypto_profile("ipsec-aes256".to_owned())
        .build()
        .unwrap();
    let tun_req = IPsecTunnelCreateModel::builder()
        .name("branch-tunnel".to_owned())
        .auto_key(auto_key.clone())
        .build()
        .unwrap();
    let created_tun = strata.ipsec_tunnels().create(&tun_req, None).await.unwrap();
    assert_eq!(created_tun.id, "tun-1");
    let upd_tun = IPsecTunnelUpdateModel::builder()
        .id("tun-1".to_owned())
        .name("branch-tunnel".to_owned())
        .auto_key(auto_key)
        .build()
        .unwrap();
    strata
        .ipsec_tunnels()
        .update("tun-1", &upd_tun, None)
        .await
        .unwrap();
    strata.ipsec_tunnels().delete("tun-1", None).await.unwrap();

    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs.len(), 15);
    assert_eq!(
        reqs[0].url().path(),
        "/config/network/v1/ike-crypto-profiles"
    );
    assert_eq!(
        reqs[2].url().path(),
        "/config/network/v1/ike-crypto-profiles/ikec-1"
    );
    assert!(
        serde_json::from_slice::<serde_json::Value>(reqs[2].body())
            .unwrap()
            .get("id")
            .is_none()
    );
    assert_eq!(reqs[6].url().path(), "/config/network/v1/ike-gateways");
    assert_eq!(
        reqs[7].url().path(),
        "/config/network/v1/ike-gateways/ikegw-1"
    );
    assert_eq!(
        reqs[9].url().path(),
        "/config/network/v1/ipsec-crypto-profiles"
    );
    assert_eq!(reqs[12].url().path(), "/config/network/v1/ipsec-tunnels");
    assert_eq!(
        reqs[14].url().path(),
        "/config/network/v1/ipsec-tunnels/tun-1"
    );
}

#[tokio::test]
async fn zone_qos_dns_and_pbf_services_round_trip_all_routes() {
    let transport = MockTransport::new(vec![
        // SecurityZone: create, update, list, fetch, delete
        (
            StatusCode::CREATED,
            r#"{"id":"zone-1","name":"trust","wire_ext":"z"}"#,
        ),
        (StatusCode::OK, r#"{"id":"zone-1","name":"trust"}"#),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"zone-1","name":"trust"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, r#"{"id":"zone-1","name":"trust"}"#),
        (StatusCode::OK, ""),
        // ZoneProtectionProfile: create, update, delete
        (StatusCode::CREATED, r#"{"id":"zpp-1","name":"strict-zpp"}"#),
        (StatusCode::OK, r#"{"id":"zpp-1","name":"strict-zpp"}"#),
        (StatusCode::OK, ""),
        // QosProfile: create, update, delete
        (StatusCode::CREATED, r#"{"id":"qp-1","name":"corp-qos"}"#),
        (StatusCode::OK, r#"{"id":"qp-1","name":"corp-qos"}"#),
        (StatusCode::OK, ""),
        // DnsProxy: create, update, delete
        (StatusCode::CREATED, r#"{"id":"dns-1","name":"branch-dns"}"#),
        (StatusCode::OK, r#"{"id":"dns-1","name":"branch-dns"}"#),
        (StatusCode::OK, ""),
        // PbfRule: create, update, list, delete, 503 non-replay
        (
            StatusCode::CREATED,
            r#"{"id":"pbf-1","name":"direct-saas"}"#,
        ),
        (StatusCode::OK, r#"{"id":"pbf-1","name":"direct-saas"}"#),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"pbf-1","name":"direct-saas"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
        (StatusCode::SERVICE_UNAVAILABLE, r#"{"error":"transient"}"#),
    ]);
    let strata = strata_client(transport.clone(), 3);

    // SecurityZone
    let zone_req = SecurityZoneCreateModel::builder()
        .name("trust".to_owned())
        .build()
        .unwrap();
    let zone = strata
        .security_zones()
        .create(&zone_req, None)
        .await
        .unwrap();
    assert_eq!(zone.id, "zone-1");
    assert_eq!(
        zone.extensions
            .get("wire_ext")
            .and_then(|v| v.as_value().as_str()),
        Some("z")
    );
    strata
        .security_zones()
        .update(
            "zone-1",
            &SecurityZoneUpdateModel::builder()
                .id("zone-1".to_owned())
                .name("trust".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let zones = strata
        .security_zones()
        .list(
            &ListOptions::new().container(Container::device("fw-1").unwrap()),
            None,
        )
        .await
        .unwrap();
    assert_eq!(zones.data.len(), 1);
    strata
        .security_zones()
        .fetch("trust", &Container::device("fw-1").unwrap(), None)
        .await
        .unwrap()
        .unwrap();
    strata
        .security_zones()
        .delete("zone-1", None)
        .await
        .unwrap();

    // ZoneProtectionProfile
    strata
        .zone_protection_profiles()
        .create(
            &ZoneProtectionProfileCreateModel::builder()
                .name("strict-zpp".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .zone_protection_profiles()
        .update(
            "zpp-1",
            &ZoneProtectionProfileUpdateModel::builder()
                .id("zpp-1".to_owned())
                .name("strict-zpp".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .zone_protection_profiles()
        .delete("zpp-1", None)
        .await
        .unwrap();

    // QosProfile
    strata
        .qos_profiles()
        .create(
            &QosProfileCreateModel::builder()
                .name("corp-qos".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .qos_profiles()
        .update(
            "qp-1",
            &QosProfileUpdateModel::builder()
                .id("qp-1".to_owned())
                .name("corp-qos".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata.qos_profiles().delete("qp-1", None).await.unwrap();

    // DnsProxy
    strata
        .dns_proxies()
        .create(
            &DnsProxyCreateModel::builder()
                .name("branch-dns".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .dns_proxies()
        .update(
            "dns-1",
            &DnsProxyUpdateModel::builder()
                .id("dns-1".to_owned())
                .name("branch-dns".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata.dns_proxies().delete("dns-1", None).await.unwrap();

    // PbfRule
    let pbf_req = PbfRuleCreateModel::builder()
        .name("direct-saas".to_owned())
        .build()
        .unwrap();
    strata.pbf_rules().create(&pbf_req, None).await.unwrap();
    strata
        .pbf_rules()
        .update(
            "pbf-1",
            &PbfRuleUpdateModel::builder()
                .id("pbf-1".to_owned())
                .name("direct-saas".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let pbfs = strata
        .pbf_rules()
        .list(
            &ListOptions::new().container(Container::folder("Shared").unwrap()),
            None,
        )
        .await
        .unwrap();
    assert_eq!(pbfs.data.len(), 1);
    strata.pbf_rules().delete("pbf-1", None).await.unwrap();

    // Non-replayable write on 503
    let err = strata.pbf_rules().create(&pbf_req, None).await.unwrap_err();
    assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);

    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs.len(), 19);
    assert_eq!(reqs[0].url().path(), "/config/network/v1/zones");
    assert_eq!(reqs[2].url().query(), Some("device=fw-1"));
    assert_eq!(
        reqs[5].url().path(),
        "/config/network/v1/zone-protection-profiles"
    );
    assert_eq!(reqs[8].url().path(), "/config/network/v1/qos-profiles");
    assert_eq!(reqs[11].url().path(), "/config/network/v1/dns-proxies");
    assert_eq!(reqs[14].url().path(), "/config/network/v1/pbf-rules");
    assert_eq!(reqs[18].url().path(), "/config/network/v1/pbf-rules");
}
