//! Models that follow `contracts/pan-scm-sdk-corrections.json`. Every value here is invented.
#![recursion_limit = "256"]
#![cfg(all(
    feature = "strata-network",
    feature = "strata-objects",
    feature = "strata-setup"
))]

use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, ErrorKind, OriginPolicy, Result, Secret,
    data::{OpenValue, Patch},
    strata::{
        DEFAULT_STRATA_ENDPOINT, StrataClient,
        network::models::{
            bgp_route_map::*, bgp_route_map_redistribution::*, dns_proxy::*,
            interface_management_profile::*, logical_router::*, route_prefix_list::*,
        },
        objects::models::{
            application::*, application_filters::*, hip_object::*, http_server_profiles::*,
            regions::*, service::*,
        },
        setup::models::device::*,
    },
    transport::{Transport, TransportRequest, TransportResponse},
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

const ID: &str = "00000000-0000-4000-8000-000000000001";

/// Answers every request with one item, and keeps what was sent.
struct OneItem {
    answer: Value,
    sent: Mutex<Vec<(Method, Value)>>,
}

impl Transport for OneItem {
    fn send<'a>(&'a self, request: TransportRequest) -> BoxFuture<'a, Result<TransportResponse>> {
        Box::pin(async move {
            let body = serde_json::from_slice(request.body()).unwrap_or(Value::Null);
            self.sent
                .lock()
                .unwrap()
                .push((request.method().clone(), body));
            let mut headers = HeaderMap::new();
            headers.insert("content-type", HeaderValue::from_static("application/json"));
            let answer = Bytes::from(self.answer.to_string());
            Ok(TransportResponse::new(
                StatusCode::OK,
                headers,
                Box::pin(stream::iter([Ok(answer)])),
            ))
        })
    }
}

fn answering(answer: Value) -> (StrataClient, Arc<OneItem>) {
    let transport = Arc::new(OneItem {
        answer,
        sent: Mutex::default(),
    });
    let endpoint = Endpoint::parse(DEFAULT_STRATA_ENDPOINT).unwrap();
    let client = Client::builder(endpoint.clone())
        .bearer_token(Secret::new("synthetic-models-token").unwrap())
        .transport(transport.clone())
        .destination_policy(Arc::new(OriginPolicy::new(vec![endpoint])))
        .build()
        .unwrap();
    (StrataClient::new(client).unwrap(), transport)
}

fn decode<T: DeserializeOwned>(wire: &Value) -> T {
    serde_json::from_str(&wire.to_string()).unwrap()
}

/// An unknown field, whose name sorts before all others.
const UNKNOWN_FIELD: &str = r#"" later_field":{"kept":[1,"two"]}"#;

/// Fields that are an open map in the models, so nothing in them is typed.
const OPEN_MAPS: [&str; 3] = ["operator", "encryption_state", "tag"];

/// Adds the unknown field to every object of `value` that is not in an open map.
fn with_unknown_fields(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            for (name, field) in fields.iter_mut() {
                if !OPEN_MAPS.contains(&name.as_str()) {
                    with_unknown_fields(field);
                }
            }
            fields.insert(" later_field".into(), json!({"kept": [1, "two"]}));
        }
        Value::Array(items) => items.iter_mut().for_each(with_unknown_fields),
        _ => {}
    }
}

/// The first field of each object of `item`, at any depth, that `T` does not type.
///
/// A model writes its own fields first and then its extensions, sorted. So a field behind the unknown one is untyped.
fn untyped<T: DeserializeOwned + Serialize>(item: &Value) -> Vec<String> {
    let mut more = item.clone();
    with_unknown_fields(&mut more);
    let written = serde_json::to_string(&decode::<T>(&more)).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&written).unwrap(), more);
    written
        .split(UNKNOWN_FIELD)
        .skip(1)
        .filter_map(|rest| rest.strip_prefix(",\""))
        .map(|rest| rest.split('"').next().unwrap().to_owned())
        .collect()
}

/// Reads `item`, checks that every field at any depth is typed and that nothing is lost, and gives the typed answer.
fn survives<T: DeserializeOwned + Serialize>(item: &Value) -> T {
    survives_with::<T>(item, &[])
}

/// Like `survives`, for an item that has fields which `T` does not type.
fn survives_with<T: DeserializeOwned + Serialize>(item: &Value, expected: &[&str]) -> T {
    assert_eq!(untyped::<T>(item), expected);
    let typed = decode::<T>(item);
    assert_eq!(serde_json::to_value(&typed).unwrap(), *item);
    typed
}

fn without_id(item: &Value) -> Value {
    let mut item = item.clone();
    item.as_object_mut().unwrap().remove("id");
    item
}

/// Creates `item` without its ID through the client, and checks what was sent and what came back.
macro_rules! creates {
    ($client:ident, $create:ty, $item:expr) => {{
        let item: &Value = $item;
        let (strata, transport) = answering(item.clone());
        let body: $create = survives(&without_id(item));
        let created = strata.$client().create(&body, None).await.unwrap();
        assert!(
            created.extensions.is_empty(),
            "a field of the answer is not typed"
        );
        assert_eq!(serde_json::to_value(&created).unwrap(), *item);
        let sent = transport.sent.lock().unwrap();
        assert_eq!(*sent, [(Method::POST, without_id(item))]);
    }};
}

fn value<T>(field: &Patch<T>) -> &T {
    match field {
        Patch::Value(value) => value,
        _ => panic!("the field is not set"),
    }
}

#[tokio::test]
async fn dns_proxies_have_underscores() {
    let item = json!({
        "id": ID, "name": "branch-dns", "folder": "Texas", "enabled": true,
        "default": {"primary": "192.0.2.53", "secondary": "192.0.2.54"},
        "interface": ["ethernet1/1"],
        "domain_servers": [{
            "name": "internal", "cacheable": true, "domain_name": ["corp.example.com"],
            "primary": "192.0.2.10",
        }],
        "static_entries": [{"name": "nas", "domain": "nas.example.com", "address": ["192.0.2.20"]}],
        "tcp_queries": {"enabled": true, "max_pending_requests": 64},
        "udp_queries": {"retries": {"interval": 2, "attempts": 5}},
        "cache": {"enabled": true, "cache_edns": true, "max_ttl": {"enabled": true, "time_to_live": 3600}},
    });
    let read: DnsProxyResponseModel = survives(&item);
    let _: DnsProxyUpdateModel = survives(&item);
    let server = &value(&read.domain_servers)[0];
    assert_eq!(value(&server.domain_name)[0], "corp.example.com");
    let cache = value(&read.cache);
    assert_eq!(*value(&value(&cache.max_ttl).time_to_live), 3600);
    assert_eq!(*value(&value(&read.tcp_queries).max_pending_requests), 64);
    creates!(dns_proxies, DnsProxyCreateModel, &item);
}

#[tokio::test]
async fn interface_management_profiles_have_underscores_and_named_addresses() {
    let item = json!({
        "id": ID, "name": "mgmt", "folder": "Texas", "http": false, "https": true, "ping": true,
        "ssh": true, "telnet": false, "snmp": true, "http_ocsp": true, "response_pages": true,
        "userid_service": true, "userid_syslog_listener_ssl": false,
        "userid_syslog_listener_udp": false, "permitted_ip": [{"name": "192.0.2.0/24"}],
    });
    let read: InterfaceManagementProfileResponseModel = survives(&item);
    let _: InterfaceManagementProfileUpdateModel = survives(&item);
    assert_eq!(value(&read.permitted_ip)[0].name, "192.0.2.0/24");
    assert!(value(&read.snmp));
    creates!(
        interface_management_profiles,
        InterfaceManagementProfileCreateModel,
        &item
    );
}

#[tokio::test]
async fn route_prefix_lists_have_their_entries_below_type() {
    let item = json!({
        "id": ID, "name": "branches", "folder": "Texas", "description": "Networks of the branches",
        "type": {"ipv4": {"ipv4_entry": [
            {"name": 10, "action": "permit", "prefix": {"entry": {
                "network": "198.51.100.0/24", "greater_than_or_equal": 25, "less_than_or_equal": 28,
            }}},
            {"name": 20, "action": "deny", "prefix": {"network": "any"}},
        ]}},
    });
    let read: RoutePrefixListResponseModel = survives(&item);
    let _: RoutePrefixListUpdateModel = survives(&item);
    let entries = value(&value(&value(&read.r#type).ipv4).ipv4_entry);
    assert_eq!(*value(&entries[0].name), 10);
    creates!(route_prefix_lists, RoutePrefixListCreateModel, &item);

    // The service speaks of IPv6 entries too, which nobody has seen.
    let other = json!({"id": ID, "name": "six", "type": {"ipv6": {"ipv6_entry": []}}});
    let _: RoutePrefixListResponseModel = survives_with(&other, &["ipv6", "ipv6_entry"]);
}

#[tokio::test]
async fn bgp_route_maps_match_with_lists_and_prepend_numbers() {
    let item = json!({
        "id": ID, "name": "to-hub", "folder": "Texas",
        "route_map": [{
            "name": 10, "action": "permit", "description": "Prefer the hub",
            "match": {"metric": 5, "tag": 7, "ipv4": {
                "address": {"prefix_list": "branches"},
                "next_hop": {"prefix_list": "hubs"},
                "route_source": {"access_list": "sources"},
            }},
            "set": {
                "local_preference": 200, "aspath_prepend": [65001, 4200000000_i64],
                "aspath_exclude": [65010], "metric": {"action": "set", "value": 10},
                "ipv4": {"source_address": "192.0.2.1/32", "next_hop": "192.0.2.2"},
            },
        }],
    });
    let read: BgpRouteMapResponseModel = survives(&item);
    let _: BgpRouteMapUpdateModel = survives(&item);
    let entry = &value(&read.route_map)[0];
    let ipv4 = value(&value(&entry.r#match).ipv4);
    assert_eq!(value(&value(&ipv4.address).prefix_list), "branches");
    let prepended = value(&value(&entry.set).aspath_prepend);
    assert!(prepended[1] == BgpRouteMapAsPathNumber::Integer(4_200_000_000));
    creates!(bgp_route_maps, BgpRouteMapCreateModel, &item);

    let mut texts = item.clone();
    texts["route_map"][0]["set"]["aspath_prepend"] = json!(["65001"]);
    texts["route_map"][0]["set"]["aspath_exclude"] = json!(["65010", 65011]);
    let _: BgpRouteMapResponseModel = survives(&texts);
}

/// The seven forms of a redistribution, each with a match and a set of its own.
fn redistributions() -> Vec<Value> {
    let by_list = json!({"prefix_list": "branches"});
    let from_bgp = json!({
        "origin": "igp", "local_preference": 100, "tag": 7,
        "ipv4": {"address": by_list, "next_hop": by_list, "route_source": by_list},
    });
    let from_ospf = json!({"metric": 5, "tag": 7, "address": by_list, "next_hop": by_list});
    let from_static = json!({"metric": 5, "ipv4": {"address": by_list, "next_hop": by_list}});
    let to_bgp = json!({
        "aspath_prepend": ["65001", "65001"], "local_preference": 200, "origin": "igp",
        "ipv4": {"source_address": "192.0.2.1/32", "next_hop": "192.0.2.2"},
    });
    let to_ospf =
        json!({"metric": {"action": "set", "value": 10}, "metric_type": "type-1", "tag": 7});
    let to_rib = json!({"source_address": "192.0.2.1/32"});
    [
        ("bgp", "ospf", &from_bgp, &to_ospf),
        ("bgp", "rib", &from_bgp, &to_rib),
        ("ospf", "bgp", &from_ospf, &to_bgp),
        ("ospf", "rib", &from_ospf, &to_rib),
        ("connected_static", "bgp", &from_static, &to_bgp),
        ("connected_static", "ospf", &from_static, &to_ospf),
        ("connected_static", "rib", &from_static, &to_rib),
    ]
    .into_iter()
    .map(|(from, to, matched, set)| {
        let entry = json!({"name": 10, "action": "permit", "match": matched, "set": set});
        json!({"id": ID, "name": "redistribute", "folder": "Texas", from: {to: {"route_map": [entry]}}})
    })
    .collect()
}

#[tokio::test]
async fn bgp_route_map_redistributions_have_seven_forms() {
    for item in redistributions() {
        let _: BgpRouteMapRedistributionResponseModel = survives(&item);
        let _: BgpRouteMapRedistributionUpdateModel = survives(&item);
        creates!(
            bgp_route_map_redistributions,
            BgpRouteMapRedistributionCreateModel,
            &item
        );
    }

    let item = &redistributions()[2];
    let read: BgpRouteMapRedistributionResponseModel = decode(item);
    let entry = &value(&value(&value(&read.ospf).bgp).route_map)[0];
    let matched = value(&entry.r#match);
    assert_eq!(value(&value(&matched.address).prefix_list), "branches");
    assert!(matched.extensions.is_empty());
    let prepended = value(&value(&entry.set).aspath_prepend);
    assert!(prepended[0] == BgpRouteMapRedistAsPathNumber::String("65001".into()));

    // What the service takes, but does not give back.
    let mut numbers = item.clone();
    numbers["ospf"]["bgp"]["route_map"][0]["set"]["aspath_prepend"] = json!([65001]);
    creates!(
        bgp_route_map_redistributions,
        BgpRouteMapRedistributionCreateModel,
        &numbers
    );

    let read: BgpRouteMapRedistributionResponseModel = decode(&redistributions()[1]);
    let entry = &value(&value(&value(&read.bgp).rib).route_map)[0];
    assert_eq!(value(&value(&entry.set).source_address), "192.0.2.1/32");
}

#[tokio::test]
async fn logical_routers_have_whole_numbers() {
    let peer = json!({
        "name": "hub", "peer_as": "65001", "peer_address": {"ip": "192.0.2.1"},
        "connection_options": {"hold_time": 90, "keep_alive_interval": 30, "multihop": "0"},
    });
    let item = json!({
        "id": ID, "name": "branch", "folder": "Texas", "routing_stack": "advanced",
        "vrf": [{
            "name": "default",
            "bgp": {"enable": true, "peer_group": [{"name": "hubs", "peer": [peer]}]},
            "ospf": {"auth_profile": [
                {"name": "area", "md5": [{"name": 1, "key": "invented", "preferred": true}]},
            ]},
        }],
    });
    let read: LogicalRouterResponseModel = survives(&item);
    let _: LogicalRouterUpdateModel = survives(&item);
    let vrf = &value(&read.vrf)[0];
    let peer = &value(&value(&value(&vrf.bgp).peer_group)[0].peer)[0];
    assert_eq!(*value(&value(&peer.connection_options).hold_time), 90);
    let key = &value(&value(&value(&vrf.ospf).auth_profile)[0].md5)[0];
    assert_eq!(key.name, 1);
    creates!(logical_routers, LogicalRouterCreateModel, &item);
}

fn application() -> Value {
    let operator =
        json!({"pattern_match": {"context": "http-req-host-header", "pattern": "payroll"}});
    json!({
        "id": ID, "name": "payroll", "folder": "Texas", "category": "business-systems",
        "subcategory": "erp-crm", "technology": "client-server", "risk": 2, "description": "Ours",
        "prone_to_misuse": false, "used_by_malware": false, "evasive_behavior": true,
        "consume_big_bandwidth": true, "able_to_transfer_file": true, "has_known_vulnerability": false,
        "tunnel_other_application": false, "tunnel_applications": false, "pervasive_use": true,
        "file_type_ident": true, "virus_ident": true, "data_ident": true, "no_appid_caching": false,
        "alg_disable_capability": "sip", "parent_app": "ssl", "timeout": 60, "tcp_timeout": 61,
        "udp_timeout": 62, "tcp_half_closed_timeout": 63, "tcp_time_wait_timeout": 64,
        "default": {"port": ["tcp/80,8443", "udp/dynamic"]},
        "signature": [{
            "name": "host", "comment": "Host header", "scope": "session", "order_free": false,
            "and_condition": [
                {"name": "And 1", "or_condition": [{"name": "Or 1", "operator": operator}]},
            ],
        }],
    })
}

#[tokio::test]
async fn applications_have_the_names_of_the_specification() {
    let item = application();
    let read: ApplicationResponseModel = survives(&item);
    let _: ApplicationUpdateModel = survives(&item);
    assert!(matches!(
        read.evasive_behavior,
        Patch::Value(OpenValue::Known(true))
    ));
    assert!(matches!(
        read.tcp_timeout,
        Patch::Value(OpenValue::Known(61))
    ));
    let OpenValue::Known(default) = value(&read.default) else {
        panic!("the ports are not typed");
    };
    assert_eq!(value(&default.port)[1], "udp/dynamic");
    assert!(matches!(
        value(&read.signature),
        OpenValue::Known(signature) if signature[0].name == "host"
    ));
    creates!(applications, ApplicationCreateModel, &item);

    for default in [
        json!({"ident_by_ip_protocol": "47"}),
        json!({"ident_by_icmp_type": {"type": "8", "code": "0"}}),
        json!({"ident_by_icmp6_type": {"type": "128"}}),
    ] {
        let mut item = item.clone();
        item["default"] = default;
        let _: ApplicationResponseModel = survives(&item);
        let _: ApplicationUpdateModel = survives(&item);
        creates!(applications, ApplicationCreateModel, &item);
    }
}

/// An application of the vendor, which has the old names in an answer.
fn vendor_application() -> Value {
    json!({
        "id": ID, "name": "invented-share", "snippet": "predefined-snippet", "category": "media",
        "subcategory": "file-sharing", "technology": "peer-to-peer", "risk": "4",
        "description": "Invented", "evasive": true, "excessive_bandwidth_use": true,
        "has_known_vulnerabilities": false, "pervasive": true, "transfers_files": true,
        "tunnels_other_apps": false, "no_certifications": true, "prone_to_misuse": true,
        "used_by_malware": false, "ports": ["tcp/80,8443", "udp/dynamic"],
        "ident_by_ip_protocol": "47", "tag": {"member": ["web", "own"]},
    })
}

#[tokio::test]
async fn applications_of_the_vendor_have_the_old_names() {
    let vendor = vendor_application();
    // Only the risk changes on the way back: from a text to a number.
    let mut written = vendor.clone();
    written["risk"] = json!(4);
    let read: ApplicationResponseModel = survives(&written);
    for switch in [
        &read.evasive,
        &read.excessive_bandwidth_use,
        &read.pervasive,
        &read.transfers_files,
        &read.no_certifications,
    ] {
        assert!(matches!(switch, Patch::Value(OpenValue::Known(true))));
    }
    for switch in [&read.has_known_vulnerabilities, &read.tunnels_other_apps] {
        assert!(matches!(switch, Patch::Value(OpenValue::Known(false))));
    }
    assert!(matches!(value(&read.ports), OpenValue::Known(ports) if ports[1] == "udp/dynamic"));
    assert!(matches!(
        value(&read.ident_by_ip_protocol),
        OpenValue::Known(protocol) if protocol == "47"
    ));
    assert!(matches!(
        value(&read.tag),
        ApplicationResponseModelTag::Map(_)
    ));
    assert!(read.evasive_behavior.is_unset() && read.default.is_unset());

    // One list has both forms, and neither fills in the names of the other.
    let own = application();
    let page = json!({"data": [vendor, own], "limit": 200, "offset": 0, "total": 2});
    let (strata, _) = answering(page);
    let page = strata.applications().list(&Default::default(), None).await;
    let read = page.unwrap().data;
    assert!(read.iter().all(|item| item.extensions.is_empty()));
    assert!(read[1].evasive.is_unset() && read[1].ports.is_unset());
    assert_eq!(serde_json::to_value(&read).unwrap(), json!([written, own]));
}

/// The service drops the old names without an error, so no model for a request has them.
#[test]
fn the_old_names_of_an_application_are_only_in_answers() {
    let mut item = vendor_application();
    item["risk"] = json!(4);
    let old = [
        "evasive",
        "excessive_bandwidth_use",
        "has_known_vulnerabilities",
        "ident_by_ip_protocol",
        "no_certifications",
        "pervasive",
        "ports",
        "tag",
        "transfers_files",
        "tunnels_other_apps",
    ];
    let create: ApplicationCreateModel = decode(&without_id(&item));
    let update: ApplicationUpdateModel = decode(&item);
    for extensions in [&create.extensions, &update.extensions] {
        assert!(extensions.iter().map(|(name, _)| name).eq(old));
    }
}

/// One value of another type must not make a whole list fail.
#[test]
fn an_application_with_values_of_other_types_is_read() {
    let mut item = vendor_application();
    for (name, unexpected) in [
        ("risk", json!(4)),
        ("evasive", json!("yes")),
        ("excessive_bandwidth_use", json!("no")),
        ("has_known_vulnerabilities", json!(0)),
        ("pervasive", json!([])),
        ("transfers_files", json!("yes")),
        ("tunnels_other_apps", json!(1)),
        ("no_certifications", json!("no")),
        ("ports", json!({"member": ["tcp/80"]})),
        ("ident_by_ip_protocol", json!(47)),
        ("tag", json!("web")),
    ] {
        item[name] = unexpected;
    }
    let read: ApplicationResponseModel = survives_with(&item, &["member"]);
    assert!(matches!(read.evasive, Patch::Value(OpenValue::Unknown(_))));

    let mut item = application();
    for (name, unexpected) in [
        ("evasive_behavior", json!("yes")),
        ("timeout", json!("60")),
        ("parent_app", json!(["ssl"])),
        ("default", json!("tcp/80")),
        ("signature", json!({"entry": []})),
    ] {
        item[name] = unexpected;
    }
    item["tag"] = json!({"entry": ["web"]});
    let read: ApplicationResponseModel = survives_with(&item, &["entry"]);
    assert!(matches!(read.timeout, Patch::Value(OpenValue::Unknown(_))));
}

#[tokio::test]
async fn application_filters_have_subcategory_and_tagging() {
    for tagging in [json!({"tag": ["web", "own"]}), json!({"no_tag": true})] {
        let item = json!({
            "id": ID, "name": "risky", "folder": "Texas", "category": ["media"],
            "subcategory": ["photo-video"], "technology": ["browser-based"], "risk": [4, 5],
            "evasive": true, "tagging": tagging, "exclude": ["web-browsing"],
        });
        let read: ApplicationFiltersResponseModel = survives(&item);
        let _: ApplicationFiltersUpdateModel = survives(&item);
        assert_eq!(value(&read.subcategory)[0], "photo-video");
        assert!(value(&read.tagging).extensions.is_empty());
        creates!(application_filters, ApplicationFiltersCreateModel, &item);
    }
}

#[tokio::test]
async fn hip_objects_have_comparisons_and_malware_as_objects() {
    for (severity, malware) in [
        (json!({"greater_equal": 3}), json!({"no": {}})),
        (json!({"is_not": 0}), json!({"yes": {}})),
        (json!({"is": 1}), json!({"yes": {"excludes": []}})),
        (json!({"greater_than": 2}), json!({"no": {}})),
        (json!({"less_equal": 4}), json!({"no": {}})),
        (
            json!({"less_than": 5}),
            json!({"yes": {"excludes": [{"name": "agent", "package": "com.example.agent"}]}}),
        ),
    ] {
        let item = json!({
            "id": ID, "name": "laptops", "folder": "Texas",
            "patch_management": {"criteria": {
                "is_installed": true, "missing_patches": {"severity": severity, "check": "has-any"},
            }},
            "disk_encryption": {"criteria": {"encrypted_locations": [
                {"name": "C:"}, {"name": "D:", "encryption_state": {"is": "encrypted"}},
            ]}},
            "mobile_device": {"criteria": {"applications": {"has_malware": malware}}},
        });
        let read: HIPObjectResponseModel = survives(&item);
        let _: HIPObjectUpdateModel = survives(&item);
        let missing = value(&value(&read.patch_management).criteria.missing_patches);
        assert!(value(&missing.severity).extensions.is_empty());
        let applications = value(&value(&read.mobile_device).criteria.applications);
        assert!(value(&applications.has_malware).extensions.is_empty());
        let locations = value(&value(&read.disk_encryption).criteria.encrypted_locations);
        assert!(locations[0].encryption_state.is_unset());
        creates!(hip_objects, HIPObjectCreateModel, &item);
    }
}

#[tokio::test]
async fn services_have_a_source_port() {
    for protocol in ["tcp", "udp"] {
        let item = json!({
            "id": ID, "name": "syslog", "folder": "Texas", "tag": ["own"],
            "protocol": {protocol: {"port": "6514", "source_port": "1024-65535"}},
        });
        let read: ServiceResponseModel = survives(&item);
        let _: ServiceUpdateModel = survives(&item);
        let port = match protocol {
            "tcp" => &value(&read.protocol.tcp).source_port,
            _ => &value(&read.protocol.udp).source_port,
        };
        assert_eq!(value(port), "1024-65535");
        creates!(services, ServiceCreateModel, &item);
    }
}

#[tokio::test]
async fn regions_have_no_description_and_no_tag() {
    let item = json!({
        "id": ID, "name": "plant", "folder": "Texas", "address": ["198.51.100.0/24"],
        "geo_location": {"latitude": 30.5, "longitude": -97.5},
    });
    let _: RegionUpdateModel = survives(&item);
    creates!(regions, RegionCreateModel, &item);

    // Whatever an answer has beyond that is kept.
    let mut more = item.clone();
    more["description"] = "The plant".into();
    more["tag"] = json!(["own"]);
    let read: RegionResponseModel = survives_with(&more, &["description"]);
    assert_eq!(read.extensions.len(), 2);
}

#[tokio::test]
async fn http_profiles_keep_user_and_password_but_no_description() {
    let item = json!({
        "id": ID, "name": "collector", "folder": "Texas", "tag_registration": true,
        "server": [{
            "name": "one", "address": "logs.example.com", "protocol": "HTTPS", "port": 443,
            "tls_version": "1.2", "http_method": "POST", "username": "writer", "password": "invented",
        }],
    });
    let _: HTTPServerProfileUpdateModel = survives(&item);
    creates!(http_server_profiles, HTTPServerProfileCreateModel, &item);

    let mut more = item.clone();
    more["description"] = "Logs".into();
    let read: HTTPServerProfileResponseModel = survives_with(&more, &["description"]);
    assert_eq!(value(&read.server[0].username), "writer");
    assert_eq!(read.extensions.len(), 1);
}

#[tokio::test]
async fn devices_have_underscores_and_the_spelling_of_the_service() {
    let device = json!({
        "id": "000000000000001", "name": "000000000000001", "folder": "Texas",
        "display_name": "fw-1", "serial_number": "000000000000001", "is_connected": true,
        "connected_since": "2026-01-02T03:04:05Z", "software_version": "11.2.4",
        "ip_address": "192.0.2.1", "ipV6_address": "2001:db8::1",
        "mac_address": "00:00:5e:00:53:01", "gp_client_verion": "6.2.0",
        "available_licensess": [{"feature": "Support", "authcode": "I0000000"}],
        "installed_licenses": [
            {"feature": "Threat", "issued": "January 01, 2026", "expires": "Never", "expired": "no"},
        ],
    });
    let read: DeviceResponseModel = survives(&device);
    assert!(read.extensions.is_empty());
    assert_eq!(value(&read.display_name), "fw-1");
    assert!(value(&read.available_licensess)[0].issued.is_unset());
    let _: DeviceCreateModel = survives(&json!({"display_name": "fw-1", "is_connected": true}));

    let page =
        json!({"data": [device, {"id": "000000000000002"}], "limit": 200, "offset": 0, "total": 2});
    let (strata, _) = answering(page);
    let page = strata.devices().list(&Default::default(), None).await;
    assert_eq!(page.unwrap().data.len(), 2);

    // There is no call to create a device. A change sends the name as the specification has it.
    let (strata, transport) = answering(device);
    let change = DeviceUpdateModel::builder()
        .id("000000000000001".into())
        .display_name(Patch::Value("fw-one".into()))
        .build()
        .unwrap();
    let devices = strata.devices();
    let changed = devices.update("000000000000001", &change, None).await;
    assert!(changed.is_ok());
    assert_eq!(
        *transport.sent.lock().unwrap(),
        [(Method::PUT, json!({"display_name": "fw-one"}))]
    );
}

/// An own `Extensions` entry cannot replace a corrected name.
#[test]
fn a_corrected_name_cannot_be_sent_twice() {
    let profile = InterfaceManagementProfileCreateModel::builder()
        .name("mgmt".into())
        .extension("permitted_ip", decode(&json!([])))
        .build()
        .unwrap();
    assert!(serde_json::to_value(&profile).is_err());
    let missing = InterfaceManagementProfilePermittedIp::builder().build();
    assert_eq!(missing.unwrap_err().kind(), ErrorKind::Validation);
}
