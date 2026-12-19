//! Strata Cloud Manager Identity and Authentication server profile clients (all 6 services).
//!
//! Covers every `scm.config.identity.*` service from pinned `pan-scm-sdk 0.15.1`
//! and `pan.dev` `config-identity` OpenAPI contracts.

use crate::scm_config::{ContainerPolicy, strata_crud_client};

/// Native typed models for Strata Identity services.
pub mod models {
    pub use crate::models::strata_identity::*;
}

use models::{
    authentication_profiles::{
        AuthenticationProfileCreateModel, AuthenticationProfileResponseModel,
        AuthenticationProfileUpdateModel,
    },
    kerberos_server_profiles::{
        KerberosServerProfileCreateModel, KerberosServerProfileResponseModel,
        KerberosServerProfileUpdateModel,
    },
    ldap_server_profiles::{
        LdapServerProfileCreateModel, LdapServerProfileResponseModel, LdapServerProfileUpdateModel,
    },
    radius_server_profiles::{
        RadiusServerProfileCreateModel, RadiusServerProfileResponseModel,
        RadiusServerProfileUpdateModel,
    },
    saml_server_profiles::{
        SamlServerProfileCreateModel, SamlServerProfileResponseModel, SamlServerProfileUpdateModel,
    },
    tacacs_server_profiles::{
        TacacsServerProfileCreateModel, TacacsServerProfileResponseModel,
        TacacsServerProfileUpdateModel,
    },
};

strata_crud_client! {
    /// Client for Strata Authentication Profiles (`/config/identity/v1/authentication-profiles`).
    pub struct AuthenticationProfileClient {
        endpoint: "/config/identity/v1/authentication-profiles",
        op_prefix: "strata.identity.authentication_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: AuthenticationProfileCreateModel,
        update: AuthenticationProfileUpdateModel,
        response: AuthenticationProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata Kerberos Server Profiles (`/config/identity/v1/kerberos-server-profiles`).
    pub struct KerberosServerProfileClient {
        endpoint: "/config/identity/v1/kerberos-server-profiles",
        op_prefix: "strata.identity.kerberos_server_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: KerberosServerProfileCreateModel,
        update: KerberosServerProfileUpdateModel,
        response: KerberosServerProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata LDAP Server Profiles (`/config/identity/v1/ldap-server-profiles`).
    pub struct LdapServerProfileClient {
        endpoint: "/config/identity/v1/ldap-server-profiles",
        op_prefix: "strata.identity.ldap_server_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: LdapServerProfileCreateModel,
        update: LdapServerProfileUpdateModel,
        response: LdapServerProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata RADIUS Server Profiles (`/config/identity/v1/radius-server-profiles`).
    pub struct RadiusServerProfileClient {
        endpoint: "/config/identity/v1/radius-server-profiles",
        op_prefix: "strata.identity.radius_server_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: RadiusServerProfileCreateModel,
        update: RadiusServerProfileUpdateModel,
        response: RadiusServerProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata SAML Server Profiles (`/config/identity/v1/saml-server-profiles`).
    pub struct SamlServerProfileClient {
        endpoint: "/config/identity/v1/saml-server-profiles",
        op_prefix: "strata.identity.saml_server_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: SamlServerProfileCreateModel,
        update: SamlServerProfileUpdateModel,
        response: SamlServerProfileResponseModel,
    }
}

strata_crud_client! {
    /// Client for Strata TACACS+ Server Profiles (`/config/identity/v1/tacacs-server-profiles`).
    pub struct TacacsServerProfileClient {
        endpoint: "/config/identity/v1/tacacs-server-profiles",
        op_prefix: "strata.identity.tacacs_server_profiles",
        policy: ContainerPolicy::FolderSnippetDevice,
        allow_position: false,
        create: TacacsServerProfileCreateModel,
        update: TacacsServerProfileUpdateModel,
        response: TacacsServerProfileResponseModel,
    }
}
