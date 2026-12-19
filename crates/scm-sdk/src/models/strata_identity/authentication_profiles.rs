//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.identity.authentication_profiles`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.authentication_profiles.AuthProfileLockout`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthProfileLockout {
    #[serde(rename = "failed_attempts", default)]
    pub failed_attempts: Patch<i64>,
    #[serde(rename = "lockout_time", default)]
    pub lockout_time: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthProfileLockout {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["failed_attempts", "lockout_time"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.failed_attempts.is_unset() {
            map.serialize_entry("failed_attempts", &self.failed_attempts)?;
        }
        if !self.lockout_time.is_unset() {
            map.serialize_entry("lockout_time", &self.lockout_time)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthProfileLockout {
    pub fn builder() -> AuthProfileLockoutBuilder {
        <AuthProfileLockoutBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthProfileLockoutBuilder {
    failed_attempts: Patch<i64>,
    lockout_time: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl AuthProfileLockoutBuilder {
    pub fn failed_attempts(mut self, value: Patch<i64>) -> Self {
        self.failed_attempts = value;
        self
    }
    pub fn lockout_time(mut self, value: Patch<i64>) -> Self {
        self.lockout_time = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthProfileLockout> {
        Ok(AuthProfileLockout {
            failed_attempts: self.failed_attempts,
            lockout_time: self.lockout_time,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthProfileLockoutBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthProfileLockoutBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthProfileLockout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthProfileLockout([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.authentication_profiles.AuthProfileMethod`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthProfileMethod {
    #[serde(rename = "cloud", default)]
    pub cloud: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "kerberos", default)]
    pub kerberos: Patch<AuthProfileMethodKerberos>,
    #[serde(rename = "ldap", default)]
    pub ldap: Patch<AuthProfileMethodLdap>,
    #[serde(rename = "local_database", default)]
    pub local_database: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "radius", default)]
    pub radius: Patch<AuthProfileMethodRadius>,
    #[serde(rename = "saml_idp", default)]
    pub saml_idp: Patch<AuthProfileMethodSamlIdp>,
    #[serde(rename = "tacplus", default)]
    pub tacplus: Patch<AuthProfileMethodTacplus>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthProfileMethod {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "cloud",
            "kerberos",
            "ldap",
            "local_database",
            "radius",
            "saml_idp",
            "tacplus",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.cloud.is_unset() {
            map.serialize_entry("cloud", &self.cloud)?;
        }
        if !self.kerberos.is_unset() {
            map.serialize_entry("kerberos", &self.kerberos)?;
        }
        if !self.ldap.is_unset() {
            map.serialize_entry("ldap", &self.ldap)?;
        }
        if !self.local_database.is_unset() {
            map.serialize_entry("local_database", &self.local_database)?;
        }
        if !self.radius.is_unset() {
            map.serialize_entry("radius", &self.radius)?;
        }
        if !self.saml_idp.is_unset() {
            map.serialize_entry("saml_idp", &self.saml_idp)?;
        }
        if !self.tacplus.is_unset() {
            map.serialize_entry("tacplus", &self.tacplus)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthProfileMethod {
    pub fn builder() -> AuthProfileMethodBuilder {
        <AuthProfileMethodBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthProfileMethodBuilder {
    cloud: Patch<TypedMap<JsonValue>>,
    kerberos: Patch<AuthProfileMethodKerberos>,
    ldap: Patch<AuthProfileMethodLdap>,
    local_database: Patch<TypedMap<JsonValue>>,
    radius: Patch<AuthProfileMethodRadius>,
    saml_idp: Patch<AuthProfileMethodSamlIdp>,
    tacplus: Patch<AuthProfileMethodTacplus>,
    extensions: Extensions<JsonValue>,
}
impl AuthProfileMethodBuilder {
    pub fn cloud(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.cloud = value;
        self
    }
    pub fn kerberos(mut self, value: Patch<AuthProfileMethodKerberos>) -> Self {
        self.kerberos = value;
        self
    }
    pub fn ldap(mut self, value: Patch<AuthProfileMethodLdap>) -> Self {
        self.ldap = value;
        self
    }
    pub fn local_database(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.local_database = value;
        self
    }
    pub fn radius(mut self, value: Patch<AuthProfileMethodRadius>) -> Self {
        self.radius = value;
        self
    }
    pub fn saml_idp(mut self, value: Patch<AuthProfileMethodSamlIdp>) -> Self {
        self.saml_idp = value;
        self
    }
    pub fn tacplus(mut self, value: Patch<AuthProfileMethodTacplus>) -> Self {
        self.tacplus = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthProfileMethod> {
        Ok(AuthProfileMethod {
            cloud: self.cloud,
            kerberos: self.kerberos,
            ldap: self.ldap,
            local_database: self.local_database,
            radius: self.radius,
            saml_idp: self.saml_idp,
            tacplus: self.tacplus,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthProfileMethodBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthProfileMethodBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthProfileMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthProfileMethod([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.authentication_profiles.AuthProfileMethodKerberos`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthProfileMethodKerberos {
    #[serde(rename = "realm", default)]
    pub realm: Patch<String>,
    #[serde(rename = "server_profile", default)]
    pub server_profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthProfileMethodKerberos {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["realm", "server_profile"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.realm.is_unset() {
            map.serialize_entry("realm", &self.realm)?;
        }
        if !self.server_profile.is_unset() {
            map.serialize_entry("server_profile", &self.server_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthProfileMethodKerberos {
    pub fn builder() -> AuthProfileMethodKerberosBuilder {
        <AuthProfileMethodKerberosBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthProfileMethodKerberosBuilder {
    realm: Patch<String>,
    server_profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AuthProfileMethodKerberosBuilder {
    pub fn realm(mut self, value: Patch<String>) -> Self {
        self.realm = value;
        self
    }
    pub fn server_profile(mut self, value: Patch<String>) -> Self {
        self.server_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthProfileMethodKerberos> {
        Ok(AuthProfileMethodKerberos {
            realm: self.realm,
            server_profile: self.server_profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthProfileMethodKerberosBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthProfileMethodKerberosBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthProfileMethodKerberos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthProfileMethodKerberos([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.authentication_profiles.AuthProfileMethodLdap`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthProfileMethodLdap {
    #[serde(rename = "login_attribute", default)]
    pub login_attribute: Patch<String>,
    #[serde(rename = "passwd_exp_days", default)]
    pub passwd_exp_days: Patch<i64>,
    #[serde(rename = "server_profile", default)]
    pub server_profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthProfileMethodLdap {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["login_attribute", "passwd_exp_days", "server_profile"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.login_attribute.is_unset() {
            map.serialize_entry("login_attribute", &self.login_attribute)?;
        }
        if !self.passwd_exp_days.is_unset() {
            map.serialize_entry("passwd_exp_days", &self.passwd_exp_days)?;
        }
        if !self.server_profile.is_unset() {
            map.serialize_entry("server_profile", &self.server_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthProfileMethodLdap {
    pub fn builder() -> AuthProfileMethodLdapBuilder {
        <AuthProfileMethodLdapBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthProfileMethodLdapBuilder {
    login_attribute: Patch<String>,
    passwd_exp_days: Patch<i64>,
    server_profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AuthProfileMethodLdapBuilder {
    pub fn login_attribute(mut self, value: Patch<String>) -> Self {
        self.login_attribute = value;
        self
    }
    pub fn passwd_exp_days(mut self, value: Patch<i64>) -> Self {
        self.passwd_exp_days = value;
        self
    }
    pub fn server_profile(mut self, value: Patch<String>) -> Self {
        self.server_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthProfileMethodLdap> {
        Ok(AuthProfileMethodLdap {
            login_attribute: self.login_attribute,
            passwd_exp_days: self.passwd_exp_days,
            server_profile: self.server_profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthProfileMethodLdapBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthProfileMethodLdapBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthProfileMethodLdap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthProfileMethodLdap([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.authentication_profiles.AuthProfileMethodRadius`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthProfileMethodRadius {
    #[serde(rename = "checkgroup", default)]
    pub checkgroup: Patch<bool>,
    #[serde(rename = "server_profile", default)]
    pub server_profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthProfileMethodRadius {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["checkgroup", "server_profile"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.checkgroup.is_unset() {
            map.serialize_entry("checkgroup", &self.checkgroup)?;
        }
        if !self.server_profile.is_unset() {
            map.serialize_entry("server_profile", &self.server_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthProfileMethodRadius {
    pub fn builder() -> AuthProfileMethodRadiusBuilder {
        <AuthProfileMethodRadiusBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthProfileMethodRadiusBuilder {
    checkgroup: Patch<bool>,
    server_profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AuthProfileMethodRadiusBuilder {
    pub fn checkgroup(mut self, value: Patch<bool>) -> Self {
        self.checkgroup = value;
        self
    }
    pub fn server_profile(mut self, value: Patch<String>) -> Self {
        self.server_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthProfileMethodRadius> {
        Ok(AuthProfileMethodRadius {
            checkgroup: self.checkgroup,
            server_profile: self.server_profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthProfileMethodRadiusBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthProfileMethodRadiusBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthProfileMethodRadius {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthProfileMethodRadius([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.authentication_profiles.AuthProfileMethodSamlIdp`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthProfileMethodSamlIdp {
    #[serde(rename = "attribute_name_usergroup", default)]
    pub attribute_name_usergroup: Patch<String>,
    #[serde(rename = "attribute_name_username", default)]
    pub attribute_name_username: Patch<String>,
    #[serde(rename = "certificate_profile", default)]
    pub certificate_profile: Patch<String>,
    #[serde(rename = "enable_single_logout", default)]
    pub enable_single_logout: Patch<bool>,
    #[serde(rename = "request_signing_certificate", default)]
    pub request_signing_certificate: Patch<String>,
    #[serde(rename = "server_profile", default)]
    pub server_profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthProfileMethodSamlIdp {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "attribute_name_usergroup",
            "attribute_name_username",
            "certificate_profile",
            "enable_single_logout",
            "request_signing_certificate",
            "server_profile",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.attribute_name_usergroup.is_unset() {
            map.serialize_entry("attribute_name_usergroup", &self.attribute_name_usergroup)?;
        }
        if !self.attribute_name_username.is_unset() {
            map.serialize_entry("attribute_name_username", &self.attribute_name_username)?;
        }
        if !self.certificate_profile.is_unset() {
            map.serialize_entry("certificate_profile", &self.certificate_profile)?;
        }
        if !self.enable_single_logout.is_unset() {
            map.serialize_entry("enable_single_logout", &self.enable_single_logout)?;
        }
        if !self.request_signing_certificate.is_unset() {
            map.serialize_entry(
                "request_signing_certificate",
                &self.request_signing_certificate,
            )?;
        }
        if !self.server_profile.is_unset() {
            map.serialize_entry("server_profile", &self.server_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthProfileMethodSamlIdp {
    pub fn builder() -> AuthProfileMethodSamlIdpBuilder {
        <AuthProfileMethodSamlIdpBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthProfileMethodSamlIdpBuilder {
    attribute_name_usergroup: Patch<String>,
    attribute_name_username: Patch<String>,
    certificate_profile: Patch<String>,
    enable_single_logout: Patch<bool>,
    request_signing_certificate: Patch<String>,
    server_profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AuthProfileMethodSamlIdpBuilder {
    pub fn attribute_name_usergroup(mut self, value: Patch<String>) -> Self {
        self.attribute_name_usergroup = value;
        self
    }
    pub fn attribute_name_username(mut self, value: Patch<String>) -> Self {
        self.attribute_name_username = value;
        self
    }
    pub fn certificate_profile(mut self, value: Patch<String>) -> Self {
        self.certificate_profile = value;
        self
    }
    pub fn enable_single_logout(mut self, value: Patch<bool>) -> Self {
        self.enable_single_logout = value;
        self
    }
    pub fn request_signing_certificate(mut self, value: Patch<String>) -> Self {
        self.request_signing_certificate = value;
        self
    }
    pub fn server_profile(mut self, value: Patch<String>) -> Self {
        self.server_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthProfileMethodSamlIdp> {
        Ok(AuthProfileMethodSamlIdp {
            attribute_name_usergroup: self.attribute_name_usergroup,
            attribute_name_username: self.attribute_name_username,
            certificate_profile: self.certificate_profile,
            enable_single_logout: self.enable_single_logout,
            request_signing_certificate: self.request_signing_certificate,
            server_profile: self.server_profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthProfileMethodSamlIdpBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthProfileMethodSamlIdpBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthProfileMethodSamlIdp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthProfileMethodSamlIdp([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.authentication_profiles.AuthProfileMethodTacplus`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthProfileMethodTacplus {
    #[serde(rename = "checkgroup", default)]
    pub checkgroup: Patch<bool>,
    #[serde(rename = "server_profile", default)]
    pub server_profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthProfileMethodTacplus {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["checkgroup", "server_profile"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.checkgroup.is_unset() {
            map.serialize_entry("checkgroup", &self.checkgroup)?;
        }
        if !self.server_profile.is_unset() {
            map.serialize_entry("server_profile", &self.server_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthProfileMethodTacplus {
    pub fn builder() -> AuthProfileMethodTacplusBuilder {
        <AuthProfileMethodTacplusBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthProfileMethodTacplusBuilder {
    checkgroup: Patch<bool>,
    server_profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AuthProfileMethodTacplusBuilder {
    pub fn checkgroup(mut self, value: Patch<bool>) -> Self {
        self.checkgroup = value;
        self
    }
    pub fn server_profile(mut self, value: Patch<String>) -> Self {
        self.server_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthProfileMethodTacplus> {
        Ok(AuthProfileMethodTacplus {
            checkgroup: self.checkgroup,
            server_profile: self.server_profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthProfileMethodTacplusBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthProfileMethodTacplusBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthProfileMethodTacplus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthProfileMethodTacplus([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.authentication_profiles.AuthenticationProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthenticationProfileBaseModel {
    #[serde(rename = "allow_list", default)]
    pub allow_list: Patch<Vec<String>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "lockout", default)]
    pub lockout: Patch<AuthProfileLockout>,
    #[serde(rename = "method", default)]
    pub method: Patch<AuthProfileMethod>,
    #[serde(rename = "multi_factor_auth", default)]
    pub multi_factor_auth: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "single_sign_on", default)]
    pub single_sign_on: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "user_domain", default)]
    pub user_domain: Patch<String>,
    #[serde(rename = "username_modifier", default)]
    pub username_modifier: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthenticationProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "allow_list",
            "device",
            "folder",
            "lockout",
            "method",
            "multi_factor_auth",
            "name",
            "single_sign_on",
            "snippet",
            "user_domain",
            "username_modifier",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.allow_list.is_unset() {
            map.serialize_entry("allow_list", &self.allow_list)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.lockout.is_unset() {
            map.serialize_entry("lockout", &self.lockout)?;
        }
        if !self.method.is_unset() {
            map.serialize_entry("method", &self.method)?;
        }
        if !self.multi_factor_auth.is_unset() {
            map.serialize_entry("multi_factor_auth", &self.multi_factor_auth)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.single_sign_on.is_unset() {
            map.serialize_entry("single_sign_on", &self.single_sign_on)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.user_domain.is_unset() {
            map.serialize_entry("user_domain", &self.user_domain)?;
        }
        if !self.username_modifier.is_unset() {
            map.serialize_entry("username_modifier", &self.username_modifier)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthenticationProfileBaseModel {
    pub fn builder() -> AuthenticationProfileBaseModelBuilder {
        <AuthenticationProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthenticationProfileBaseModelBuilder {
    allow_list: Patch<Vec<String>>,
    device: Patch<String>,
    folder: Patch<String>,
    lockout: Patch<AuthProfileLockout>,
    method: Patch<AuthProfileMethod>,
    multi_factor_auth: Patch<TypedMap<JsonValue>>,
    name: Option<String>,
    single_sign_on: Patch<TypedMap<JsonValue>>,
    snippet: Patch<String>,
    user_domain: Patch<String>,
    username_modifier: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AuthenticationProfileBaseModelBuilder {
    pub fn allow_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.allow_list = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn lockout(mut self, value: Patch<AuthProfileLockout>) -> Self {
        self.lockout = value;
        self
    }
    pub fn method(mut self, value: Patch<AuthProfileMethod>) -> Self {
        self.method = value;
        self
    }
    pub fn multi_factor_auth(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.multi_factor_auth = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn single_sign_on(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.single_sign_on = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn user_domain(mut self, value: Patch<String>) -> Self {
        self.user_domain = value;
        self
    }
    pub fn username_modifier(mut self, value: Patch<String>) -> Self {
        self.username_modifier = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthenticationProfileBaseModel> {
        Ok(AuthenticationProfileBaseModel {
            allow_list: self.allow_list,
            device: self.device,
            folder: self.folder,
            lockout: self.lockout,
            method: self.method,
            multi_factor_auth: self.multi_factor_auth,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            single_sign_on: self.single_sign_on,
            snippet: self.snippet,
            user_domain: self.user_domain,
            username_modifier: self.username_modifier,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthenticationProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthenticationProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.authentication_profiles.AuthenticationProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthenticationProfileCreateModel {
    #[serde(rename = "allow_list", default)]
    pub allow_list: Patch<Vec<String>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "lockout", default)]
    pub lockout: Patch<AuthProfileLockout>,
    #[serde(rename = "method", default)]
    pub method: Patch<AuthProfileMethod>,
    #[serde(rename = "multi_factor_auth", default)]
    pub multi_factor_auth: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "single_sign_on", default)]
    pub single_sign_on: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "user_domain", default)]
    pub user_domain: Patch<String>,
    #[serde(rename = "username_modifier", default)]
    pub username_modifier: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthenticationProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "allow_list",
            "device",
            "folder",
            "lockout",
            "method",
            "multi_factor_auth",
            "name",
            "single_sign_on",
            "snippet",
            "user_domain",
            "username_modifier",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.allow_list.is_unset() {
            map.serialize_entry("allow_list", &self.allow_list)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.lockout.is_unset() {
            map.serialize_entry("lockout", &self.lockout)?;
        }
        if !self.method.is_unset() {
            map.serialize_entry("method", &self.method)?;
        }
        if !self.multi_factor_auth.is_unset() {
            map.serialize_entry("multi_factor_auth", &self.multi_factor_auth)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.single_sign_on.is_unset() {
            map.serialize_entry("single_sign_on", &self.single_sign_on)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.user_domain.is_unset() {
            map.serialize_entry("user_domain", &self.user_domain)?;
        }
        if !self.username_modifier.is_unset() {
            map.serialize_entry("username_modifier", &self.username_modifier)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthenticationProfileCreateModel {
    pub fn builder() -> AuthenticationProfileCreateModelBuilder {
        <AuthenticationProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthenticationProfileCreateModelBuilder {
    allow_list: Patch<Vec<String>>,
    device: Patch<String>,
    folder: Patch<String>,
    lockout: Patch<AuthProfileLockout>,
    method: Patch<AuthProfileMethod>,
    multi_factor_auth: Patch<TypedMap<JsonValue>>,
    name: Option<String>,
    single_sign_on: Patch<TypedMap<JsonValue>>,
    snippet: Patch<String>,
    user_domain: Patch<String>,
    username_modifier: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AuthenticationProfileCreateModelBuilder {
    pub fn allow_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.allow_list = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn lockout(mut self, value: Patch<AuthProfileLockout>) -> Self {
        self.lockout = value;
        self
    }
    pub fn method(mut self, value: Patch<AuthProfileMethod>) -> Self {
        self.method = value;
        self
    }
    pub fn multi_factor_auth(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.multi_factor_auth = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn single_sign_on(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.single_sign_on = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn user_domain(mut self, value: Patch<String>) -> Self {
        self.user_domain = value;
        self
    }
    pub fn username_modifier(mut self, value: Patch<String>) -> Self {
        self.username_modifier = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthenticationProfileCreateModel> {
        Ok(AuthenticationProfileCreateModel {
            allow_list: self.allow_list,
            device: self.device,
            folder: self.folder,
            lockout: self.lockout,
            method: self.method,
            multi_factor_auth: self.multi_factor_auth,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            single_sign_on: self.single_sign_on,
            snippet: self.snippet,
            user_domain: self.user_domain,
            username_modifier: self.username_modifier,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthenticationProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthenticationProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.authentication_profiles.AuthenticationProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthenticationProfileResponseModel {
    #[serde(rename = "allow_list", default)]
    pub allow_list: Patch<Vec<String>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "lockout", default)]
    pub lockout: Patch<AuthProfileLockout>,
    #[serde(rename = "method", default)]
    pub method: Patch<AuthProfileMethod>,
    #[serde(rename = "multi_factor_auth", default)]
    pub multi_factor_auth: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "single_sign_on", default)]
    pub single_sign_on: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "user_domain", default)]
    pub user_domain: Patch<String>,
    #[serde(rename = "username_modifier", default)]
    pub username_modifier: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthenticationProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "allow_list",
            "device",
            "folder",
            "id",
            "lockout",
            "method",
            "multi_factor_auth",
            "name",
            "single_sign_on",
            "snippet",
            "user_domain",
            "username_modifier",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.allow_list.is_unset() {
            map.serialize_entry("allow_list", &self.allow_list)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.lockout.is_unset() {
            map.serialize_entry("lockout", &self.lockout)?;
        }
        if !self.method.is_unset() {
            map.serialize_entry("method", &self.method)?;
        }
        if !self.multi_factor_auth.is_unset() {
            map.serialize_entry("multi_factor_auth", &self.multi_factor_auth)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.single_sign_on.is_unset() {
            map.serialize_entry("single_sign_on", &self.single_sign_on)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.user_domain.is_unset() {
            map.serialize_entry("user_domain", &self.user_domain)?;
        }
        if !self.username_modifier.is_unset() {
            map.serialize_entry("username_modifier", &self.username_modifier)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthenticationProfileResponseModel {
    pub fn builder() -> AuthenticationProfileResponseModelBuilder {
        <AuthenticationProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthenticationProfileResponseModelBuilder {
    allow_list: Patch<Vec<String>>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    lockout: Patch<AuthProfileLockout>,
    method: Patch<AuthProfileMethod>,
    multi_factor_auth: Patch<TypedMap<JsonValue>>,
    name: Option<String>,
    single_sign_on: Patch<TypedMap<JsonValue>>,
    snippet: Patch<String>,
    user_domain: Patch<String>,
    username_modifier: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AuthenticationProfileResponseModelBuilder {
    pub fn allow_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.allow_list = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn lockout(mut self, value: Patch<AuthProfileLockout>) -> Self {
        self.lockout = value;
        self
    }
    pub fn method(mut self, value: Patch<AuthProfileMethod>) -> Self {
        self.method = value;
        self
    }
    pub fn multi_factor_auth(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.multi_factor_auth = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn single_sign_on(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.single_sign_on = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn user_domain(mut self, value: Patch<String>) -> Self {
        self.user_domain = value;
        self
    }
    pub fn username_modifier(mut self, value: Patch<String>) -> Self {
        self.username_modifier = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthenticationProfileResponseModel> {
        Ok(AuthenticationProfileResponseModel {
            allow_list: self.allow_list,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            lockout: self.lockout,
            method: self.method,
            multi_factor_auth: self.multi_factor_auth,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            single_sign_on: self.single_sign_on,
            snippet: self.snippet,
            user_domain: self.user_domain,
            username_modifier: self.username_modifier,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthenticationProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthenticationProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.authentication_profiles.AuthenticationProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthenticationProfileUpdateModel {
    #[serde(rename = "allow_list", default)]
    pub allow_list: Patch<Vec<String>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "lockout", default)]
    pub lockout: Patch<AuthProfileLockout>,
    #[serde(rename = "method", default)]
    pub method: Patch<AuthProfileMethod>,
    #[serde(rename = "multi_factor_auth", default)]
    pub multi_factor_auth: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "single_sign_on", default)]
    pub single_sign_on: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "user_domain", default)]
    pub user_domain: Patch<String>,
    #[serde(rename = "username_modifier", default)]
    pub username_modifier: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthenticationProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "allow_list",
            "device",
            "folder",
            "id",
            "lockout",
            "method",
            "multi_factor_auth",
            "name",
            "single_sign_on",
            "snippet",
            "user_domain",
            "username_modifier",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.allow_list.is_unset() {
            map.serialize_entry("allow_list", &self.allow_list)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.lockout.is_unset() {
            map.serialize_entry("lockout", &self.lockout)?;
        }
        if !self.method.is_unset() {
            map.serialize_entry("method", &self.method)?;
        }
        if !self.multi_factor_auth.is_unset() {
            map.serialize_entry("multi_factor_auth", &self.multi_factor_auth)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.single_sign_on.is_unset() {
            map.serialize_entry("single_sign_on", &self.single_sign_on)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.user_domain.is_unset() {
            map.serialize_entry("user_domain", &self.user_domain)?;
        }
        if !self.username_modifier.is_unset() {
            map.serialize_entry("username_modifier", &self.username_modifier)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthenticationProfileUpdateModel {
    pub fn builder() -> AuthenticationProfileUpdateModelBuilder {
        <AuthenticationProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthenticationProfileUpdateModelBuilder {
    allow_list: Patch<Vec<String>>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    lockout: Patch<AuthProfileLockout>,
    method: Patch<AuthProfileMethod>,
    multi_factor_auth: Patch<TypedMap<JsonValue>>,
    name: Option<String>,
    single_sign_on: Patch<TypedMap<JsonValue>>,
    snippet: Patch<String>,
    user_domain: Patch<String>,
    username_modifier: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AuthenticationProfileUpdateModelBuilder {
    pub fn allow_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.allow_list = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn lockout(mut self, value: Patch<AuthProfileLockout>) -> Self {
        self.lockout = value;
        self
    }
    pub fn method(mut self, value: Patch<AuthProfileMethod>) -> Self {
        self.method = value;
        self
    }
    pub fn multi_factor_auth(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.multi_factor_auth = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn single_sign_on(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.single_sign_on = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn user_domain(mut self, value: Patch<String>) -> Self {
        self.user_domain = value;
        self
    }
    pub fn username_modifier(mut self, value: Patch<String>) -> Self {
        self.username_modifier = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthenticationProfileUpdateModel> {
        Ok(AuthenticationProfileUpdateModel {
            allow_list: self.allow_list,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            lockout: self.lockout,
            method: self.method,
            multi_factor_auth: self.multi_factor_auth,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            single_sign_on: self.single_sign_on,
            snippet: self.snippet,
            user_domain: self.user_domain,
            username_modifier: self.username_modifier,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthenticationProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthenticationProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationProfileUpdateModel([REDACTED])")
    }
}
