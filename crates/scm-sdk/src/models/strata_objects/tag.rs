//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.objects.tag`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.objects.tag.Colors`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Colors {
    AzureBlue,
    Black,
    Blue,
    BlueGray,
    BlueViolet,
    Brown,
    BurntSienna,
    CeruleanBlue,
    Chestnut,
    CobaltBlue,
    Copper,
    Cyan,
    ForestGreen,
    Gold,
    Gray,
    Green,
    Lavender,
    LightGray,
    LightGreen,
    Lime,
    Magenta,
    Mahogany,
    Maroon,
    MediumBlue,
    MediumRose,
    MediumViolet,
    MidnightBlue,
    Olive,
    Orange,
    Orchid,
    Peach,
    Purple,
    Red,
    RedViolet,
    RedOrange,
    Salmon,
    Thistle,
    TurquoiseBlue,
    VioletBlue,
    Yellow,
    YellowOrange,
    Unknown(String),
}
impl Colors {
    pub fn as_str(&self) -> &str {
        match self {
            Self::AzureBlue => "Azure Blue",
            Self::Black => "Black",
            Self::Blue => "Blue",
            Self::BlueGray => "Blue Gray",
            Self::BlueViolet => "Blue Violet",
            Self::Brown => "Brown",
            Self::BurntSienna => "Burnt Sienna",
            Self::CeruleanBlue => "Cerulean Blue",
            Self::Chestnut => "Chestnut",
            Self::CobaltBlue => "Cobalt Blue",
            Self::Copper => "Copper",
            Self::Cyan => "Cyan",
            Self::ForestGreen => "Forest Green",
            Self::Gold => "Gold",
            Self::Gray => "Gray",
            Self::Green => "Green",
            Self::Lavender => "Lavender",
            Self::LightGray => "Light Gray",
            Self::LightGreen => "Light Green",
            Self::Lime => "Lime",
            Self::Magenta => "Magenta",
            Self::Mahogany => "Mahogany",
            Self::Maroon => "Maroon",
            Self::MediumBlue => "Medium Blue",
            Self::MediumRose => "Medium Rose",
            Self::MediumViolet => "Medium Violet",
            Self::MidnightBlue => "Midnight Blue",
            Self::Olive => "Olive",
            Self::Orange => "Orange",
            Self::Orchid => "Orchid",
            Self::Peach => "Peach",
            Self::Purple => "Purple",
            Self::Red => "Red",
            Self::RedViolet => "Red Violet",
            Self::RedOrange => "Red-Orange",
            Self::Salmon => "Salmon",
            Self::Thistle => "Thistle",
            Self::TurquoiseBlue => "Turquoise Blue",
            Self::VioletBlue => "Violet Blue",
            Self::Yellow => "Yellow",
            Self::YellowOrange => "Yellow-Orange",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for Colors {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for Colors {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "Azure Blue" => Self::AzureBlue,
            "Black" => Self::Black,
            "Blue" => Self::Blue,
            "Blue Gray" => Self::BlueGray,
            "Blue Violet" => Self::BlueViolet,
            "Brown" => Self::Brown,
            "Burnt Sienna" => Self::BurntSienna,
            "Cerulean Blue" => Self::CeruleanBlue,
            "Chestnut" => Self::Chestnut,
            "Cobalt Blue" => Self::CobaltBlue,
            "Copper" => Self::Copper,
            "Cyan" => Self::Cyan,
            "Forest Green" => Self::ForestGreen,
            "Gold" => Self::Gold,
            "Gray" => Self::Gray,
            "Green" => Self::Green,
            "Lavender" => Self::Lavender,
            "Light Gray" => Self::LightGray,
            "Light Green" => Self::LightGreen,
            "Lime" => Self::Lime,
            "Magenta" => Self::Magenta,
            "Mahogany" => Self::Mahogany,
            "Maroon" => Self::Maroon,
            "Medium Blue" => Self::MediumBlue,
            "Medium Rose" => Self::MediumRose,
            "Medium Violet" => Self::MediumViolet,
            "Midnight Blue" => Self::MidnightBlue,
            "Olive" => Self::Olive,
            "Orange" => Self::Orange,
            "Orchid" => Self::Orchid,
            "Peach" => Self::Peach,
            "Purple" => Self::Purple,
            "Red" => Self::Red,
            "Red Violet" => Self::RedViolet,
            "Red-Orange" => Self::RedOrange,
            "Salmon" => Self::Salmon,
            "Thistle" => Self::Thistle,
            "Turquoise Blue" => Self::TurquoiseBlue,
            "Violet Blue" => Self::VioletBlue,
            "Yellow" => Self::Yellow,
            "Yellow-Orange" => Self::YellowOrange,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for Colors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Colors([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.tag.TagBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TagBaseModel {
    #[serde(rename = "color", default)]
    pub color: Patch<String>,
    #[serde(rename = "comments", default)]
    pub comments: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TagBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["color", "comments", "device", "folder", "name", "snippet"];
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
        if !self.color.is_unset() {
            map.serialize_entry("color", &self.color)?;
        }
        if !self.comments.is_unset() {
            map.serialize_entry("comments", &self.comments)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TagBaseModel {
    pub fn builder() -> TagBaseModelBuilder {
        <TagBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TagBaseModelBuilder {
    color: Patch<String>,
    comments: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TagBaseModelBuilder {
    pub fn color(mut self, value: Patch<String>) -> Self {
        self.color = value;
        self
    }
    pub fn comments(mut self, value: Patch<String>) -> Self {
        self.comments = value;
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TagBaseModel> {
        Ok(TagBaseModel {
            color: self.color,
            comments: self.comments,
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TagBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TagBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TagBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TagBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.tag.TagCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TagCreateModel {
    #[serde(rename = "color", default)]
    pub color: Patch<String>,
    #[serde(rename = "comments", default)]
    pub comments: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TagCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["color", "comments", "device", "folder", "name", "snippet"];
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
        if !self.color.is_unset() {
            map.serialize_entry("color", &self.color)?;
        }
        if !self.comments.is_unset() {
            map.serialize_entry("comments", &self.comments)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TagCreateModel {
    pub fn builder() -> TagCreateModelBuilder {
        <TagCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TagCreateModelBuilder {
    color: Patch<String>,
    comments: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TagCreateModelBuilder {
    pub fn color(mut self, value: Patch<String>) -> Self {
        self.color = value;
        self
    }
    pub fn comments(mut self, value: Patch<String>) -> Self {
        self.comments = value;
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TagCreateModel> {
        Ok(TagCreateModel {
            color: self.color,
            comments: self.comments,
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TagCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TagCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TagCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TagCreateModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.tag.TagResponseModel.comments`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum TagResponseModelComments {
    Map(TypedMap<JsonValue>),
    String(String),
    Unknown(JsonValue),
}
impl fmt::Debug for TagResponseModelComments {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TagResponseModelComments([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.tag.TagResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TagResponseModel {
    #[serde(rename = "color", default)]
    pub color: Patch<String>,
    #[serde(rename = "comments", default)]
    pub comments: Patch<TagResponseModelComments>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TagResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "color", "comments", "device", "folder", "id", "name", "snippet",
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
        if !self.color.is_unset() {
            map.serialize_entry("color", &self.color)?;
        }
        if !self.comments.is_unset() {
            map.serialize_entry("comments", &self.comments)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TagResponseModel {
    pub fn builder() -> TagResponseModelBuilder {
        <TagResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TagResponseModelBuilder {
    color: Patch<String>,
    comments: Patch<TagResponseModelComments>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TagResponseModelBuilder {
    pub fn color(mut self, value: Patch<String>) -> Self {
        self.color = value;
        self
    }
    pub fn comments(mut self, value: Patch<TagResponseModelComments>) -> Self {
        self.comments = value;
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
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TagResponseModel> {
        Ok(TagResponseModel {
            color: self.color,
            comments: self.comments,
            device: self.device,
            folder: self.folder,
            id: self.id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TagResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TagResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TagResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TagResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.tag.TagUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TagUpdateModel {
    #[serde(rename = "color", default)]
    pub color: Patch<String>,
    #[serde(rename = "comments", default)]
    pub comments: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TagUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "color", "comments", "device", "folder", "id", "name", "snippet",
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
        if !self.color.is_unset() {
            map.serialize_entry("color", &self.color)?;
        }
        if !self.comments.is_unset() {
            map.serialize_entry("comments", &self.comments)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TagUpdateModel {
    pub fn builder() -> TagUpdateModelBuilder {
        <TagUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TagUpdateModelBuilder {
    color: Patch<String>,
    comments: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TagUpdateModelBuilder {
    pub fn color(mut self, value: Patch<String>) -> Self {
        self.color = value;
        self
    }
    pub fn comments(mut self, value: Patch<String>) -> Self {
        self.comments = value;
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
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TagUpdateModel> {
        Ok(TagUpdateModel {
            color: self.color,
            comments: self.comments,
            device: self.device,
            folder: self.folder,
            id: self.id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TagUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TagUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TagUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TagUpdateModel([REDACTED])")
    }
}
