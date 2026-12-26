//! CNPJ lookup types.

use serde::{Deserialize, Serialize};

/// A postal address as the registry returns it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostalAddress {
    /// City.
    pub city: String,
    /// Complement, when there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub complement: Option<String>,
    /// District (bairro).
    pub district: String,
    /// Street number.
    pub number: String,
    /// State (UF, 2 letters).
    pub state: String,
    /// Street.
    pub street: String,
    /// CEP.
    pub zip: String,
}

/// Registration data of a CNPJ (`GET /cnpj/{cnpj}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CnpjProfile {
    /// Whether the company is active.
    pub active: bool,
    /// Registered address.
    pub address: PostalAddress,
    /// Registered legal name (razão social).
    pub legal_name: String,
    /// Whether the company is a MEI, when known.
    #[serde(default)]
    pub mei: Option<bool>,
    /// IBGE municipality code, when known.
    #[serde(default)]
    pub municipality_code: Option<String>,
    /// Whether the company is in Simples Nacional, when known.
    #[serde(default)]
    pub simples: Option<bool>,
    /// Registration situation (for example `ATIVA`).
    pub situation: String,
    /// Trade name (nome fantasia); empty when there is none.
    #[serde(default)]
    pub trade_name: String,
    /// Main activity (CNAE, 7 digits).
    #[serde(default)]
    pub cnae: Option<CnaeActivity>,
    /// Secondary activities.
    #[serde(default)]
    pub secondary_cnaes: Vec<CnaeActivity>,
    /// Default service code (cTribNac) that fits the main activity. Only a
    /// suggestion: confirm it before using it. `None` when no code is a sure
    /// match.
    #[serde(default)]
    pub suggested_service_code: Option<CnaeActivity>,
    /// Date the CNPJ opened (`YYYY-MM-DD`), when the registry says.
    #[serde(default)]
    pub opening_date: Option<String>,
}

/// An activity (CNAE) or a service code: a code and its description.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CnaeActivity {
    /// The code.
    pub code: String,
    /// What it is.
    pub description: String,
}
