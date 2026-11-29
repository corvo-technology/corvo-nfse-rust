//! DPS numbering of a company: 4 ops.

use crate::error::CorvoError;
use crate::resources::companies::encode;
use crate::transport::RequestSpec;
use crate::types::fiscal::{DpsNumberingCheck, DpsSequence, DpsSequenceSetParams};

/// DPS numbering resource, obtained via
/// [`Corvo::dps_sequence()`](crate::Corvo::dps_sequence).
pub struct DpsSequenceResource<'c> {
    pub(crate) transport: &'c crate::transport::Transport,
}

impl<'c> DpsSequenceResource<'c> {
    pub(crate) fn new(transport: &'c crate::transport::Transport) -> Self {
        Self { transport }
    }

    /// The DPS numbering of a company (`GET /companies/:id/dps-sequence`).
    pub async fn get(&self, company_id: &str) -> Result<DpsSequence, CorvoError> {
        let spec = RequestSpec::get(&format!("/companies/{}/dps-sequence", encode(company_id)));
        self.transport.request_json(&spec).await
    }

    /// Continue the numbering from the last note issued elsewhere
    /// (`PUT /companies/:id/dps-sequence`).
    ///
    /// A number below the current one fails with `DPS_NUMBER_BELOW_CURRENT`.
    pub async fn set(
        &self,
        company_id: &str,
        params: &DpsSequenceSetParams,
    ) -> Result<DpsSequence, CorvoError> {
        let spec = RequestSpec::put(&format!("/companies/{}/dps-sequence", encode(company_id)))
            .json(params)?;
        self.transport.request_json(&spec).await
    }

    /// Ask the government whether the next DPS numbers (up to 20 in a row) were
    /// already used (`POST /companies/:id/dps-sequence/check`). It only reads:
    /// nothing is issued and no number changes. A 503
    /// `DPS_NUMBERING_CHECK_UNAVAILABLE` means no answer: try again later.
    pub async fn check(&self, company_id: &str) -> Result<DpsNumberingCheck, CorvoError> {
        let spec = RequestSpec::post(&format!(
            "/companies/{}/dps-sequence/check",
            encode(company_id)
        ));
        self.transport.request_json(&spec).await
    }

    /// Mark the numbering as checked, so the first note is not held back
    /// (`POST /companies/:id/dps-sequence/confirm`). With `last_number` it first
    /// moves the numbering forward (never back).
    pub async fn confirm(
        &self,
        company_id: &str,
        params: &DpsSequenceSetParams,
    ) -> Result<DpsSequence, CorvoError> {
        let spec = RequestSpec::post(&format!(
            "/companies/{}/dps-sequence/confirm",
            encode(company_id)
        ))
        .json(params)?;
        self.transport.request_json(&spec).await
    }
}
