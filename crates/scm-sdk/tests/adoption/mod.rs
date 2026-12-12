//! Shared harness for the independent wire fixtures of adopted vendor operations.
//!
//! `tools/spec-adoption-fixtures.mjs` samples every request and response from the
//! pinned upstream documents and validates them with AJV before these tests run.
#![allow(dead_code)]
use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Endpoint, RequestOptions, Result, Secret,
    auth::{AuthContext, TokenLease, TokenProvider},
    transport::{Transport, TransportRequest, TransportResponse},
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

pub const ADOPTION_WIRE: &str =
    include_str!("../../../../contracts/spec-adoption/2026-12/wire-fixtures.json");

/// Every fixture case of one pinned source.
pub fn cases(corpus: &str, source: &str) -> Vec<Value> {
    serde_json::from_str::<Value>(corpus).unwrap()["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| case["source"] == source)
        .cloned()
        .collect()
}

pub struct Expected {
    pub base: String,
    pub method: Method,
    pub path: String,
    pub query: BTreeMap<String, Vec<String>>,
    pub body: Option<Value>,
    pub content_type: Option<String>,
    /// Expected `json` part and file part names of a multipart request.
    pub multipart: Option<(Value, Vec<String>)>,
    pub headers: Vec<(String, String)>,
    /// Header names that must not be present.
    pub absent: Vec<String>,
    pub status: u16,
    pub reply: Option<Value>,
}
impl Expected {
    /// A bodyless request with an HTTP 200 JSON reply.
    pub fn new(base: &str, method: Method, path: &str, reply: Value) -> Self {
        Self {
            base: base.to_owned(),
            method,
            path: path.to_owned(),
            query: BTreeMap::new(),
            body: None,
            content_type: None,
            multipart: None,
            headers: Vec::new(),
            absent: Vec::new(),
            status: 200,
            reply: Some(reply),
        }
    }
    pub fn query(mut self, key: &str, values: &[&str]) -> Self {
        self.query
            .insert(key.into(), values.iter().map(|v| (*v).to_owned()).collect());
        self
    }
    pub fn body(mut self, body: Value) -> Self {
        self.body = Some(body);
        self
    }
    pub fn status(mut self, status: u16) -> Self {
        self.status = status;
        self
    }
    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }
    pub fn without_header(mut self, name: &str) -> Self {
        self.absent.push(name.into());
        self
    }
    /// The request and reply of one fixture case under a plane base URL.
    pub fn from_case(base: &str, case: &Value) -> Self {
        Self {
            base: base.to_owned(),
            method: Method::from_bytes(case["method"].as_str().unwrap().as_bytes()).unwrap(),
            path: case["path"].as_str().unwrap().to_owned(),
            query: case["queryWire"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(key, values)| {
                    (
                        key.clone(),
                        values
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|value| value.as_str().unwrap().to_owned())
                            .collect(),
                    )
                })
                .collect(),
            body: case.get("body").cloned(),
            content_type: case
                .get("body")
                .and(case["contentType"].as_str())
                .map(str::to_owned),
            multipart: case.get("multipart").map(|parts| {
                (
                    parts["json"].clone(),
                    parts["fileParts"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|name| name.as_str().unwrap().to_owned())
                        .collect(),
                )
            }),
            headers: Vec::new(),
            absent: Vec::new(),
            status: case["status"].as_u64().unwrap() as u16,
            reply: case.get("responseBody").cloned(),
        }
    }
}

/// A transport that accepts exactly the queued requests, in order.
#[derive(Default)]
pub struct Wire {
    expected: Mutex<VecDeque<Expected>>,
    pub calls: AtomicUsize,
}
impl Wire {
    pub fn push(&self, expected: Expected) {
        self.expected.lock().unwrap().push_back(expected);
    }
    pub fn done(&self) {
        assert!(
            self.expected.lock().unwrap().is_empty(),
            "unconsumed wire fixture"
        );
    }
    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}
impl Transport for Wire {
    fn send<'a>(&'a self, request: TransportRequest) -> BoxFuture<'a, Result<TransportResponse>> {
        Box::pin(async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let expected = self
                .expected
                .lock()
                .unwrap()
                .pop_front()
                .expect("unexpected request or replay");
            let mut url = request.url().clone();
            url.set_query(None);
            assert_eq!(url.as_str(), format!("{}{}", expected.base, expected.path));
            assert_eq!(request.method(), expected.method);
            let mut query = BTreeMap::<String, Vec<String>>::new();
            for (key, value) in request.url().query_pairs() {
                query
                    .entry(key.into_owned())
                    .or_default()
                    .push(value.into_owned());
            }
            assert_eq!(query, expected.query, "query of {}", expected.path);
            let headers = request.headers();
            // OAuth planes send a bearer token; the runtime plane sends its own key header.
            if let Some(authorization) = headers.get("authorization") {
                assert!(authorization.is_sensitive());
            }
            for (name, value) in &expected.headers {
                assert_eq!(headers[name.as_str()], value.as_str(), "header {name}");
            }
            for name in &expected.absent {
                assert!(
                    !headers.contains_key(name.as_str()),
                    "unexpected header {name}"
                );
            }
            if let Some((json, files)) = &expected.multipart {
                let content_type = headers["content-type"].to_str().unwrap();
                let boundary = content_type
                    .strip_prefix("multipart/form-data; boundary=")
                    .expect("multipart content type");
                let parts = multipart_parts(request.body(), boundary);
                let mut names: Vec<_> = parts.keys().cloned().collect();
                names.sort();
                let mut wanted: Vec<_> = files.iter().cloned().chain(["json".to_owned()]).collect();
                wanted.sort();
                assert_eq!(names, wanted, "multipart parts of {}", expected.path);
                assert_eq!(
                    serde_json::from_slice::<Value>(&parts["json"]).unwrap(),
                    *json,
                    "json part of {}",
                    expected.path
                );
            }
            match expected.body {
                None if expected.multipart.is_some() => {}
                Some(body) => {
                    assert_eq!(
                        headers["content-type"],
                        expected
                            .content_type
                            .as_deref()
                            .unwrap_or("application/json")
                    );
                    assert_eq!(
                        serde_json::from_slice::<Value>(request.body()).unwrap(),
                        body,
                        "body of {}",
                        expected.path
                    );
                }
                None => assert!(request.body().is_empty(), "unexpected body"),
            }
            let body = match expected.reply {
                Some(value) => Bytes::from(serde_json::to_vec(&value).unwrap()),
                None => Bytes::new(),
            };
            let mut headers = HeaderMap::new();
            headers.insert("content-type", HeaderValue::from_static("application/json"));
            Ok(TransportResponse::new(
                StatusCode::from_u16(expected.status).unwrap(),
                headers,
                Box::pin(stream::iter([Ok(body)])),
            ))
        })
    }
}

/// Part name to content of a `multipart/form-data` body.
fn multipart_parts(body: &[u8], boundary: &str) -> BTreeMap<String, Vec<u8>> {
    let delimiter = format!("--{boundary}");
    let text = body;
    let mut parts = BTreeMap::new();
    let mut rest = text;
    while let Some(start) = find(rest, delimiter.as_bytes()) {
        rest = &rest[start + delimiter.len()..];
        if rest.starts_with(b"--") {
            break;
        }
        let end = find(rest, delimiter.as_bytes()).expect("closing boundary");
        let part = &rest[..end];
        let split = find(part, b"\r\n\r\n").expect("part headers");
        let headers = String::from_utf8_lossy(&part[..split]).into_owned();
        let name = headers
            .split("name=\"")
            .nth(1)
            .and_then(|tail| tail.split('"').next())
            .expect("part name")
            .to_owned();
        let content = &part[split + 4..];
        let content = content.strip_suffix(b"\r\n").unwrap_or(content);
        parts.insert(name, content.to_vec());
    }
    parts
}
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// A fixed OAuth token; `calls` proves a rejection happened before authentication.
pub struct Token {
    context: AuthContext,
    pub calls: AtomicUsize,
}
impl Token {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            context: AuthContext::new(
                Endpoint::parse("https://issuer.example/token").unwrap(),
                "adoption-client",
                1,
                "123456789",
            )
            .unwrap(),
            calls: AtomicUsize::new(0),
        })
    }
    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}
impl TokenProvider for Token {
    fn token<'a>(&'a self, _: &'a RequestOptions) -> BoxFuture<'a, Result<TokenLease>> {
        Box::pin(async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            TokenLease::new(
                Secret::new("fixture-adoption-token").unwrap(),
                1,
                Duration::from_secs(3600),
            )
        })
    }
    fn context(&self) -> &AuthContext {
        &self.context
    }
    fn invalidate(&self, _: u64) -> bool {
        false
    }
}

pub fn text(query: &Value, key: &str) -> Option<String> {
    query.get(key).map(|value| match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    })
}
pub fn number(query: &Value, key: &str) -> Option<u64> {
    query.get(key).and_then(Value::as_u64)
}
pub fn flag(query: &Value, key: &str) -> Option<bool> {
    query.get(key).and_then(Value::as_bool)
}
pub fn list(query: &Value, key: &str) -> Option<Vec<String>> {
    query.get(key).map(|value| {
        value
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item.as_str().unwrap().to_owned())
            .collect()
    })
}
