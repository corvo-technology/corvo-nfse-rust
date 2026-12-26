//! Digital certificate (e-CNPJ A1) types.

use serde::{Deserialize, Serialize};

use crate::types::common::{empty_as_null, null_as_empty};

/// A stored PKCS#12 certificate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Certificate {
    /// Unique id.
    pub id: String,
    /// Company the certificate belongs to. Empty for an office certificate
    /// (`null` on the wire), which is shared by several companies.
    #[serde(
        default,
        deserialize_with = "null_as_empty",
        serialize_with = "empty_as_null"
    )]
    pub company_id: String,
    /// Certificate serial number.
    pub serial_number: String,
    /// Issuing authority.
    pub issuer: String,
    /// Subject (holder) distinguished name.
    pub subject: String,
    /// Certificate fingerprint.
    pub fingerprint: String,
    /// Validity start (RFC 3339).
    pub valid_from: String,
    /// Validity end (RFC 3339).
    pub valid_until: String,
    /// Lifecycle status.
    pub status: String,
    /// Creation timestamp (RFC 3339).
    pub created_at: String,
    /// `company` (own certificate of the company) or `proxy` (office
    /// certificate).
    #[serde(default)]
    pub purpose: Option<String>,
}

/// Input for uploading a PKCS#12 certificate.
///
/// Build this with [`CertificateUploadParams::new`], which infers the file name
/// from the bytes' origin. The SDK sends it as `multipart/form-data`; you never
/// touch the multipart encoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CertificateUploadParams {
    /// Raw `.p12`/`.pfx` bytes (max 50 KiB).
    pub file: Vec<u8>,
    /// File name reported to the server; defaults to `certificate.p12`.
    pub file_name: Option<String>,
    /// Password protecting the PKCS#12 bundle.
    pub password: String,
}

impl CertificateUploadParams {
    /// Create upload params from raw `.p12` bytes and the bundle password.
    pub fn new(file: impl Into<Vec<u8>>, password: impl Into<String>) -> Self {
        Self {
            file: file.into(),
            file_name: None,
            password: password.into(),
        }
    }

    /// Override the reported file name.
    pub fn file_name(mut self, name: impl Into<String>) -> Self {
        self.file_name = Some(name.into());
        self
    }
}

/// An office (proxy) certificate: the accountant's e-CPF or e-CNPJ that several
/// companies issue with. Never carries the CPF or CNPJ of the holder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyCertificate {
    /// Unique id.
    pub id: String,
    /// Always `proxy`.
    pub purpose: String,
    /// `active`, `expired` or `revoked`.
    pub status: String,
    /// Certificate serial number.
    pub serial_number: String,
    /// Issuing authority.
    pub issuer: String,
    /// Validity start (RFC 3339).
    pub valid_from: String,
    /// Validity end (RFC 3339).
    pub valid_until: String,
    /// Name of the holder.
    pub holder_name: String,
    /// `cpf`, `cnpj` or `unknown`.
    pub holder_kind: String,
    /// How many companies issue with it.
    pub companies_count: i64,
    /// Creation timestamp (RFC 3339).
    pub created_at: String,
}

/// Answer of [`Certificates::replace_office`](crate::Certificates::replace_office).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplacedProxyCertificate {
    /// The new certificate.
    #[serde(flatten)]
    pub certificate: ProxyCertificate,
    /// How many companies moved to it.
    pub moved_companies: i64,
    /// `true` when the new certificate belongs to another holder: check that
    /// the power of attorney also covers it.
    pub holder_changed: bool,
}
