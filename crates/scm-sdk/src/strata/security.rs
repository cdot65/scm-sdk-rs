//! Strata Cloud Manager Security policy and profile clients (all 12 services).
//!
//! Covers every `scm.config.security.*` service from pinned `pan-scm-sdk 0.15.1`
//! and `pan.dev` `config-security` / `config-identity` OpenAPI contracts, including
//! rulebase (`?position=pre|post`) and `POST /{id}:move` reordering on all 4 rule services.

use crate::scm_config::{ContainerPolicy, strata_crud_client, strata_rulebase_client};

/// Native typed models for Strata Security services.
pub mod models {
    pub use crate::models::strata_security::*;
}

use models::{
    anti_spyware_profiles::{
        AntiSpywareProfileCreateModel, AntiSpywareProfileResponseModel,
        AntiSpywareProfileUpdateModel,
    },
    app_override_rules::{
        AppOverrideRuleCreateModel, AppOverrideRuleResponseModel, AppOverrideRuleUpdateModel,
    },
    authentication_rules::{
        AuthenticationRuleCreateModel, AuthenticationRuleResponseModel,
        AuthenticationRuleUpdateModel,
    },
    decryption_profiles::{
        DecryptionProfileCreateModel, DecryptionProfileResponseModel, DecryptionProfileUpdateModel,
    },
    decryption_rules::{
        DecryptionRuleCreateModel, DecryptionRuleResponseModel, DecryptionRuleUpdateModel,
    },
    dns_security_profiles::{
        DNSSecurityProfileCreateModel, DNSSecurityProfileResponseModel,
        DNSSecurityProfileUpdateModel,
    },
    file_blocking_profiles::{
        FileBlockingProfileCreateModel, FileBlockingProfileResponseModel,
        FileBlockingProfileUpdateModel,
    },
    security_rules::{SecurityRuleCreateModel, SecurityRuleResponseModel, SecurityRuleUpdateModel},
    url_access_profiles::{
        URLAccessProfileCreateModel, URLAccessProfileResponseModel, URLAccessProfileUpdateModel,
    },
    url_categories::{
        URLCategoriesCreateModel, URLCategoriesResponseModel, URLCategoriesUpdateModel,
    },
    vulnerability_protection_profiles::{
        VulnerabilityProfileCreateModel, VulnerabilityProfileResponseModel,
        VulnerabilityProfileUpdateModel,
    },
    wildfire_antivirus_profiles::{
        WildfireAvProfileCreateModel, WildfireAvProfileResponseModel, WildfireAvProfileUpdateModel,
    },
};

strata_rulebase_client! {
    /// Client for Strata Security Rules (`/config/security/v1/security-rules`).
    pub struct SecurityRuleClient {
        endpoint: "/config/security/v1/security-rules",
        op_prefix: "strata.security.security_rules",
        policy: ContainerPolicy::FolderSnippetDevice,
        create: SecurityRuleCreateModel,
        update: SecurityRuleUpdateModel,
        response: SecurityRuleResponseModel,
    }
}

strata_rulebase_client! {
    /// Client for Strata Decryption Rules (`/config/security/v1/decryption-rules`).
    pub struct DecryptionRuleClient {
        endpoint: "/config/security/v1/decryption-rules",
        op_prefix: "strata.security.decryption_rules",
        policy: ContainerPolicy::FolderSnippetDevice,
        create: DecryptionRuleCreateModel,
        update: DecryptionRuleUpdateModel,
        response: DecryptionRuleResponseModel,
    }
}

strata_rulebase_client! {
    /// Client for Strata App Override Rules (`/config/security/v1/app-override-rules`).
    pub struct AppOverrideRuleClient {
        endpoint: "/config/security/v1/app-override-rules",
        op_prefix: "strata.security.app_override_rules",
        policy: ContainerPolicy::FolderSnippetDevice,
        create: AppOverrideRuleCreateModel,
        update: AppOverrideRuleUpdateModel,
        response: AppOverrideRuleResponseModel,
    }
}

strata_rulebase_client! {
    /// Client for Strata Authentication Rules (`/config/identity/v1/authentication-rules`).
    pub struct AuthenticationRuleClient {
        endpoint: "/config/identity/v1/authentication-rules",
        op_prefix: "strata.security.authentication_rules",
        policy: ContainerPolicy::FolderSnippetDevice,
        create: AuthenticationRuleCreateModel,
        update: AuthenticationRuleUpdateModel,
        response: AuthenticationRuleResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Anti-Spyware Profiles (`/config/security/v1/anti-spyware-profiles`).
    pub struct AntiSpywareProfileClient {
        endpoint: "/config/security/v1/anti-spyware-profiles",
        op_prefix: "strata.security.anti_spyware_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: AntiSpywareProfileCreateModel,
        update: AntiSpywareProfileUpdateModel,
        response: AntiSpywareProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Decryption Profiles (`/config/security/v1/decryption-profiles`).
    pub struct DecryptionProfileClient {
        endpoint: "/config/security/v1/decryption-profiles",
        op_prefix: "strata.security.decryption_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: DecryptionProfileCreateModel,
        update: DecryptionProfileUpdateModel,
        response: DecryptionProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata DNS Security Profiles (`/config/security/v1/dns-security-profiles`).
    pub struct DnsSecurityProfileClient {
        endpoint: "/config/security/v1/dns-security-profiles",
        op_prefix: "strata.security.dns_security_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: DNSSecurityProfileCreateModel,
        update: DNSSecurityProfileUpdateModel,
        response: DNSSecurityProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata File Blocking Profiles (`/config/security/v1/file-blocking-profiles`).
    pub struct FileBlockingProfileClient {
        endpoint: "/config/security/v1/file-blocking-profiles",
        op_prefix: "strata.security.file_blocking_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: FileBlockingProfileCreateModel,
        update: FileBlockingProfileUpdateModel,
        response: FileBlockingProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata URL Access Profiles (`/config/security/v1/url-access-profiles`).
    pub struct UrlAccessProfileClient {
        endpoint: "/config/security/v1/url-access-profiles",
        op_prefix: "strata.security.url_access_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: URLAccessProfileCreateModel,
        update: URLAccessProfileUpdateModel,
        response: URLAccessProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Custom URL Categories (`/config/security/v1/url-categories`).
    pub struct UrlCategoriesClient {
        endpoint: "/config/security/v1/url-categories",
        op_prefix: "strata.security.url_categories",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: URLCategoriesCreateModel,
        update: URLCategoriesUpdateModel,
        response: URLCategoriesResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Vulnerability Protection Profiles (`/config/security/v1/vulnerability-protection-profiles`).
    pub struct VulnerabilityProtectionProfileClient {
        endpoint: "/config/security/v1/vulnerability-protection-profiles",
        op_prefix: "strata.security.vulnerability_protection_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: VulnerabilityProfileCreateModel,
        update: VulnerabilityProfileUpdateModel,
        response: VulnerabilityProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata WildFire Antivirus Profiles (`/config/security/v1/wildfire-anti-virus-profiles`).
    pub struct WildfireAntivirusProfileClient {
        endpoint: "/config/security/v1/wildfire-anti-virus-profiles",
        op_prefix: "strata.security.wildfire_antivirus_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: WildfireAvProfileCreateModel,
        update: WildfireAvProfileUpdateModel,
        response: WildfireAvProfileResponseModel,
    }
}
