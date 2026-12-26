//! Workspaces resource: one workspace for each company or client of your
//! system, all using your plan. With `iterate`.

use crate::error::CorvoError;
use crate::resources::companies::encode;
use crate::transport::{push_query, Paginator, RequestSpec, Unwrap};
use crate::types::common::Paginated;
use crate::types::workspace::{
    Workspace, WorkspaceCreateParams, WorkspaceListParams, WorkspaceUpdateParams,
    WorkspaceUsageReport,
};

/// Workspaces resource, obtained via [`Corvo::workspaces()`](crate::Corvo::workspaces).
///
/// Needs a `full_access` key. These routes never send `Corvo-Workspace`, even on
/// a client bound to a workspace.
pub struct Workspaces<'c> {
    transport: &'c crate::transport::Transport,
}

impl<'c> Workspaces<'c> {
    pub(crate) fn new(transport: &'c crate::transport::Transport) -> Self {
        Self { transport }
    }

    /// Create a workspace that uses your plan (`POST /workspaces`). No API key
    /// is created: keep using yours, with [`Corvo::with_workspace`](crate::Corvo::with_workspace).
    ///
    /// Needs an active paid plan, with a test key too
    /// (403 `ERROR_WORKSPACE_PLAN_REQUIRED`). The same `external_id` or
    /// `idempotency_key` again answers with the existing workspace, unchanged.
    pub async fn create(
        &self,
        params: &WorkspaceCreateParams,
        idempotency_key: Option<&str>,
    ) -> Result<Workspace, CorvoError> {
        let spec = RequestSpec::post("/workspaces")
            .json(params)?
            .idempotency_key(idempotency_key.map(str::to_owned));
        self.transport.request_json(&spec).await
    }

    /// The workspaces that use your plan, newest first (`GET /workspaces`). The
    /// workspace of the plan itself is not listed.
    pub async fn list(
        &self,
        params: &WorkspaceListParams,
    ) -> Result<Paginated<Workspace>, CorvoError> {
        let mut query = list_query(params);
        push_query(&mut query, "cursor", params.cursor.clone());
        self.transport
            .list_page("/workspaces", &query, Unwrap::None)
            .await
    }

    /// Stream every workspace across pages (`GET /workspaces`).
    ///
    /// The first page failure surfaces as the first `Err` from the stream.
    pub fn iterate(&self, params: &WorkspaceListParams) -> Paginator<'c, Workspace> {
        Paginator::new(
            self.transport,
            "/workspaces",
            list_query(params),
            Unwrap::None,
            params.cursor.clone(),
        )
    }

    /// Fetch one workspace (`GET /workspaces/:id`). One that does not use your
    /// plan answers 404 `ERROR_WORKSPACE_NOT_FOUND`.
    pub async fn get(&self, id: &str) -> Result<Workspace, CorvoError> {
        let spec = RequestSpec::get(&format!("/workspaces/{}", encode(id)));
        self.transport.request_json(&spec).await
    }

    /// Change the name, the monthly limit or the `external_id`
    /// (`PATCH /workspaces/:id`). Only the fields set are sent.
    pub async fn update(
        &self,
        id: &str,
        params: &WorkspaceUpdateParams,
    ) -> Result<Workspace, CorvoError> {
        let spec = RequestSpec::patch(&format!("/workspaces/{}", encode(id))).json(params)?;
        self.transport.request_json(&spec).await
    }

    /// Notes used in the billing period by your plan and by each workspace
    /// (`GET /workspaces/usage`). The key needs `billing.view`.
    pub async fn usage(&self) -> Result<WorkspaceUsageReport, CorvoError> {
        let spec = RequestSpec::get("/workspaces/usage");
        self.transport.request_json(&spec).await
    }
}

/// The filters of `GET /workspaces`, without the cursor.
fn list_query(params: &WorkspaceListParams) -> Vec<(String, String)> {
    let mut query = Vec::new();
    push_query(&mut query, "externalId", params.external_id.clone());
    push_query(&mut query, "limit", params.limit.map(|l| l.to_string()));
    query
}
