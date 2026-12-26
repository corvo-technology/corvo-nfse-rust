//! Yearly MEI revenue limit of a company: 2 ops.

use serde_json::json;

use crate::error::CorvoError;
use crate::resources::companies::encode;
use crate::transport::{push_query, RequestSpec};
use crate::types::mei::MeiLimit;

/// MEI limit resource, obtained via
/// [`Corvo::mei_limit()`](crate::Corvo::mei_limit).
pub struct MeiLimitResource<'c> {
    pub(crate) transport: &'c crate::transport::Transport,
}

impl<'c> MeiLimitResource<'c> {
    pub(crate) fn new(transport: &'c crate::transport::Transport) -> Self {
        Self { transport }
    }

    /// How much of the yearly limit the company used in `year` (default: the
    /// current one) (`GET /companies/:id/mei-limit`).
    pub async fn get(&self, company_id: &str, year: Option<i32>) -> Result<MeiLimit, CorvoError> {
        let mut query = Vec::new();
        push_query(&mut query, "year", year.map(|y| y.to_string()));
        let spec =
            RequestSpec::get(&format!("/companies/{}/mei-limit", encode(company_id))).query(query);
        self.transport.request_json(&spec).await
    }

    /// Set what was billed outside Corvo in `year`, in reais; it replaces the
    /// previous value and `0` clears it
    /// (`PUT /companies/:id/mei-limit/manual-revenue`).
    pub async fn set_manual_revenue(
        &self,
        company_id: &str,
        year: i32,
        amount: f64,
    ) -> Result<MeiLimit, CorvoError> {
        let spec = RequestSpec::put(&format!(
            "/companies/{}/mei-limit/manual-revenue",
            encode(company_id)
        ))
        .json(&json!({ "year": year, "amount": amount }))?;
        self.transport.request_json(&spec).await
    }
}
