//! Companies (emitters) resource: CRUD, batch and NF-e settings, with `iterate`.

use serde_json::Value;

use crate::error::CorvoError;
use crate::transport::{push_query, Paginator, RequestSpec, Unwrap};
use crate::types::common::Paginated;
use crate::types::company::{
    Company, CompanyBatchParams, CompanyBatchResult, CompanyCreateOptions, CompanyCreateParams,
    CompanyUpdateParams,
};
use crate::types::nfe::{NfeSettings, NfeSettingsUpdateParams};

/// Filters for listing companies.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CompanyListParams {
    /// Page size (1–1000, default 50).
    pub limit: Option<u16>,
    /// Opaque cursor from a previous page.
    pub cursor: Option<String>,
}

/// Companies resource, obtained via [`Corvo::companies()`](crate::Corvo::companies).
pub struct Companies<'c> {
    pub(crate) transport: &'c crate::transport::Transport,
}

impl<'c> Companies<'c> {
    pub(crate) fn new(transport: &'c crate::transport::Transport) -> Self {
        Self { transport }
    }

    /// Create a company (`POST /companies`).
    pub async fn create(&self, params: &CompanyCreateParams) -> Result<Company, CorvoError> {
        let spec = RequestSpec::post("/companies").json(params)?;
        self.transport.request_json(&spec).await
    }

    /// [`create`](Self::create) with the opening date and the DPS series
    /// (`POST /companies`).
    pub async fn create_with(
        &self,
        params: &CompanyCreateParams,
        options: &CompanyCreateOptions,
    ) -> Result<Company, CorvoError> {
        let encode_error = |e| CorvoError::Config(format!("failed to serialize request body: {e}"));
        let mut body = serde_json::to_value(params).map_err(encode_error)?;
        let extra = serde_json::to_value(options).map_err(encode_error)?;
        if let (Some(body), Value::Object(extra)) = (body.as_object_mut(), extra) {
            body.extend(extra);
        }
        let spec = RequestSpec::post("/companies").json(&body)?;
        self.transport.request_json(&spec).await
    }

    /// Register up to 100 companies from their CNPJ (`POST /companies/batch`).
    ///
    /// Needs the office mode on. A bad row never stops the others: read the
    /// `status` of each. The lookups take time, so consider a longer
    /// [`timeout`](crate::CorvoBuilder::timeout) for large batches.
    pub async fn create_batch(
        &self,
        params: &CompanyBatchParams,
    ) -> Result<CompanyBatchResult, CorvoError> {
        let spec = RequestSpec::post("/companies/batch").json(params)?;
        self.transport.request_json(&spec).await
    }

    /// [`list`](Self::list) with only the companies in a power-of-attorney
    /// status of the office mode: `unknown`, `ok` or `problem`
    /// (`GET /companies?proxyStatus=`).
    pub async fn list_by_proxy_status(
        &self,
        proxy_status: &str,
        params: CompanyListParams,
    ) -> Result<Paginated<Company>, CorvoError> {
        let mut query = vec![("proxyStatus".to_owned(), proxy_status.to_owned())];
        push_query(&mut query, "limit", params.limit.map(|l| l.to_string()));
        push_query(&mut query, "cursor", params.cursor);
        self.transport
            .list_page("/companies", &query, Unwrap::None)
            .await
    }

    /// Stream every company in a power-of-attorney status across pages.
    pub fn iterate_by_proxy_status(
        &self,
        proxy_status: &str,
        params: CompanyListParams,
    ) -> Paginator<'c, Company> {
        let mut query = vec![("proxyStatus".to_owned(), proxy_status.to_owned())];
        push_query(&mut query, "limit", params.limit.map(|l| l.to_string()));
        Paginator::new(
            self.transport,
            "/companies",
            query,
            Unwrap::None,
            params.cursor,
        )
    }

    /// List companies (`GET /companies`).
    pub async fn list(&self, params: CompanyListParams) -> Result<Paginated<Company>, CorvoError> {
        let mut query = Vec::new();
        push_query(&mut query, "limit", params.limit.map(|l| l.to_string()));
        push_query(&mut query, "cursor", params.cursor);
        self.transport
            .list_page("/companies", &query, Unwrap::None)
            .await
    }

    /// Stream every company across pages (`GET /companies`).
    ///
    /// The first page failure surfaces as the first `Err` from the stream.
    pub fn iterate(&self, params: CompanyListParams) -> Paginator<'c, Company> {
        let mut query = Vec::new();
        push_query(&mut query, "limit", params.limit.map(|l| l.to_string()));
        Paginator::new(
            self.transport,
            "/companies",
            query,
            Unwrap::None,
            params.cursor,
        )
    }

    /// Fetch one company (`GET /companies/:id`).
    pub async fn get(&self, id: &str) -> Result<Company, CorvoError> {
        let spec = RequestSpec::get(&format!("/companies/{}", encode(id)));
        self.transport.request_json(&spec).await
    }

    /// Update a company (`PATCH /companies/:id`).
    pub async fn update(
        &self,
        id: &str,
        params: &CompanyUpdateParams,
    ) -> Result<Company, CorvoError> {
        let spec = RequestSpec::patch(&format!("/companies/{}", encode(id))).json(params)?;
        self.transport.request_json(&spec).await
    }

    /// The NF-e settings of a company (`GET /companies/:id/nfe-settings`):
    /// state registration, CRT, series and Simples defaults, `missing` (what the
    /// company still lacks to issue) and `readiness`.
    ///
    /// With `check_sefaz` it asks the SEFAZ "Consulta Cadastro" now (with the
    /// company certificate) which state registrations the CNPJ has; otherwise
    /// `readiness` is the last conclusive answer kept.
    pub async fn nfe_settings(
        &self,
        id: &str,
        check_sefaz: bool,
    ) -> Result<NfeSettings, CorvoError> {
        let mut query = Vec::new();
        if check_sefaz {
            query.push(("check".to_owned(), "sefaz".to_owned()));
        }
        let spec =
            RequestSpec::get(&format!("/companies/{}/nfe-settings", encode(id))).query(query);
        self.transport.request_json(&spec).await
    }

    /// Set the NF-e settings of a company (`PUT /companies/:id/nfe-settings`).
    /// Fields left out take their defaults. A refusal of the SEFAZ cadastro for
    /// the saved IE comes as `registration_warning`, never as an error.
    pub async fn update_nfe_settings(
        &self,
        id: &str,
        params: &NfeSettingsUpdateParams,
    ) -> Result<NfeSettings, CorvoError> {
        let spec =
            RequestSpec::put(&format!("/companies/{}/nfe-settings", encode(id))).json(params)?;
        self.transport.request_json(&spec).await
    }

    /// Delete a company (`DELETE /companies/:id`). A `204` maps to `Ok(())`.
    pub async fn remove(&self, id: &str) -> Result<(), CorvoError> {
        let spec = RequestSpec::delete(&format!("/companies/{}", encode(id)));
        self.transport
            .request_json::<serde::de::IgnoredAny>(&spec)
            .await
            .map(|_| ())
    }
}

/// Percent-encode a path segment (mirrors the Node SDK's `encodeURIComponent`).
pub(crate) fn encode(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    for byte in segment.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}
