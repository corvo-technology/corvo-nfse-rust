//! Marketplaces of a company (NF-e intermediary): 3 ops.

use crate::error::CorvoError;
use crate::resources::companies::encode;
use crate::transport::RequestSpec;
use crate::types::common::Deleted;
use crate::types::nfe::{NfeMarketplace, NfeMarketplaceSaveParams};

/// NF-e marketplaces resource, obtained via
/// [`Corvo::nfe_marketplaces()`](crate::Corvo::nfe_marketplaces).
pub struct NfeMarketplaces<'c> {
    pub(crate) transport: &'c crate::transport::Transport,
}

impl<'c> NfeMarketplaces<'c> {
    pub(crate) fn new(transport: &'c crate::transport::Transport) -> Self {
        Self { transport }
    }

    /// The marketplaces saved for a company
    /// (`GET /companies/:company_id/nfe-marketplaces`). Not paginated.
    pub async fn list(&self, company_id: &str) -> Result<Vec<NfeMarketplace>, CorvoError> {
        let spec = RequestSpec::get(&format!(
            "/companies/{}/nfe-marketplaces",
            encode(company_id)
        ));
        self.transport.request_json(&spec).await
    }

    /// Save a marketplace; the same CNPJ updates it, up to 30 per company
    /// (`POST /companies/:company_id/nfe-marketplaces`).
    pub async fn save(
        &self,
        company_id: &str,
        params: &NfeMarketplaceSaveParams,
    ) -> Result<NfeMarketplace, CorvoError> {
        let spec = RequestSpec::post(&format!(
            "/companies/{}/nfe-marketplaces",
            encode(company_id)
        ))
        .json(params)?;
        self.transport.request_json(&spec).await
    }

    /// Remove a marketplace; issued NF-e keep their intermediary
    /// (`DELETE /companies/:company_id/nfe-marketplaces/:marketplace_id`).
    pub async fn remove(
        &self,
        company_id: &str,
        marketplace_id: &str,
    ) -> Result<Deleted, CorvoError> {
        let spec = RequestSpec::delete(&format!(
            "/companies/{}/nfe-marketplaces/{}",
            encode(company_id),
            encode(marketplace_id)
        ));
        self.transport.request_json(&spec).await
    }
}
