use crate::{
    Client, Error, ErrorKind, RawRequest, RequestOptions, Result,
    data::{FiniteNumber, Optional, Patch},
    pagination::Page,
};

const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

/// Zero-based Spring paging. Sort entries are emitted separately and in caller order.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct SpringListParams {
    pub page: Option<u64>,
    pub size: Option<u32>,
    pub sort: Vec<String>,
}
impl SpringListParams {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn page(mut self, value: u64) -> Self {
        self.page = Some(value);
        self
    }
    pub fn size(mut self, value: u32) -> Self {
        self.size = Some(value);
        self
    }
    pub fn sort(mut self, values: impl IntoIterator<Item = String>) -> Self {
        self.sort = values.into_iter().collect();
        self
    }
}
crate::redaction::redacted_debug!(SpringListParams);
pub type DataPatternListParams = SpringListParams;
pub type DataProfileListParams = SpringListParams;

#[derive(Clone, Default)]
#[non_exhaustive]
pub struct DictionaryListParams {
    pub page: Option<u64>,
    pub size: Option<u32>,
    pub sort: Vec<String>,
    pub keywords: Option<bool>,
}
crate::redaction::redacted_debug!(DictionaryListParams);

/// Request-only lifecycle filter. It cannot express an unfamiliar server status.
#[derive(Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FilteringStatus {
    Enabled,
    Disabled,
}
impl FilteringStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
        }
    }
}
crate::redaction::redacted_debug!(FilteringStatus);

#[derive(Clone, Default)]
#[non_exhaustive]
pub struct DataFilteringProfileListParams {
    pub page: Option<u64>,
    pub size: Option<u32>,
    pub sort: Vec<String>,
    pub status: Option<FilteringStatus>,
    pub name: Option<String>,
}
crate::redaction::redacted_debug!(DataFilteringProfileListParams);

pub(super) fn query(
    page: Option<u64>,
    size: Option<u32>,
    sort: &[String],
) -> Result<Vec<(String, String)>> {
    if page.is_some_and(|value| value > MAX_SAFE_INTEGER)
        || size == Some(0)
        || sort.len() > 128
        || sort.iter().any(|value| {
            value.is_empty() || value.len() > 1024 || value.chars().any(char::is_control)
        })
    {
        return Err(Error::new(ErrorKind::Validation));
    }
    let mut query = Vec::new();
    if let Some(value) = page {
        query.push(("page".into(), value.to_string()));
    }
    if let Some(value) = size {
        query.push(("size".into(), value.to_string()));
    }
    query.extend(sort.iter().map(|value| ("sort".into(), value.clone())));
    Ok(query)
}
pub(super) fn filter(value: &str) -> Result<()> {
    if value.len() > 4096 || value.chars().any(char::is_control) {
        Err(Error::new(ErrorKind::Validation))
    } else {
        Ok(())
    }
}
pub(super) fn spring<T>(
    items: Vec<T>,
    last: Optional<bool>,
    total_pages: Optional<FiniteNumber>,
    page: u64,
    size: u32,
) -> Result<Page<T, u64>> {
    let last = match last {
        Optional::Value(value) => value,
        Optional::Unset => match total_pages {
            Optional::Value(value) => {
                let total = value
                    .as_f64()
                    .ok_or_else(|| Error::new(ErrorKind::Pagination))?;
                if total < 0.0 || total.fract() != 0.0 || total > MAX_SAFE_INTEGER as f64 {
                    return Err(Error::new(ErrorKind::Pagination));
                }
                page as f64 + 1.0 >= total
            }
            Optional::Unset => items.len() < (size as usize),
        },
    };
    if !last && items.is_empty() {
        return Err(Error::new(ErrorKind::Pagination));
    }
    let next = if last {
        None
    } else {
        Some(
            page.checked_add(1)
                .filter(|value| *value <= MAX_SAFE_INTEGER)
                .ok_or_else(|| Error::new(ErrorKind::Pagination))?,
        )
    };
    Ok(Page { items, next })
}

/// Listing options for peripherals. Omitted values are not sent.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct PeripheralListParams {
    pub page: Option<u64>,
    pub size: Option<u32>,
    pub sort: Vec<String>,
    /// Comma-separated peripheral types: `usb`, `printer`, `network_share`.
    pub peripheral_type: Option<String>,
    pub with_groups: Option<bool>,
}
crate::redaction::redacted_debug!(PeripheralListParams);

/// Listing options for endpoint policies. Omitted values are not sent.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct EndpointPolicyListParams {
    pub page: Option<u64>,
    pub size: Option<u32>,
    pub sort: Vec<String>,
    pub enabled: Option<bool>,
}
crate::redaction::redacted_debug!(EndpointPolicyListParams);
pub type DocumentTypeListParams = SpringListParams;
pub type EdmDatasetListParams = SpringListParams;

/// Validate a v2 query against its pinned operation contract before auth.
pub(super) fn v2_query(
    operation: &str,
    query: Vec<(String, String)>,
) -> Result<Vec<(String, String)>> {
    static CONTRACTS: crate::vendor_contract::Contracts = std::sync::OnceLock::new();
    crate::vendor_contract::checked_query(
        &CONTRACTS,
        include_str!("v2_contract.json"),
        operation,
        query,
    )
}
/// Validate a v1 (incidents) query against its pinned operation contract before auth.
pub(super) fn v1_query(
    operation: &str,
    query: Vec<(String, String)>,
) -> Result<Vec<(String, String)>> {
    static CONTRACTS: crate::vendor_contract::Contracts = std::sync::OnceLock::new();
    crate::vendor_contract::checked_query(
        &CONTRACTS,
        include_str!("v1_contract.json"),
        operation,
        query,
    )
}
fn present<T>(value: Patch<T>) -> Optional<T> {
    match value {
        Patch::Value(value) => Optional::Value(value),
        Patch::Unset | Patch::Null => Optional::Unset,
    }
}
/// Page position for current page envelopes, whose members may be null or absent.
pub(super) fn vendor_page<T>(
    content: Patch<Vec<T>>,
    last: Patch<bool>,
    total_pages: Patch<FiniteNumber>,
    page: u64,
    size: u32,
) -> Result<Page<T, u64>> {
    let items = match content {
        Patch::Value(items) => items,
        Patch::Unset | Patch::Null => Vec::new(),
    };
    spring(items, present(last), present(total_pages), page, size)
}
/// Send a validated JSON body to an operation that returns no content.
pub(super) async fn send_model_empty<T: serde::Serialize>(
    client: &Client,
    request: RawRequest,
    body: &T,
    schema: &str,
    options: Option<&RequestOptions>,
) -> Result<()> {
    let options = client.operation_options(options)?;
    let bytes = client.validated_json(body, schema, &options).await?;
    client
        .send_empty(request.body(bytes, "application/json")?, Some(&options))
        .await
}
/// Offset walk shared by the current Spring resource families.
macro_rules! spring_walk {
    ($client:ident, $params:ty, $item:ty) => {
        impl $client {
            /// Walk pages from the requested page. An empty non-final page is an error.
            pub fn list_pages(
                &self,
                params: &$params,
                max_pages: usize,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<crate::pagination::Pages<'static, $item, u64>> {
                super::common::query(params.page, params.size, &params.sort)?;
                let client = self.clone();
                let mut params = params.clone();
                let initial = params.page.unwrap_or(0);
                let size = params.size.unwrap_or(50);
                params.size = Some(size);
                let options = self.client.operation_options(options)?;
                crate::pagination::Pages::new(
                    initial,
                    options,
                    self.client.session(),
                    max_pages,
                    move |page, options| {
                        let client = client.clone();
                        let mut params = params.clone();
                        params.page = Some(page);
                        async move {
                            let result = client.list(&params, Some(&options)).await?;
                            super::common::vendor_page(
                                result.content,
                                result.last,
                                result.total_pages,
                                page,
                                size,
                            )
                        }
                    },
                )
            }
            pub fn list_items(
                &self,
                params: &$params,
                max_pages: usize,
                options: Option<&crate::RequestOptions>,
            ) -> crate::Result<crate::pagination::Items<'static, $item, u64>> {
                Ok(self.list_pages(params, max_pages, options)?.items())
            }
            /// Collect within explicit item, byte and page bounds.
            pub async fn list_all(
                &self,
                params: &$params,
                collect: crate::pagination::CollectOptions,
                options: Option<&crate::RequestOptions>,
            ) -> crate::pagination::CollectionResult<$item, u64> {
                match self.list_pages(params, collect.max_pages, options) {
                    Ok(pages) => pages.collect(collect).await,
                    Err(error) => Err(error.into()),
                }
            }
        }
    };
}
pub(super) use spring_walk;
