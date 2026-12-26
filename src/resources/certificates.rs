//! Digital certificates resource: 3 company ops and 4 office ops.

use reqwest::multipart::{Form, Part};

use crate::error::CorvoError;
use crate::resources::companies::encode;
use crate::transport::{push_query, RequestSpec, Unwrap};
use crate::types::certificate::{
    Certificate, CertificateUploadParams, ProxyCertificate, ReplacedProxyCertificate,
};
use crate::types::common::Paginated;

/// Certificates resource, obtained via
/// [`Corvo::certificates()`](crate::Corvo::certificates).
pub struct Certificates<'c> {
    pub(crate) transport: &'c crate::transport::Transport,
}

impl<'c> Certificates<'c> {
    pub(crate) fn new(transport: &'c crate::transport::Transport) -> Self {
        Self { transport }
    }

    /// Upload a PKCS#12 (`.p12`) certificate (`POST /companies/:id/certificates`).
    ///
    /// The multipart body is built for you: file part plus `password`.
    pub async fn upload(
        &self,
        company_id: &str,
        params: &CertificateUploadParams,
    ) -> Result<Certificate, CorvoError> {
        let path = format!("/companies/{}/certificates", encode(company_id));
        let spec = upload_spec(&path, params);
        self.transport.request_json(&spec).await
    }

    /// List a company's certificates (`GET /companies/:id/certificates`).
    pub async fn list(
        &self,
        company_id: &str,
        limit: Option<u16>,
        cursor: Option<&str>,
    ) -> Result<Paginated<Certificate>, CorvoError> {
        let mut query = Vec::new();
        push_query(&mut query, "limit", limit.map(|l| l.to_string()));
        push_query(&mut query, "cursor", cursor.map(str::to_owned));
        self.transport
            .list_page(
                &format!("/companies/{}/certificates", encode(company_id)),
                &query,
                Unwrap::None,
            )
            .await
    }

    /// Delete a certificate
    /// (`DELETE /companies/:id/certificates/:cert_id`). A `204` maps to `Ok(())`.
    pub async fn remove(&self, company_id: &str, cert_id: &str) -> Result<(), CorvoError> {
        let spec = RequestSpec::delete(&format!(
            "/companies/{}/certificates/{}",
            encode(company_id),
            encode(cert_id)
        ));
        self.transport
            .request_json::<serde::de::IgnoredAny>(&spec)
            .await
            .map(|_| ())
    }

    /// The office (proxy) certificates of the workspace
    /// (`GET /certificates`).
    pub async fn list_office(
        &self,
        limit: Option<u16>,
        cursor: Option<&str>,
    ) -> Result<Paginated<ProxyCertificate>, CorvoError> {
        let mut query = Vec::new();
        push_query(&mut query, "limit", limit.map(|l| l.to_string()));
        push_query(&mut query, "cursor", cursor.map(str::to_owned));
        self.transport
            .list_page("/certificates", &query, Unwrap::None)
            .await
    }

    /// Upload the accountant's A1 certificate, not tied to one company
    /// (`POST /certificates`). Needs the office mode on.
    pub async fn upload_office(
        &self,
        params: &CertificateUploadParams,
    ) -> Result<ProxyCertificate, CorvoError> {
        let spec = upload_spec("/certificates", params);
        self.transport.request_json(&spec).await
    }

    /// Replace an office certificate: every company that uses it moves to the
    /// new one (`POST /certificates/:id/replace`).
    pub async fn replace_office(
        &self,
        id: &str,
        params: &CertificateUploadParams,
    ) -> Result<ReplacedProxyCertificate, CorvoError> {
        let spec = upload_spec(&format!("/certificates/{}/replace", encode(id)), params);
        self.transport.request_json(&spec).await
    }

    /// Remove an office certificate (`DELETE /certificates/:id`). Fails with
    /// `ERROR_CERTIFICATE_IN_USE` while a company still issues with it.
    pub async fn remove_office(&self, id: &str) -> Result<(), CorvoError> {
        let spec = RequestSpec::delete(&format!("/certificates/{}", encode(id)));
        self.transport.request_unit(&spec).await
    }
}

/// The multipart upload of a PKCS#12 file and its password.
fn upload_spec(path: &str, params: &CertificateUploadParams) -> RequestSpec {
    let file_name = params
        .file_name
        .clone()
        .unwrap_or_else(|| "certificate.p12".to_owned());
    let file_bytes = params.file.clone();
    let password = params.password.clone();
    RequestSpec::post(path).form(move || {
        let part = Part::bytes(file_bytes.clone())
            .file_name(file_name.clone())
            .mime_str("application/x-pkcs12")
            .expect("valid x-pkcs12 mime");
        Form::new()
            .part("file", part)
            .text("password", password.clone())
    })
}
