//! Yearly revenue limit of a MEI company.

use serde::{Deserialize, Serialize};

/// Where the revenue of the year came from, in reais.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MeiRevenue {
    /// Sum of the three sources.
    pub total: f64,
    /// NFS-e, NF-e and NFC-e issued by Corvo.
    pub corvo: f64,
    /// NFS-e issued elsewhere that the national portal shows.
    pub portal: f64,
    /// What you typed as billed outside Corvo.
    pub manual: f64,
}

/// How much of the yearly MEI limit a company used. When `applicable` is
/// `false` (the company is not MEI) only `year` comes with it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeiLimit {
    /// Whether the current fiscal profile is MEI.
    pub applicable: bool,
    /// Calendar year.
    pub year: i32,
    /// Yearly limit in reais.
    #[serde(default)]
    pub limit: Option<f64>,
    /// Up to this value (20% above the limit) the excess is taxed; above it
    /// the exclusion is retroactive.
    #[serde(default)]
    pub tolerance_limit: Option<f64>,
    /// Still available up to the limit.
    #[serde(default)]
    pub remaining: Option<f64>,
    /// Percent of the limit used.
    #[serde(default)]
    pub percent_used: Option<f64>,
    /// `true` in the year the company opened.
    #[serde(default)]
    pub proportional: Option<bool>,
    /// Date the CNPJ opened.
    #[serde(default)]
    pub opening_date: Option<String>,
    /// Revenue of the year.
    #[serde(default)]
    pub revenue: Option<MeiRevenue>,
    /// `ok`, `near`, `exceeded` or `tolerance_exceeded`.
    #[serde(default)]
    pub status: Option<String>,
    /// Notice about what is not counted.
    #[serde(default)]
    pub note: Option<String>,
}

/// Warning of a note that passes the yearly MEI limit. The note is issued all
/// the same.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeiLimitWarning {
    /// `MEI_LIMIT_EXCEEDED` or `MEI_LIMIT_TOLERANCE_EXCEEDED`.
    pub code: String,
    /// Message with the amounts.
    pub message: String,
}
