//! Unit tests of the operations and fields added by API contract 0.5.0, 0.6.0
//! and what came after, with mocked HTTP: method, path, query, body, parsing and
//! errors. All data is fictitious.

use std::collections::BTreeMap;

use corvo_nfse::*;
use serde_json::{json, Value};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "corvo_test_0123456789abcdef0123456789abcdef01234567";
const UUID: &str = "11111111-1111-4111-8111-111111111111";
const UUID2: &str = "22222222-2222-4222-8222-222222222222";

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

/// The only request the server received, with its JSON body (or null).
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

fn api_error(status: u16, code: &str) -> Value {
    json!({ "statusCode": status, "code": code, "message": "nope", "requestId": UUID })
}

fn invoice(id: &str) -> Value {
    json!({
        "id": id, "companyId": UUID, "tenantId": UUID2, "environment": "test",
        "externalId": null, "idempotencyKey": null, "status": "queued",
        "documentsStatus": "pending", "emailStatus": null, "stage": "pending",
        "customerSnapshot": { "name": "Cliente" },
        "serviceSnapshot": { "code": "010101", "description": "S", "municipalityCode": "3550308",
                              "purchaseOrder": "PO-1", "notes": "n" },
        "taxSnapshot": {}, "amount": 10.5, "currency": "BRL",
        "competenceDate": "2026-11-24T00:00:00.000Z",
        "dpsId": null, "dpsSeries": null, "dpsNumber": null, "accessKey": null,
        "nfseNumber": null, "fiscalProvider": "nacional", "fiscalSchemaVersion": "1.01",
        "issuedAt": null, "authorizedAt": null, "lastErrorCode": null,
        "lastErrorMessage": null, "lastErrorProvider": null, "documentsReadyAt": null,
        "lastEmailStatus": null, "lastEmailSentAt": null,
        "createdAt": "2026-11-24T00:00:00Z", "updatedAt": "2026-11-24T00:00:00Z",
        "substitutesInvoiceId": UUID, "substitutionDescription": "motivo", "portalFlag": "taker_rejected"
    })
}

/// The error of an API answer: status and code.
fn assert_api<T: std::fmt::Debug>(result: Result<T, CorvoError>, status: u16, code: &str) {
    let error = result.unwrap_err();
    assert_eq!((error.status(), error.code()), (status, code));
    assert_eq!(error.request_id(), Some(UUID));
}

/// A client whose `verb path` answers the API error `code`.
async fn failing(verb: &str, p: &str, status: u16, code: &str) -> (MockServer, Corvo) {
    setup(verb, p, status, api_error(status, code)).await
}

fn data(value: Value) -> Value {
    json!({ "data": value })
}

fn proxy_certificate() -> Value {
    json!({
        "id": UUID, "purpose": "proxy", "status": "active", "serialNumber": "01AB",
        "issuer": "AC Exemplo", "validFrom": "2026-01-01T00:00:00Z",
        "validUntil": "2027-01-01T00:00:00Z", "holderName": "Escritorio Exemplo",
        "holderKind": "a_new_kind", "companiesCount": 3, "createdAt": "2026-12-01T00:00:00Z"
    })
}

fn company() -> Value {
    json!({
        "id": UUID, "tenantId": UUID2, "legalName": "Empresa Exemplo Ltda",
        "taxId": "12ABC34501DE35", "simpleNational": true, "fiscalSchemaVersion": "1.01",
        "environment": "test", "status": "ready", "setupGaps": [],
        "createdAt": "2026-12-01T00:00:00Z", "updatedAt": "2026-12-01T00:00:00Z",
        "certificateId": UUID2, "dpsSeries": "2", "openingDate": "2026-03-10",
        "proxyStatus": "problem", "proxyCheckedAt": "2026-12-02T00:00:00Z",
        "proxyLastError": "Sem procuracao"
    })
}

fn marketplace() -> Value {
    json!({
        "id": UUID, "companyId": UUID2, "name": "Loja Exemplo", "cnpj": "11222333000181",
        "storeId": "minha-loja", "createdAt": "2026-12-16T00:00:00Z"
    })
}

fn has(body: &[u8], text: &str) -> bool {
    String::from_utf8_lossy(body).contains(text)
}

// ---------------------------------------------------------------- certificates

#[tokio::test]
async fn certificates_list_office_sends_query() {
    let (server, corvo) = setup(
        "GET",
        "/v1/certificates",
        200,
        page(json!([proxy_certificate()]), Some("c2")),
    )
    .await;
    let result = corvo
        .certificates()
        .list_office(Some(10), Some("c1"))
        .await
        .unwrap();
    assert_eq!(result.data[0].companies_count, 3);
    assert_eq!(result.data[0].holder_kind, "a_new_kind");
    assert_eq!(result.pagination.next_cursor.as_deref(), Some("c2"));
    let (req, _) = sent(&server).await;
    assert_eq!(query(&req)["limit"], "10");
    assert_eq!(query(&req)["cursor"], "c1");

    let (_s, corvo) = failing("GET", "/v1/certificates", 403, "ERROR_PERMISSION_DENIED").await;
    assert_api(
        corvo.certificates().list_office(None, None).await,
        403,
        "ERROR_PERMISSION_DENIED",
    );
}

#[tokio::test]
async fn certificates_upload_office_sends_multipart() {
    let params = CertificateUploadParams::new(b"pfx-bytes".to_vec(), "senha-exemplo")
        .file_name("escritorio.pfx");
    let (server, corvo) = setup("POST", "/v1/certificates", 201, data(proxy_certificate())).await;
    let result = corvo.certificates().upload_office(&params).await.unwrap();
    assert_eq!(result.purpose, "proxy");
    let (req, _) = sent(&server).await;
    assert!(header(&req, "content-type")
        .unwrap()
        .starts_with("multipart/form-data"));
    assert!(has(&req.body, "name=\"file\"; filename=\"escritorio.pfx\""));
    assert!(has(&req.body, "pfx-bytes"));
    assert!(has(&req.body, "senha-exemplo"));

    let code = "ERROR_CERTIFICATE_ALREADY_EXISTS";
    let (_s, corvo) = failing("POST", "/v1/certificates", 409, code).await;
    assert_api(corvo.certificates().upload_office(&params).await, 409, code);
}

#[tokio::test]
async fn certificates_replace_office_reads_the_move() {
    let params = CertificateUploadParams::new(b"pfx-bytes".to_vec(), "senha-exemplo");
    let route = format!("/v1/certificates/{UUID}/replace");
    let mut answer = proxy_certificate();
    answer["movedCompanies"] = json!(3);
    answer["holderChanged"] = json!(true);
    let (server, corvo) = setup("POST", &route, 200, data(answer)).await;
    let result = corvo
        .certificates()
        .replace_office(UUID, &params)
        .await
        .unwrap();
    assert_eq!(result.certificate.id, UUID);
    assert_eq!((result.moved_companies, result.holder_changed), (3, true));
    let (req, _) = sent(&server).await;
    assert!(has(&req.body, "filename=\"certificate.p12\""));

    let code = "ERROR_PROXY_MODE_DISABLED";
    let (_s, corvo) = failing("POST", &route, 422, code).await;
    assert_api(
        corvo.certificates().replace_office(UUID, &params).await,
        422,
        code,
    );
}

#[tokio::test]
async fn certificates_remove_office_accepts_204() {
    let route = format!("/v1/certificates/{UUID}");
    let (server, corvo) = setup("DELETE", &route, 204, Value::Null).await;
    corvo.certificates().remove_office(UUID).await.unwrap();
    sent(&server).await;

    let code = "ERROR_CERTIFICATE_IN_USE";
    let (_s, corvo) = failing("DELETE", &route, 409, code).await;
    assert_api(corvo.certificates().remove_office(UUID).await, 409, code);
}

#[test]
fn company_certificate_without_company_reads_as_empty() {
    let raw = json!({
        "id": UUID, "companyId": null, "purpose": "proxy", "serialNumber": "1",
        "issuer": "AC", "subject": "Escritorio", "fingerprint": "aa",
        "validFrom": "2026-01-01", "validUntil": "2027-01-01", "status": "active",
        "createdAt": "2026-01-01"
    });
    let certificate: Certificate = serde_json::from_value(raw).unwrap();
    assert_eq!(certificate.company_id, "");
    assert_eq!(certificate.purpose.as_deref(), Some("proxy"));
    assert!(serde_json::to_value(&certificate).unwrap()["companyId"].is_null());
}

// ---------------------------------------------------------------- companies

fn create_params() -> CompanyCreateParams {
    CompanyCreateParams {
        legal_name: "Empresa Exemplo Ltda".into(),
        tax_id: "11222333000181".into(),
        tax_regime: TaxRegime::Mei,
        municipality_code: "3550308".into(),
        trade_name: None,
        municipal_reg: None,
        send_municipal_reg: None,
        default_service_code: None,
        simple_national: None,
        special_regime: None,
        simples_rate: None,
        simples_iss_rate: None,
        address: None,
    }
}

#[tokio::test]
async fn companies_create_with_merges_the_options() {
    let (server, corvo) = setup("POST", "/v1/companies", 201, data(company())).await;
    let options = CompanyCreateOptions {
        opening_date: Some("2026-03-10".into()),
        dps_series: Some("2".into()),
    };
    let result = corvo
        .companies()
        .create_with(&create_params(), &options)
        .await
        .unwrap();
    assert_eq!(result.certificate_id.as_deref(), Some(UUID2));
    assert_eq!(result.proxy_status.as_deref(), Some("problem"));
    let (_, body) = sent(&server).await;
    assert_eq!(body["legalName"], "Empresa Exemplo Ltda");
    assert_eq!(body["openingDate"], "2026-03-10");
    assert_eq!(body["dpsSeries"], "2");

    let code = "ERROR_DPS_SERIES_INVALID";
    let (_s, corvo) = failing("POST", "/v1/companies", 422, code).await;
    assert_api(
        corvo
            .companies()
            .create_with(&create_params(), &options)
            .await,
        422,
        code,
    );
}

#[tokio::test]
async fn companies_update_can_detach_the_certificate() {
    let route = format!("/v1/companies/{UUID}");
    let (server, corvo) = setup("PATCH", &route, 200, data(company())).await;
    let params = CompanyUpdateParams {
        certificate_id: Some(None),
        opening_date: Some(Some("2026-03-10".into())),
        ..Default::default()
    };
    corvo.companies().update(UUID, &params).await.unwrap();
    let (_, body) = sent(&server).await;
    assert_eq!(
        body,
        json!({ "certificateId": null, "openingDate": "2026-03-10" })
    );
}

#[tokio::test]
async fn companies_create_batch_sends_rows_and_reads_each_answer() {
    let answer = json!({
        "created": 1, "exists": 0, "errors": 1,
        "results": [
            { "cnpj": "11222333000181", "status": "created", "companyId": UUID },
            { "cnpj": "12ABC34501DE35", "status": "error", "code": "A_NEW_CODE", "message": "no" }
        ]
    });
    let (server, corvo) = setup("POST", "/v1/companies/batch", 200, data(answer)).await;
    let mut row = CompanyBatchItem::new("11.222.333/0001-81");
    row.regime = Some(TaxRegime::SimplesNacional);
    row.aliquota = Some("6.54".into());
    let params = CompanyBatchParams {
        items: vec![row, CompanyBatchItem::new("12ABC34501DE35")],
        certificate_id: Some(UUID2.into()),
    };
    let result = corvo.companies().create_batch(&params).await.unwrap();
    assert_eq!((result.created, result.errors), (1, 1));
    assert_eq!(result.results[1].code.as_deref(), Some("A_NEW_CODE"));
    let (_, body) = sent(&server).await;
    assert_eq!(
        body,
        json!({
            "certificateId": UUID2,
            "items": [
                { "cnpj": "11.222.333/0001-81", "regime": "Simples Nacional", "aliquota": "6.54" },
                { "cnpj": "12ABC34501DE35" }
            ]
        })
    );

    let code = "ERROR_BATCH_TOO_LARGE";
    let (_s, corvo) = failing("POST", "/v1/companies/batch", 422, code).await;
    assert_api(corvo.companies().create_batch(&params).await, 422, code);
}

#[tokio::test]
async fn companies_list_by_proxy_status_sends_the_filter() {
    let params = CompanyListParams {
        limit: Some(2),
        cursor: Some("c1".into()),
    };
    let (server, corvo) = setup("GET", "/v1/companies", 200, page(json!([company()]), None)).await;
    let result = corvo
        .companies()
        .list_by_proxy_status("problem", params.clone())
        .await
        .unwrap();
    assert_eq!(result.data[0].dps_series.as_deref(), Some("2"));
    let (req, _) = sent(&server).await;
    let q = query(&req);
    assert_eq!(q["proxyStatus"], "problem");
    assert_eq!((q["limit"].as_str(), q["cursor"].as_str()), ("2", "c1"));

    let (server, corvo) = setup("GET", "/v1/companies", 200, page(json!([company()]), None)).await;
    let all = corvo
        .companies()
        .iterate_by_proxy_status("ok", params)
        .collect()
        .await
        .unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(query(&sent(&server).await.0)["proxyStatus"], "ok");

    let (_s, corvo) = failing("GET", "/v1/companies", 400, "ERROR_VALIDATION").await;
    assert_api(
        corvo
            .companies()
            .list_by_proxy_status("x", CompanyListParams::default())
            .await,
        400,
        "ERROR_VALIDATION",
    );
}

#[tokio::test]
async fn dps_sequence_set_series_sends_series_and_number() {
    let route = format!("/v1/companies/{UUID}/dps-sequence");
    let answer = data(json!({ "lastNumber": 0, "series": "3" }));
    let (server, corvo) = setup("PUT", &route, 200, answer.clone()).await;
    let result = corvo
        .dps_sequence()
        .set_series(UUID, "3", None)
        .await
        .unwrap();
    assert_eq!(result.series, "3");
    assert_eq!(sent(&server).await.1, json!({ "series": "3" }));

    let (server, corvo) = setup("PUT", &route, 200, answer).await;
    corvo
        .dps_sequence()
        .set_series(UUID, "3", Some(40))
        .await
        .unwrap();
    assert_eq!(
        sent(&server).await.1,
        json!({ "series": "3", "lastNumber": 40 })
    );

    let code = "ERROR_DPS_SERIES_LOCKED";
    let (_s, corvo) = failing("PUT", &route, 422, code).await;
    assert_api(
        corvo.dps_sequence().set_series(UUID, "3", None).await,
        422,
        code,
    );
}

// ---------------------------------------------------------------- settings

#[tokio::test]
async fn settings_get_and_update() {
    let answer = data(json!({
        "proxyMode": true, "proxyModeAvailable": true, "defaultDpsSeries": null,
        "effectiveDefaultDpsSeries": "2"
    }));
    let (server, corvo) = setup("GET", "/v1/settings", 200, answer.clone()).await;
    let settings = corvo.settings().get().await.unwrap();
    assert!(settings.proxy_mode);
    assert_eq!(settings.default_dps_series, None);
    sent(&server).await;

    let (server, corvo) = setup("PATCH", "/v1/settings", 200, answer).await;
    let params = TenantSettingsUpdateParams {
        proxy_mode: Some(true),
        default_dps_series: Some(None),
    };
    corvo.settings().update(&params).await.unwrap();
    assert_eq!(
        sent(&server).await.1,
        json!({ "proxyMode": true, "defaultDpsSeries": null })
    );

    let (_s, corvo) = failing("GET", "/v1/settings", 403, "ERROR_PERMISSION_DENIED").await;
    assert_api(corvo.settings().get().await, 403, "ERROR_PERMISSION_DENIED");
    let code = "ERROR_PROXY_MODE_IN_USE";
    let (_s, corvo) = failing("PATCH", "/v1/settings", 409, code).await;
    assert_api(corvo.settings().update(&params).await, 409, code);
}

// ---------------------------------------------------------------- MEI limit

#[tokio::test]
async fn mei_limit_get_sends_the_year() {
    let route = format!("/v1/companies/{UUID}/mei-limit");
    let answer = data(json!({
        "applicable": true, "year": 2026, "limit": 81000, "toleranceLimit": 97200,
        "remaining": 1000.5, "percentUsed": 98.8, "proportional": false, "openingDate": null,
        "revenue": { "total": 79999.5, "corvo": 70000, "portal": 9999.5, "manual": 0 },
        "status": "near", "note": "n"
    }));
    let (server, corvo) = setup("GET", &route, 200, answer).await;
    let limit = corvo.mei_limit().get(UUID, Some(2026)).await.unwrap();
    assert_eq!(limit.status.as_deref(), Some("near"));
    assert_eq!(limit.revenue.unwrap().portal, 9999.5);
    assert_eq!(query(&sent(&server).await.0)["year"], "2026");

    let other = data(json!({ "applicable": false, "year": 2026 }));
    let (server, corvo) = setup("GET", &route, 200, other).await;
    let limit = corvo.mei_limit().get(UUID, None).await.unwrap();
    assert!(!limit.applicable && limit.limit.is_none() && limit.revenue.is_none());
    assert!(query(&sent(&server).await.0).is_empty());

    let code = "ERROR_COMPANY_NOT_FOUND";
    let (_s, corvo) = failing("GET", &route, 404, code).await;
    assert_api(corvo.mei_limit().get(UUID, None).await, 404, code);
}

#[tokio::test]
async fn mei_limit_set_manual_revenue_sends_body() {
    let route = format!("/v1/companies/{UUID}/mei-limit/manual-revenue");
    let answer = data(json!({ "applicable": true, "year": 2026 }));
    let (server, corvo) = setup("PUT", &route, 200, answer).await;
    let limit = corvo
        .mei_limit()
        .set_manual_revenue(UUID, 2026, 12500.5)
        .await
        .unwrap();
    assert_eq!(limit.year, 2026);
    assert_eq!(
        sent(&server).await.1,
        json!({ "year": 2026, "amount": 12500.5 })
    );

    let (_s, corvo) = failing("PUT", &route, 400, "ERROR_VALIDATION").await;
    assert_api(
        corvo.mei_limit().set_manual_revenue(UUID, 2026, -1.0).await,
        400,
        "ERROR_VALIDATION",
    );
}

// ---------------------------------------------------------------- marketplaces

#[tokio::test]
async fn nfe_marketplaces_list_save_and_remove() {
    let base = format!("/v1/companies/{UUID2}/nfe-marketplaces");
    let (server, corvo) = setup("GET", &base, 200, data(json!([marketplace()]))).await;
    let list = corvo.nfe_marketplaces().list(UUID2).await.unwrap();
    assert_eq!(
        list[0].intermediary(),
        NfeIntermediary {
            cnpj: "11222333000181".into(),
            id: "minha-loja".into()
        }
    );
    sent(&server).await;

    let params = NfeMarketplaceSaveParams {
        name: "Loja Exemplo".into(),
        cnpj: "11.222.333/0001-81".into(),
        store_id: "minha-loja".into(),
    };
    let (server, corvo) = setup("POST", &base, 201, data(marketplace())).await;
    let saved = corvo.nfe_marketplaces().save(UUID2, &params).await.unwrap();
    assert_eq!(saved.store_id, "minha-loja");
    assert_eq!(
        sent(&server).await.1,
        json!({ "name": "Loja Exemplo", "cnpj": "11.222.333/0001-81", "storeId": "minha-loja" })
    );

    let one = format!("{base}/{UUID}");
    let (server, corvo) = setup("DELETE", &one, 200, data(json!({ "deleted": true }))).await;
    assert!(
        corvo
            .nfe_marketplaces()
            .remove(UUID2, UUID)
            .await
            .unwrap()
            .deleted
    );
    sent(&server).await;

    let (_s, corvo) = failing("GET", &base, 404, "ERROR_COMPANY_NOT_FOUND").await;
    assert_api(
        corvo.nfe_marketplaces().list(UUID2).await,
        404,
        "ERROR_COMPANY_NOT_FOUND",
    );
    let code = "ERROR_MARKETPLACES_LIMIT";
    let (_s, corvo) = failing("POST", &base, 409, code).await;
    assert_api(
        corvo.nfe_marketplaces().save(UUID2, &params).await,
        409,
        code,
    );
    let code = "ERROR_MARKETPLACE_NOT_FOUND";
    let (_s, corvo) = failing("DELETE", &one, 404, code).await;
    assert_api(
        corvo.nfe_marketplaces().remove(UUID2, UUID).await,
        404,
        code,
    );
}

// ---------------------------------------------------------------- new fields

#[test]
fn nfe_params_carry_presence_and_intermediary() {
    let mut params = NfeCreateParams::new("c", NfeRecipient::default(), vec![], vec![]);
    let body = serde_json::to_value(&params).unwrap();
    assert!(body.get("indPres").is_none() && body.get("intermediary").is_none());
    params.ind_pres = Some(2);
    params.intermediary = Some(NfeIntermediary {
        cnpj: "11222333000181".into(),
        id: "minha-loja".into(),
    });
    let body = serde_json::to_value(&params).unwrap();
    assert_eq!(body["indPres"], 2);
    assert_eq!(body["intermediary"]["id"], "minha-loja");
}

#[test]
fn invoice_params_carry_foreign_trade_and_taker_address() {
    let params = InvoiceCreateParams {
        customer: Some(InvoiceCustomerInput {
            address: Some(InvoiceCustomerAddressInput {
                number: Some("100".into()),
                complement: Some("Sala 2".into()),
                district: Some("Centro".into()),
                city_code: Some("3550308".into()),
                ..Default::default()
            }),
            ..Default::default()
        }),
        service: InvoiceServiceInput {
            foreign_trade: Some(ForeignTrade {
                service_mode: "1".into(),
                currency: "220".into(),
                amount_in_currency: 1500.5,
                send_to_mdic: Some("0".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        ..Default::default()
    };
    let body = serde_json::to_value(&params).unwrap();
    assert_eq!(body["customer"]["address"]["cityCode"], "3550308");
    assert_eq!(body["customer"]["address"]["district"], "Centro");
    let trade = &body["service"]["foreignTrade"];
    assert_eq!(trade["serviceMode"], "1");
    assert_eq!(trade["amountInCurrency"], 1500.5);
    assert_eq!(trade["sendToMdic"], "0");
    assert!(trade.get("resultCountry").is_none());
}

#[test]
fn invoice_reads_certificate_requester_and_mei_warnings() {
    let mut raw = invoice(UUID);
    let plain: Invoice = serde_json::from_value(raw.clone()).unwrap();
    assert!(plain.certificate.is_none() && plain.warnings.is_empty());
    raw["certificate"] = json!({ "id": UUID2 });
    raw["authorizedBy"] = json!({ "type": "api_key", "label": "Chave de API" });
    raw["serviceSnapshot"]["foreignTrade"] = json!({ "currency": "220" });
    raw["warnings"] = json!([{ "code": "MEI_LIMIT_EXCEEDED", "message": "m" }]);
    let full: Invoice = serde_json::from_value(raw).unwrap();
    assert_eq!(full.certificate.unwrap().id, UUID2);
    assert_eq!(full.authorized_by.unwrap().requester_type, "api_key");
    assert_eq!(full.warnings[0].code, "MEI_LIMIT_EXCEEDED");
    assert!(full.service_snapshot.foreign_trade.is_some());

    let accepted: NfeAccepted = serde_json::from_value(json!({
        "type": "nfe", "id": UUID, "status": "queued",
        "warnings": [{ "code": "MEI_LIMIT_TOLERANCE_EXCEEDED", "message": "m" }]
    }))
    .unwrap();
    assert_eq!(accepted.warnings.len(), 1);
    let validation: NfeValidation = serde_json::from_value(json!({
        "valid": true, "accessKeyPreview": "0",
        "warnings": [{ "code": "MEI_LIMIT_EXCEEDED", "message": "m" }]
    }))
    .unwrap();
    assert_eq!(validation.warnings.len(), 1);
}

#[tokio::test]
async fn invoices_list_all_sends_origin_and_reads_the_new_columns() {
    let row = json!({
        "id": UUID, "type": "nfe", "companyId": UUID2, "environment": "test",
        "status": "rejected", "number": 7, "accessKey": null, "amount": "10.00",
        "externalId": null, "issuedAt": null, "createdAt": "2026-12-20T00:00:00Z",
        "customerName": "Maria", "description": "Camiseta", "itemCount": 2,
        "scheduledFor": null, "portalFlag": null, "errorCode": "539", "errorMessage": "Duplicidade"
    });
    let (server, corvo) = setup("GET", "/v1/invoices", 200, page(json!([row]), None)).await;
    let params = InvoiceListAllParams {
        origin: Some(InvoiceOrigin::Schedule),
        ..Default::default()
    };
    let result = corvo.invoices().list_all(&params).await.unwrap();
    assert_eq!(result.data[0].item_count, Some(2));
    assert_eq!(result.data[0].customer_name.as_deref(), Some("Maria"));
    assert_eq!(result.data[0].error_code.as_deref(), Some("539"));
    let q = query(&sent(&server).await.0);
    assert_eq!(
        (q["type"].as_str(), q["origin"].as_str()),
        ("all", "schedule")
    );
}

#[tokio::test]
async fn customer_abroad_is_read_and_addressed_by_id() {
    let raw = json!({
        "id": UUID, "taxId": null, "name": "Example Inc", "email": null,
        "foreign": {
            "country": "US", "noTaxIdReason": "a_new_reason", "postalCode": "10001",
            "city": "New York", "region": "NY", "street": "Example Street", "number": "1",
            "district": "Midtown"
        },
        "lastUsedAt": "2026-12-16T00:00:00Z", "createdAt": "2026-12-16T00:00:00Z",
        "updatedAt": "2026-12-16T00:00:00Z"
    });
    let (server, corvo) = setup("GET", &format!("/v1/customers/{UUID}"), 200, data(raw)).await;
    let customer = corvo.customers().get(UUID).await.unwrap();
    assert_eq!(customer.tax_id, "");
    assert_eq!(customer.id.as_deref(), Some(UUID));
    assert_eq!(customer.foreign.as_ref().unwrap().country, "US");
    assert!(serde_json::to_value(&customer).unwrap()["taxId"].is_null());
    sent(&server).await;
}

#[test]
fn service_tax_profile_params_send_the_approximate_taxes() {
    let mut params = ServiceTaxProfileCreateParams::new("Perfil", "010101", "2026-12-01");
    params.pis_cofins_cst = Some("08".into());
    params.approximate_tax_rates = Some(ApproximateTaxRates {
        federal: "13.45".into(),
        state: None,
        municipal: "2.00".into(),
    });
    let body = serde_json::to_value(&params).unwrap();
    assert_eq!(body["pisCofinsCst"], "08");
    assert_eq!(
        body["approximateTaxRates"],
        json!({ "federal": "13.45", "municipal": "2.00" })
    );
    let update = ServiceTaxProfileUpdateParams {
        pis_cofins_cst: Some(None),
        approximate_tax_rates: Some(None),
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(&update).unwrap(),
        json!({ "pisCofinsCst": null, "approximateTaxRates": null })
    );
}
