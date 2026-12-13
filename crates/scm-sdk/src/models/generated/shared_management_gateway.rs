//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s002461`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputParallelToolCalls(bool);
impl GatewayInferenceInputParallelToolCalls {
    pub fn new(value: bool) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &bool {
        &self.0
    }
    pub fn into_inner(self) -> bool {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceInputParallelToolCalls {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputParallelToolCalls([REDACTED])")
    }
}
