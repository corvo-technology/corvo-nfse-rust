//! Favorite service types.

use serde::{Deserialize, Serialize};

/// A favorite service saved for a company.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceFavorite {
    /// Unique id.
    pub id: String,
    /// Owning tenant id.
    pub tenant_id: String,
    /// Company it belongs to.
    pub company_id: String,
    /// Short name (up to 80 characters).
    pub label: String,
    /// National service code (6 digits).
    pub service_code: String,
    /// Service description.
    pub description: String,
    /// Usual amount in centavos.
    pub amount_cents: Option<i64>,
    /// IBGE municipality code.
    pub municipality_code: Option<String>,
    /// Creation timestamp (RFC 3339).
    pub created_at: String,
}

/// Parameters for saving a favorite service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceFavoriteCreateParams {
    /// Short name (1 to 80 characters).
    pub label: String,
    /// National service code (6 digits).
    pub service_code: String,
    /// Service description (1 to 2000 characters).
    pub description: String,
    /// Usual amount in centavos (at least 1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount_cents: Option<i64>,
    /// IBGE municipality code (7 digits).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub municipality_code: Option<String>,
}

/// A product saved for a company: it fills the items of the NF-e and NFC-e.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductFavorite {
    /// Unique id.
    pub id: String,
    /// Owning tenant id.
    pub tenant_id: String,
    /// Company it belongs to.
    pub company_id: String,
    /// Short name.
    pub label: String,
    /// Product name (up to 120 characters).
    pub description: String,
    /// Your own code.
    pub code: Option<String>,
    /// Barcode.
    pub gtin: Option<String>,
    /// NCM, 8 digits.
    pub ncm: Option<String>,
    /// CEST.
    pub cest: Option<String>,
    /// CFOP.
    pub cfop: Option<String>,
    /// Unit.
    pub unit: Option<String>,
    /// Price of one unit, in reais.
    pub unit_price: Option<f64>,
    /// CSOSN (`102`, `101`, `400` or `500`); `None` follows the company.
    pub csosn: Option<String>,
    /// Origin of the goods, 0 to 8.
    pub origin: Option<i64>,
    /// Creation timestamp (RFC 3339).
    pub created_at: String,
}

/// Parameters for saving a product (`kind: "product"`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductFavoriteCreateParams {
    /// Product name (up to 120 characters).
    pub description: String,
    /// NCM, 8 digits.
    pub ncm: String,
    /// Price of one unit, in reais.
    pub unit_price: f64,
    /// Short name; the description when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Your own product code (up to 60 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Barcode, 8 to 14 digits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gtin: Option<String>,
    /// CEST, 7 digits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cest: Option<String>,
    /// CFOP, 4 digits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cfop: Option<String>,
    /// Unit (up to 6 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// CSOSN: `102`, `101`, `400` or `500`. Leave out to follow the company.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub csosn: Option<crate::types::nfe::Csosn>,
    /// Origin of the goods, 0 to 8.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<u8>,
}
