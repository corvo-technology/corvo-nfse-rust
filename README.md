# corvo-nfse

**The Rust SDK for the [Corvo](https://corvo.tech) NFS-e API.** Register companies, calculate taxes, issue Brazilian service invoices (NFS-e) and goods invoices (NF-e and NFC-e), follow them by webhook and download the PDF and XML, from Rust 1.75+.

- **Async** on `tokio` + `reqwest` with `rustls` (no OpenSSL).
- **`Result`-based errors.** API, network and timeout failures are `Err(CorvoError::…)` values carrying the server's stable `code`, the HTTP `status`, the `request_id` and the field-level `details`. Nothing panics.
- **Pagination built in.** Every list returns `Paginated<T>` (`{ data, pagination }`), and `.iterate(params)` streams every page.
- **Safe retries.** Issuing an invoice and sending an email accept an idempotency key.
- **Webhook signature check** in constant time.

Full API reference: <https://corvo.tech/en/docs>. Machine-readable contract (OpenAPI 0.7.0): <https://corvo.tech/openapi.json>; a copy is vendored in `spec/openapi.json`.

## Install

```toml
[dependencies]
corvo-nfse = "0.7"
tokio = { version = "1", features = ["full"] }
```

## Quickstart

Start with a `corvo_test_...` key: invoices issued with it have no fiscal value.

```rust
use corvo_nfse::Corvo;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let corvo = Corvo::builder()
        .api_key("corvo_test_...") // or set CORVO_API_KEY
        // .base_url("https://api.corvo.tech") // default; also read from CORVO_BASE_URL
        .build()?;

    let page = corvo.companies().list(Default::default()).await?;
    println!("{} companies", page.data.len());
    Ok(())
}
```

### Register a company

```rust
use corvo_nfse::{CompanyCreateParams, TaxRegime};

let company = corvo
    .companies()
    .create(&CompanyCreateParams {
        legal_name: "Empresa Exemplo Ltda".into(),
        tax_id: "11222333000181".into(),
        tax_regime: TaxRegime::SimplesNacional, // MEI or SimplesNacional: the only regimes Corvo serves
        simples_rate: Some("6.54".into()), // required for Simples Nacional: effective DAS rate (%)
        simples_iss_rate: None,
        municipality_code: "3550308".into(), // IBGE code, 7 digits
        default_service_code: Some("010101".into()), // used when an invoice omits service.code
        trade_name: None,
        municipal_reg: None,
        send_municipal_reg: None,
        simple_national: None,
        special_regime: None,
        address: None,
    })
    .await?;
```

In `live`, also upload the A1 certificate with `corvo.certificates().upload(...)`. The company is ready when `company.status` is `"ready"` and `company.setup_gaps` is empty.

### Issue up to 50 invoices at once

`create_batch` takes 1 to 50 items (they can belong to different companies). Items are checked one by one: valid ones are saved together, invalid ones come back `rejected` and are not saved. Send an `idempotency_key` per item, so repeating the batch after a timeout returns the saved ones with `replayed`. To declare a deduction from the ISS base, set `deduction` on the invoice (greater than 0 and less than `amount` minus `discount`).

```rust
use corvo_nfse::{InvoiceBatchItem, InvoiceCreateParams, InvoiceServiceInput};

let item = |row: u32, amount: f64| InvoiceBatchItem {
    invoice: InvoiceCreateParams {
        company_tax_id: Some("11222333000181".into()),
        service: InvoiceServiceInput { description: Some("Consultoria".into()), ..Default::default() },
        amount,
        competence_date: "2026-10-16".into(),
        ..Default::default()
    },
    idempotency_key: Some(format!("sheet-row-{row}")),
};

let batch = corvo.invoices().create_batch(&[item(2, 150.5), item(3, 300.0)]).await?;
for result in batch.results.iter().filter(|r| r.status == "rejected") {
    println!("{} {:?}", result.index, result.error);
}
```

The route allows 10 batches per minute per tenant (`429` with `Retry-After`).

### Estimate the taxes before issuing

Nothing is issued, stored or charged.

```rust
use corvo_nfse::{InvoiceCreateParams, InvoiceServiceInput};

let estimate = corvo
    .invoices()
    .calculate(&InvoiceCreateParams {
        company_tax_id: Some("11222333000181".into()),
        service: InvoiceServiceInput {
            description: Some("Consultoria".into()),
            ..Default::default()
        },
        amount: 1500.0,
        competence_date: "2026-10-16".into(),
        ..Default::default()
    })
    .await?;
// estimate.status is "ready" or "blocked": a fiscal gap is data, not an error.
```

### Issue an invoice

Issuing is asynchronous: a successful call means the request was accepted, not that the invoice is authorized. Follow the status with `invoices().get()` or webhooks.

```rust
use corvo_nfse::{InvoiceCreateParams, InvoiceCustomerInput, InvoiceServiceInput};

let invoice = corvo
    .invoices()
    .create(
        &InvoiceCreateParams {
            company_tax_id: Some("11222333000181".into()), // or company_id
            // The customer is optional; when sent, tax_id (CPF or CNPJ) is required.
            customer: Some(InvoiceCustomerInput {
                tax_id: "52998224725".into(),
                name: Some("Cliente".into()),
                email: Some("cliente@example.com".into()),
                ..Default::default()
            }),
            service: InvoiceServiceInput {
                description: Some("Consultoria".into()), // code and city default to the company's
                ..Default::default()
            },
            amount: 150.50,
            competence_date: "2026-10-16".into(),
            ..Default::default()
        },
        Some("order-42"), // idempotency key: the same key never issues twice
    )
    .await?;
println!("queued {}", invoice.id);
```

`create` returns an `InvoiceCreated`: the invoice for an immediate issuance, or a `Schedule` when `options.type` is `Schedule` or `Recurring` (see below).

### Schedule or repeat an invoice

`options.type` `Schedule` or `Recurring` create a *schedule* (answer `202`): the note only exists when it runs (09:00 America/Sao_Paulo, Monday to Friday). `competence_date` is the first run and must be from tomorrow on.

```rust
use corvo_nfse::{Frequency, InvoiceOptions, InvoiceType, RecurrenceOptions};

let created = corvo.invoices().create(&InvoiceCreateParams {
    company_tax_id: Some("11222333000181".into()),
    service: InvoiceServiceInput { description: Some("Mensalidade".into()), ..Default::default() },
    amount: 300.0,
    competence_date: "2026-12-01".into(),
    options: Some(InvoiceOptions {
        invoice_type: Some(InvoiceType::Recurring),
        recurrence: Some(RecurrenceOptions { frequency: Frequency::Monthly, ends_on: None }),
        ..Default::default()
    }),
    ..Default::default()
}, Some("mensalidade-acme")).await?;
let schedule = created.into_schedule().expect("a schedule");

let runs = corvo.schedules().list_runs(&schedule.id, None, None).await?;
corvo.schedules().pause(&schedule.id).await?; // also resume, cancel, update, list, get
```

### Look up a CNPJ, saved customers and favorite services

```rust
let company = corvo.cnpj().lookup("11222333000181").await?;
println!("{} ({})", company.legal_name, company.situation);

let customers = corvo.customers().search(&Default::default()).await?; // also get, update, remove, iterate
let favorites = corvo.service_favorites().list("company-uuid").await?; // also create, remove
```

### Send the monthly package to the accountant

```rust
corvo.accountant_package().update("company-uuid", Some("contador@example.com")).await?;
let sent = corvo.accountant_package().send("company-uuid", "2026-10").await?;
let zip = corvo.invoice_package().download("company-uuid", "2026-10", None).await?; // bytes of the ZIP
```

### Import a spreadsheet

```rust
use corvo_nfse::{ImportEmitParams, ImportStartParams};

let started = corvo.imports().start(&ImportStartParams::new(std::fs::read("notas.csv")?).file_name("notas.csv")).await?;
// poll corvo.imports().get(&started.id) until status is Ready, fix rows with update_row, then:
corvo.imports().emit(&started.id, &ImportEmitParams::default()).await?;
```

Also in the SDK: substitute an authorized invoice (`invoices().substitute`), resolve `manual_review` (`invoices().review`), the DPS numbering (`dps_sequence()`), fiscal profiles, service tax profiles and payment platform integrations (`integrations()`, `integration_connections()`, `integration_operations()`).

### NF-e and NFC-e

NF-e (goods, model 55) and NFC-e (sale to the final consumer, model 65) go through the same `invoices()` resource. They run in test mode for now: with a live key the API answers `NFE_PRODUCTION_DISABLED`. Corvo does not calculate taxes: you inform the CFOP, the NCM and the CSOSN of each item. Fill the company first with `companies().update_nfe_settings`, and always send an idempotency key when issuing.

```rust
use corvo_nfse::*;

let item = NfeItem::new("CAM-01", "Camiseta", "61091000", "5102", "UN", 2.0, 50.0);

// 1. Preview the approximate taxes and the Simples credit (nothing is stored or charged).
let calc = corvo.invoices()
    .calculate_product(&ProductCalculateParams::new(
        "company_id",
        NfeDocumentType::Nfe,
        vec![NfeCalculateItem { ncm: "61091000".into(), cfop: "5102".into(), quantity: 2.0, unit_price: 50.0, ..Default::default() }],
    ))
    .await?;
println!("{} warnings", calc.warnings.len());

// 2. Dry-run: every validator and the official XSD, without calling the SEFAZ.
let recipient = NfeRecipient {
    tax_id: "52998224725".into(),
    name: "Maria".into(),
    ind_ie_dest: 9, // 1 contributor, 2 exempt, 9 non-contributor
    address: NfeAddress { street: "Rua das Flores".into(), number: "20".into(), district: "Centro".into(),
        zip: "01310100".into(), city_code: "3550308".into(), city: "Sao Paulo".into(), state: "SP".into(), complement: None },
    ..Default::default()
};
let mut params = NfeCreateParams::new("company_id", recipient, vec![item.clone()], vec![NfePayment::new("17", 100.0)]);
params.external_id = Some("pedido-9".into());
corvo.invoices().validate_nfe(&params, false).await?; // a problem is a 422 with every issue in `details`

// 3. Issue (answers `queued`; the result comes by webhook `nfe.document.*` or by polling).
let accepted = corvo.invoices().create_nfe(&params, Some("pedido-9-v1")).await?
    .into_accepted().expect("queued");

// 4. Read it: `get_any` tells NFS-e, NF-e and NFC-e apart by `type`.
if let Some(nfe) = corvo.invoices().get_any(&accepted.id).await?.into_nfe() {
    println!("{:?} key {:?} total {}", nfe.status, nfe.access_key, nfe.totals.v_nf);
}

// 5. Cancel (authorized only; 15 to 255 characters) or send a correction letter (CC-e, NF-e only).
corvo.invoices().cancel_nfe(&accepted.id, "Pedido cancelado pelo cliente antes da entrega").await?;
corvo.invoices().correct(&accepted.id, "Corrigir o endereco de entrega para Rua das Flores, 20").await?;

// 6. Find a note by your own reference (exact; 404 when none, 409 EXTERNAL_ID_AMBIGUOUS when many).
let note = corvo.invoices().get_by_external_id("pedido-9").await?;
```

An NFC-e is the same without the recipient (optional) and with `NfceCreateParams`, `create_nfce`, `validate_nfce`; `contingency: Some(NfceContingency::Offline)` answers at once with the signed note (`NfeCreated::Offline`). An NFC-e can be cancelled for a short time after the authorization (30 minutes in SP) and has no correction letter. Also available: `list_nfe` / `list_all`, `resubmit_nfe` (fix a `rejected` note), `discard` and `sync` (`reconciliation_required` or `manual_review`), `inutilize` + `list_inutilizations` + `number_gaps` for skipped numbers, `nfe_timeline`, `pdf_with_layout` (DANFCE `80mm` or `a4`), saved products (`service_favorites().list_products` / `create_product`) and `NFE_WEBHOOK_EVENTS`.

### Office mode (accountants)

An accountant's office issues for many companies with one certificate and the power of attorney each company grants. It is off by default: the operator enables it on the installation and each workspace turns it on. NF-e and NFC-e still need the own certificate of the company.

```rust
use corvo_nfse::*;

corvo.settings().update(&TenantSettingsUpdateParams { proxy_mode: Some(true), ..Default::default() }).await?;

let pfx = std::fs::read("escritorio.pfx")?;
let certificate = corvo.certificates().upload_office(&CertificateUploadParams::new(pfx, "senha-do-certificado")).await?;
// also list_office, replace_office (moves every company at once) and remove_office

let mut row = CompanyBatchItem::new("11222333000181");
row.aliquota = Some("6.54".into()); // Simples Nacional rows need it
let batch = corvo
    .companies()
    .create_batch(&CompanyBatchParams { items: vec![row], certificate_id: Some(certificate.id) }) // up to 100 rows
    .await?;
for answer in batch.results.iter().filter(|r| r.status == "error") {
    println!("{} {:?}", answer.cnpj, answer.code); // codes are open strings
}

// Companies whose power of attorney the government refused.
let problems = corvo.companies().list_by_proxy_status("problem", Default::default()).await?;
```

To register one company with an opening date or a DPS series, use `companies().create_with(&params, &CompanyCreateOptions { .. })`. `dps_sequence().set_series` changes the series before the first DPS number is used.

### MEI yearly limit

```rust
let limit = corvo.mei_limit().get("company-uuid", None).await?; // the current year
if limit.applicable {
    println!("{:?}% used, status {:?}", limit.percent_used, limit.status);
}
// What was billed outside Corvo (replaces the previous value; 0 clears it).
corvo.mei_limit().set_manual_revenue("company-uuid", 2026, 12500.50).await?;
```

A note that passes the limit is still issued, with `warnings` on the answer (`Invoice`, `NfeAccepted`, `NfeValidation`).

### NF-e sold on a marketplace

```rust
use corvo_nfse::*;

let marketplace = corvo
    .nfe_marketplaces()
    .save("company-uuid", &NfeMarketplaceSaveParams {
        name: "Loja Exemplo".into(),
        cnpj: "11.222.333/0001-81".into(),
        store_id: "minha-loja".into(),
    })
    .await?; // also list and remove

// `params` is the NfeCreateParams of the NF-e section above.
params.ind_pres = Some(2); // internet; this is the default with an intermediary
params.intermediary = Some(marketplace.intermediary());
```

### Customers abroad and foreign trade

A customer outside Brazil is saved with an `id` and `foreign`, and an empty `tax_id`: pass the `id` to `customers().get`, `update` and `remove`. A service sold to them needs `service.foreign_trade`.

```rust
use corvo_nfse::{ForeignTrade, InvoiceServiceInput};

let service = InvoiceServiceInput {
    description: Some("Software development".into()),
    foreign_trade: Some(ForeignTrade {
        service_mode: "1".into(),
        relationship: "0".into(),
        currency: "220".into(), // USD
        amount_in_currency: 1500.50,
        support_mechanism_provider: "01".into(),
        support_mechanism_taker: "01".into(),
        temporary_goods_movement: "1".into(),
        ..Default::default()
    }),
    ..Default::default()
};
```

### Workspaces (one for each client)

A workspace keeps its own companies, invoices, customers and webhooks, and uses your plan. You need a `full_access` key and an **active paid plan** (with a test key too).

```rust
use corvo_nfse::*;

// 1. Create a workspace for a client. The same external_id again returns the same one.
let mut params = WorkspaceCreateParams::new("Cliente Exemplo");
params.external_id = Some("cliente-1".into());
params.monthly_limit = Some(100);
let workspace = corvo.workspaces().create(&params, Some("cliente-1")).await?; // no API key is created

// 2. Store workspace.id next to the client in your database.

// 3. Issue an invoice for it: same key, a client bound to the workspace.
let client = corvo.with_workspace(workspace.id.as_str()); // `corvo` does not change
let invoice = client
    .invoices()
    .create(
        &InvoiceCreateParams {
            company_tax_id: Some("11222333000181".into()), // a company registered in that workspace
            service: InvoiceServiceInput { description: Some("Consultoria".into()), ..Default::default() },
            amount: 150.50,
            competence_date: "2026-12-26".into(),
            ..Default::default()
        },
        Some("cliente-1-pedido-1"),
    )
    .await?;

// 4. Read the usage of your plan and of each workspace.
let usage = corvo.workspaces().usage().await?;
for row in &usage.workspaces {
    println!("{}: {} used, {:?} left", row.name, row.used, row.remaining);
}

// Change the limit: Some(None) removes it, leaving the field None keeps it.
corvo.workspaces().update(&workspace.id, &WorkspaceUpdateParams { monthly_limit: Some(None), ..Default::default() }).await?;
```

Something of another workspace answers **404**, like something that does not exist. To send the header on every call of a client, use `Corvo::builder().workspace_id(id)`; `without_workspace()` goes back to the workspace of the key. The `/workspaces*`, `/plans` and health routes never send it. A webhook event says where it happened in `WebhookEvent::workspace_id`. Errors are `CorvoError::Api` with codes such as `ERROR_WORKSPACE_PLAN_REQUIRED` and `ERROR_WORKSPACE_NOT_FOUND`.

### Cancel an invoice

`cancel` takes a reason (`IssueError`, `ServiceNotProvided` or `Other`) and an optional description. To cancel an `authorized` invoice, or one still `processing`, the API requires a description of 15 to 255 characters; for a `queued` invoice it is optional.

```rust
use corvo_nfse::{InvoiceCancelParams, InvoiceCancellationReason, InvoiceStatus};

let params = InvoiceCancelParams::new(InvoiceCancellationReason::IssueError)
    .description("Issued with the wrong amount");
let invoice = corvo.invoices().cancel("inv_…", &params).await?;
// queued -> Cancelled right away; authorized -> Cancelling while the Sefin
// processes it; processing -> stays Processing with cancellation_requested_at set.

// Later, check the result:
let invoice = corvo.invoices().get("inv_…").await?;
match invoice.status {
    InvoiceStatus::Cancelled => println!("cancelled at {:?}", invoice.cancelled_at),
    InvoiceStatus::Cancelling => println!("still cancelling"),
    InvoiceStatus::Authorized => println!("rejected: {:?}", invoice.last_error_message),
    other => println!("status {}", other.as_str()),
}
```

Invoices in `retry_pending`, `reconciliation_required` or `manual_review` fail with `CorvoError::Api` status `409` and code `ERROR_INVOICE_NOT_CANCELLABLE`. An invalid description fails with `422`. The `nfse.invoice.cancelled` and `nfse.invoice.cancellation_rejected` webhooks report the outcome. Cancelling an authorized NFS-e does not refund the credit.

### Error handling

```rust
use corvo_nfse::CorvoError;

match corvo.invoices().get("inv_…").await {
    Ok(invoice) => println!("{invoice:?}"),
    Err(CorvoError::Api { status, code, details, request_id, .. }) => {
        eprintln!("API error {status} ({code}), request {request_id:?}: {details:?}");
    }
    Err(e @ CorvoError::Timeout) => eprintln!("retry later: {e}"),
    Err(e) => eprintln!("fatal: {e}"),
}
```

`CorvoError` variants: `Api` (with `status`, `code`, `message`, `details`, `request_id`, `retry_after`), `Network`, `Timeout`, `InvalidUrl`, `Config`.

### Iterate every page

```rust
let all: Vec<_> = corvo.invoices().iterate(&Default::default()).collect().await?; // a failed page is the first Err
```

### Download the PDF or XML

The invoice must be `authorized` and have its documents ready.

```rust
let pdf = corvo.invoices().pdf("inv_…").await?;
std::fs::write(pdf.file_name.as_deref().unwrap_or("invoice.pdf"), &pdf.bytes)?;
```

### Verify webhook signatures

```rust
use corvo_nfse::verify_signature;

// raw_body: the request body bytes exactly as received (do not re-serialize);
// the header is X-Corvo-Signature.
if verify_signature(&raw_body, signature_header, "whsec_…") {
    // authentic: deduplicate by the event id, the same event can arrive twice
}
```

## Resources

All 128 operations of the contract are covered (`tests/contract_coverage.rs` checks them against `spec/openapi.json`).

| Namespace | Operations |
|---|---|
| `corvo.companies()` | `create`, `create_with`, `create_batch`, `list_by_proxy_status`, `iterate_by_proxy_status`, `list`, `iterate`, `get`, `update`, `remove`, `nfe_settings`, `update_nfe_settings` |
| `corvo.workspaces()` | `create`, `list`, `iterate`, `get`, `update`, `usage` |
| `corvo.certificates()` | `upload`, `list`, `remove`, `list_office`, `upload_office`, `replace_office`, `remove_office` |
| `corvo.settings()` / `corvo.mei_limit()` | `get`, `update` / `get`, `set_manual_revenue` |
| `corvo.nfe_marketplaces()` | `list`, `save`, `remove` |
| `corvo.invoices()` | `create`, `create_batch`, `calculate`, `list`, `iterate`, `get`, `events`, `pdf`, `xml`, `download_url`, `send_email`, `cancel`, `substitute`, `overview`, `review`, `get_any`, `get_by_external_id`, `create_nfe`, `create_nfce`, `validate_nfe`, `validate_nfce`, `calculate_product`, `resubmit_nfe`, `resubmit_nfce`, `list_nfe`, `iterate_nfe`, `list_all`, `iterate_all`, `nfe_timeline`, `cancel_nfe`, `correct`, `discard`, `sync`, `inutilize`, `list_inutilizations`, `iterate_inutilizations`, `number_gaps`, `send_email_with`, `pdf_with_layout` |
| `corvo.schedules()` | `list`, `iterate`, `get`, `update`, `pause`, `resume`, `cancel`, `list_runs`, `list_runs_of_type` |
| `corvo.imports()` | `start`, `list`, `get`, `emit`, `rows`, `iterate_rows`, `update_row`, `discard`, `download_template`, `download_errors` |
| `corvo.customers()` / `corvo.cnpj()` | `search`, `iterate`, `get`, `update`, `remove` / `lookup` |
| `corvo.service_favorites()` | `list`, `create`, `remove`, `list_products`, `create_product` |
| `corvo.accountant_package()` / `corvo.invoice_package()` | `get`, `update`, `send`, `list_sends` / `summary`, `download` |
| `corvo.fiscal_profiles()` / `corvo.service_tax_profiles()` / `corvo.dps_sequence()` | `list`, `upsert`, `approve` / `list`, `create`, `update`, `remove`, `approve` / `get`, `set`, `set_series`, `check`, `confirm` |
| `corvo.integrations()` / `.integration_connections()` / `.integration_operations()` | `list_providers` / `list`, `create`, `get`, `validate`, `update_credentials`, `activate`, `pause`, `disconnect`, `list_rules`, `replace_rules`, `list_events`, `list_operations` / `list_pending`, `get`, `ignore`, `resolve`, `complete_customer`, `retry` |
| `corvo.webhooks()` | `list`, `create`, `remove`, `test`, `.deliveries().{list, iterate, stats, retry}` |
| `corvo.credits()` | `balance`, `plans`, `history`, `iterate_history`, `preview_purchase` |
| `corvo.billing()` | `plan`, `usage` |
| `corvo.fiscal_portal()` | `status` |
| `corvo.plans()` | `list`, `get` (public price catalog, no API key), `quote` (outside the contract) |
| `corvo.health()` | `live`, `ready` |

Changing plans and the billing portal exist only in the dashboard, so they are not in the SDK.

## Configuration

| Option | Environment | Default |
|---|---|---|
| `api_key` | `CORVO_API_KEY` | required |
| `base_url` | `CORVO_BASE_URL` | `https://api.corvo.tech` |
| `prefix` | none | `v1` |
| `timeout` | none | 30s |
| `allow_insecure_http` | none | `false` (`http://` only for loopback and private hosts) |

## Behavior

- **Auth.** Every request sends `X-API-Key`. Keys are `corvo_test_...` or `corvo_live_...` and belong to one account and environment; the key decides the environment. The optional `Corvo-Workspace` header picks a workspace (see Workspaces).
- **Plans.** Plan slugs are `free`, `solo`, `equipe`, `empresa` and `escala` (plus `self-hosted`): treat the slug as an open string and read the allowances from the plan.
- **Environment.** Webhooks and integration connections are tied to the environment of the key that created them: manage live ones with a `corvo_live_` key. Webhook URLs on private networks are refused.
- **Responses.** Single resources and list items come back as the API's `data`; lists add `pagination`. Optional fields are `Option<_>`.
- **Errors.** `code` is the API's `ERROR_*` code, falling back to `http_<status>`; local failures use `network_error` and `timeout`. On `429`, `retry_after` holds the seconds to wait.

## Development

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test       # wiremock tests; the contract test is #[ignore] without env
cargo doc --no-deps
```

The contract test in `tests/contract.rs` runs only when `CORVO_API_KEY` and `CORVO_BASE_URL` point to a reachable instance.

## License

MIT, see [LICENSE](LICENSE).
