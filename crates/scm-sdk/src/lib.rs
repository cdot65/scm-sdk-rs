//! Native async Strata Cloud Manager SDK.
//!
//! The application owns the Tokio runtime, credential persistence and enforcement policy.
//! SDK formatting contains metadata; API data remains available through explicit access.
#![forbid(unsafe_code)]
#![doc = concat!("\n## Explicit credentials\n\n```no_run\n", include_str!("../examples/foundation.rs"), "\n```")]

pub mod auth;
pub mod config;
pub mod configuration;
pub mod constants;
pub mod data;
pub mod environment;
pub mod error;
pub mod helpers;
pub mod pagination;
#[cfg(feature = "realtime")]
pub mod realtime;
pub mod secret;
pub mod streaming;
pub mod transport;
pub mod validation;

#[cfg(feature = "models-core")]
pub mod airs;
#[cfg(feature = "models-core")]
pub mod dlp;
#[cfg(feature = "models-core")]
mod models;
#[cfg(feature = "models-core")]
pub mod prisma_access;
#[cfg(feature = "models-prisma-browser")]
pub mod prisma_browser;
#[cfg(feature = "models-core")]
pub mod shared;
#[cfg(feature = "models-core")]
pub mod strata;

#[cfg(any(
    feature = "prisma-access-deployment",
    feature = "prisma-access-mobile-agent",
    feature = "prisma-access-insights",
    feature = "prisma-access-ztna",
    feature = "prisma-access-adem",
    feature = "strata-operations",
    feature = "strata-setup",
    feature = "strata-objects",
    feature = "strata-security",
    feature = "strata-identity",
    feature = "strata-network",
    feature = "strata-incidents"
))]
mod scm_config;

#[cfg(any(
    feature = "dlp",
    feature = "red-team",
    feature = "gateway",
    feature = "prisma-browser"
))]
mod multipart;

#[cfg(any(feature = "dlp", feature = "gateway", feature = "model-security"))]
mod vendor_contract;

mod json_decode;
mod observability;
mod redaction;

#[cfg(feature = "gateway")]
pub mod routing;

mod engine;

pub use config::{Endpoint, Limits, OriginPolicy, RequestOptions, Session};
pub use engine::{Client, ClientBuilder, RawRequest};
pub use error::{
    Error, ErrorKind, ErrorMetadata, ErrorType, FailureKind, ProblemDetails, ProblemFieldError,
    RemoteOutcome, Result,
};
#[cfg(feature = "gateway")]
pub use routing::{GatewayRouting, RuntimeReplay};
pub use secret::Secret;
