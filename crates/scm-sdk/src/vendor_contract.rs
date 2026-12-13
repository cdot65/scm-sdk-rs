//! Query contracts generated from pinned vendor specifications.
//!
//! `tools/spec_adoption.py` writes one contract file per product. Each entry
//! names an operation's strict query root and the wire type of every declared
//! parameter, so a client validates its query before credentials or transport.
use crate::{Error, ErrorKind, Result, validation::Mode};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct QueryContract {
    query_kinds: BTreeMap<String, String>,
    query_schema: String,
}
pub(crate) type Contracts = OnceLock<std::result::Result<BTreeMap<String, QueryContract>, ()>>;

fn scalar(kind: Option<&str>, value: &str) -> Result<Value> {
    Ok(match kind {
        Some("integer") => Value::from(
            value
                .parse::<u64>()
                .map_err(|_| Error::new(ErrorKind::Validation))?,
        ),
        Some("number") => serde_json::Number::from_f64(
            value
                .parse::<f64>()
                .map_err(|_| Error::new(ErrorKind::Validation))?,
        )
        .map(Value::Number)
        .ok_or_else(|| Error::new(ErrorKind::Validation))?,
        Some("boolean") => match value {
            "true" => Value::Bool(true),
            "false" => Value::Bool(false),
            _ => return Err(Error::new(ErrorKind::Validation)),
        },
        _ => Value::String(value.to_owned()),
    })
}

/// Validate query pairs against the operation's pinned contract.
///
/// Repeated keys are accepted only for parameters the specification declares as
/// arrays. An undeclared key reaches the strict root as a string and is rejected.
pub(crate) fn checked_query(
    cell: &'static Contracts,
    source: &'static str,
    operation: &str,
    query: Vec<(String, String)>,
) -> Result<Vec<(String, String)>> {
    let contracts = cell
        .get_or_init(|| serde_json::from_str(source).map_err(|_| ()))
        .as_ref()
        .map_err(|_| Error::new(ErrorKind::Configuration))?;
    let contract = contracts
        .get(operation)
        .ok_or_else(|| Error::new(ErrorKind::Configuration))?;
    let mut values = Map::new();
    for (key, value) in &query {
        let kind = contract.query_kinds.get(key).map(String::as_str);
        match kind.and_then(|kind| kind.strip_prefix("array:")) {
            Some(item) => {
                let typed = scalar(Some(item), value)?;
                match values
                    .entry(key.clone())
                    .or_insert_with(|| Value::Array(Vec::new()))
                {
                    Value::Array(items) => items.push(typed),
                    _ => return Err(Error::new(ErrorKind::Validation)),
                }
            }
            None => {
                if values.insert(key.clone(), scalar(kind, value)?).is_some() {
                    return Err(Error::new(ErrorKind::Validation));
                }
            }
        }
    }
    crate::validation::parse(&contract.query_schema, Value::Object(values), Mode::Request)?;
    Ok(query)
}

/// Ordered query pairs with bounded allocation, built before authentication.
pub(crate) struct Pairs {
    values: Vec<(String, String)>,
    bytes: usize,
}
// Which helpers are used depends on the enabled product features.
#[allow(dead_code)]
impl Pairs {
    pub(crate) fn new() -> Self {
        Self {
            values: Vec::new(),
            bytes: 0,
        }
    }
    pub(crate) fn text(&mut self, key: &str, value: Option<&str>) -> Result<()> {
        let Some(value) = value else { return Ok(()) };
        if value.chars().any(char::is_control) {
            return Err(Error::new(ErrorKind::Validation));
        }
        self.bytes = self
            .bytes
            .checked_add(key.len())
            .and_then(|total| total.checked_add(value.len()))
            .filter(|total| *total <= crate::config::MAX_URL_BYTES)
            .ok_or_else(|| Error::new(ErrorKind::Limit))?;
        if self.values.len() >= 256 {
            return Err(Error::new(ErrorKind::Limit));
        }
        self.values.push((key.into(), value.into()));
        Ok(())
    }
    pub(crate) fn number(&mut self, key: &str, value: Option<u64>) -> Result<()> {
        match value {
            Some(value) if value > 9_007_199_254_740_991 => Err(Error::new(ErrorKind::Validation)),
            Some(value) => self.text(key, Some(&value.to_string())),
            None => Ok(()),
        }
    }
    pub(crate) fn boolean(&mut self, key: &str, value: Option<bool>) -> Result<()> {
        self.text(key, value.map(|value| if value { "true" } else { "false" }))
    }
    pub(crate) fn list(&mut self, key: &str, values: Option<&[String]>) -> Result<()> {
        for value in values.unwrap_or_default() {
            self.text(key, Some(value))?;
        }
        Ok(())
    }
    pub(crate) fn finish(self) -> Vec<(String, String)> {
        self.values
    }
}
