use super::{
    PeripheralListParams, common,
    models::api_v2::{PagePeripheralResponse, PeripheralRequest, PeripheralResponse},
};
use crate::{Client, RawRequest, RequestOptions, Result};
use http::Method;
const PATH: &str = "/v2/api/peripherals";

/// Peripheral devices (USB, printer, network share) referenced by endpoint policies.
#[derive(Clone, Debug)]
pub struct PeripheralsClient {
    pub(super) client: Client,
}
impl PeripheralsClient {
    pub async fn list(
        &self,
        params: &PeripheralListParams,
        options: Option<&RequestOptions>,
    ) -> Result<PagePeripheralResponse> {
        let mut query = common::query(params.page, params.size, &params.sort)?;
        if let Some(value) = &params.peripheral_type {
            common::filter(value)?;
            query.push(("peripheral-type".into(), value.clone()));
        }
        if let Some(value) = params.with_groups {
            query.push(("with-groups".into(), value.to_string()));
        }
        self.client
            .send_contract(
                RawRequest::read(PATH)
                    .query(common::v2_query("listPeripherals", query)?)
                    .named("dlp.peripherals.list"),
                v2_root!("listPeripherals", "response"),
                options,
            )
            .await
    }
    pub async fn create(
        &self,
        body: &PeripheralRequest,
        options: Option<&RequestOptions>,
    ) -> Result<PeripheralResponse> {
        self.client
            .send_model(
                RawRequest::new(Method::POST, PATH).named("dlp.peripherals.create"),
                body,
                v2_root!("createPeripheral", "body"),
                v2_root!("createPeripheral", "response"),
                options,
            )
            .await
    }
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<PeripheralResponse> {
        self.client
            .send_contract(
                RawRequest::read(PATH)
                    .segment(id)?
                    .named("dlp.peripherals.get"),
                v2_root!("getPeripheral", "response"),
                options,
            )
            .await
    }
    pub async fn replace(
        &self,
        id: &str,
        body: &PeripheralRequest,
        options: Option<&RequestOptions>,
    ) -> Result<PeripheralResponse> {
        self.client
            .send_model(
                RawRequest::new(Method::PUT, PATH)
                    .segment(id)?
                    .named("dlp.peripherals.replace"),
                body,
                v2_root!("updatePeripheral", "body"),
                v2_root!("updatePeripheral", "response"),
                options,
            )
            .await
    }
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        self.client
            .send_empty(
                RawRequest::new(Method::DELETE, PATH)
                    .segment(id)?
                    .named("dlp.peripherals.delete"),
                options,
            )
            .await
    }
}
common::spring_walk!(PeripheralsClient, PeripheralListParams, PeripheralResponse);
