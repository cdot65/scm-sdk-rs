#![cfg(feature = "strata-network")]

use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, ErrorKind, Limits, OriginPolicy, RemoteOutcome, Result, Secret,
    data::Patch,
    strata::{
        Container, DEFAULT_STRATA_ENDPOINT, ListOptions, StrataClient,
        network::models::{
            aggregate_interface::{AggregateInterfaceCreateModel, AggregateInterfaceUpdateModel},
            bgp_address_family_profile::{
                BgpAddressFamilyProfileCreateModel, BgpAddressFamilyProfileUpdateModel,
            },
            bgp_auth_profile::{BgpAuthProfileCreateModel, BgpAuthProfileUpdateModel},
            bgp_filtering_profile::{
                BgpFilteringProfileCreateModel, BgpFilteringProfileUpdateModel,
            },
            bgp_redistribution_profile::{
                BgpRedistributionProfileCreateModel, BgpRedistributionProfileUpdateModel,
            },
            bgp_route_map::{BgpRouteMapCreateModel, BgpRouteMapUpdateModel},
            bgp_route_map_redistribution::{
                BgpRouteMapRedistributionCreateModel, BgpRouteMapRedistributionUpdateModel,
            },
            dhcp_interface::{DhcpInterfaceCreateModel, DhcpInterfaceUpdateModel},
            ethernet_interface::{EthernetInterfaceCreateModel, EthernetInterfaceUpdateModel},
            interface_management_profile::{
                InterfaceManagementProfileCreateModel, InterfaceManagementProfileUpdateModel,
            },
            layer2_subinterface::{Layer2SubinterfaceCreateModel, Layer2SubinterfaceUpdateModel},
            layer3_subinterface::{Layer3SubinterfaceCreateModel, Layer3SubinterfaceUpdateModel},
            logical_router::{LogicalRouterCreateModel, LogicalRouterUpdateModel},
            loopback_interface::{LoopbackInterfaceCreateModel, LoopbackInterfaceUpdateModel},
            ospf_auth_profile::{OspfAuthProfileCreateModel, OspfAuthProfileUpdateModel},
            route_access_list::{RouteAccessListCreateModel, RouteAccessListUpdateModel},
            route_prefix_list::{RoutePrefixListCreateModel, RoutePrefixListUpdateModel},
            tunnel_interface::{TunnelInterfaceCreateModel, TunnelInterfaceUpdateModel},
            vlan_interface::{VlanInterfaceCreateModel, VlanInterfaceUpdateModel},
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
        .bearer_token(Secret::new("synthetic-network-routing-token").unwrap())
        .transport(transport)
        .destination_policy(Arc::new(OriginPolicy::new(vec![ep])))
        .limits(limits)
        .build()
        .unwrap();
    StrataClient::new(client).unwrap()
}

#[tokio::test]
async fn interface_services_round_trip_crud_list_fetch_and_strip_update_id() {
    let transport = MockTransport::new(vec![
        // AggregateInterface: create, get, update, list_all (2 pages), fetch, delete, 503 non-replay
        (
            StatusCode::CREATED,
            r#"{"id":"ae-1","name":"ae1","future_ext":"preserved"}"#,
        ),
        (StatusCode::OK, r#"{"id":"ae-1","name":"ae1"}"#),
        (StatusCode::OK, r#"{"id":"ae-1","name":"ae1"}"#),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"ae-1","name":"ae1"}],"limit":1,"offset":0,"total":2}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"ae-2","name":"ae2"}],"limit":1,"offset":1,"total":2}"#,
        ),
        (StatusCode::OK, r#"{"id":"ae-1","name":"ae1"}"#),
        (StatusCode::OK, ""),
        (StatusCode::SERVICE_UNAVAILABLE, r#"{"error":"transient"}"#),
        // EthernetInterface: create, update, delete
        (
            StatusCode::CREATED,
            r#"{"id":"eth-1","name":"ethernet1/1"}"#,
        ),
        (StatusCode::OK, r#"{"id":"eth-1","name":"ethernet1/1"}"#),
        (StatusCode::OK, ""),
        // Layer2Subinterface: create, update, delete
        (
            StatusCode::CREATED,
            r#"{"id":"l2-1","name":"ethernet1/1.10","vlan_tag":"10"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"l2-1","name":"ethernet1/1.10","vlan_tag":"10"}"#,
        ),
        (StatusCode::OK, ""),
        // Layer3Subinterface: create, update, delete
        (
            StatusCode::CREATED,
            r#"{"id":"l3-1","name":"ethernet1/1.20"}"#,
        ),
        (StatusCode::OK, r#"{"id":"l3-1","name":"ethernet1/1.20"}"#),
        (StatusCode::OK, ""),
        // LoopbackInterface: create, update, delete
        (StatusCode::CREATED, r#"{"id":"lo-1","name":"loopback.1"}"#),
        (StatusCode::OK, r#"{"id":"lo-1","name":"loopback.1"}"#),
        (StatusCode::OK, ""),
        // TunnelInterface: create, update, delete
        (StatusCode::CREATED, r#"{"id":"tun-1","name":"tunnel.1"}"#),
        (StatusCode::OK, r#"{"id":"tun-1","name":"tunnel.1"}"#),
        (StatusCode::OK, ""),
        // VlanInterface: create, update, delete
        (StatusCode::CREATED, r#"{"id":"vl-1","name":"vlan.100"}"#),
        (StatusCode::OK, r#"{"id":"vl-1","name":"vlan.100"}"#),
        (StatusCode::OK, ""),
        // DhcpInterface: create, update, delete
        (
            StatusCode::CREATED,
            r#"{"id":"dhcp-1","name":"ethernet1/2"}"#,
        ),
        (StatusCode::OK, r#"{"id":"dhcp-1","name":"ethernet1/2"}"#),
        (StatusCode::OK, ""),
        // InterfaceManagementProfile: create, update, list, delete
        (StatusCode::CREATED, r#"{"id":"imp-1","name":"allow-ping"}"#),
        (StatusCode::OK, r#"{"id":"imp-1","name":"allow-ping"}"#),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"imp-1","name":"allow-ping"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
    ]);
    let strata = strata_client(transport.clone(), 3);

    // Pre-dispatch local path validation check
    let bad = strata
        .aggregate_interfaces()
        .get("../escape", None)
        .await
        .unwrap_err();
    assert_eq!(bad.kind(), ErrorKind::Validation);
    assert_eq!(bad.remote_outcome(), RemoteOutcome::NotSent);
    assert_eq!(transport.count(), 0);

    // 1. AggregateInterface
    let ae_req = AggregateInterfaceCreateModel::builder()
        .name("ae1".to_owned())
        .folder(Patch::Value("Shared".to_owned()))
        .build()
        .unwrap();
    let ae = strata
        .aggregate_interfaces()
        .create(&ae_req, None)
        .await
        .unwrap();
    assert_eq!(ae.id, "ae-1");
    assert_eq!(
        ae.extensions
            .get("future_ext")
            .and_then(|v| v.as_value().as_str()),
        Some("preserved")
    );
    strata
        .aggregate_interfaces()
        .get("ae-1", None)
        .await
        .unwrap();
    strata
        .aggregate_interfaces()
        .update(
            "ae-1",
            &AggregateInterfaceUpdateModel::builder()
                .id("ae-1".to_owned())
                .name("ae1".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let all_ae = strata
        .aggregate_interfaces()
        .list_all(
            &ListOptions::new()
                .container(Container::folder("Shared").unwrap())
                .limit(1),
            None,
        )
        .await
        .unwrap();
    assert_eq!(all_ae.len(), 2);
    strata
        .aggregate_interfaces()
        .fetch("ae1", &Container::folder("Shared").unwrap(), None)
        .await
        .unwrap()
        .unwrap();
    strata
        .aggregate_interfaces()
        .delete("ae-1", None)
        .await
        .unwrap();
    let err = strata
        .aggregate_interfaces()
        .create(&ae_req, None)
        .await
        .unwrap_err();
    assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);

    // 2. EthernetInterface
    strata
        .ethernet_interfaces()
        .create(
            &EthernetInterfaceCreateModel::builder()
                .name("ethernet1/1".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .ethernet_interfaces()
        .update(
            "eth-1",
            &EthernetInterfaceUpdateModel::builder()
                .id("eth-1".to_owned())
                .name("ethernet1/1".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .ethernet_interfaces()
        .delete("eth-1", None)
        .await
        .unwrap();

    // 3. Layer2Subinterface
    strata
        .layer2_subinterfaces()
        .create(
            &Layer2SubinterfaceCreateModel::builder()
                .name("ethernet1/1.10".to_owned())
                .vlan_tag("10".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .layer2_subinterfaces()
        .update(
            "l2-1",
            &Layer2SubinterfaceUpdateModel::builder()
                .id("l2-1".to_owned())
                .name("ethernet1/1.10".to_owned())
                .vlan_tag("10".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .layer2_subinterfaces()
        .delete("l2-1", None)
        .await
        .unwrap();

    // 4. Layer3Subinterface
    strata
        .layer3_subinterfaces()
        .create(
            &Layer3SubinterfaceCreateModel::builder()
                .name("ethernet1/1.20".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .layer3_subinterfaces()
        .update(
            "l3-1",
            &Layer3SubinterfaceUpdateModel::builder()
                .id("l3-1".to_owned())
                .name("ethernet1/1.20".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .layer3_subinterfaces()
        .delete("l3-1", None)
        .await
        .unwrap();

    // 5. LoopbackInterface
    strata
        .loopback_interfaces()
        .create(
            &LoopbackInterfaceCreateModel::builder()
                .name("loopback.1".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .loopback_interfaces()
        .update(
            "lo-1",
            &LoopbackInterfaceUpdateModel::builder()
                .id("lo-1".to_owned())
                .name("loopback.1".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .loopback_interfaces()
        .delete("lo-1", None)
        .await
        .unwrap();

    // 6. TunnelInterface
    strata
        .tunnel_interfaces()
        .create(
            &TunnelInterfaceCreateModel::builder()
                .name("tunnel.1".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .tunnel_interfaces()
        .update(
            "tun-1",
            &TunnelInterfaceUpdateModel::builder()
                .id("tun-1".to_owned())
                .name("tunnel.1".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .tunnel_interfaces()
        .delete("tun-1", None)
        .await
        .unwrap();

    // 7. VlanInterface
    strata
        .vlan_interfaces()
        .create(
            &VlanInterfaceCreateModel::builder()
                .name("vlan.100".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .vlan_interfaces()
        .update(
            "vl-1",
            &VlanInterfaceUpdateModel::builder()
                .id("vl-1".to_owned())
                .name("vlan.100".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata.vlan_interfaces().delete("vl-1", None).await.unwrap();

    // 8. DhcpInterface
    strata
        .dhcp_interfaces()
        .create(
            &DhcpInterfaceCreateModel::builder()
                .name("ethernet1/2".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .dhcp_interfaces()
        .update(
            "dhcp-1",
            &DhcpInterfaceUpdateModel::builder()
                .id("dhcp-1".to_owned())
                .name("ethernet1/2".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .dhcp_interfaces()
        .delete("dhcp-1", None)
        .await
        .unwrap();

    // 9. InterfaceManagementProfile
    strata
        .interface_management_profiles()
        .create(
            &InterfaceManagementProfileCreateModel::builder()
                .name("allow-ping".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .interface_management_profiles()
        .update(
            "imp-1",
            &InterfaceManagementProfileUpdateModel::builder()
                .id("imp-1".to_owned())
                .name("allow-ping".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let imps = strata
        .interface_management_profiles()
        .list(
            &ListOptions::new().container(Container::device("fw-edge-1").unwrap()),
            None,
        )
        .await
        .unwrap();
    assert_eq!(imps.data.len(), 1);
    strata
        .interface_management_profiles()
        .delete("imp-1", None)
        .await
        .unwrap();

    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs.len(), 33);
    assert_eq!(
        reqs[0].url().path(),
        "/config/network/v1/aggregate-interfaces"
    );
    assert_eq!(reqs[2].method(), &Method::PUT);
    assert!(
        serde_json::from_slice::<serde_json::Value>(reqs[2].body())
            .unwrap()
            .get("id")
            .is_none()
    );
    assert_eq!(
        reqs[8].url().path(),
        "/config/network/v1/ethernet-interfaces"
    );
    assert_eq!(
        reqs[11].url().path(),
        "/config/network/v1/layer2-subinterfaces"
    );
    assert_eq!(
        reqs[14].url().path(),
        "/config/network/v1/layer3-subinterfaces"
    );
    assert_eq!(
        reqs[17].url().path(),
        "/config/network/v1/loopback-interfaces"
    );
    assert_eq!(
        reqs[20].url().path(),
        "/config/network/v1/tunnel-interfaces"
    );
    assert_eq!(reqs[23].url().path(), "/config/network/v1/vlan-interfaces");
    assert_eq!(reqs[26].url().path(), "/config/network/v1/dhcp-interfaces");
    assert_eq!(
        reqs[29].url().path(),
        "/config/network/v1/interface-management-profiles"
    );
    assert_eq!(reqs[31].url().query(), Some("device=fw-edge-1"));
}

#[tokio::test]
async fn logical_router_and_routing_services_round_trip_and_redact_auth_secrets() {
    let transport = MockTransport::new(vec![
        // LogicalRouter: create, update, list, fetch, delete
        (
            StatusCode::CREATED,
            r#"{"id":"lr-1","name":"default-vr","extra_lr":42}"#,
        ),
        (StatusCode::OK, r#"{"id":"lr-1","name":"default-vr"}"#),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"lr-1","name":"default-vr"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, r#"{"id":"lr-1","name":"default-vr"}"#),
        (StatusCode::OK, ""),
        // BgpAddressFamilyProfile: create, update, delete
        (
            StatusCode::CREATED,
            r#"{"id":"baf-1","name":"ipv4-unicast"}"#,
        ),
        (StatusCode::OK, r#"{"id":"baf-1","name":"ipv4-unicast"}"#),
        (StatusCode::OK, ""),
        // BgpAuthProfile: create, update, delete
        (
            StatusCode::CREATED,
            r#"{"id":"ba-1","name":"bgp-md5","secret":"super-secret-bgp-md5"}"#,
        ),
        (StatusCode::OK, r#"{"id":"ba-1","name":"bgp-md5"}"#),
        (StatusCode::OK, ""),
        // BgpFilteringProfile: create, update, delete
        (StatusCode::CREATED, r#"{"id":"bf-1","name":"filter-in"}"#),
        (StatusCode::OK, r#"{"id":"bf-1","name":"filter-in"}"#),
        (StatusCode::OK, ""),
        // BgpRedistributionProfile: create, update, delete
        (
            StatusCode::CREATED,
            r#"{"id":"br-1","name":"redist-static"}"#,
        ),
        (StatusCode::OK, r#"{"id":"br-1","name":"redist-static"}"#),
        (StatusCode::OK, ""),
        // BgpRouteMap: create, update, delete
        (
            StatusCode::CREATED,
            r#"{"id":"brm-1","name":"rm-prefer-isp1"}"#,
        ),
        (StatusCode::OK, r#"{"id":"brm-1","name":"rm-prefer-isp1"}"#),
        (StatusCode::OK, ""),
        // BgpRouteMapRedistribution: create, update, delete
        (
            StatusCode::CREATED,
            r#"{"id":"brmr-1","name":"rm-redist-ospf"}"#,
        ),
        (StatusCode::OK, r#"{"id":"brmr-1","name":"rm-redist-ospf"}"#),
        (StatusCode::OK, ""),
        // OspfAuthProfile: create, update, delete
        (
            StatusCode::CREATED,
            r#"{"id":"oa-1","name":"ospf-auth","password":"super-secret-ospf-pw"}"#,
        ),
        (StatusCode::OK, r#"{"id":"oa-1","name":"ospf-auth"}"#),
        (StatusCode::OK, ""),
        // RouteAccessList: create, update, delete
        (
            StatusCode::CREATED,
            r#"{"id":"ral-1","name":"acl-rfc1918"}"#,
        ),
        (StatusCode::OK, r#"{"id":"ral-1","name":"acl-rfc1918"}"#),
        (StatusCode::OK, ""),
        // RoutePrefixList: create, update, delete, 503 non-replay
        (StatusCode::CREATED, r#"{"id":"rpl-1","name":"pfx-corp"}"#),
        (StatusCode::OK, r#"{"id":"rpl-1","name":"pfx-corp"}"#),
        (StatusCode::OK, ""),
        (StatusCode::SERVICE_UNAVAILABLE, r#"{"error":"transient"}"#),
    ]);
    let strata = strata_client(transport.clone(), 3);

    // 10. LogicalRouter
    let lr = strata
        .logical_routers()
        .create(
            &LogicalRouterCreateModel::builder()
                .name("default-vr".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    assert_eq!(lr.id, "lr-1");
    assert_eq!(
        lr.extensions
            .get("extra_lr")
            .and_then(|v| v.as_value().as_i64()),
        Some(42)
    );
    strata
        .logical_routers()
        .update(
            "lr-1",
            &LogicalRouterUpdateModel::builder()
                .id("lr-1".to_owned())
                .name("default-vr".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let lrs = strata
        .logical_routers()
        .list(
            &ListOptions::new().container(Container::snippet("RoutingSnip").unwrap()),
            None,
        )
        .await
        .unwrap();
    assert_eq!(lrs.data.len(), 1);
    strata
        .logical_routers()
        .fetch(
            "default-vr",
            &Container::snippet("RoutingSnip").unwrap(),
            None,
        )
        .await
        .unwrap()
        .unwrap();
    strata.logical_routers().delete("lr-1", None).await.unwrap();

    // 11. BgpAddressFamilyProfile
    strata
        .bgp_address_family_profiles()
        .create(
            &BgpAddressFamilyProfileCreateModel::builder()
                .name("ipv4-unicast".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .bgp_address_family_profiles()
        .update(
            "baf-1",
            &BgpAddressFamilyProfileUpdateModel::builder()
                .id("baf-1".to_owned())
                .name("ipv4-unicast".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .bgp_address_family_profiles()
        .delete("baf-1", None)
        .await
        .unwrap();

    // 12. BgpAuthProfile (verify Debug redacts secret)
    let bgp_auth_req = BgpAuthProfileCreateModel::builder()
        .name("bgp-md5".to_owned())
        .secret(Patch::Value("super-secret-bgp-md5".to_owned()))
        .build()
        .unwrap();
    assert!(
        !format!("{bgp_auth_req:?}").contains("super-secret-bgp-md5"),
        "BGP auth request Debug must redact secret"
    );
    let bgp_auth_resp = strata
        .bgp_auth_profiles()
        .create(&bgp_auth_req, None)
        .await
        .unwrap();
    assert!(
        !format!("{bgp_auth_resp:?}").contains("super-secret-bgp-md5"),
        "BGP auth response Debug must redact secret"
    );
    strata
        .bgp_auth_profiles()
        .update(
            "ba-1",
            &BgpAuthProfileUpdateModel::builder()
                .id("ba-1".to_owned())
                .name("bgp-md5".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .bgp_auth_profiles()
        .delete("ba-1", None)
        .await
        .unwrap();

    // 13. BgpFilteringProfile
    strata
        .bgp_filtering_profiles()
        .create(
            &BgpFilteringProfileCreateModel::builder()
                .name("filter-in".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .bgp_filtering_profiles()
        .update(
            "bf-1",
            &BgpFilteringProfileUpdateModel::builder()
                .id("bf-1".to_owned())
                .name("filter-in".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .bgp_filtering_profiles()
        .delete("bf-1", None)
        .await
        .unwrap();

    // 14. BgpRedistributionProfile
    strata
        .bgp_redistribution_profiles()
        .create(
            &BgpRedistributionProfileCreateModel::builder()
                .name("redist-static".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .bgp_redistribution_profiles()
        .update(
            "br-1",
            &BgpRedistributionProfileUpdateModel::builder()
                .id("br-1".to_owned())
                .name("redist-static".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .bgp_redistribution_profiles()
        .delete("br-1", None)
        .await
        .unwrap();

    // 15. BgpRouteMap
    strata
        .bgp_route_maps()
        .create(
            &BgpRouteMapCreateModel::builder()
                .name("rm-prefer-isp1".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .bgp_route_maps()
        .update(
            "brm-1",
            &BgpRouteMapUpdateModel::builder()
                .id("brm-1".to_owned())
                .name("rm-prefer-isp1".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata.bgp_route_maps().delete("brm-1", None).await.unwrap();

    // 16. BgpRouteMapRedistribution
    strata
        .bgp_route_map_redistributions()
        .create(
            &BgpRouteMapRedistributionCreateModel::builder()
                .name("rm-redist-ospf".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .bgp_route_map_redistributions()
        .update(
            "brmr-1",
            &BgpRouteMapRedistributionUpdateModel::builder()
                .id("brmr-1".to_owned())
                .name("rm-redist-ospf".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .bgp_route_map_redistributions()
        .delete("brmr-1", None)
        .await
        .unwrap();

    // 17. OspfAuthProfile (verify Debug redacts password)
    let ospf_req = OspfAuthProfileCreateModel::builder()
        .name("ospf-auth".to_owned())
        .password(Patch::Value("super-secret-ospf-pw".to_owned()))
        .build()
        .unwrap();
    assert!(
        !format!("{ospf_req:?}").contains("super-secret-ospf-pw"),
        "OSPF auth request Debug must redact password"
    );
    let ospf_resp = strata
        .ospf_auth_profiles()
        .create(&ospf_req, None)
        .await
        .unwrap();
    assert!(
        !format!("{ospf_resp:?}").contains("super-secret-ospf-pw"),
        "OSPF auth response Debug must redact password"
    );
    strata
        .ospf_auth_profiles()
        .update(
            "oa-1",
            &OspfAuthProfileUpdateModel::builder()
                .id("oa-1".to_owned())
                .name("ospf-auth".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .ospf_auth_profiles()
        .delete("oa-1", None)
        .await
        .unwrap();

    // 18. RouteAccessList
    strata
        .route_access_lists()
        .create(
            &RouteAccessListCreateModel::builder()
                .name("acl-rfc1918".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .route_access_lists()
        .update(
            "ral-1",
            &RouteAccessListUpdateModel::builder()
                .id("ral-1".to_owned())
                .name("acl-rfc1918".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .route_access_lists()
        .delete("ral-1", None)
        .await
        .unwrap();

    // 19. RoutePrefixList
    let pfx_req = RoutePrefixListCreateModel::builder()
        .name("pfx-corp".to_owned())
        .build()
        .unwrap();
    strata
        .route_prefix_lists()
        .create(&pfx_req, None)
        .await
        .unwrap();
    strata
        .route_prefix_lists()
        .update(
            "rpl-1",
            &RoutePrefixListUpdateModel::builder()
                .id("rpl-1".to_owned())
                .name("pfx-corp".to_owned())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    strata
        .route_prefix_lists()
        .delete("rpl-1", None)
        .await
        .unwrap();
    let err = strata
        .route_prefix_lists()
        .create(&pfx_req, None)
        .await
        .unwrap_err();
    assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);

    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs.len(), 33);
    assert_eq!(reqs[0].url().path(), "/config/network/v1/logical-routers");
    assert!(
        serde_json::from_slice::<serde_json::Value>(reqs[1].body())
            .unwrap()
            .get("id")
            .is_none()
    );
    assert_eq!(
        reqs[5].url().path(),
        "/config/network/v1/bgp-address-family-profiles"
    );
    assert_eq!(reqs[8].url().path(), "/config/network/v1/bgp-auth-profiles");
    assert_eq!(
        reqs[11].url().path(),
        "/config/network/v1/bgp-filtering-profiles"
    );
    assert_eq!(
        reqs[14].url().path(),
        "/config/network/v1/bgp-redistribution-profiles"
    );
    assert_eq!(reqs[17].url().path(), "/config/network/v1/bgp-route-maps");
    assert_eq!(
        reqs[20].url().path(),
        "/config/network/v1/bgp-route-map-redistributions"
    );
    assert_eq!(
        reqs[23].url().path(),
        "/config/network/v1/ospf-auth-profiles"
    );
    assert_eq!(
        reqs[26].url().path(),
        "/config/network/v1/route-access-lists"
    );
    assert_eq!(
        reqs[29].url().path(),
        "/config/network/v1/route-prefix-lists"
    );
    assert_eq!(
        reqs[32].url().path(),
        "/config/network/v1/route-prefix-lists"
    );
}
