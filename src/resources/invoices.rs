//! Invoices resource.

use serde::Serialize;
use serde_json::{json, Value};

use crate::error::CorvoError;
use crate::resources::companies::encode;
use crate::transport::{push_query, DownloadedFile, Paginator, RequestSpec, Unwrap};
use crate::types::common::Paginated;
use crate::types::invoice::{
    DownloadFormat, Invoice, InvoiceBatchItem, InvoiceBatchSummary, InvoiceCalculation,
    InvoiceCancelParams, InvoiceCreateParams, InvoiceCreated, InvoiceDownloadUrl,
    InvoiceEmailResult, InvoiceEvent, InvoiceListParams, InvoiceOverview, InvoiceReviewParams,
    InvoiceReviewResult, InvoiceSubstituteParams, OverviewPeriod,
};
use crate::types::nfe::{
    AnyInvoice, InvoiceEmailParams, InvoiceListAllParams, InvoiceSummary, NfceCreateParams,
    NfcePdfLayout, Nfe, NfeAccepted, NfeCreateParams, NfeCreated, NfeDocumentType, NfeEvent,
    NfeInutilization, NfeInutilizationListParams, NfeInutilizationParams, NfeListParams,
    NfeNumberGap, NfeTimelineEntry, NfeValidation, ProductCalculateParams, ProductCalculation,
};

/// Invoices resource, obtained via [`Corvo::invoices()`](crate::Corvo::invoices).
pub struct Invoices<'c> {
    pub(crate) transport: &'c crate::transport::Transport,
}

impl<'c> Invoices<'c> {
    pub(crate) fn new(transport: &'c crate::transport::Transport) -> Self {
        Self { transport }
    }

    /// Issue an invoice, or schedule one (`POST /invoices`).
    ///
    /// Answers `202`. With `options.type` `IMMEDIATE` (the default) the answer is
    /// the invoice, `queued`; with `SCHEDULE` or `RECURRING` it is the
    /// [schedule](crate::Schedule) that will issue it (see
    /// [`InvoiceCreated`]). Follow the runs with
    /// [`Schedules::list_runs`](crate::Schedules::list_runs).
    ///
    /// `idempotency_key` is sent as the `Idempotency-Key` header when provided;
    /// retries with the same key never duplicate an invoice.
    pub async fn create(
        &self,
        params: &InvoiceCreateParams,
        idempotency_key: Option<&str>,
    ) -> Result<InvoiceCreated, CorvoError> {
        let spec = RequestSpec::post("/invoices")
            .json(params)?
            .idempotency_key(idempotency_key.map(str::to_owned));
        self.transport.request_json(&spec).await
    }

    /// Replace an authorized invoice with a corrected one
    /// (`POST /invoices/:id/substitute`). Answers `202` with the new invoice.
    ///
    /// Only the reason, `service.description`, `purchase_order` and `notes` can
    /// change. `idempotency_key` is sent as the `Idempotency-Key` header.
    pub async fn substitute(
        &self,
        id: &str,
        params: &InvoiceSubstituteParams,
        idempotency_key: Option<&str>,
    ) -> Result<Invoice, CorvoError> {
        let spec = RequestSpec::post(&format!("/invoices/{}/substitute", encode(id)))
            .json(params)?
            .idempotency_key(idempotency_key.map(str::to_owned));
        self.transport.request_json(&spec).await
    }

    /// Invoice overview of the tenant and environment (`GET /invoices/overview`).
    pub async fn overview(
        &self,
        period: Option<OverviewPeriod>,
    ) -> Result<InvoiceOverview, CorvoError> {
        let mut query = Vec::new();
        push_query(&mut query, "period", period.map(|p| p.as_str().to_owned()));
        let spec = RequestSpec::get("/invoices/overview").query(query);
        self.transport.request_json(&spec).await
    }

    /// Resolve up to 100 invoices in `manual_review`: retry or discard
    /// (`POST /invoices/review`).
    pub async fn review(
        &self,
        params: &InvoiceReviewParams,
    ) -> Result<InvoiceReviewResult, CorvoError> {
        let spec = RequestSpec::post("/invoices/review").json(params)?;
        self.transport.request_json(&spec).await
    }

    /// Issue 1 to 50 invoices in one call (`POST /invoices/batches`), for one
    /// company or several.
    ///
    /// Items are checked one by one: valid ones are saved together, invalid ones
    /// come back `rejected` and are not saved. Match `results[].index` to the
    /// item you sent, fix only the rejected ones and send them again. Send an
    /// `idempotency_key` per item; the `Idempotency-Key` header is not used by
    /// this route.
    pub async fn create_batch(
        &self,
        invoices: &[InvoiceBatchItem],
    ) -> Result<InvoiceBatchSummary, CorvoError> {
        let spec = RequestSpec::post("/invoices/batches").json(&json!({ "invoices": invoices }))?;
        self.transport.request_json(&spec).await
    }

    /// Estimate the taxes of an invoice without issuing, storing or charging
    /// anything (`POST /invoices/calculate`).
    ///
    /// A fiscal gap is not an error: the result has `status == "blocked"`.
    pub async fn calculate(
        &self,
        params: &InvoiceCreateParams,
    ) -> Result<InvoiceCalculation, CorvoError> {
        // The answer is `{ data: InvoiceCalculation }`; the transport unwraps it.
        let spec = RequestSpec::post("/invoices/calculate").json(params)?;
        self.transport.request_json(&spec).await
    }

    /// Fetch one invoice (`GET /invoices/:id`).
    pub async fn get(&self, id: &str) -> Result<Invoice, CorvoError> {
        let spec = RequestSpec::get(&format!("/invoices/{}", encode(id)));
        self.transport.request_json(&spec).await
    }

    /// List invoices (`GET /invoices`).
    pub async fn list(&self, params: &InvoiceListParams) -> Result<Paginated<Invoice>, CorvoError> {
        self.transport
            .list_page("/invoices", &list_query(params), Unwrap::None)
            .await
    }

    /// Stream every invoice across pages (`GET /invoices`).
    ///
    /// The first page failure surfaces as the first `Err` from the stream.
    pub fn iterate(&self, params: &InvoiceListParams) -> Paginator<'c, Invoice> {
        Paginator::new(
            self.transport,
            "/invoices",
            list_query(params),
            Unwrap::None,
            params.cursor.clone(),
        )
    }

    /// List status events of an invoice (`GET /invoices/:id/events`).
    pub async fn events(
        &self,
        id: &str,
        limit: Option<u16>,
        cursor: Option<&str>,
    ) -> Result<Paginated<InvoiceEvent>, CorvoError> {
        let mut query = Vec::new();
        push_query(&mut query, "limit", limit.map(|l| l.to_string()));
        push_query(&mut query, "cursor", cursor.map(str::to_owned));
        self.transport
            .list_page(
                &format!("/invoices/{}/events", encode(id)),
                &query,
                Unwrap::None,
            )
            .await
    }

    /// Download the invoice PDF (`GET /invoices/:id/pdf`).
    pub async fn pdf(&self, id: &str) -> Result<DownloadedFile, CorvoError> {
        let spec = RequestSpec::get(&format!("/invoices/{}/pdf", encode(id)));
        self.transport.request_raw(&spec).await
    }

    /// Download the invoice XML (`GET /invoices/:id/xml`).
    pub async fn xml(&self, id: &str) -> Result<DownloadedFile, CorvoError> {
        let spec = RequestSpec::get(&format!("/invoices/{}/xml", encode(id)));
        self.transport.request_raw(&spec).await
    }

    /// Get a pre-signed download URL (`POST /invoices/:id/download-url`).
    pub async fn download_url(
        &self,
        id: &str,
        format: DownloadFormat,
    ) -> Result<InvoiceDownloadUrl, CorvoError> {
        let spec = RequestSpec::post(&format!("/invoices/{}/download-url", encode(id)))
            .json(&json!({ "format": format.as_str() }))?;
        self.transport.request_json(&spec).await
    }

    /// Request the invoice e-mail (`POST /invoices/:id/email`). Answers `202`.
    ///
    /// Sends to the customer's e-mail, or to `email` when given.
    pub async fn send_email(
        &self,
        id: &str,
        email: Option<&str>,
        idempotency_key: Option<&str>,
    ) -> Result<InvoiceEmailResult, CorvoError> {
        let mut spec = RequestSpec::post(&format!("/invoices/{}/email", encode(id)));
        if let Some(email) = email {
            spec = spec.json(&json!({ "email": email }))?;
        }
        let spec = spec.idempotency_key(idempotency_key.map(str::to_owned));
        self.transport.request_json(&spec).await
    }

    /// Cancel an invoice (`POST /invoices/:id/cancel`) and return it in its
    /// new state.
    ///
    /// * A `queued` invoice is cancelled right away: `status` is
    ///   [`InvoiceStatus::Cancelled`](crate::InvoiceStatus::Cancelled).
    /// * An `authorized` invoice moves to
    ///   [`InvoiceStatus::Cancelling`](crate::InvoiceStatus::Cancelling) while
    ///   the Sefin processes the cancellation event.
    /// * A `processing` invoice stays `processing` with
    ///   `cancellation_requested_at` set; it is cancelled once authorized.
    ///
    /// Follow the outcome with [`get`](Self::get) (or the
    /// `nfse.invoice.cancelled` / `nfse.invoice.cancellation_rejected`
    /// webhooks): `Cancelled` means done; back to `Authorized` with
    /// `last_error_code`/`last_error_message` set means the Sefin rejected it.
    /// Repeating the request returns the current state.
    ///
    /// Invoices in `retry_pending`, `reconciliation_required` or
    /// `manual_review` fail with [`CorvoError::Api`] status 409, code
    /// `ERROR_INVOICE_NOT_CANCELLABLE`; an invalid description fails with 422.
    ///
    /// ```no_run
    /// # async fn run(corvo: corvo_nfse::Corvo) -> Result<(), corvo_nfse::CorvoError> {
    /// use corvo_nfse::{InvoiceCancelParams, InvoiceCancellationReason, InvoiceStatus};
    ///
    /// let params = InvoiceCancelParams::new(InvoiceCancellationReason::IssueError)
    ///     .description("Issued with the wrong amount");
    /// corvo.invoices().cancel("inv_123", &params).await?;
    ///
    /// let invoice = corvo.invoices().get("inv_123").await?;
    /// if invoice.status == InvoiceStatus::Cancelled {
    ///     println!("cancelled at {:?}", invoice.cancelled_at);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn cancel(
        &self,
        id: &str,
        params: &InvoiceCancelParams,
    ) -> Result<Invoice, CorvoError> {
        let spec = RequestSpec::post(&format!("/invoices/{}/cancel", encode(id))).json(params)?;
        self.transport.request_json(&spec).await
    }

    /// Fetch one note of any type (`GET /invoices/:id`): the NFS-e, NF-e or
    /// NFC-e, told apart by `type`.
    ///
    /// [`get`](Self::get) is for an NFS-e only; it fails to parse an NF-e.
    pub async fn get_any(&self, id: &str) -> Result<AnyInvoice, CorvoError> {
        let spec = RequestSpec::get(&format!("/invoices/{}", encode(id)));
        self.transport.request_json(&spec).await
    }

    /// Find a note by your own reference, the `externalId` you sent when
    /// issuing (`GET /invoices/external/:externalId`).
    ///
    /// The match is exact and searches every type. When none has it the answer
    /// is 404; when more than one has it, 409 `EXTERNAL_ID_AMBIGUOUS`
    /// (read the one you want with [`get_any`](Self::get_any)).
    pub async fn get_by_external_id(&self, external_id: &str) -> Result<AnyInvoice, CorvoError> {
        let spec = RequestSpec::get(&format!("/invoices/external/{}", encode(external_id)));
        self.transport.request_json(&spec).await
    }

    /// Issue an NF-e (`POST /invoices` with `type: "nfe"`).
    ///
    /// Send an `idempotency_key`: the API requires it for an NF-e. Answers
    /// `202` with the note `queued`, or `200` with `replayed: true` when the
    /// key was already used. With `options.type` `SCHEDULE` or `RECURRING` it
    /// creates a schedule. The result comes by webhook (`nfe.document.*`) or
    /// [`get_any`](Self::get_any). The NF-e only runs in test mode for now.
    pub async fn create_nfe(
        &self,
        params: &NfeCreateParams,
        idempotency_key: Option<&str>,
    ) -> Result<NfeCreated, CorvoError> {
        let spec = RequestSpec::post("/invoices")
            .json(&typed_body(params, NfeDocumentType::Nfe)?)?
            .idempotency_key(idempotency_key.map(str::to_owned));
        self.transport.request_json(&spec).await
    }

    /// Issue an NFC-e (`POST /invoices` with `type: "nfce"`).
    ///
    /// Same rules as [`create_nfe`](Self::create_nfe). With
    /// `contingency: Offline` the answer is `201` at once
    /// ([`NfeCreated::Offline`]).
    pub async fn create_nfce(
        &self,
        params: &NfceCreateParams,
        idempotency_key: Option<&str>,
    ) -> Result<NfeCreated, CorvoError> {
        let spec = RequestSpec::post("/invoices")
            .json(&typed_body(params, NfeDocumentType::Nfce)?)?
            .idempotency_key(idempotency_key.map(str::to_owned));
        self.transport.request_json(&spec).await
    }

    /// Dry-run of [`create_nfe`](Self::create_nfe) (`POST /invoices/validate`):
    /// runs the company checks, every validator and the official XSD. Nothing
    /// is saved, no credit is used and the SEFAZ is not called. A problem is a
    /// 422 with all the issues in `details`.
    pub async fn validate_nfe(
        &self,
        params: &NfeCreateParams,
        include_xml: bool,
    ) -> Result<NfeValidation, CorvoError> {
        self.validate(&typed_body(params, NfeDocumentType::Nfe)?, include_xml)
            .await
    }

    /// Dry-run of [`create_nfce`](Self::create_nfce) (`POST /invoices/validate`).
    pub async fn validate_nfce(
        &self,
        params: &NfceCreateParams,
        include_xml: bool,
    ) -> Result<NfeValidation, CorvoError> {
        self.validate(&typed_body(params, NfeDocumentType::Nfce)?, include_xml)
            .await
    }

    async fn validate(&self, body: &Value, include_xml: bool) -> Result<NfeValidation, CorvoError> {
        let mut query = Vec::new();
        if include_xml {
            query.push(("includeXml".to_owned(), "true".to_owned()));
        }
        let spec = RequestSpec::post("/invoices/validate")
            .query(query)
            .json(body)?;
        self.transport.request_json(&spec).await
    }

    /// Preview the taxes of an NF-e or NFC-e (`POST /invoices/calculate` with
    /// `type: "nfe"` or `"nfce"`). Nothing is stored or charged.
    ///
    /// [`calculate`](Self::calculate) is the NFS-e estimate.
    pub async fn calculate_product(
        &self,
        params: &ProductCalculateParams,
    ) -> Result<ProductCalculation, CorvoError> {
        let spec = RequestSpec::post("/invoices/calculate").json(params)?;
        self.transport.request_json(&spec).await
    }

    /// Fix a `rejected` NF-e and send it again (`PUT /invoices/:id`): it keeps
    /// the number and draws a new key. Answers `202` (`queued`), or `200` with
    /// `replayed: true` for the same body.
    pub async fn resubmit_nfe(
        &self,
        id: &str,
        params: &NfeCreateParams,
        idempotency_key: Option<&str>,
    ) -> Result<NfeAccepted, CorvoError> {
        let spec = RequestSpec::put(&format!("/invoices/{}", encode(id)))
            .json(&typed_body(params, NfeDocumentType::Nfe)?)?
            .idempotency_key(idempotency_key.map(str::to_owned));
        self.transport.request_json(&spec).await
    }

    /// Fix a rejected NFC-e and send it again (`PUT /invoices/:id`). An off-line
    /// NFC-e only accepts changes to the description, barcode, NCM, CEST, unit
    /// and `additionalInfo`.
    pub async fn resubmit_nfce(
        &self,
        id: &str,
        params: &NfceCreateParams,
        idempotency_key: Option<&str>,
    ) -> Result<NfeAccepted, CorvoError> {
        let spec = RequestSpec::put(&format!("/invoices/{}", encode(id)))
            .json(&typed_body(params, NfeDocumentType::Nfce)?)?
            .idempotency_key(idempotency_key.map(str::to_owned));
        self.transport.request_json(&spec).await
    }

    /// List NF-e or NFC-e (`GET /invoices?type=nfe|nfce`).
    pub async fn list_nfe(&self, params: &NfeListParams) -> Result<Paginated<Nfe>, CorvoError> {
        self.transport
            .list_page("/invoices", &nfe_list_query(params), Unwrap::None)
            .await
    }

    /// Stream every NF-e or NFC-e across pages.
    pub fn iterate_nfe(&self, params: &NfeListParams) -> Paginator<'c, Nfe> {
        Paginator::new(
            self.transport,
            "/invoices",
            nfe_list_query(params),
            Unwrap::None,
            params.cursor.clone(),
        )
    }

    /// List the notes of every type in one short shape
    /// (`GET /invoices?type=all`).
    pub async fn list_all(
        &self,
        params: &InvoiceListAllParams,
    ) -> Result<Paginated<InvoiceSummary>, CorvoError> {
        self.transport
            .list_page("/invoices", &all_list_query(params), Unwrap::None)
            .await
    }

    /// Stream every note of every type across pages.
    pub fn iterate_all(&self, params: &InvoiceListAllParams) -> Paginator<'c, InvoiceSummary> {
        Paginator::new(
            self.transport,
            "/invoices",
            all_list_query(params),
            Unwrap::None,
            params.cursor.clone(),
        )
    }

    /// The timeline of an NF-e or NFC-e: its states, cancellations and
    /// correction letters (`GET /invoices/:id/events`). Not paginated.
    pub async fn nfe_timeline(&self, id: &str) -> Result<Vec<NfeTimelineEntry>, CorvoError> {
        let spec = RequestSpec::get(&format!("/invoices/{}/events", encode(id)));
        self.transport.request_json(&spec).await
    }

    /// Cancel an NF-e or NFC-e (`POST /invoices/:id/cancel`).
    ///
    /// Only for a note in `authorized`. `justification` has 15 to 255
    /// characters. Answers `202` with the note in `cancelling`; the SEFAZ answer
    /// comes by webhook (`nfe.document.cancelled` or
    /// `nfe.document.cancellation_rejected`). The credit is not given back. An
    /// NFC-e can be cancelled for a short time after the authorization
    /// (30 minutes in SP).
    pub async fn cancel_nfe(&self, id: &str, justification: &str) -> Result<Nfe, CorvoError> {
        let spec = RequestSpec::post(&format!("/invoices/{}/cancel", encode(id)))
            .json(&json!({ "justification": justification }))?;
        self.transport.request_json(&spec).await
    }

    /// Send a correction letter (CC-e) of an authorized NF-e
    /// (`POST /invoices/:id/corrections`). Answers `202` with the event in
    /// `pending`.
    ///
    /// `correction` has 15 to 1000 characters and cannot change values, taxes,
    /// the parties or the dates. Up to 20 letters per note. An NFC-e has no
    /// correction letter (422 `INVOICE_OPERATION_NOT_SUPPORTED`).
    pub async fn correct(&self, id: &str, correction: &str) -> Result<NfeEvent, CorvoError> {
        let spec = RequestSpec::post(&format!("/invoices/{}/corrections", encode(id)))
            .json(&json!({ "correction": correction }))?;
        self.transport.request_json(&spec).await
    }

    /// Discard a `rejected` NF-e (`POST /invoices/:id/discard`). The number it
    /// used stays burned: close the gap with [`inutilize`](Self::inutilize).
    pub async fn discard(&self, id: &str) -> Result<Nfe, CorvoError> {
        let spec = RequestSpec::post(&format!("/invoices/{}/discard", encode(id)));
        self.transport.request_json(&spec).await
    }

    /// Ask the SEFAZ what it has for an NF-e in `reconciliation_required` or
    /// `manual_review` and adopt it (`POST /invoices/:id/sync`).
    pub async fn sync(&self, id: &str) -> Result<Nfe, CorvoError> {
        let spec = RequestSpec::post(&format!("/invoices/{}/sync", encode(id)));
        self.transport.request_json(&spec).await
    }

    /// Void a range of numbers that will never be used
    /// (`POST /invoices/inutilizations`). Answers `202` with the request in
    /// `pending`; the result comes by webhook (`nfe.inutilization.completed` or
    /// `nfe.inutilization.rejected`). It cannot be undone.
    pub async fn inutilize(
        &self,
        params: &NfeInutilizationParams,
        idempotency_key: Option<&str>,
    ) -> Result<NfeInutilization, CorvoError> {
        let spec = RequestSpec::post("/invoices/inutilizations")
            .json(params)?
            .idempotency_key(idempotency_key.map(str::to_owned));
        self.transport.request_json(&spec).await
    }

    /// List the inutilization requests (`GET /invoices/inutilizations`).
    pub async fn list_inutilizations(
        &self,
        params: &NfeInutilizationListParams,
    ) -> Result<Paginated<NfeInutilization>, CorvoError> {
        self.transport
            .list_page(
                "/invoices/inutilizations",
                &inutilization_query(params),
                Unwrap::None,
            )
            .await
    }

    /// Stream every inutilization request across pages.
    pub fn iterate_inutilizations(
        &self,
        params: &NfeInutilizationListParams,
    ) -> Paginator<'c, NfeInutilization> {
        Paginator::new(
            self.transport,
            "/invoices/inutilizations",
            inutilization_query(params),
            Unwrap::None,
            params.cursor.clone(),
        )
    }

    /// The numbers that no NF-e holds and no inutilization covers, in runs per
    /// company and series (`GET /invoices/number-gaps`). Computed when asked.
    pub async fn number_gaps(
        &self,
        document_type: NfeDocumentType,
        company_id: Option<&str>,
    ) -> Result<Vec<NfeNumberGap>, CorvoError> {
        let mut query = vec![("type".to_owned(), document_type.as_str().to_owned())];
        push_query(&mut query, "companyId", company_id.map(str::to_owned));
        let spec = RequestSpec::get("/invoices/number-gaps").query(query);
        self.transport.request_json(&spec).await
    }

    /// Request the invoice e-mail with all the options
    /// (`POST /invoices/:id/email`): another destination and/or a new download
    /// link. Answers `202`.
    pub async fn send_email_with(
        &self,
        id: &str,
        params: &InvoiceEmailParams,
        idempotency_key: Option<&str>,
    ) -> Result<InvoiceEmailResult, CorvoError> {
        let spec = RequestSpec::post(&format!("/invoices/{}/email", encode(id)))
            .json(params)?
            .idempotency_key(idempotency_key.map(str::to_owned));
        self.transport.request_json(&spec).await
    }

    /// Download the DANFCE of an NFC-e in the paper you choose
    /// (`GET /invoices/:id/pdf?layout=80mm|a4`).
    pub async fn pdf_with_layout(
        &self,
        id: &str,
        layout: NfcePdfLayout,
    ) -> Result<DownloadedFile, CorvoError> {
        let spec = RequestSpec::get(&format!("/invoices/{}/pdf", encode(id)))
            .query(vec![("layout".to_owned(), layout.as_str().to_owned())]);
        self.transport.request_raw(&spec).await
    }
}

fn list_query(params: &InvoiceListParams) -> Vec<(String, String)> {
    let mut query = Vec::new();
    push_query(&mut query, "companyId", params.company_id.clone());
    push_query(
        &mut query,
        "status",
        params.status.map(|s| s.as_str().to_owned()),
    );
    push_query(&mut query, "from", params.from.clone());
    push_query(&mut query, "to", params.to.clone());
    push_query(&mut query, "externalId", params.external_id.clone());
    push_query(&mut query, "customerTaxId", params.customer_tax_id.clone());
    push_query(
        &mut query,
        "origin",
        params.origin.map(|o| o.as_str().to_owned()),
    );
    push_query(&mut query, "limit", params.limit.map(|l| l.to_string()));
    push_query(&mut query, "cursor", params.cursor.clone());
    query
}

fn nfe_list_query(params: &NfeListParams) -> Vec<(String, String)> {
    let mut query = vec![("type".to_owned(), params.document_type.as_str().to_owned())];
    push_query(&mut query, "companyId", params.company_id.clone());
    push_query(
        &mut query,
        "status",
        params.status.map(|s| s.as_str().to_owned()),
    );
    push_query(&mut query, "externalId", params.external_id.clone());
    push_query(&mut query, "limit", params.limit.map(|l| l.to_string()));
    push_query(&mut query, "cursor", params.cursor.clone());
    query
}

fn all_list_query(params: &InvoiceListAllParams) -> Vec<(String, String)> {
    let mut query = vec![("type".to_owned(), "all".to_owned())];
    push_query(&mut query, "companyId", params.company_id.clone());
    push_query(&mut query, "status", params.status.clone());
    push_query(&mut query, "externalId", params.external_id.clone());
    push_query(
        &mut query,
        "origin",
        params.origin.map(|o| o.as_str().to_owned()),
    );
    push_query(&mut query, "from", params.from.clone());
    push_query(&mut query, "to", params.to.clone());
    push_query(&mut query, "limit", params.limit.map(|l| l.to_string()));
    push_query(&mut query, "cursor", params.cursor.clone());
    query
}

fn inutilization_query(params: &NfeInutilizationListParams) -> Vec<(String, String)> {
    let mut query = vec![("type".to_owned(), params.document_type.as_str().to_owned())];
    push_query(&mut query, "companyId", params.company_id.clone());
    push_query(
        &mut query,
        "status",
        params.status.map(|s| s.as_str().to_owned()),
    );
    push_query(&mut query, "limit", params.limit.map(|l| l.to_string()));
    push_query(&mut query, "cursor", params.cursor.clone());
    query
}

/// The wire body of an NF-e or NFC-e: the params plus the `type` that tells
/// them from an NFS-e.
fn typed_body<T: Serialize>(params: &T, kind: NfeDocumentType) -> Result<Value, CorvoError> {
    let mut body = serde_json::to_value(params)
        .map_err(|e| CorvoError::Config(format!("failed to serialize request body: {e}")))?;
    if let Value::Object(map) = &mut body {
        map.insert("type".to_owned(), json!(kind.as_str()));
    }
    Ok(body)
}
