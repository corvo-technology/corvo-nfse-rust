//! Favorite services and products of a company: 3 ops.

use crate::error::CorvoError;
use crate::resources::companies::encode;
use crate::transport::push_query;
use crate::transport::RequestSpec;
use crate::types::common::Deleted;
use crate::types::service_favorite::{
    ProductFavorite, ProductFavoriteCreateParams, ServiceFavorite, ServiceFavoriteCreateParams,
};
use serde_json::Value;

/// Favorite services resource, obtained via
/// [`Corvo::service_favorites()`](crate::Corvo::service_favorites).
pub struct ServiceFavorites<'c> {
    pub(crate) transport: &'c crate::transport::Transport,
}

impl<'c> ServiceFavorites<'c> {
    pub(crate) fn new(transport: &'c crate::transport::Transport) -> Self {
        Self { transport }
    }

    /// List the favorite services of a company
    /// (`GET /companies/:company_id/service-favorites`).
    pub async fn list(&self, company_id: &str) -> Result<Vec<ServiceFavorite>, CorvoError> {
        let spec = RequestSpec::get(&format!(
            "/companies/{}/service-favorites",
            encode(company_id)
        ));
        self.transport.request_json(&spec).await
    }

    /// Save a favorite service (`POST /companies/:company_id/service-favorites`).
    pub async fn create(
        &self,
        company_id: &str,
        params: &ServiceFavoriteCreateParams,
    ) -> Result<ServiceFavorite, CorvoError> {
        let spec = RequestSpec::post(&format!(
            "/companies/{}/service-favorites",
            encode(company_id)
        ))
        .json(params)?;
        self.transport.request_json(&spec).await
    }

    /// List the products saved for a company
    /// (`GET /companies/:company_id/service-favorites?kind=product`).
    pub async fn list_products(
        &self,
        company_id: &str,
    ) -> Result<Vec<ProductFavorite>, CorvoError> {
        let mut query = Vec::new();
        push_query(&mut query, "kind", Some("product"));
        let spec = RequestSpec::get(&format!(
            "/companies/{}/service-favorites",
            encode(company_id)
        ))
        .query(query);
        self.transport.request_json(&spec).await
    }

    /// Save a product for the NF-e and NFC-e
    /// (`POST /companies/:company_id/service-favorites` with `kind: "product"`).
    pub async fn create_product(
        &self,
        company_id: &str,
        params: &ProductFavoriteCreateParams,
    ) -> Result<ProductFavorite, CorvoError> {
        let mut body = serde_json::to_value(params)
            .map_err(|e| CorvoError::Config(format!("failed to serialize request body: {e}")))?;
        if let Value::Object(map) = &mut body {
            map.insert("kind".to_owned(), Value::String("product".to_owned()));
        }
        let spec = RequestSpec::post(&format!(
            "/companies/{}/service-favorites",
            encode(company_id)
        ))
        .json(&body)?;
        self.transport.request_json(&spec).await
    }

    /// Remove a favorite service or product
    /// (`DELETE /companies/:company_id/service-favorites/:favorite_id`).
    pub async fn remove(&self, company_id: &str, favorite_id: &str) -> Result<Deleted, CorvoError> {
        let spec = RequestSpec::delete(&format!(
            "/companies/{}/service-favorites/{}",
            encode(company_id),
            encode(favorite_id)
        ));
        self.transport.request_json(&spec).await
    }
}
