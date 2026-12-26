# Changelog

## 0.7.0

Aligns the SDK with API contract 0.7.0 (128 operations): workspaces. No method, type or field was removed or renamed, and a client without a workspace sends the same requests as before.

### Added

- `workspaces().{create, list, iterate, get, update, usage}`, with `Workspace`, `WorkspaceCreateParams`, `WorkspaceUpdateParams`, `WorkspaceListParams`, `WorkspaceUsageReport` and `WorkspaceUsageRow`. Needs a `full_access` key; creating needs an active paid plan.
- Header `Corvo-Workspace`: `CorvoBuilder::workspace_id`, `Corvo::with_workspace` and `Corvo::without_workspace`. Never sent on `/workspaces*`, `/plans` or health routes. A blank id is a `CorvoError::Config`.
- `Corvo` is `Clone`.
- `WebhookEvent` (with `workspace_id`), `WebhookDelivery.workspace_id` and `QuotaStatus.shared`.
- The vendored contract is now 0.7.0 (`spec/openapi.json`, with its `CHANGELOG.md` and `README.md`).
- Error codes `ERROR_WORKSPACE_*` and `ERROR_ACCOUNT_DELETION_PENDING` arrive in `CorvoError::Api`. `QuotaStatus.reason` can be `workspace_limit_reached` and `CreditTransaction.source` can be `shared` (both are strings).

### Notes

- New public fields on `WebhookDelivery` and `QuotaStatus` mean that a struct literal (or an exhaustive pattern) of them without `..` no longer compiles.

## 0.6.0

Aligns the SDK with API contract 0.6.0 (123 operations), including the contract changes of 0.5.0 and the unreleased ones published with it. No method was removed or changed. There is no 0.5.0 of this crate.

### Added

- Office mode: `settings().{get, update}`, `certificates().{list_office, upload_office, replace_office, remove_office}`, `companies().{create_batch, create_with, list_by_proxy_status, iterate_by_proxy_status}` and `dps_sequence().set_series`.
- MEI yearly limit: `mei_limit().{get, set_manual_revenue}`, and `warnings` on `Invoice`, `NfeAccepted` and `NfeValidation`.
- NF-e marketplaces: `nfe_marketplaces().{list, save, remove}`; `ind_pres` and `intermediary` on `NfeCreateParams`.
- `Company`: `certificate_id`, `dps_series`, `opening_date`, `proxy_status`, `proxy_checked_at`, `proxy_last_error`; `CompanyUpdateParams`: `certificate_id`, `opening_date`.
- `Certificate.purpose`; `Invoice.certificate` and `authorized_by`; `CnpjProfile.opening_date`; `SavedCustomer.id` and `foreign`.
- Foreign trade (`InvoiceServiceInput.foreign_trade`, also in the service snapshot); `number`, `complement`, `district` and `city_code` on the customer address of an invoice.
- Service tax profiles: `pis_cofins_cst` and `approximate_tax_rates`.
- `InvoiceSummary`: `customer_name`, `description`, `item_count`, `scheduled_for`, `portal_flag`, `error_code`, `error_message`; `InvoiceListAllParams.origin`.
- `IntegrationOperationDetail.remembers_customer`.

### Changed

- `SavedCustomer.tax_id` is empty for a customer abroad, and `Certificate.company_id` is empty for an office certificate (both are `null` on the wire). The type stays `String`.
- `FiscalWarning.step` defaults to empty when the API names none.
- The vendored `spec/openapi.json` and the contract-coverage test are now at 0.6.0 / 123 operations. The test looks for each method in the file of its own resource.

### Notes

- New public fields mean that a struct literal (or an exhaustive pattern) of an existing type without `..` no longer compiles; this affects `CompanyUpdateParams`, `NfeCreateParams`, `InvoiceListAllParams`, `InvoiceServiceInput`, `InvoiceCustomerAddressInput`, the service tax profile params and the response types. Use `..Default::default()` or the `new` constructors; method calls are unchanged. `CompanyCreateParams`, `CompanyListParams` and `DpsSequenceSetParams` did not change.
- Error codes and the new status fields are open strings.

## 0.4.0

Aligns the SDK with API contract 0.4.0 (111 operations): NF-e (model 55), NFC-e (model 65) and the rest. No public method was removed or changed.

### Added

- NF-e and NFC-e on `invoices()`: `create_nfe`, `create_nfce` (`NfeCreated`: queued, off-line NFC-e or schedule), `validate_nfe`, `validate_nfce`, `calculate_product` (preview of approximate taxes, Simples credit and warnings), `resubmit_nfe`, `resubmit_nfce`, `get_any` (`AnyInvoice`: NFS-e, NF-e or NFC-e by `type`), `get_by_external_id` (exact, 404, 409 `EXTERNAL_ID_AMBIGUOUS`), `list_nfe` / `iterate_nfe`, `list_all` / `iterate_all` (`type=all`), `nfe_timeline`, `cancel_nfe`, `correct` (correction letter, CC-e), `discard`, `sync`, `inutilize`, `list_inutilizations` / `iterate_inutilizations`, `number_gaps`, `send_email_with` (`regenerate_link`), `pdf_with_layout` (DANFCE `80mm` / `a4`).
- Types: `Nfe`, `NfeItem`, `NfeItemTax` (CSOSN, `pCredSN`, ...), `NfeRecipient`, `NfceRecipient`, `NfeAddress`, `NfePayment` (`tPag`, `amount`, `card`), `NfeTotals`, `NfeEvent`, `NfeStatus`, `NfeInutilization`, `NfeNumberGap`, `NfeValidation`, `ProductCalculation` and `NfeWarning` (`{code, message}`), `InvoiceSummary`, `InvoiceKind`.
- `companies().nfe_settings(id, check_sefaz)` and `update_nfe_settings` (state registration, CRT, series, Simples defaults, readiness).
- `ErrorDetail` also carries `id`, `kind`, `status` and `created_at`, and `CorvoError::details()` returns the list: on the 409 `EXTERNAL_ID_AMBIGUOUS` of `get_by_external_id` it holds the matching notes.
- `service_favorites().list_products` / `create_product` (saved products for the NF-e and NFC-e items).
- Saved customers have `address`, `ind_ie_dest` and `state_registration` (also on `CustomerUpdateParams`). `CnpjProfile` has `cnae`, `secondary_cnaes` and `suggested_service_code`.
- `dps_sequence().check` (asks the government which next DPS numbers are used) and `confirm`.
- `integration_operations()`: `list_pending`, `get`, `ignore`, `resolve`.
- `schedules()`: `type` (`nfse` or `nfe`) on `Schedule`, a `document_type` filter on `list` and `list_runs_of_type`.
- Webhooks: `NFE_WEBHOOK_EVENTS` (the `nfe.*` and `nfce.*` events); deliveries have `document_id` and `invoice_id`, and can be filtered by `invoice_id`, `document_id`, `event_type` and `status` (`hours` up to 720).
- `InvoiceListParams.origin` filter; `InvoiceOverview.recent_notes` (NFS-e, NF-e and NFC-e together; `recent_invoices` keeps only the NFS-e); `PortalStatus.authorities` and `connection`; `QuotaStatus.avulso_balance`; new fields on integration providers and operations.

### Changed

- Fixed: path segments were percent-encoded twice (`%2F` was sent as `%252F`), which broke ids with special characters such as an `externalId`.
- The vendored `spec/openapi.json` and the contract-coverage test are now at 0.4.0 / 111 operations.

### Notes

- New public fields on parameter structs (`InvoiceListParams.origin`, `ScheduleListParams.document_type`, `CustomerUpdateParams.address`, `.ind_ie_dest`, `.state_registration`, `WebhookDeliveryListParams`) mean that a struct literal without `..Default::default()` no longer compiles; method calls are unchanged.
- `invoices().get` and `list` stay NFS-e only; use `get_any` or `list_nfe` for NF-e and NFC-e.
- The structured `details` of a `409 EXTERNAL_ID_AMBIGUOUS` (`matches`) and the NF-e error `type` are not exposed on `CorvoError::Api` yet; the `code` is.

## 0.3.0

Aligns the SDK with API contract 0.3.0 (94 operations).

### Breaking

- Plan slugs are now `free`, `solo`, `equipe`, `empresa`, `escala` (and `self-hosted`); `developer`, `growth`, `scale` and `volume` are gone. Slugs are open strings.
- `invoices().create` returns `InvoiceCreated` (an invoice, or a `Schedule` for `SCHEDULE` and `RECURRING`); use `.into_invoice()` / `.into_schedule()`.
- `CreditBalance`: removed `tenant_id`, `overage_units` and `overage_amount_cents`; added `plan_remaining` and `avulso_balance`; `balance` and `hard_limit` are `i64` (`balance` includes the loose notes).
- `BillingUsage`: removed `overage_units` and `overage_amount_cents`; added `avulso_balance`; `hard_limit` is `i64`. `BillingSubscription` gained `stripe_portal_available`, `stripe_subscription` and `pix_subscription`. The 404 of a workspace without a plan has code `NO_PLAN_ASSIGNED`.
- `Invoice` follows the contract: removed `document_key_version`; `service_snapshot.{code, description, municipality_code}`, `fiscal_provider` and `fiscal_schema_version` are required; `documents_status` and the e-mail statuses are enums; `InvoiceStage` has `Cancelled`.
- `InvoiceCustomerInput.tax_id` is now `Option<String>` (a customer outside Brazil uses `foreign`).
- `invoices().send_email` takes the optional destination: `send_email(id, email, idempotency_key)`.
- `InvoiceEvent.from_status` / `to_status` are strings.
- `Company` no longer has `deleted_at`; `TaxRegime` has `LucroPresumido` and `LucroReal`.
- `WebhookDeliveryListParams.hours` and `deliveries().stats(hours)` are `f64`. `WebhookTestResult` carries `error` and `status_code`.
- `Webhook` has `environment`: a test key can no longer reach live webhooks; URLs on private networks are rejected. `WEBHOOK_EVENTS` has 12 events (`nfse.invoice.taker_rejected`).

### Added

- Public plan prices, no API key needed: `plans().list(limit, cursor, cycle)` and `plans().get(slug, cycle)` return `PlanPrice` (`monthly_equivalent_cents`, `charge_total_cents`; `cycle` is `monthly` or `annual`). `PlanQuote` is replaced by `PlanPrice`.

- Resources: `customers()`, `cnpj()`, `service_favorites()`, `accountant_package()`, `invoice_package()`, `schedules()`, `imports()` (multipart upload, template and errors CSV), `fiscal_profiles()`, `service_tax_profiles()`, `dps_sequence()`, `integrations()`, `integration_connections()`, `integration_operations()`, `fiscal_portal()`.
- `invoices()`: `substitute`, `overview`, `review`; `customer_tax_id` filter on `list`; `purchase_order`, `notes`, `options.recurrence` and `customer.foreign` on create; new invoice fields `substitutes_invoice_id`, `substitution_description`, `portal_flag`.
- `credits().preview_purchase(units)` (`GET /credits/purchase/preview`).
- `tests/contract_coverage.rs` checks every operationId of the vendored `spec/openapi.json`.

### Changed

- `invoice_package().summary` returns `total` as a decimal `String` (`"1234.50"`), not a number.
- `CompanyUpdateParams.tax_id` is removed: the CNPJ cannot be changed.
- `invoices().send_email` without an address and `imports().emit` without `send_email` send no body.
- Nullable fields of the contract (company address, trade name, rates; invoice e-mail status, cancellation reason, portal flag; calculation `classification`, `applicability`, `calculation`) deserialize as `None`/null. `error.details` of a batch result can be a list or an object.

- Version, `User-Agent` and `VERSION` are `0.3.0`.
- `Transport` supports `PUT`; downloads can set `Accept` (ZIP, CSV).
- `POST /invoices/calculate` is read as `{ data }` (the API wraps it, although `openapi.json` shows it bare).
