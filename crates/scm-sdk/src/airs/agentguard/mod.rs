//! Experimental AgentGuard browser contracts; implementation and live qualification are separate.
/// Typed contracts of this family. Enabled by `models-agentguard`, by the product feature
/// and by `models`.
#[cfg(feature = "models-agentguard")]
pub mod models {
    pub use crate::models::agentguard::*;
}
#[cfg(feature = "agentguard")]
mod client;
#[cfg(feature = "agentguard")]
pub use client::AgentGuardClient;
