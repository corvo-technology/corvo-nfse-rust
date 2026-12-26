//! Shared wire types: pagination envelopes.

use serde::{Deserialize, Serialize};

/// Issuance environment of a tenant or document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Environment {
    /// Test environment (`corvo_test_` keys).
    #[serde(rename = "test")]
    Test,
    /// Production environment (`corvo_live_` keys).
    #[serde(rename = "live")]
    Live,
}

impl Environment {
    /// The exact string the API expects on the wire.
    pub fn as_str(&self) -> &'static str {
        match self {
            Environment::Test => "test",
            Environment::Live => "live",
        }
    }
}

/// Cursor pagination metadata returned alongside every list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pagination {
    /// Page size that was applied (1–1000, default 50).
    pub limit: u16,
    /// Whether more pages exist after this one.
    pub has_more: bool,
    /// Opaque cursor for the next page; `None` when `has_more` is `false`.
    pub next_cursor: Option<String>,
}

/// A single page of results: the items plus their pagination metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Paginated<T> {
    /// The items in this page.
    pub data: Vec<T>,
    /// Pagination metadata for the page.
    pub pagination: Pagination,
}

/// Answer of the delete routes that return `{ deleted: true }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deleted {
    /// Always `true`.
    pub deleted: bool,
}

/// Reads a `null` text as empty, for fields that are `String` in this SDK and
/// became nullable in the contract.
pub(crate) fn null_as_empty<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(Option::<String>::deserialize(deserializer)?.unwrap_or_default())
}

/// Writes an empty text back as `null` (the reverse of [`null_as_empty`]).
pub(crate) fn empty_as_null<S>(value: &str, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    if value.is_empty() {
        serializer.serialize_none()
    } else {
        serializer.serialize_str(value)
    }
}
