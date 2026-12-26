//! Workspace types.

use serde::{Deserialize, Deserializer, Serialize};

/// A workspace that uses your plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Workspace {
    /// Unique id: pass it to [`Corvo::with_workspace`](crate::Corvo::with_workspace).
    pub id: String,
    /// Name.
    pub name: String,
    /// Your own reference.
    pub external_id: Option<String>,
    /// Notes per billing period; `None` = no limit.
    pub monthly_limit: Option<u32>,
    /// Notes used in the current billing period.
    pub used: i64,
    /// Notes left under `monthly_limit`; `None` without a limit.
    pub remaining: Option<i64>,
    /// Creation timestamp (RFC 3339).
    pub created_at: String,
}

/// Body of `POST /workspaces`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceCreateParams {
    /// Name (2 to 60 characters).
    pub name: String,
    /// Your own reference (1 to 100 characters), unique among the workspaces of
    /// your plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Notes per billing period (1 to 999999); `None` = no limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monthly_limit: Option<u32>,
}

impl WorkspaceCreateParams {
    /// Parameters with only the name.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Default::default()
        }
    }
}

/// Body of `PATCH /workspaces/{id}`. A field left `None` is not sent and does
/// not change.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceUpdateParams {
    /// New name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New reference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// `None` keeps the limit, `Some(None)` sends `null` and removes it,
    /// `Some(Some(n))` sets it.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub monthly_limit: Option<Option<u32>>,
}

/// Reads a field that is there, `null` included, as `Some`.
fn present<'de, D>(deserializer: D) -> Result<Option<Option<u32>>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<u32>::deserialize(deserializer).map(Some)
}

/// Filters for listing workspaces.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkspaceListParams {
    /// Only the workspace with this reference.
    pub external_id: Option<String>,
    /// Page size (1–1000, default 50).
    pub limit: Option<u16>,
    /// Opaque cursor from a previous page.
    pub cursor: Option<String>,
}

/// Notes used in the billing period (`GET /workspaces/usage`). With the key of
/// a workspace that uses another one, only its own numbers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceUsageReport {
    /// Start of the period (RFC 3339).
    pub period_start: String,
    /// End of the period (RFC 3339).
    pub period_end: String,
    /// Notes of the plan in the period; `None` with the key of a workspace that
    /// uses another one.
    pub included: Option<i64>,
    /// Notes used in the period, all rows together.
    pub used: i64,
    /// Notes left, when the API says.
    pub remaining: Option<i64>,
    /// One row per workspace.
    pub workspaces: Vec<WorkspaceUsageRow>,
}

/// The usage of one workspace in a [`WorkspaceUsageReport`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceUsageRow {
    /// Workspace id.
    pub id: String,
    /// Name.
    pub name: String,
    /// Your own reference.
    pub external_id: Option<String>,
    /// Notes per billing period; `None` = no limit.
    pub monthly_limit: Option<u32>,
    /// Notes used in the period.
    pub used: i64,
    /// Notes left under `monthly_limit`; `None` without a limit.
    pub remaining: Option<i64>,
    /// `true` for the workspace of the plan itself.
    pub is_principal: bool,
}
