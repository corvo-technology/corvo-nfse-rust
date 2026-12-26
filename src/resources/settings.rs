//! Workspace settings of the office mode: 2 ops.

use crate::error::CorvoError;
use crate::transport::RequestSpec;
use crate::types::settings::{TenantSettings, TenantSettingsUpdateParams};

/// Settings resource, obtained via
/// [`Corvo::settings()`](crate::Corvo::settings).
pub struct Settings<'c> {
    pub(crate) transport: &'c crate::transport::Transport,
}

impl<'c> Settings<'c> {
    pub(crate) fn new(transport: &'c crate::transport::Transport) -> Self {
        Self { transport }
    }

    /// The settings of the office mode (`GET /settings`).
    pub async fn get(&self) -> Result<TenantSettings, CorvoError> {
        let spec = RequestSpec::get("/settings");
        self.transport.request_json(&spec).await
    }

    /// Turn the office mode on or off and set the DPS series of new companies
    /// (`PATCH /settings`). Fails with `ERROR_PROXY_MODE_UNAVAILABLE` or, while
    /// companies still use an office certificate, `ERROR_PROXY_MODE_IN_USE`.
    pub async fn update(
        &self,
        params: &TenantSettingsUpdateParams,
    ) -> Result<TenantSettings, CorvoError> {
        let spec = RequestSpec::patch("/settings").json(params)?;
        self.transport.request_json(&spec).await
    }
}
