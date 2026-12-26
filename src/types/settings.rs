//! Workspace settings of the office mode.

use serde::{Deserialize, Serialize};

/// The settings of the office mode, where an accountant's office issues for
/// many companies with one certificate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TenantSettings {
    /// Whether the office mode is on.
    pub proxy_mode: bool,
    /// Whether this installation lets it be turned on.
    pub proxy_mode_available: bool,
    /// DPS series you set for new companies; `None` is the default of the mode.
    #[serde(default)]
    pub default_dps_series: Option<String>,
    /// The series a new company really gets.
    pub effective_default_dps_series: String,
}

/// Change to the settings. Only provided fields change.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TenantSettingsUpdateParams {
    /// Turn the office mode on or off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy_mode: Option<bool>,
    /// DPS series of new companies (1 to 99999); `Some(None)` goes back to the
    /// default of the mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_dps_series: Option<Option<String>>,
}
