//! Saved customer types.

use serde::{Deserialize, Serialize};

use crate::types::common::{empty_as_null, null_as_empty};

/// Address of a saved customer, the one that fills the NF-e recipient (CEP
/// with 8 digits).
pub type CustomerAddress = crate::types::nfe::NfeAddress;

/// A customer saved from a previous invoice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedCustomer {
    /// CPF or CNPJ (which may have letters), without punctuation. Empty for a
    /// customer abroad (`null` on the wire): use `id` and `foreign`.
    #[serde(
        default,
        deserialize_with = "null_as_empty",
        serialize_with = "empty_as_null"
    )]
    pub tax_id: String,
    /// Name.
    pub name: String,
    /// E-mail, when known.
    pub email: Option<String>,
    /// Address used to fill the NF-e recipient.
    #[serde(default)]
    pub address: Option<CustomerAddress>,
    /// 1 ICMS contributor, 2 exempt, 9 non-contributor.
    #[serde(rename = "indIeDest", default)]
    pub ind_ie_dest: Option<u8>,
    /// State registration (IE).
    #[serde(default)]
    pub state_registration: Option<String>,
    /// When it was last used on an invoice (RFC 3339).
    pub last_used_at: String,
    /// Creation timestamp (RFC 3339).
    pub created_at: String,
    /// Last update timestamp (RFC 3339).
    pub updated_at: String,
    /// Identifier of the saved customer: use it instead of the CPF/CNPJ for a
    /// customer abroad.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Data of a customer abroad.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foreign: Option<SavedForeignCustomer>,
}

/// Filters for [`Customers::search`](crate::Customers::search). The cursor is
/// the offset of the next page: pass it back untouched.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CustomerSearchParams {
    /// Part of the name or e-mail, or the start of the CPF, CNPJ or NIF (up to
    /// 100 characters).
    pub search: Option<String>,
    /// Page size (1–1000, default 50).
    pub limit: Option<u16>,
    /// Opaque cursor from a previous page.
    pub cursor: Option<String>,
}

/// Correction of a saved customer. Only provided fields change.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomerUpdateParams {
    /// New name (up to 300 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New e-mail; `Some(None)` clears it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<Option<String>>,
    /// New NF-e address; `Some(None)` removes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<Option<CustomerAddress>>,
    /// 1 contributor, 2 exempt, 9 non-contributor; `Some(None)` removes it.
    #[serde(rename = "indIeDest", default, skip_serializing_if = "Option::is_none")]
    pub ind_ie_dest: Option<Option<u8>>,
    /// State registration (IE, up to 20 characters); `Some(None)` removes it.
    #[serde(
        rename = "stateRegistration",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub state_registration: Option<Option<String>>,
}

/// A saved customer outside Brazil.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedForeignCustomer {
    /// ISO 3166-1 alpha-2 country, never `BR`.
    pub country: String,
    /// Tax id in that country (NIF).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    /// `exempt` or `not_required`, when there is no NIF.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_tax_id_reason: Option<String>,
    /// Postal code.
    pub postal_code: String,
    /// City.
    pub city: String,
    /// Region or state.
    pub region: String,
    /// Street.
    pub street: String,
    /// Number.
    pub number: String,
    /// District.
    pub district: String,
    /// Complement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub complement: Option<String>,
}
