//! Unit tests of the operations added or changed by API contract 0.4.0 (NF-e,
//! NFC-e and the rest), with mocked HTTP: method, path, query, headers, body
//! and parsing.

use std::collections::BTreeMap;

use corvo_nfse::*;
use serde_json::{json, Value};
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "corvo_test_0123456789abcdef0123456789abcdef01234567";
const UUID: &str = "11111111-1111-4111-8111-111111111111";
const UUID2: &str = "22222222-2222-4222-8222-222222222222";
const ACCESS_KEY: &str = "35261112345678000195550010000000011000000015";

/// A mock server answering `status` with `body` on `verb path`, and a client for it.
async fn setup(verb: &str, p: &str, status: u16, body: Value) -> (MockServer, Corvo) {
    let server = MockServer::start().await;
    let template = if body.is_null() {
        ResponseTemplate::new(status)
    } else {
        ResponseTemplate::new(status).set_body_json(body)
    };
    Mock::given(method(verb))
        .and(path(p))
        .respond_with(template)
        .mount(&server)
        .await;
    let corvo = Corvo::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .build()
        .unwrap();
    (server, corvo)
}

async fn sent(server: &MockServer) -> (wiremock::Request, Value) {
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1, "exactly one request");
    let request = requests.into_iter().next().unwrap();
    let body = serde_json::from_slice(&request.body).unwrap_or(Value::Null);
    (request, body)
}

fn header(request: &wiremock::Request, name: &str) -> Option<String> {
    request
        .headers
        .get(name)
        .map(|v| v.to_str().unwrap().to_owned())
}

fn query(request: &wiremock::Request) -> BTreeMap<String, String> {
    request.url.query_pairs().into_owned().collect()
}

fn page(items: Value, next: Option<&str>) -> Value {
    json!({
        "data": items,
        "pagination": { "limit": 50, "hasMore": next.is_some(), "nextCursor": next }
    })
}

fn nfe(id: &str, kind: &str, status: &str) -> Value {
    json!({
        "type": kind, "id": id, "companyId": UUID2, "environment": "test",
        "model": if kind == "nfce" { 65 } else { 55 }, "status": status,
        "series": 1, "number": 7, "accessKey": ACCESS_KEY,
        "issuedAt": "2026-11-27T10:00:00Z", "authorizedAt": "2026-11-27T10:00:02Z",
        "protocol": "135260000000001", "cStat": "100", "xMotivo": "Autorizado o uso da NF-e",
        "natOp": "Venda de mercadoria",
        "recipient": { "taxId": "52998224725", "name": "Maria" },
        "items": [{ "nItem": 1, "description": "Camiseta" }],
        "totals": { "vProd": "100.00", "vDesc": "0.00", "vFrete": "0.00", "vSeg": "0.00",
                    "vOutro": "0.00", "vNF": "100.00" },
        "payment": { "details": [] }, "additionalInfo": null, "externalId": "pedido-9",
        "cancelReason": null, "cancelRequestedAt": null,
        "documentsReady": true, "documentsReadyAt": "2026-11-27T10:00:10Z",
        "documentsStatus": "ready", "stage": "completed",
        "emailStatus": "sent", "emailSentAt": "2026-11-27T10:00:20Z",
        "attempt": 1, "lastError": null, "nextCheckAt": null,
        "createdAt": "2026-11-27T10:00:00Z", "updatedAt": "2026-11-27T10:00:20Z",
        "qrCode": "https://www.nfce.fazenda.sp.gov.br/qrcode?p=x", "urlChave": "https://x",
        "emissionType": 1, "fiscalEvents": [event("correction")]
    })
}

fn event(kind: &str) -> Value {
    json!({
        "id": UUID, "documentId": UUID2, "type": kind,
        "tpEvento": if kind == "correction" { "110110" } else { "110111" },
        "sequence": 1, "status": "pending", "text": "Corrigir o endereco de entrega",
        "protocol": null, "cStat": null, "xMotivo": null,
        "createdAt": "2026-11-27T10:00:00Z", "updatedAt": "2026-11-27T10:00:00Z"
    })
}

fn schedule() -> Value {
    json!({
        "id": UUID, "type": "nfe", "company_id": UUID2, "kind": "once", "status": "active",
        "anchor_on": "2026-12-01", "ends_on": null, "frequency": null,
        "next_run_on": "2026-12-01", "last_run_on": null, "attempts": 0,
        "pause_reason": null, "invoice": {}, "created_at": "2026-11-27T00:00:00Z"
    })
}

fn nfse() -> Value {
    json!({
        "type": "nfse",
        "id": UUID, "companyId": UUID, "tenantId": UUID2, "environment": "test",
        "externalId": null, "idempotencyKey": null, "status": "queued",
        "documentsStatus": "pending", "emailStatus": null, "stage": "pending",
        "customerSnapshot": { "name": "Cliente" },
        "serviceSnapshot": { "code": "010101", "description": "S", "municipalityCode": "3550308" },
        "taxSnapshot": {}, "amount": 10.5, "currency": "BRL",
        "competenceDate": "2026-11-24T00:00:00.000Z",
        "dpsId": null, "dpsSeries": null, "dpsNumber": null, "accessKey": null,
        "nfseNumber": null, "fiscalProvider": "nacional", "fiscalSchemaVersion": "1.01",
        "issuedAt": null, "authorizedAt": null, "lastErrorCode": null,
        "lastErrorMessage": null, "lastErrorProvider": null, "documentsReadyAt": null,
        "lastEmailStatus": null, "lastEmailSentAt": null,
        "createdAt": "2026-11-24T00:00:00Z", "updatedAt": "2026-11-24T00:00:00Z"
    })
}

fn address() -> NfeAddress {
    NfeAddress {
        street: "Rua das Flores".into(),
        number: "20".into(),
        district: "Centro".into(),
        zip: "01310100".into(),
        city_code: "3550308".into(),
        city: "Sao Paulo".into(),
        state: "SP".into(),
        complement: None,
    }
}

fn item() -> NfeItem {
    let mut item = NfeItem::new("CAM-01", "Camiseta", "61091000", "5102", "UN", 2.0, 50.0);
    item.tax = Some(NfeItemTax {
        csosn: Some(Csosn::Csosn102),
        origin: Some(0),
        ..NfeItemTax::default()
    });
    item
}

fn nfe_params() -> NfeCreateParams {
    let recipient = NfeRecipient {
        tax_id: "52998224725".into(),
        name: "Maria".into(),
        ind_ie_dest: 9,
        address: address(),
        ..NfeRecipient::default()
    };
    let mut params = NfeCreateParams::new(
        UUID2,
        recipient,
        vec![item()],
        vec![NfePayment::new("17", 100.0)],
    );
    params.external_id = Some("pedido-9".into());
    params
}

fn nfce_params() -> NfceCreateParams {
    NfceCreateParams::new(UUID2, vec![item()], vec![NfePayment::new("01", 100.0)])
}

#[tokio::test]
async fn create_nfe_adds_the_type_and_the_idempotency_key() {
    let (server, corvo) = setup(
        "POST",
        "/v1/invoices",
        202,
        json!({ "data": { "type": "nfe", "id": UUID, "status": "queued" } }),
    )
    .await;
    let created = corvo
        .invoices()
        .create_nfe(&nfe_params(), Some("nfe-1"))
        .await
        .unwrap();
    let accepted = created.into_accepted().unwrap();
    assert_eq!(accepted.id, UUID);
    assert_eq!(accepted.status, NfeStatus::Queued);
    assert_eq!(accepted.document_type, NfeDocumentType::Nfe);
    assert_eq!(accepted.replayed, None);

    let (req, body) = sent(&server).await;
    assert_eq!(header(&req, "idempotency-key").as_deref(), Some("nfe-1"));
    assert_eq!(body["type"], "nfe");
    assert_eq!(body["companyId"], UUID2);
    assert_eq!(body["externalId"], "pedido-9");
    assert_eq!(body["recipient"]["indIeDest"], 9);
    assert_eq!(body["recipient"]["taxId"], "52998224725");
    assert_eq!(body["recipient"]["address"]["cityCode"], "3550308");
    assert_eq!(body["items"][0]["ncm"], "61091000");
    assert_eq!(body["items"][0]["cfop"], "5102");
    assert_eq!(body["items"][0]["unitPrice"], 50.0);
    assert_eq!(body["items"][0]["tax"]["csosn"], "102");
    assert_eq!(body["payments"], json!([{ "tPag": "17", "amount": 100.0 }]));
    assert!(body.get("natOp").is_none(), "unset fields are not sent");
}

#[tokio::test]
async fn create_nfe_replayed_answers_200() {
    let (_server, corvo) = setup(
        "POST",
        "/v1/invoices",
        200,
        json!({ "data": { "type": "nfe", "id": UUID, "status": "authorized", "replayed": true } }),
    )
    .await;
    let accepted = corvo
        .invoices()
        .create_nfe(&nfe_params(), Some("nfe-1"))
        .await
        .unwrap()
        .into_accepted()
        .unwrap();
    assert_eq!(accepted.replayed, Some(true));
    assert_eq!(accepted.status, NfeStatus::Authorized);
}

#[tokio::test]
async fn create_nfe_with_schedule_option_returns_a_schedule() {
    let (server, corvo) = setup("POST", "/v1/invoices", 202, json!({ "data": schedule() })).await;
    let mut params = nfe_params();
    params.competence_date = Some("2026-12-01".into());
    params.options = Some(InvoiceOptions {
        invoice_type: Some(InvoiceType::Schedule),
        ..InvoiceOptions::default()
    });
    let created = corvo
        .invoices()
        .create_nfe(&params, Some("k"))
        .await
        .unwrap();
    assert!(created.id().is_none());
    let schedule = created.into_schedule().unwrap();
    assert_eq!(schedule.document_type, Some(ScheduleDocumentType::Nfe));
    let (_req, body) = sent(&server).await;
    assert_eq!(body["options"], json!({ "type": "SCHEDULE" }));
    assert_eq!(body["competenceDate"], "2026-12-01");
}

#[tokio::test]
async fn create_nfce_offline_answers_201_with_the_signed_note() {
    let (server, corvo) = setup(
        "POST",
        "/v1/invoices",
        201,
        json!({ "data": {
            "type": "nfce", "id": UUID, "status": "contingency_pending",
            "accessKey": ACCESS_KEY, "qrCode": "https://qr", "xmlUrl": "https://x.xml",
            "pdfUrl": "https://x.pdf"
        } }),
    )
    .await;
    let mut params = nfce_params();
    params.contingency = Some(NfceContingency::Offline);
    params.ind_pres = Some(1);
    params.recipient = Some(NfceRecipient {
        tax_id: Some("52998224725".into()),
        ..NfceRecipient::default()
    });
    let offline = corvo
        .invoices()
        .create_nfce(&params, Some("nfce-1"))
        .await
        .unwrap()
        .into_offline()
        .unwrap();
    assert_eq!(offline.status, NfeStatus::ContingencyPending);
    assert_eq!(offline.access_key, ACCESS_KEY);
    assert_eq!(offline.pdf_url, "https://x.pdf");
    let (req, body) = sent(&server).await;
    assert_eq!(header(&req, "idempotency-key").as_deref(), Some("nfce-1"));
    assert_eq!(body["type"], "nfce");
    assert_eq!(body["contingency"], "offline");
    assert_eq!(body["indPres"], 1);
    assert_eq!(body["recipient"], json!({ "taxId": "52998224725" }));
}

#[tokio::test]
async fn validate_nfe_and_nfce_send_include_xml() {
    let (server, corvo) = setup(
        "POST",
        "/v1/invoices/validate",
        200,
        json!({ "data": { "valid": true, "accessKeyPreview": ACCESS_KEY, "xml": "<NFe/>" } }),
    )
    .await;
    let validation = corvo
        .invoices()
        .validate_nfe(&nfe_params(), true)
        .await
        .unwrap();
    assert!(validation.valid);
    assert_eq!(validation.access_key_preview, ACCESS_KEY);
    assert_eq!(validation.xml.as_deref(), Some("<NFe/>"));
    let (req, body) = sent(&server).await;
    assert_eq!(
        query(&req).get("includeXml").map(String::as_str),
        Some("true")
    );
    assert_eq!(body["type"], "nfe");

    let (server, corvo) = setup(
        "POST",
        "/v1/invoices/validate",
        200,
        json!({ "data": { "valid": true, "accessKeyPreview": ACCESS_KEY } }),
    )
    .await;
    let validation = corvo
        .invoices()
        .validate_nfce(&nfce_params(), false)
        .await
        .unwrap();
    assert_eq!(validation.xml, None);
    let (req, body) = sent(&server).await;
    assert!(query(&req).is_empty());
    assert_eq!(body["type"], "nfce");
}

#[tokio::test]
async fn validate_failure_keeps_every_issue() {
    let (_server, corvo) = setup(
        "POST",
        "/v1/invoices/validate",
        422,
        json!({
            "statusCode": 422, "code": "NFE_VALIDATION_FAILED", "message": "invalid",
            "type": "validation",
            "details": [
                { "field": "items[0].ncm", "code": "NCM_INVALID", "message": "NCM invalid" },
                { "field": "items[0].cfop", "code": "CFOP_INVALID", "message": "CFOP invalid" }
            ]
        }),
    )
    .await;
    let err = corvo
        .invoices()
        .validate_nfe(&nfe_params(), false)
        .await
        .unwrap_err();
    assert_eq!(err.status(), 422);
    assert_eq!(err.code(), "NFE_VALIDATION_FAILED");
    match err {
        CorvoError::Api { details, .. } => assert_eq!(details.len(), 2),
        other => panic!("unexpected {other:?}"),
    }
}

#[tokio::test]
async fn calculate_product_parses_fiscal_fields_and_warnings() {
    let (server, corvo) = setup(
        "POST",
        "/v1/invoices/calculate",
        200,
        json!({ "data": {
            "items": [{
                "nItem": 1, "vProd": "100.00", "vTotTrib": "32.50",
                "icmsSn": { "csosn": "101", "pCredSN": "1.25", "vCredICMSSN": "1.25" },
                "approximateTaxes": { "federal": "10.00", "state": "20.00", "municipal": "0.00",
                    "total": "30.00", "percent": "30.00", "source": "IBPT", "version": "26.2.A" },
                "ibsCbs": null,
                "warnings": [{ "code": "CSOSN_101_NON_CONTRIBUTOR", "message": "m" }]
            }],
            "totals": { "vProd": "100.00", "vTotTrib": "32.50", "vTotTribPercent": "32.50",
                        "vCredICMSSN": "1.25", "ibsCbs": null },
            "warnings": [{ "code": "W", "message": "geral" }]
        } }),
    )
    .await;
    let mut params = ProductCalculateParams::new(
        UUID2,
        NfeDocumentType::Nfe,
        vec![NfeCalculateItem {
            ncm: "61091000".into(),
            cfop: "5102".into(),
            quantity: 2.0,
            unit_price: 50.0,
            origin: Some(0),
            ..NfeCalculateItem::default()
        }],
    );
    params.recipient = Some(NfeCalculateRecipient {
        ind_ie_dest: Some(9),
        ..NfeCalculateRecipient::default()
    });
    let calc = corvo.invoices().calculate_product(&params).await.unwrap();
    assert_eq!(calc.items[0].n_item, 1);
    assert_eq!(
        calc.items[0].icms_sn.v_cred_icms_sn.as_deref(),
        Some("1.25")
    );
    assert_eq!(calc.items[0].warnings[0].code, "CSOSN_101_NON_CONTRIBUTOR");
    assert_eq!(
        calc.items[0].approximate_taxes.as_ref().unwrap().source,
        "IBPT"
    );
    assert_eq!(calc.totals.v_cred_icms_sn, "1.25");
    assert_eq!(calc.warnings.len(), 1);
    let (_req, body) = sent(&server).await;
    assert_eq!(body["type"], "nfe");
    assert_eq!(body["recipient"], json!({ "indIeDest": 9 }));
    assert_eq!(body["items"][0]["origin"], 0);
}

#[tokio::test]
async fn get_any_tells_the_types_apart() {
    let (_server, corvo) = setup(
        "GET",
        &format!("/v1/invoices/{UUID}"),
        200,
        json!({ "data": nfe(UUID, "nfe", "authorized") }),
    )
    .await;
    let any = corvo.invoices().get_any(UUID).await.unwrap();
    assert_eq!(any.kind(), InvoiceKind::Nfe);
    let note = any.into_nfe().unwrap();
    assert_eq!(note.status, NfeStatus::Authorized);
    assert_eq!(note.totals.v_nf, "100.00");
    assert_eq!(note.access_key.as_deref(), Some(ACCESS_KEY));
    assert_eq!(note.documents_status, DocumentsStatus::Ready);
    assert_eq!(note.email_status, Some(EmailStatus::Sent));
    assert_eq!(note.fiscal_events.len(), 1);
    assert_eq!(note.fiscal_events[0].tp_evento, "110110");
    assert_eq!(note.c_stat.as_deref(), Some("100"));

    let (_server, corvo) = setup(
        "GET",
        &format!("/v1/invoices/{UUID}"),
        200,
        json!({ "data": nfe(UUID, "nfce", "authorized") }),
    )
    .await;
    let any = corvo.invoices().get_any(UUID).await.unwrap();
    assert_eq!(any.kind(), InvoiceKind::Nfce);
    assert_eq!(any.nfe().unwrap().model, 65);
}

#[tokio::test]
async fn get_any_parses_an_nfse_too() {
    let (_server, corvo) = setup(
        "GET",
        &format!("/v1/invoices/{UUID}"),
        200,
        json!({ "data": nfse() }),
    )
    .await;
    let any = corvo.invoices().get_any(UUID).await.unwrap();
    assert_eq!(any.kind(), InvoiceKind::Nfse);
    assert_eq!(any.nfse().unwrap().id, UUID);
    // the NFS-e getter keeps working on a body that now carries `type: "nfse"`
    let (_server, corvo) = setup(
        "GET",
        &format!("/v1/invoices/{UUID}"),
        200,
        json!({ "data": nfse() }),
    )
    .await;
    assert_eq!(corvo.invoices().get(UUID).await.unwrap().id, UUID);
}

#[tokio::test]
async fn get_by_external_id_encodes_the_id_and_reports_ambiguity() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path_regex(r"^/v1/invoices/external/[^/]+$"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": nfe(UUID, "nfe", "authorized") })),
        )
        .mount(&server)
        .await;
    let corvo = Corvo::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .build()
        .unwrap();
    let any = corvo
        .invoices()
        .get_by_external_id("pedido/9")
        .await
        .unwrap();
    assert_eq!(any.nfe().unwrap().external_id.as_deref(), Some("pedido-9"));
    let (req, _) = sent(&server).await;
    assert_eq!(req.url.path(), "/v1/invoices/external/pedido%2F9");

    let (_server, corvo) = setup(
        "GET",
        "/v1/invoices/external/dup",
        409,
        json!({
            "statusCode": 409, "code": "EXTERNAL_ID_AMBIGUOUS", "message": "more than one",
            "details": [
                { "id": UUID, "type": "nfe", "status": "authorized", "createdAt": "2026-11-01T10:00:00.000Z" },
                { "id": "b-2", "type": "nfse", "status": "issued", "createdAt": "2026-11-02T10:00:00.000Z" }
            ]
        }),
    )
    .await;
    let err = corvo
        .invoices()
        .get_by_external_id("dup")
        .await
        .unwrap_err();
    assert_eq!(err.status(), 409);
    assert_eq!(err.code(), "EXTERNAL_ID_AMBIGUOUS");
    let matches = err.details();
    assert_eq!(matches.len(), 2);
    assert_eq!(matches[0].id.as_deref(), Some(UUID));
    assert_eq!(matches[0].kind.as_deref(), Some("nfe"));
    assert_eq!(matches[0].status.as_deref(), Some("authorized"));
    assert_eq!(matches[1].kind.as_deref(), Some("nfse"));
    assert_eq!(
        matches[1].created_at.as_deref(),
        Some("2026-11-02T10:00:00.000Z")
    );

    let (_server, corvo) = setup(
        "GET",
        "/v1/invoices/external/none",
        404,
        json!({ "statusCode": 404, "code": "NOT_FOUND", "message": "no" }),
    )
    .await;
    assert_eq!(
        corvo
            .invoices()
            .get_by_external_id("none")
            .await
            .unwrap_err()
            .status(),
        404
    );
}

#[tokio::test]
async fn list_nfe_sends_type_and_filters_and_iterates() {
    let (server, corvo) = setup(
        "GET",
        "/v1/invoices",
        200,
        page(json!([nfe(UUID, "nfce", "authorized")]), Some("c2")),
    )
    .await;
    let mut params = NfeListParams::new(NfeDocumentType::Nfce);
    params.company_id = Some(UUID2.into());
    params.status = Some(NfeStatus::Authorized);
    params.external_id = Some("pedido-9".into());
    params.limit = Some(10);
    let list = corvo.invoices().list_nfe(&params).await.unwrap();
    assert_eq!(list.data[0].document_type, NfeDocumentType::Nfce);
    assert_eq!(list.pagination.next_cursor.as_deref(), Some("c2"));
    let (req, _) = sent(&server).await;
    let q = query(&req);
    assert_eq!(q["type"], "nfce");
    assert_eq!(q["companyId"], UUID2);
    assert_eq!(q["status"], "authorized");
    assert_eq!(q["externalId"], "pedido-9");
    assert_eq!(q["limit"], "10");

    let (_server, corvo) = setup(
        "GET",
        "/v1/invoices",
        200,
        page(json!([nfe(UUID, "nfe", "authorized")]), None),
    )
    .await;
    let all = corvo
        .invoices()
        .iterate_nfe(&NfeListParams::new(NfeDocumentType::Nfe))
        .collect()
        .await
        .unwrap();
    assert_eq!(all.len(), 1);
}

#[tokio::test]
async fn list_all_uses_the_summary_shape() {
    let (server, corvo) = setup(
        "GET",
        "/v1/invoices",
        200,
        page(
            json!([
                { "id": UUID, "type": "nfe", "companyId": UUID2, "environment": "test",
                  "status": "authorized", "number": 7, "accessKey": ACCESS_KEY, "amount": "100.00",
                  "externalId": null, "issuedAt": null, "createdAt": "2026-11-27T10:00:00Z" },
                { "id": UUID2, "type": "nfse", "companyId": UUID2, "environment": "test",
                  "status": "queued", "number": null, "accessKey": null, "amount": null,
                  "externalId": "x", "issuedAt": null, "createdAt": "2026-11-27T10:00:00Z" }
            ]),
            None,
        ),
    )
    .await;
    let params = InvoiceListAllParams {
        external_id: Some("x".into()),
        status: Some("authorized".into()),
        ..InvoiceListAllParams::default()
    };
    let list = corvo.invoices().list_all(&params).await.unwrap();
    assert_eq!(list.data[0].kind, InvoiceKind::Nfe);
    assert_eq!(list.data[1].kind, InvoiceKind::Nfse);
    assert_eq!(list.data[0].amount.as_deref(), Some("100.00"));
    let (req, _) = sent(&server).await;
    let q = query(&req);
    assert_eq!(q["type"], "all");
    assert_eq!(q["externalId"], "x");
    assert_eq!(q["status"], "authorized");
}

#[tokio::test]
async fn list_by_origin_and_external_id_for_nfse() {
    let (server, corvo) = setup("GET", "/v1/invoices", 200, page(json!([]), None)).await;
    let params = InvoiceListParams {
        origin: Some(InvoiceOrigin::Integration),
        external_id: Some("e1".into()),
        ..InvoiceListParams::default()
    };
    corvo.invoices().list(&params).await.unwrap();
    let (req, _) = sent(&server).await;
    let q = query(&req);
    assert_eq!(q["origin"], "integration");
    assert_eq!(q["externalId"], "e1");
    assert!(!q.contains_key("type"));
}

#[tokio::test]
async fn cancel_nfe_sends_the_justification() {
    let (server, corvo) = setup(
        "POST",
        &format!("/v1/invoices/{UUID}/cancel"),
        202,
        json!({ "data": nfe(UUID, "nfe", "cancelling") }),
    )
    .await;
    let note = corvo
        .invoices()
        .cancel_nfe(UUID, "Pedido cancelado pelo cliente antes da entrega")
        .await
        .unwrap();
    assert_eq!(note.status, NfeStatus::Cancelling);
    let (_req, body) = sent(&server).await;
    assert_eq!(
        body,
        json!({ "justification": "Pedido cancelado pelo cliente antes da entrega" })
    );
}

#[tokio::test]
async fn correct_sends_the_letter_and_returns_the_event() {
    let (server, corvo) = setup(
        "POST",
        &format!("/v1/invoices/{UUID}/corrections"),
        202,
        json!({ "data": event("correction") }),
    )
    .await;
    let ev = corvo
        .invoices()
        .correct(
            UUID,
            "Corrigir o endereco de entrega para Rua das Flores, 20",
        )
        .await
        .unwrap();
    assert_eq!(ev.sequence, 1);
    assert_eq!(ev.status, "pending");
    assert_eq!(ev.event_type, "correction");
    let (_req, body) = sent(&server).await;
    assert_eq!(
        body,
        json!({ "correction": "Corrigir o endereco de entrega para Rua das Flores, 20" })
    );
}

#[tokio::test]
async fn nfce_correction_is_refused() {
    let (_server, corvo) = setup(
        "POST",
        &format!("/v1/invoices/{UUID}/corrections"),
        422,
        json!({ "statusCode": 422, "code": "INVOICE_OPERATION_NOT_SUPPORTED", "message": "no" }),
    )
    .await;
    let err = corvo
        .invoices()
        .correct(UUID, "texto de correcao com quinze letras")
        .await
        .unwrap_err();
    assert_eq!(err.code(), "INVOICE_OPERATION_NOT_SUPPORTED");
}

#[tokio::test]
async fn discard_and_sync_return_the_note() {
    let (server, corvo) = setup(
        "POST",
        &format!("/v1/invoices/{UUID}/discard"),
        200,
        json!({ "data": nfe(UUID, "nfe", "discarded") }),
    )
    .await;
    assert_eq!(
        corvo.invoices().discard(UUID).await.unwrap().status,
        NfeStatus::Discarded
    );
    let (req, _) = sent(&server).await;
    assert_eq!(req.method.as_str(), "POST");

    let (_server, corvo) = setup(
        "POST",
        &format!("/v1/invoices/{UUID}/sync"),
        200,
        json!({ "data": nfe(UUID, "nfe", "authorized") }),
    )
    .await;
    assert_eq!(
        corvo.invoices().sync(UUID).await.unwrap().status,
        NfeStatus::Authorized
    );

    let (_server, corvo) = setup(
        "POST",
        &format!("/v1/invoices/{UUID}/sync"),
        409,
        json!({ "statusCode": 409, "code": "NFE_INVALID_STATE", "message": "no" }),
    )
    .await;
    assert_eq!(
        corvo.invoices().sync(UUID).await.unwrap_err().code(),
        "NFE_INVALID_STATE"
    );
}

#[tokio::test]
async fn resubmit_puts_the_new_body_with_idempotency() {
    let (server, corvo) = setup(
        "PUT",
        &format!("/v1/invoices/{UUID}"),
        202,
        json!({ "data": { "type": "nfe", "id": UUID, "status": "queued" } }),
    )
    .await;
    let accepted = corvo
        .invoices()
        .resubmit_nfe(UUID, &nfe_params(), Some("again-1"))
        .await
        .unwrap();
    assert_eq!(accepted.status, NfeStatus::Queued);
    let (req, body) = sent(&server).await;
    assert_eq!(header(&req, "idempotency-key").as_deref(), Some("again-1"));
    assert_eq!(body["type"], "nfe");

    let (server, corvo) = setup(
        "PUT",
        &format!("/v1/invoices/{UUID}"),
        200,
        json!({ "data": { "type": "nfce", "id": UUID, "status": "queued", "replayed": true } }),
    )
    .await;
    let accepted = corvo
        .invoices()
        .resubmit_nfce(UUID, &nfce_params(), None)
        .await
        .unwrap();
    assert_eq!(accepted.replayed, Some(true));
    let (_req, body) = sent(&server).await;
    assert_eq!(body["type"], "nfce");
}

#[tokio::test]
async fn nfe_timeline_is_not_paginated() {
    let (_server, corvo) = setup(
        "GET",
        &format!("/v1/invoices/{UUID}/events"),
        200,
        json!({ "data": [
            { "kind": "status", "at": "2026-11-27T10:00:00Z", "status": "authorized",
              "from": "processing", "tpEvento": null, "sequence": null, "eventId": null,
              "text": null, "cStat": "100", "xMotivo": "Autorizado" },
            { "kind": "event", "at": "2026-11-27T11:00:00Z", "status": "registered",
              "from": null, "tpEvento": "110110", "sequence": 1, "eventId": UUID,
              "text": "carta", "cStat": "135", "xMotivo": "Evento registrado" }
        ] }),
    )
    .await;
    let timeline = corvo.invoices().nfe_timeline(UUID).await.unwrap();
    assert_eq!(timeline.len(), 2);
    assert_eq!(timeline[0].from_status.as_deref(), Some("processing"));
    assert_eq!(timeline[1].tp_evento.as_deref(), Some("110110"));
    assert_eq!(timeline[1].sequence, Some(1));
}

#[tokio::test]
async fn inutilize_list_and_number_gaps() {
    let inut = json!({
        "id": UUID, "companyId": UUID2, "environment": "test", "model": 55, "series": 1,
        "start": 10, "end": 12, "justification": "Numeracao pulada por falha do emissor",
        "status": "pending", "protocol": null, "cStat": null, "xMotivo": null,
        "createdAt": "2026-11-27T10:00:00Z", "updatedAt": "2026-11-27T10:00:00Z"
    });
    let (server, corvo) = setup(
        "POST",
        "/v1/invoices/inutilizations",
        202,
        json!({ "data": inut }),
    )
    .await;
    let params = NfeInutilizationParams {
        document_type: NfeDocumentType::Nfe,
        company_id: UUID2.into(),
        series: 1,
        start: 10,
        end: 12,
        justification: "Numeracao pulada por falha do emissor".into(),
    };
    let result = corvo
        .invoices()
        .inutilize(&params, Some("inut-1"))
        .await
        .unwrap();
    assert_eq!(result.status, InutilizationStatus::Pending);
    assert_eq!((result.start, result.end), (10, 12));
    let (req, body) = sent(&server).await;
    assert_eq!(header(&req, "idempotency-key").as_deref(), Some("inut-1"));
    assert_eq!(
        body,
        json!({ "type": "nfe", "companyId": UUID2, "series": 1, "start": 10, "end": 12,
                "justification": "Numeracao pulada por falha do emissor" })
    );

    let (server, corvo) = setup(
        "GET",
        "/v1/invoices/inutilizations",
        200,
        page(json!([inut]), None),
    )
    .await;
    let mut params = NfeInutilizationListParams::new(NfeDocumentType::Nfce);
    params.status = Some(InutilizationStatus::Homologada);
    params.company_id = Some(UUID2.into());
    let listed = corvo.invoices().list_inutilizations(&params).await.unwrap();
    assert_eq!(listed.data.len(), 1);
    let (req, _) = sent(&server).await;
    let q = query(&req);
    assert_eq!(q["type"], "nfce");
    assert_eq!(q["status"], "homologada");
    assert_eq!(q["companyId"], UUID2);

    let (server, corvo) = setup(
        "GET",
        "/v1/invoices/number-gaps",
        200,
        json!({ "data": [{ "companyId": UUID2, "series": 1, "start": 10, "end": 12 }] }),
    )
    .await;
    let gaps = corvo
        .invoices()
        .number_gaps(NfeDocumentType::Nfe, Some(UUID2))
        .await
        .unwrap();
    assert_eq!(gaps.len(), 1);
    assert_eq!((gaps[0].start, gaps[0].end), (10, 12));
    let (req, _) = sent(&server).await;
    assert_eq!(query(&req)["type"], "nfe");
}

#[tokio::test]
async fn email_with_regenerate_link_and_pdf_layout() {
    let (server, corvo) = setup(
        "POST",
        &format!("/v1/invoices/{UUID}/email"),
        202,
        json!({ "data": { "emailId": UUID, "status": "queued" } }),
    )
    .await;
    let params = InvoiceEmailParams {
        email: Some("a@b.com".into()),
        regenerate_link: Some(true),
    };
    corvo
        .invoices()
        .send_email_with(UUID, &params, Some("m-1"))
        .await
        .unwrap();
    let (req, body) = sent(&server).await;
    assert_eq!(header(&req, "idempotency-key").as_deref(), Some("m-1"));
    assert_eq!(body, json!({ "email": "a@b.com", "regenerateLink": true }));

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/v1/invoices/{UUID}/pdf")))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"%PDF".to_vec()))
        .mount(&server)
        .await;
    let corvo = Corvo::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .build()
        .unwrap();
    let file = corvo
        .invoices()
        .pdf_with_layout(UUID, NfcePdfLayout::A4)
        .await
        .unwrap();
    assert_eq!(file.bytes, b"%PDF");
    let (req, _) = sent(&server).await;
    assert_eq!(query(&req)["layout"], "a4");
}

#[tokio::test]
async fn overview_counts_every_type_and_keeps_the_nfse_list() {
    let line = json!({
        "id": UUID2, "type": "nfce", "companyId": UUID, "environment": "test",
        "status": "authorized", "number": 3, "accessKey": ACCESS_KEY, "amount": "9.90",
        "recipientName": null, "externalId": null, "authorizedAt": null,
        "createdAt": "2026-11-27T10:00:00Z"
    });
    let (_server, corvo) = setup(
        "GET",
        "/v1/invoices/overview",
        200,
        json!({ "data": {
            "counts": { "authorized": 3, "processing": 1, "rejected": 0 },
            "dailyActivity": [{ "date": "2026-11-27", "count": 2 }],
            "from": "2026-11-21", "period": "7d", "timezone": "America/Sao_Paulo",
            "to": "2026-11-27", "recentInvoices": [nfse(), line]
        } }),
    )
    .await;
    let overview = corvo.invoices().overview(None).await.unwrap();
    assert_eq!(overview.recent_notes.len(), 2);
    assert_eq!(overview.recent_invoices.len(), 1);
    assert_eq!(overview.recent_invoices[0].id, UUID);
    match &overview.recent_notes[1] {
        OverviewNote::Nfe(item) => {
            assert_eq!(item.document_type, NfeDocumentType::Nfce);
            assert_eq!(item.amount.as_deref(), Some("9.90"));
        }
        other => panic!("unexpected {other:?}"),
    }
}

fn settings() -> Value {
    json!({
        "companyId": UUID2, "stateRegistration": "111111111111", "crt": 1,
        "defaultSeries": 1, "nfceDefaultSeries": 1, "nfceAutoOffline": false,
        "defaultNatOp": "Venda de mercadoria", "defaultCsosn": "102", "pCredSN": null,
        "defaultOrigin": 0, "defaultPisCst": "49", "defaultCofinsCst": "49",
        "enabledAt": "2026-11-27T10:00:00Z", "missing": ["address_zip"],
        "registrationWarning": null,
        "readiness": {
            "companyId": UUID2, "ready": false, "status": "ie_suggested", "message": "Salve a IE",
            "stateRegistration": null, "suggestedStateRegistration": "111111111111",
            "registrations": [{ "stateRegistration": "111111111111", "enabled": true }],
            "sefazCStat": "111", "sefazReason": "Consulta cadastro", "missing": [],
            "checkedAt": "2026-11-27T10:00:00Z"
        }
    })
}

#[tokio::test]
async fn nfe_settings_get_with_sefaz_check_and_update() {
    let (server, corvo) = setup(
        "GET",
        &format!("/v1/companies/{UUID2}/nfe-settings"),
        200,
        json!({ "data": settings() }),
    )
    .await;
    let s = corvo.companies().nfe_settings(UUID2, true).await.unwrap();
    assert_eq!(s.default_csosn, "102");
    assert_eq!(s.missing, vec!["address_zip".to_owned()]);
    let readiness = s.readiness.unwrap();
    assert_eq!(readiness.status, "ie_suggested");
    assert_eq!(
        readiness.suggested_state_registration.as_deref(),
        Some("111111111111")
    );
    assert!(readiness.registrations[0].enabled);
    let (req, _) = sent(&server).await;
    assert_eq!(query(&req)["check"], "sefaz");

    let (server, corvo) = setup(
        "GET",
        &format!("/v1/companies/{UUID2}/nfe-settings"),
        200,
        json!({ "data": { "readiness": null, "companyId": UUID2, "stateRegistration": null,
            "crt": null, "defaultSeries": 1, "nfceDefaultSeries": 1, "nfceAutoOffline": false,
            "defaultNatOp": "Venda de mercadoria", "defaultCsosn": "102", "pCredSN": null,
            "defaultOrigin": 0, "defaultPisCst": "49", "defaultCofinsCst": "49",
            "enabledAt": null, "missing": [], "registrationWarning": null } }),
    )
    .await;
    let s = corvo.companies().nfe_settings(UUID2, false).await.unwrap();
    assert!(s.readiness.is_none());
    let (req, _) = sent(&server).await;
    assert!(query(&req).is_empty());

    let (server, corvo) = setup(
        "PUT",
        &format!("/v1/companies/{UUID2}/nfe-settings"),
        200,
        json!({ "data": settings() }),
    )
    .await;
    let params = NfeSettingsUpdateParams {
        state_registration: Some("111111111111".into()),
        crt: Some(1),
        default_csosn: Some(Csosn::Csosn101),
        p_cred_sn: Some(Some(1.25)),
        ..NfeSettingsUpdateParams::default()
    };
    corvo
        .companies()
        .update_nfe_settings(UUID2, &params)
        .await
        .unwrap();
    let (_req, body) = sent(&server).await;
    assert_eq!(
        body,
        json!({ "stateRegistration": "111111111111", "crt": 1, "defaultCsosn": "101",
                "pCredSN": 1.25 })
    );
}

#[tokio::test]
async fn product_favorites_use_kind_product() {
    let product = json!({
        "id": UUID, "tenantId": UUID2, "companyId": UUID2, "kind": "product",
        "label": "Camiseta", "description": "Camiseta", "serviceCode": null, "amountCents": null,
        "municipalityCode": null, "code": "CAM-01", "gtin": null, "ncm": "61091000",
        "cest": null, "cfop": "5102", "unit": "UN", "unitPrice": 50.0, "csosn": "102",
        "origin": 0, "createdAt": "2026-11-27T10:00:00Z"
    });
    let (server, corvo) = setup(
        "GET",
        &format!("/v1/companies/{UUID2}/service-favorites"),
        200,
        json!({ "data": [product] }),
    )
    .await;
    let list = corvo
        .service_favorites()
        .list_products(UUID2)
        .await
        .unwrap();
    assert_eq!(list[0].ncm.as_deref(), Some("61091000"));
    assert_eq!(list[0].unit_price, Some(50.0));
    let (req, _) = sent(&server).await;
    assert_eq!(query(&req)["kind"], "product");

    let (server, corvo) = setup(
        "POST",
        &format!("/v1/companies/{UUID2}/service-favorites"),
        201,
        json!({ "data": product }),
    )
    .await;
    let params = ProductFavoriteCreateParams {
        description: "Camiseta".into(),
        ncm: "61091000".into(),
        unit_price: 50.0,
        csosn: Some(Csosn::Csosn102),
        ..ProductFavoriteCreateParams::default()
    };
    corvo
        .service_favorites()
        .create_product(UUID2, &params)
        .await
        .unwrap();
    let (_req, body) = sent(&server).await;
    assert_eq!(
        body,
        json!({ "kind": "product", "description": "Camiseta", "ncm": "61091000",
                "unitPrice": 50.0, "csosn": "102" })
    );
}

#[tokio::test]
async fn saved_customer_address_and_ie_round_trip() {
    let customer = json!({
        "taxId": "52998224725", "name": "Maria", "email": null,
        "address": { "street": "Rua das Flores", "number": "20", "district": "Centro",
                     "zip": "01310100", "cityCode": "3550308", "city": "Sao Paulo",
                     "state": "SP", "complement": null },
        "indIeDest": 9, "stateRegistration": null,
        "lastUsedAt": "2026-11-27T00:00:00Z", "createdAt": "2026-11-27T00:00:00Z",
        "updatedAt": "2026-11-27T00:00:00Z"
    });
    let (server, corvo) = setup(
        "PATCH",
        "/v1/customers/52998224725",
        200,
        json!({ "data": customer }),
    )
    .await;
    let params = CustomerUpdateParams {
        address: Some(Some(address())),
        ind_ie_dest: Some(Some(9)),
        state_registration: Some(None),
        ..CustomerUpdateParams::default()
    };
    let saved = corvo
        .customers()
        .update("52998224725", &params)
        .await
        .unwrap();
    assert_eq!(saved.ind_ie_dest, Some(9));
    assert_eq!(saved.address.unwrap().city_code, "3550308");
    let (_req, body) = sent(&server).await;
    assert_eq!(body["indIeDest"], 9);
    assert!(body["stateRegistration"].is_null());
    assert!(body.as_object().unwrap().contains_key("stateRegistration"));
    assert_eq!(body["address"]["cityCode"], "3550308");
    assert!(body.get("name").is_none());
}

#[tokio::test]
async fn cnpj_lookup_has_the_activities() {
    let (_server, corvo) = setup(
        "GET",
        "/v1/cnpj/00000000000191",
        200,
        json!({ "data": {
            "active": true,
            "address": { "city": "Brasilia", "district": "Asa Sul", "number": "1",
                         "state": "DF", "street": "SQS 1", "zip": "70000000" },
            "legalName": "Empresa", "situation": "ATIVA", "tradeName": "",
            "cnae": { "code": "4781400", "description": "Comercio de roupas" },
            "secondaryCnaes": [{ "code": "4782201", "description": "Calcados" }],
            "suggestedServiceCode": null
        } }),
    )
    .await;
    let profile = corvo.cnpj().lookup("00000000000191").await.unwrap();
    assert_eq!(profile.cnae.unwrap().code, "4781400");
    assert_eq!(profile.secondary_cnaes.len(), 1);
    assert!(profile.suggested_service_code.is_none());
}

#[tokio::test]
async fn dps_numbering_check_and_confirm() {
    let (server, corvo) = setup(
        "POST",
        &format!("/v1/companies/{UUID2}/dps-sequence/check"),
        200,
        json!({ "data": {
            "series": "900", "nextNumber": 5, "usedNumbers": [5, 6], "suggestedNext": 7,
            "moreMayBeUsed": false, "checkedAt": "2026-11-27T10:00:00Z"
        } }),
    )
    .await;
    let check = corvo.dps_sequence().check(UUID2).await.unwrap();
    assert_eq!(check.used_numbers, vec![5, 6]);
    assert_eq!(check.suggested_next, 7);
    assert!(!check.more_may_be_used);
    let (req, _) = sent(&server).await;
    assert_eq!(req.method.as_str(), "POST");

    let (server, corvo) = setup(
        "POST",
        &format!("/v1/companies/{UUID2}/dps-sequence/confirm"),
        200,
        json!({ "data": { "lastNumber": 6, "series": "900" } }),
    )
    .await;
    let seq = corvo
        .dps_sequence()
        .confirm(
            UUID2,
            &DpsSequenceSetParams {
                last_number: Some(6),
            },
        )
        .await
        .unwrap();
    assert_eq!(seq.last_number, 6);
    let (_req, body) = sent(&server).await;
    assert_eq!(body, json!({ "lastNumber": 6 }));
}

fn operation() -> Value {
    json!({
        "id": UUID, "connectionId": UUID2, "provider": "woovi", "environment": "test",
        "amountCents": 1000, "blockReason": "customer_tax_id_missing", "commercialState": "paid",
        "currency": "BRL",
        "customer": { "name": null, "email": null, "taxId": null, "taxIdMasked": false,
                      "address": { "city": "Sao Paulo" } },
        "fiscalStatus": "needs_attention", "invoiceId": null, "operationKey": "k",
        "paidAt": null, "createdAt": "2026-11-27T00:00:00Z", "updatedAt": "2026-11-27T00:00:00Z"
    })
}

#[tokio::test]
async fn integration_operations_pending_detail_ignore_resolve() {
    let (server, corvo) = setup(
        "GET",
        "/v1/integrations/operations",
        200,
        json!({ "data": [operation()] }),
    )
    .await;
    let list = corvo
        .integration_operations()
        .list_pending(Some("test"), Some(20))
        .await
        .unwrap();
    assert_eq!(list[0].provider.as_deref(), Some("woovi"));
    assert_eq!(list[0].connection_id.as_deref(), Some(UUID2));
    assert_eq!(
        list[0]
            .customer
            .as_ref()
            .unwrap()
            .address
            .as_ref()
            .unwrap()
            .city
            .as_deref(),
        Some("Sao Paulo")
    );
    let (req, _) = sent(&server).await;
    let q = query(&req);
    assert_eq!(q["environment"], "test");
    assert_eq!(q["limit"], "20");

    let (_server, corvo) = setup(
        "GET",
        &format!("/v1/integrations/operations/{UUID}"),
        200,
        json!({ "data": {
            "id": UUID, "connectionId": UUID2, "provider": "woovi", "environment": "test",
            "operationKey": "k", "commercialState": "paid", "fiscalStatus": "needs_attention",
            "blockReason": null, "amountCents": 1000, "currency": "BRL", "customer": null,
            "paidAt": null, "invoiceId": null, "createdAt": "2026-11-27T00:00:00Z",
            "updatedAt": "2026-11-27T00:00:00Z",
            "service": { "code": "010101", "description": "Consultoria" },
            "lastError": null, "sendEmail": true
        } }),
    )
    .await;
    let detail = corvo.integration_operations().get(UUID).await.unwrap();
    assert_eq!(detail.service.code.as_deref(), Some("010101"));
    assert!(detail.send_email);

    let (server, corvo) = setup(
        "POST",
        &format!("/v1/integrations/operations/{UUID}/ignore"),
        200,
        json!({ "data": operation() }),
    )
    .await;
    corvo
        .integration_operations()
        .ignore(UUID, "venda de teste")
        .await
        .unwrap();
    let (_req, body) = sent(&server).await;
    assert_eq!(body, json!({ "reason": "venda de teste" }));

    let (server, corvo) = setup(
        "POST",
        &format!("/v1/integrations/operations/{UUID}/resolve"),
        200,
        json!({ "data": { "outcome": { "state": "processed", "operationId": UUID },
                          "operation": operation() } }),
    )
    .await;
    let params = ResolveOperationParams {
        customer: Some(SaleCustomer {
            tax_id: "52998224725".into(),
            name: Some("Maria".into()),
            ..SaleCustomer::default()
        }),
        service: Some(SaleService {
            code: Some("010101".into()),
            description: Some("Consultoria".into()),
        }),
        send_email: Some(false),
    };
    let resolved = corvo
        .integration_operations()
        .resolve(UUID, &params)
        .await
        .unwrap();
    assert_eq!(resolved.operation.id, UUID);
    let (_req, body) = sent(&server).await;
    assert_eq!(
        body,
        json!({ "customer": { "taxId": "52998224725", "name": "Maria" },
                "service": { "code": "010101", "description": "Consultoria" },
                "sendEmail": false })
    );
}

#[tokio::test]
async fn schedules_filter_by_type() {
    let (server, corvo) = setup("GET", "/v1/schedules", 200, page(json!([schedule()]), None)).await;
    let params = ScheduleListParams {
        document_type: Some(ScheduleDocumentType::Nfe),
        ..ScheduleListParams::default()
    };
    let list = corvo.schedules().list(&params).await.unwrap();
    assert_eq!(list.data[0].document_type, Some(ScheduleDocumentType::Nfe));
    let (req, _) = sent(&server).await;
    assert_eq!(query(&req)["type"], "nfe");

    let (server, corvo) = setup(
        "GET",
        &format!("/v1/schedules/{UUID}/runs"),
        200,
        page(json!([]), None),
    )
    .await;
    corvo
        .schedules()
        .list_runs_of_type(UUID, ScheduleDocumentType::Nfse, Some(5), None)
        .await
        .unwrap();
    let (req, _) = sent(&server).await;
    let q = query(&req);
    assert_eq!(q["type"], "nfse");
    assert_eq!(q["limit"], "5");
}

#[tokio::test]
async fn webhook_deliveries_filter_by_document_and_event() {
    let (server, corvo) = setup(
        "GET",
        "/v1/webhooks/deliveries",
        200,
        page(
            json!([{
                "id": UUID, "tenantId": UUID2, "webhookConfigId": UUID2,
                "documentId": UUID, "eventType": "nfe.document.authorized",
                "environment": "test", "url": "https://x.test/h", "status": "sent",
                "retryCount": 0, "createdAt": "2026-11-27T10:00:00Z"
            }]),
            None,
        ),
    )
    .await;
    let params = WebhookDeliveryListParams {
        hours: Some(720.0),
        document_id: Some(UUID.into()),
        event_type: Some("nfe.document.authorized".into()),
        status: Some("sent".into()),
        ..WebhookDeliveryListParams::default()
    };
    let list = corvo.webhooks().deliveries().list(params).await.unwrap();
    assert_eq!(list.data[0].document_id.as_deref(), Some(UUID));
    assert_eq!(list.data[0].invoice_id, None);
    let (req, _) = sent(&server).await;
    let q = query(&req);
    assert_eq!(q["hours"], "720");
    assert_eq!(q["document_id"], UUID);
    assert_eq!(q["event_type"], "nfe.document.authorized");
    assert_eq!(q["status"], "sent");
}

#[test]
fn nfe_webhook_events_cover_nfe_and_nfce() {
    assert_eq!(NFE_WEBHOOK_EVENTS.len(), 30);
    for event in [
        "nfe.document.authorized",
        "nfe.document.corrected",
        "nfe.inutilization.completed",
        "nfce.document.cancelled",
        "nfce.contingency.deadline_near",
        "nfe.contingency.entered",
        "nfe.contingency.exited",
    ] {
        assert!(NFE_WEBHOOK_EVENTS.contains(&event), "{event}");
    }
}

#[tokio::test]
async fn portal_status_has_the_nfe_authorities() {
    let (_server, corvo) = setup(
        "GET",
        "/v1/fiscal-portal/status",
        200,
        json!({ "data": {
            "available": true, "environment": "test", "retryAt": null, "since": null,
            "authorities": [{ "authority": "nfe-sp-2", "available": false,
                              "since": "2026-11-27T10:00:00Z", "retryAt": null }],
            "connection": { "state": "ok", "since": null, "ourSide": false,
                            "authorities": [{ "authority": "nfe-sp-2", "reachable": true,
                                              "checkedAt": "2026-11-27T10:00:00Z" }] }
        } }),
    )
    .await;
    let status = corvo.fiscal_portal().status().await.unwrap();
    assert_eq!(status.authorities[0].authority, "nfe-sp-2");
    assert!(!status.authorities[0].available);
    assert!(status.connection.unwrap().authorities[0].reachable);
}
