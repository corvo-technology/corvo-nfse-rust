//! NF-e (model 55) and NFC-e (model 65) types.
//!
//! Requests and responses use `camelCase`; a few fiscal fields keep the exact
//! SEFAZ spelling (`tPag`, `pCredSN`, `indIeDest`, ...) and are renamed
//! explicitly. Money in requests is a number in reais; money in responses is a
//! decimal string.

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::types::common::Environment;
use crate::types::invoice::{DocumentsStatus, EmailStatus, Invoice, InvoiceOptions};

wire_enum! {
    /// Kind of a fiscal note of goods.
    NfeDocumentType {
        /// NF-e, model 55 (goods, between companies).
        Nfe => "nfe",
        /// NFC-e, model 65 (sale to the final consumer).
        Nfce => "nfce",
    }
}

wire_enum! {
    /// Kind of any note, as `GET /invoices?type=all` and the overview tell them apart.
    InvoiceKind {
        /// NFS-e (service).
        Nfse => "nfse",
        /// NF-e (model 55).
        Nfe => "nfe",
        /// NFC-e (model 65).
        Nfce => "nfce",
    }
}

wire_enum! {
    /// State of an NF-e or NFC-e.
    NfeStatus {
        /// Waiting to be sent.
        Queued => "queued",
        /// Off-line NFC-e signed and waiting to be transmitted.
        ContingencyPending => "contingency_pending",
        /// Being sent to the SEFAZ.
        Processing => "processing",
        /// Authorized.
        Authorized => "authorized",
        /// Rejected by the SEFAZ: fix it with `resubmit_nfe` or discard it.
        Rejected => "rejected",
        /// Denied (uso denegado).
        Denied => "denied",
        /// Waiting for a new attempt.
        RetryPending => "retry_pending",
        /// The answer of the SEFAZ is not known yet: use `sync`.
        ReconciliationRequired => "reconciliation_required",
        /// Needs a person: use `sync` or discard.
        ManualReview => "manual_review",
        /// Cancellation event being processed.
        Cancelling => "cancelling",
        /// Cancelled.
        Cancelled => "cancelled",
        /// Rejected and discarded; its number is a gap.
        Discarded => "discarded",
    }
}

wire_enum! {
    /// CSOSN of the Simples Nacional supported by Corvo.
    Csosn {
        /// 102: taxed without credit permission.
        Csosn102 => "102",
        /// 101: taxed with credit permission.
        Csosn101 => "101",
        /// 400: not taxed by the Simples.
        Csosn400 => "400",
        /// 500: ICMS charged by substitution.
        Csosn500 => "500",
    }
}

wire_enum! {
    /// `contingency` of an NFC-e.
    NfceContingency {
        /// Number, sign and answer at once; transmit later.
        Offline => "offline",
    }
}

wire_enum! {
    /// DANFCE paper of the PDF.
    NfcePdfLayout {
        /// Thermal-printer cupom (default).
        Mm80 => "80mm",
        /// A4 sheet.
        A4 => "a4",
    }
}

wire_enum! {
    /// State of an inutilization request.
    InutilizationStatus {
        /// Waiting for the SEFAZ.
        Pending => "pending",
        /// Approved.
        Homologada => "homologada",
        /// Refused by the SEFAZ.
        Rejected => "rejected",
    }
}

wire_enum! {
    /// Where an invoice came from (`origin` filter of the list).
    InvoiceOrigin {
        /// Issued in the web app.
        Dashboard => "dashboard",
        /// Issued by the API.
        Api => "api",
        /// A sale of a connected payment platform.
        Integration => "integration",
        /// A scheduled or recurring invoice.
        Schedule => "schedule",
        /// A spreadsheet import.
        Import => "import",
    }
}

/// Address of the NF-e recipient (or of an NFC-e consumer).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeAddress {
    /// Street (2 to 60 characters).
    pub street: String,
    /// Number (1 to 60 characters).
    pub number: String,
    /// District (2 to 60 characters).
    pub district: String,
    /// CEP, 8 digits (a dash is accepted).
    pub zip: String,
    /// IBGE city code, 7 digits.
    pub city_code: String,
    /// City name.
    pub city: String,
    /// State (UF), 2 letters.
    pub state: String,
    /// Complement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub complement: Option<String>,
}

/// The buyer of an NF-e.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeRecipient {
    /// CPF or CNPJ.
    pub tax_id: String,
    /// Name (2 to 60 characters).
    pub name: String,
    /// 1 ICMS contributor, 2 exempt, 9 non-contributor.
    #[serde(rename = "indIeDest")]
    pub ind_ie_dest: u8,
    /// State registration (IE).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_registration: Option<String>,
    /// E-mail for the DANFE and the XML.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Address.
    pub address: NfeAddress,
}

/// The consumer of an NFC-e. Everything is optional; the CPF or CNPJ becomes
/// required from the limit of the state, and for a delivery sale.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfceRecipient {
    /// CPF or CNPJ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    /// Name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// E-mail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Address (required for a delivery sale).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<NfeAddress>,
}

/// Simples Nacional taxes of an item. Leave a field out to follow the
/// settings of the company.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct NfeItemTax {
    /// Origin of the goods, 0 to 8.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<u8>,
    /// CSOSN: 102, 101, 400 or 500.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub csosn: Option<Csosn>,
    /// Credit rate of the Simples (CSOSN 101), 0 to 100.
    #[serde(rename = "pCredSN", default, skip_serializing_if = "Option::is_none")]
    pub p_cred_sn: Option<f64>,
    /// Credit amount of the Simples, in reais.
    #[serde(
        rename = "vCredICMSSN",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub v_cred_icms_sn: Option<f64>,
    /// PIS CST (`49`).
    #[serde(rename = "pisCst", default, skip_serializing_if = "Option::is_none")]
    pub pis_cst: Option<String>,
    /// COFINS CST (`49`).
    #[serde(rename = "cofinsCst", default, skip_serializing_if = "Option::is_none")]
    pub cofins_cst: Option<String>,
    /// Rate of the ICMS ST already collected (CSOSN 500).
    #[serde(rename = "pST", default, skip_serializing_if = "Option::is_none")]
    pub p_st: Option<f64>,
    /// Base of the ICMS ST withheld before (CSOSN 500).
    #[serde(rename = "vBCSTRet", default, skip_serializing_if = "Option::is_none")]
    pub v_bc_st_ret: Option<f64>,
    /// ICMS ST withheld before (CSOSN 500).
    #[serde(
        rename = "vICMSSTRet",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub v_icms_st_ret: Option<f64>,
    /// ICMS of the substitute (CSOSN 500).
    #[serde(
        rename = "vICMSSubstituto",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub v_icms_substituto: Option<f64>,
}

/// One item of an NF-e or NFC-e. Corvo does not calculate the taxes: you
/// inform the CFOP, the NCM and the CSOSN.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeItem {
    /// Your own product code (up to 60 characters).
    pub code: String,
    /// Description of the product.
    pub description: String,
    /// NCM, 8 digits.
    pub ncm: String,
    /// CFOP, 4 digits.
    pub cfop: String,
    /// Unit, for example `UN` (up to 6 characters).
    pub unit: String,
    /// Quantity (at least 0.0001).
    pub quantity: f64,
    /// Price of one unit, in reais.
    pub unit_price: f64,
    /// CEST, 7 digits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cest: Option<String>,
    /// Barcode (GTIN): 8, 12, 13 or 14 digits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gtin: Option<String>,
    /// Discount of the item, in reais.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discount: Option<f64>,
    /// Freight of the item, in reais.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub freight: Option<f64>,
    /// Insurance of the item, in reais.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub insurance: Option<f64>,
    /// Other expenses of the item, in reais.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other: Option<f64>,
    /// Approximate taxes of the item (`vTotTrib`); Corvo fills it when left out.
    #[serde(rename = "vTotTrib", default, skip_serializing_if = "Option::is_none")]
    pub v_tot_trib: Option<f64>,
    /// Simples Nacional taxes of the item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax: Option<NfeItemTax>,
}

impl NfeItem {
    /// An item with the required fields.
    pub fn new(
        code: impl Into<String>,
        description: impl Into<String>,
        ncm: impl Into<String>,
        cfop: impl Into<String>,
        unit: impl Into<String>,
        quantity: f64,
        unit_price: f64,
    ) -> Self {
        Self {
            code: code.into(),
            description: description.into(),
            ncm: ncm.into(),
            cfop: cfop.into(),
            unit: unit.into(),
            quantity,
            unit_price,
            ..Self::default()
        }
    }
}

/// Card data of a payment (NFC-e and NF-e).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NfceCard {
    /// Brand, 2 digits (`01` Visa, `02` Mastercard, ...).
    #[serde(rename = "tBand", default, skip_serializing_if = "Option::is_none")]
    pub t_band: Option<String>,
    /// Authorization code.
    #[serde(rename = "cAut", default, skip_serializing_if = "Option::is_none")]
    pub c_aut: Option<String>,
    /// CNPJ of the card operator.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cnpj: Option<String>,
    /// 1 integrated with the POS, 2 not integrated (default).
    #[serde(rename = "tpIntegra", default, skip_serializing_if = "Option::is_none")]
    pub tp_integra: Option<u8>,
}

/// A payment of an NF-e or NFC-e. `payments` minus `change` must equal the
/// total of the note.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct NfePayment {
    /// Payment method, 2 digits (`01` cash, `03` credit card, `17` Pix, ...).
    #[serde(rename = "tPag")]
    pub t_pag: String,
    /// Amount in reais.
    pub amount: f64,
    /// Card data, when it is a card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<NfceCard>,
}

impl NfePayment {
    /// A payment of `amount` reais by method `t_pag`.
    pub fn new(t_pag: impl Into<String>, amount: f64) -> Self {
        Self {
            t_pag: t_pag.into(),
            amount,
            card: None,
        }
    }
}

/// A payment of an NFC-e (same shape as [`NfePayment`]).
pub type NfcePayment = NfePayment;

/// Parameters to issue (or schedule, or validate) an NF-e.
///
/// Used by [`Invoices::create_nfe`](crate::Invoices::create_nfe),
/// [`Invoices::validate_nfe`](crate::Invoices::validate_nfe) and
/// [`Invoices::resubmit_nfe`](crate::Invoices::resubmit_nfe). The `type` field
/// of the wire body is added by the SDK.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeCreateParams {
    /// Company that issues.
    pub company_id: String,
    /// The buyer.
    pub recipient: NfeRecipient,
    /// Items (1 to 990).
    pub items: Vec<NfeItem>,
    /// Payments (1 to 100).
    pub payments: Vec<NfePayment>,
    /// Your own reference (up to 255 characters). It is not unique.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Nature of the operation (up to 60 characters); the company default when
    /// left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nat_op: Option<String>,
    /// Change given back, in reais.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change: Option<f64>,
    /// Additional information (up to 5000 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub additional_info: Option<String>,
    /// E-mail the DANFE and the XML to the recipient (default `true`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_email: Option<bool>,
    /// DANFE print: 1 portrait (default), 2 landscape.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tp_imp: Option<u8>,
    /// Purpose of the note (`finNFe`): only 1 (normal).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fin_nfe: Option<u8>,
    /// Competence date (`YYYY-MM-DD`), for a schedule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub competence_date: Option<String>,
    /// `options.type` `SCHEDULE` or `RECURRING` creates a schedule instead of
    /// an NF-e.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<InvoiceOptions>,
    /// Buyer presence: 1 in person, 2 internet, 3 phone, 4 delivery, 5 in
    /// person outside the store, 9 other. Defaults to 2 with an `intermediary`,
    /// else 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ind_pres: Option<u8>,
    /// Marketplace where the sale was made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intermediary: Option<NfeIntermediary>,
}

impl NfeCreateParams {
    /// Parameters with the required fields.
    pub fn new(
        company_id: impl Into<String>,
        recipient: NfeRecipient,
        items: Vec<NfeItem>,
        payments: Vec<NfePayment>,
    ) -> Self {
        Self {
            company_id: company_id.into(),
            recipient,
            items,
            payments,
            ..Self::default()
        }
    }
}

/// Parameters to issue (or validate) an NFC-e.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfceCreateParams {
    /// Company that issues.
    pub company_id: String,
    /// Items (1 to 990).
    pub items: Vec<NfeItem>,
    /// Payments (1 to 100).
    pub payments: Vec<NfcePayment>,
    /// The consumer, optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipient: Option<NfceRecipient>,
    /// Your own reference (up to 255 characters). It is not unique.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Change given back, in reais.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change: Option<f64>,
    /// Additional information (up to 5000 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub additional_info: Option<String>,
    /// E-mail the DANFCE to the consumer (default `true`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_email: Option<bool>,
    /// Presence: 1 in person (default), 4 delivery, 5 in person outside the
    /// establishment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ind_pres: Option<u8>,
    /// `offline` numbers, signs and answers at once; Corvo transmits later.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contingency: Option<NfceContingency>,
}

impl NfceCreateParams {
    /// Parameters with the required fields.
    pub fn new(
        company_id: impl Into<String>,
        items: Vec<NfeItem>,
        payments: Vec<NfcePayment>,
    ) -> Self {
        Self {
            company_id: company_id.into(),
            items,
            payments,
            ..Self::default()
        }
    }
}

/// An item of a tax preview: only the NCM, the CFOP, the quantity and the price
/// are required.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeCalculateItem {
    /// NCM, 8 digits.
    pub ncm: String,
    /// CFOP, 4 digits.
    pub cfop: String,
    /// Quantity.
    pub quantity: f64,
    /// Price of one unit, in reais.
    pub unit_price: f64,
    /// Your own product code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Origin of the goods, 0 to 8.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<u8>,
    /// CEST, 7 digits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cest: Option<String>,
    /// Barcode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gtin: Option<String>,
    /// Discount of the item, in reais.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discount: Option<f64>,
    /// Freight of the item, in reais.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub freight: Option<f64>,
    /// Insurance of the item, in reais.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub insurance: Option<f64>,
    /// Other expenses of the item, in reais.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other: Option<f64>,
    /// Approximate taxes of the item.
    #[serde(rename = "vTotTrib", default, skip_serializing_if = "Option::is_none")]
    pub v_tot_trib: Option<f64>,
    /// Simples Nacional taxes of the item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax: Option<NfeItemTax>,
}

/// The recipient of a tax preview: the CSOSN 101 credit only fits an ICMS
/// contributor.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeCalculateRecipient {
    /// 1 contributor, 2 exempt, 9 non-contributor.
    #[serde(rename = "indIeDest", default, skip_serializing_if = "Option::is_none")]
    pub ind_ie_dest: Option<u8>,
    /// State (UF).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// CPF or CNPJ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    /// Name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// E-mail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// State registration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_registration: Option<String>,
}

/// Parameters of [`Invoices::calculate_product`](crate::Invoices::calculate_product).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductCalculateParams {
    /// Company that would issue.
    pub company_id: String,
    /// `nfe` or `nfce`.
    #[serde(rename = "type")]
    pub document_type: NfeDocumentType,
    /// Items (1 to 990).
    pub items: Vec<NfeCalculateItem>,
    /// The recipient, optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipient: Option<NfeCalculateRecipient>,
}

impl ProductCalculateParams {
    /// Parameters with the required fields.
    pub fn new(
        company_id: impl Into<String>,
        document_type: NfeDocumentType,
        items: Vec<NfeCalculateItem>,
    ) -> Self {
        Self {
            company_id: company_id.into(),
            document_type,
            items,
            recipient: None,
        }
    }
}

/// A warning of a tax preview or a validation: a code and a plain message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NfeWarning {
    /// Stable code, for example `CSOSN_101_NON_CONTRIBUTOR`.
    pub code: String,
    /// Plain message.
    pub message: String,
}

/// The CSOSN credit of an item in a preview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductIcmsSn {
    /// CSOSN used.
    pub csosn: String,
    /// Credit rate, when there is one.
    #[serde(rename = "pCredSN", default)]
    pub p_cred_sn: Option<String>,
    /// Credit amount, when there is one.
    #[serde(rename = "vCredICMSSN", default)]
    pub v_cred_icms_sn: Option<String>,
}

/// Approximate taxes (Lei da Transparencia) of an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApproximateTaxes {
    /// Federal part.
    pub federal: String,
    /// State part.
    pub state: String,
    /// Municipal part.
    pub municipal: String,
    /// Total.
    pub total: String,
    /// Percentage of the total over the item.
    pub percent: String,
    /// Source of the table (`IBPT`).
    pub source: String,
    /// Version of the table.
    pub version: String,
}

/// One item of a tax preview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductCalculationItem {
    /// Position of the item, from 1.
    pub n_item: i64,
    /// Value of the products, a decimal string.
    pub v_prod: String,
    /// Approximate taxes of the item: your value, or the IBPT total.
    #[serde(default)]
    pub v_tot_trib: Option<String>,
    /// The CSOSN credit.
    pub icms_sn: ProductIcmsSn,
    /// The IBPT approximate taxes.
    #[serde(default)]
    pub approximate_taxes: Option<ApproximateTaxes>,
    /// The IBS/CBS group of the item (free-form); `None` while not required.
    #[serde(default)]
    pub ibs_cbs: Option<Value>,
    /// Warnings of the item.
    #[serde(default)]
    pub warnings: Vec<NfeWarning>,
}

/// Totals of a tax preview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductCalculationTotals {
    /// Value of the products.
    pub v_prod: String,
    /// Approximate taxes.
    #[serde(default)]
    pub v_tot_trib: Option<String>,
    /// Approximate taxes, in percent.
    #[serde(default)]
    pub v_tot_trib_percent: Option<String>,
    /// Credit of the Simples.
    #[serde(rename = "vCredICMSSN")]
    pub v_cred_icms_sn: String,
    /// IBS/CBS totals (free-form).
    #[serde(default)]
    pub ibs_cbs: Option<Value>,
}

/// Preview of the taxes of an NF-e or NFC-e
/// ([`Invoices::calculate_product`](crate::Invoices::calculate_product)).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductCalculation {
    /// One entry per item.
    pub items: Vec<ProductCalculationItem>,
    /// Totals.
    pub totals: ProductCalculationTotals,
    /// Warnings of the note.
    #[serde(default)]
    pub warnings: Vec<NfeWarning>,
}

/// Totals of an NF-e, decimal strings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NfeTotals {
    /// Products.
    #[serde(rename = "vProd")]
    pub v_prod: String,
    /// Discount.
    #[serde(rename = "vDesc")]
    pub v_desc: String,
    /// Freight.
    #[serde(rename = "vFrete")]
    pub v_frete: String,
    /// Insurance.
    #[serde(rename = "vSeg")]
    pub v_seg: String,
    /// Other expenses.
    #[serde(rename = "vOutro")]
    pub v_outro: String,
    /// Total of the note.
    #[serde(rename = "vNF")]
    pub v_nf: String,
}

/// The last error of an NF-e.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NfeError {
    /// Who has to act: `communication`, `validation` or `configuration`.
    #[serde(rename = "type")]
    pub error_type: String,
    /// Stable code.
    pub code: String,
    /// Message.
    pub message: String,
    /// What to do about it.
    #[serde(default)]
    pub hint: Option<String>,
}

/// An event of an NF-e: a cancellation or a correction letter (CC-e).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeEvent {
    /// Unique id.
    pub id: String,
    /// The NF-e.
    pub document_id: String,
    /// `cancellation` or `correction`.
    #[serde(rename = "type")]
    pub event_type: String,
    /// `110111` (cancellation) or `110110` (correction).
    pub tp_evento: String,
    /// `nSeqEvento` of the event.
    pub sequence: i64,
    /// `pending`, `pending_check`, `registered` or `rejected`.
    pub status: String,
    /// The justification or the text of the letter.
    #[serde(default)]
    pub text: Option<String>,
    /// SEFAZ protocol.
    #[serde(default)]
    pub protocol: Option<String>,
    /// SEFAZ status code.
    #[serde(default, rename = "cStat")]
    pub c_stat: Option<String>,
    /// SEFAZ reason.
    #[serde(default)]
    pub x_motivo: Option<String>,
    /// Creation timestamp (RFC 3339).
    pub created_at: String,
    /// Last update timestamp (RFC 3339).
    pub updated_at: String,
}

/// An NF-e (model 55) or NFC-e (model 65).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Nfe {
    /// `nfe` or `nfce`.
    #[serde(rename = "type")]
    pub document_type: NfeDocumentType,
    /// Unique id.
    pub id: String,
    /// Company that issued.
    pub company_id: String,
    /// `test` or `live`.
    pub environment: Environment,
    /// 55 or 65.
    pub model: i64,
    /// State.
    pub status: NfeStatus,
    /// Series.
    pub series: Option<i64>,
    /// Number.
    pub number: Option<i64>,
    /// Access key (44 digits).
    pub access_key: Option<String>,
    /// When it was issued (RFC 3339).
    pub issued_at: Option<String>,
    /// When it was authorized (RFC 3339).
    pub authorized_at: Option<String>,
    /// SEFAZ protocol.
    pub protocol: Option<String>,
    /// SEFAZ status code.
    #[serde(rename = "cStat")]
    pub c_stat: Option<String>,
    /// SEFAZ reason.
    pub x_motivo: Option<String>,
    /// Nature of the operation.
    pub nat_op: String,
    /// The recipient as sent (free-form).
    pub recipient: Option<Value>,
    /// The items as sent (free-form).
    pub items: Vec<Value>,
    /// Totals.
    pub totals: NfeTotals,
    /// The payments as sent (free-form).
    pub payment: Value,
    /// Additional information.
    pub additional_info: Option<String>,
    /// Your own reference.
    pub external_id: Option<String>,
    /// Reason of the cancellation.
    pub cancel_reason: Option<String>,
    /// When the cancellation was asked (RFC 3339).
    pub cancel_requested_at: Option<String>,
    /// Whether the PDF and the XML are ready.
    pub documents_ready: bool,
    /// When they became ready (RFC 3339).
    pub documents_ready_at: Option<String>,
    /// `pending` or `ready`.
    pub documents_status: DocumentsStatus,
    /// `pending`, `authorized`, `documents_ready`, `completed`, `failed` or
    /// `cancelled`.
    pub stage: String,
    /// E-mail state.
    pub email_status: Option<EmailStatus>,
    /// When the e-mail was sent (RFC 3339).
    pub email_sent_at: Option<String>,
    /// Number of the current attempt.
    pub attempt: i64,
    /// The last error, when there is one.
    pub last_error: Option<NfeError>,
    /// When the SEFAZ will be asked again (RFC 3339).
    pub next_check_at: Option<String>,
    /// Creation timestamp (RFC 3339).
    pub created_at: String,
    /// Last update timestamp (RFC 3339).
    pub updated_at: String,
    /// QR Code of the NFC-e (and of the NF-e consult).
    #[serde(default)]
    pub qr_code: Option<String>,
    /// URL to consult the note by its key.
    #[serde(default)]
    pub url_chave: Option<String>,
    /// `tpEmis`: 1 normal, 9 off-line NFC-e.
    #[serde(default)]
    pub emission_type: Option<i64>,
    /// When the off-line contingency began (RFC 3339).
    #[serde(default)]
    pub contingency_at: Option<String>,
    /// Limit to transmit the off-line NFC-e (RFC 3339).
    #[serde(default)]
    pub contingency_deadline_at: Option<String>,
    /// Why it was issued off-line.
    #[serde(default)]
    pub contingency_reason: Option<String>,
    /// Cancellations and correction letters.
    #[serde(default)]
    pub fiscal_events: Vec<NfeEvent>,
}

/// The answer of `POST /invoices` for an NF-e or NFC-e: accepted, `queued`.
/// `replayed` is `true` when the same `Idempotency-Key` was already used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NfeAccepted {
    /// `nfe` or `nfce`.
    #[serde(rename = "type")]
    pub document_type: NfeDocumentType,
    /// Id of the note.
    pub id: String,
    /// State.
    pub status: NfeStatus,
    /// `true` when this is the answer of an earlier request.
    #[serde(default)]
    pub replayed: Option<bool>,
    /// Set when the note passes the yearly MEI limit; it is not blocked.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<crate::types::mei::MeiLimitWarning>,
}

/// The answer of an off-line NFC-e (`contingency: offline`): `201` with the
/// signed note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfceOfflineAccepted {
    /// Always `nfce`.
    #[serde(rename = "type")]
    pub document_type: NfeDocumentType,
    /// Id of the note.
    pub id: String,
    /// `contingency_pending`.
    pub status: NfeStatus,
    /// Access key (44 digits).
    pub access_key: String,
    /// QR Code.
    pub qr_code: String,
    /// URL of the signed XML.
    pub xml_url: String,
    /// URL of the DANFCE.
    pub pdf_url: String,
    /// `true` when this is the answer of an earlier request.
    #[serde(default)]
    pub replayed: Option<bool>,
}

/// What `POST /invoices` created for an NF-e or NFC-e.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum NfeCreated {
    /// Accepted, `queued`.
    Accepted(NfeAccepted),
    /// An off-line NFC-e, already signed.
    Offline(NfceOfflineAccepted),
    /// The schedule that will issue the NF-e (`options.type` `SCHEDULE` or
    /// `RECURRING`).
    Schedule(Box<crate::types::schedule::Schedule>),
}

impl NfeCreated {
    /// The id of the note, when one was created.
    pub fn id(&self) -> Option<&str> {
        match self {
            NfeCreated::Accepted(a) => Some(&a.id),
            NfeCreated::Offline(o) => Some(&o.id),
            NfeCreated::Schedule(_) => None,
        }
    }

    /// The acceptance, when the note was queued.
    pub fn into_accepted(self) -> Option<NfeAccepted> {
        match self {
            NfeCreated::Accepted(a) => Some(a),
            _ => None,
        }
    }

    /// The off-line NFC-e, when it was issued in contingency.
    pub fn into_offline(self) -> Option<NfceOfflineAccepted> {
        match self {
            NfeCreated::Offline(o) => Some(o),
            _ => None,
        }
    }

    /// The schedule, when one was created.
    pub fn into_schedule(self) -> Option<crate::types::schedule::Schedule> {
        match self {
            NfeCreated::Schedule(s) => Some(*s),
            _ => None,
        }
    }
}

impl<'de> Deserialize<'de> for NfeCreated {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        let custom = serde::de::Error::custom;
        if value.get("anchor_on").is_some() {
            serde_json::from_value(value)
                .map(|s| NfeCreated::Schedule(Box::new(s)))
                .map_err(custom)
        } else if value.get("accessKey").is_some() {
            serde_json::from_value(value)
                .map(NfeCreated::Offline)
                .map_err(custom)
        } else {
            serde_json::from_value(value)
                .map(NfeCreated::Accepted)
                .map_err(custom)
        }
    }
}

/// Any note, told apart by `type`: what `GET /invoices/:id` and
/// `GET /invoices/external/:externalId` answer.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum AnyInvoice {
    /// An NFS-e.
    Nfse(Box<Invoice>),
    /// An NF-e or NFC-e.
    Nfe(Box<Nfe>),
}

impl AnyInvoice {
    /// The NFS-e, when it is one.
    pub fn nfse(&self) -> Option<&Invoice> {
        match self {
            AnyInvoice::Nfse(i) => Some(i),
            AnyInvoice::Nfe(_) => None,
        }
    }

    /// The NF-e or NFC-e, when it is one.
    pub fn nfe(&self) -> Option<&Nfe> {
        match self {
            AnyInvoice::Nfe(n) => Some(n),
            AnyInvoice::Nfse(_) => None,
        }
    }

    /// Which kind of note it is.
    pub fn kind(&self) -> InvoiceKind {
        match self {
            AnyInvoice::Nfse(_) => InvoiceKind::Nfse,
            AnyInvoice::Nfe(n) => match n.document_type {
                NfeDocumentType::Nfe => InvoiceKind::Nfe,
                NfeDocumentType::Nfce => InvoiceKind::Nfce,
            },
        }
    }

    /// The NFS-e, or `None` for an NF-e or NFC-e.
    pub fn into_nfse(self) -> Option<Invoice> {
        match self {
            AnyInvoice::Nfse(i) => Some(*i),
            AnyInvoice::Nfe(_) => None,
        }
    }

    /// The NF-e or NFC-e, or `None` for an NFS-e.
    pub fn into_nfe(self) -> Option<Nfe> {
        match self {
            AnyInvoice::Nfe(n) => Some(*n),
            AnyInvoice::Nfse(_) => None,
        }
    }
}

fn is_product_type(value: &Value) -> bool {
    matches!(
        value.get("type").and_then(Value::as_str),
        Some("nfe") | Some("nfce")
    )
}

impl<'de> Deserialize<'de> for AnyInvoice {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        let custom = serde::de::Error::custom;
        if is_product_type(&value) {
            serde_json::from_value(value)
                .map(|n| AnyInvoice::Nfe(Box::new(n)))
                .map_err(custom)
        } else {
            serde_json::from_value(value)
                .map(|i| AnyInvoice::Nfse(Box::new(i)))
                .map_err(custom)
        }
    }
}

/// A note in the short shape of `GET /invoices?type=all`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceSummary {
    /// Unique id.
    pub id: String,
    /// `nfse`, `nfe` or `nfce`.
    #[serde(rename = "type")]
    pub kind: InvoiceKind,
    /// Company that issued.
    pub company_id: String,
    /// `test` or `live`.
    pub environment: Environment,
    /// State (NFS-e or NF-e vocabulary, by `kind`).
    pub status: String,
    /// Number.
    pub number: Option<i64>,
    /// Access key.
    pub access_key: Option<String>,
    /// Amount, a decimal string.
    pub amount: Option<String>,
    /// Your own reference.
    pub external_id: Option<String>,
    /// When it was issued (RFC 3339).
    pub issued_at: Option<String>,
    /// Creation timestamp (RFC 3339).
    pub created_at: String,
    /// Who the note is for.
    #[serde(default)]
    pub customer_name: Option<String>,
    /// The service (NFS-e) or the first item (NF-e, NFC-e).
    #[serde(default)]
    pub description: Option<String>,
    /// Number of items (NF-e and NFC-e).
    #[serde(default)]
    pub item_count: Option<i64>,
    /// When a scheduled note is released (RFC 3339).
    #[serde(default)]
    pub scheduled_for: Option<String>,
    /// NFS-e only: what the national portal says of the note.
    #[serde(default)]
    pub portal_flag: Option<String>,
    /// Only on `rejected`, `denied` and `failed`.
    #[serde(default)]
    pub error_code: Option<String>,
    /// Message of the error.
    #[serde(default)]
    pub error_message: Option<String>,
}

/// An NF-e or NFC-e in the overview: a short line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewNfeItem {
    /// Unique id.
    pub id: String,
    /// `nfe` or `nfce`.
    #[serde(rename = "type")]
    pub document_type: NfeDocumentType,
    /// Company that issued.
    pub company_id: String,
    /// `test` or `live`.
    pub environment: Environment,
    /// State.
    pub status: String,
    /// Number.
    pub number: Option<i64>,
    /// Access key.
    pub access_key: Option<String>,
    /// Amount, a decimal string.
    pub amount: Option<String>,
    /// Name of the recipient.
    pub recipient_name: Option<String>,
    /// Your own reference.
    pub external_id: Option<String>,
    /// When it was authorized (RFC 3339).
    pub authorized_at: Option<String>,
    /// Creation timestamp (RFC 3339).
    pub created_at: String,
}

/// A recent note of the overview, told apart by `type`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum OverviewNote {
    /// An NFS-e, the whole invoice.
    Nfse(Box<Invoice>),
    /// An NF-e or NFC-e, a short line.
    Nfe(Box<OverviewNfeItem>),
}

impl<'de> Deserialize<'de> for OverviewNote {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        let custom = serde::de::Error::custom;
        if is_product_type(&value) {
            serde_json::from_value(value)
                .map(|n| OverviewNote::Nfe(Box::new(n)))
                .map_err(custom)
        } else {
            serde_json::from_value(value)
                .map(|i| OverviewNote::Nfse(Box::new(i)))
                .map_err(custom)
        }
    }
}

/// An entry of the timeline of an NF-e (`GET /invoices/:id/events` for an
/// NF-e): a state change or an event (cancellation, correction letter).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeTimelineEntry {
    /// `status` or `event`.
    pub kind: String,
    /// When it happened (RFC 3339).
    pub at: String,
    /// The state, or the state of the event.
    pub status: String,
    /// The state before, for a state change.
    #[serde(rename = "from")]
    pub from_status: Option<String>,
    /// `110111` or `110110`, for an event.
    pub tp_evento: Option<String>,
    /// `nSeqEvento`, for an event.
    pub sequence: Option<i64>,
    /// Id of the event.
    pub event_id: Option<String>,
    /// Text of the event.
    pub text: Option<String>,
    /// SEFAZ status code.
    #[serde(rename = "cStat")]
    pub c_stat: Option<String>,
    /// SEFAZ reason.
    pub x_motivo: Option<String>,
}

/// Filters of [`Invoices::list_nfe`](crate::Invoices::list_nfe).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NfeListParams {
    /// `nfe` lists NF-e, `nfce` lists NFC-e.
    pub document_type: NfeDocumentType,
    /// Only notes of this company.
    pub company_id: Option<String>,
    /// Only notes in this state.
    pub status: Option<NfeStatus>,
    /// Only notes created with this `externalId`.
    pub external_id: Option<String>,
    /// Page size (1–1000, default 50).
    pub limit: Option<u16>,
    /// Opaque cursor from a previous page.
    pub cursor: Option<String>,
}

impl NfeListParams {
    /// Filters for one kind of note.
    pub fn new(document_type: NfeDocumentType) -> Self {
        Self {
            document_type,
            company_id: None,
            status: None,
            external_id: None,
            limit: None,
            cursor: None,
        }
    }
}

/// Filters of [`Invoices::list_all`](crate::Invoices::list_all): every type in
/// one summary shape.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InvoiceListAllParams {
    /// Only notes of this company.
    pub company_id: Option<String>,
    /// Only notes in this state (any vocabulary).
    pub status: Option<String>,
    /// Only notes created with this `externalId`.
    pub external_id: Option<String>,
    /// Only notes created at or after this timestamp.
    pub from: Option<String>,
    /// Only notes created at or before this timestamp.
    pub to: Option<String>,
    /// Page size (1–1000, default 50).
    pub limit: Option<u16>,
    /// Opaque cursor from a previous page.
    pub cursor: Option<String>,
    /// Only notes that came from here. With every type the API accepts
    /// `integration`, `schedule` and `import` only.
    pub origin: Option<InvoiceOrigin>,
}

/// Request to void a range of numbers
/// ([`Invoices::inutilize`](crate::Invoices::inutilize)).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeInutilizationParams {
    /// `nfe` (model 55) or `nfce` (model 65).
    #[serde(rename = "type")]
    pub document_type: NfeDocumentType,
    /// Company.
    pub company_id: String,
    /// Series.
    pub series: u32,
    /// First number (from 1).
    pub start: u64,
    /// Last number (up to 999999999; at most 1000 numbers per request).
    pub end: u64,
    /// Reason, 15 to 255 characters.
    pub justification: String,
}

/// Filters of [`Invoices::list_inutilizations`](crate::Invoices::list_inutilizations).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NfeInutilizationListParams {
    /// `nfe` (model 55) or `nfce` (model 65).
    pub document_type: NfeDocumentType,
    /// Only this company.
    pub company_id: Option<String>,
    /// Only this state.
    pub status: Option<InutilizationStatus>,
    /// Page size (1–1000, default 50).
    pub limit: Option<u16>,
    /// Opaque cursor from a previous page.
    pub cursor: Option<String>,
}

impl NfeInutilizationListParams {
    /// Filters for one model.
    pub fn new(document_type: NfeDocumentType) -> Self {
        Self {
            document_type,
            company_id: None,
            status: None,
            limit: None,
            cursor: None,
        }
    }
}

/// A request to void numbers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeInutilization {
    /// Unique id.
    pub id: String,
    /// Company.
    pub company_id: String,
    /// `test` or `live`.
    pub environment: Environment,
    /// 55 or 65.
    pub model: i64,
    /// Series.
    pub series: i64,
    /// First number.
    pub start: i64,
    /// Last number.
    pub end: i64,
    /// Reason.
    pub justification: String,
    /// `pending`, `homologada` or `rejected`.
    pub status: InutilizationStatus,
    /// SEFAZ protocol.
    pub protocol: Option<String>,
    /// SEFAZ status code.
    #[serde(rename = "cStat")]
    pub c_stat: Option<String>,
    /// SEFAZ reason.
    pub x_motivo: Option<String>,
    /// Creation timestamp (RFC 3339).
    pub created_at: String,
    /// Last update timestamp (RFC 3339).
    pub updated_at: String,
    /// `true` when this is the answer of an earlier request.
    #[serde(default)]
    pub replayed: Option<bool>,
}

/// A run of skipped numbers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeNumberGap {
    /// Company.
    pub company_id: String,
    /// Series.
    pub series: i64,
    /// First number of the run.
    pub start: i64,
    /// Last number of the run.
    pub end: i64,
}

/// Result of the dry-run of an emission
/// ([`Invoices::validate_nfe`](crate::Invoices::validate_nfe)).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeValidation {
    /// Always `true`: a problem answers `422`.
    pub valid: bool,
    /// The key the next note would get; it changes at each call.
    pub access_key_preview: String,
    /// The preview XML, with `includeXml`.
    #[serde(default)]
    pub xml: Option<String>,
    /// Set when the note passes the yearly MEI limit; it is not blocked.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<crate::types::mei::MeiLimitWarning>,
}

/// One state registration (IE) of a CNPJ at the SEFAZ.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeRegistration {
    /// The IE.
    pub state_registration: String,
    /// Whether it is enabled.
    pub enabled: bool,
}

/// Whether a company can issue NF-e and NFC-e.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeReadiness {
    /// Company.
    pub company_id: String,
    /// Whether it can issue.
    pub ready: bool,
    /// `ready`, `ie_suggested`, `ie_choose`, `no_registration`, `not_enabled`,
    /// `not_credentialed`, `ie_mismatch`, `unavailable`, `sefaz_rejected`,
    /// `no_certificate` or `company_incomplete`.
    pub status: String,
    /// Plain message.
    pub message: String,
    /// The IE saved.
    pub state_registration: Option<String>,
    /// The IE to save when there is exactly one enabled.
    pub suggested_state_registration: Option<String>,
    /// IEs the SEFAZ has for the CNPJ.
    pub registrations: Vec<NfeRegistration>,
    /// SEFAZ status code.
    pub sefaz_c_stat: Option<String>,
    /// SEFAZ reason.
    pub sefaz_reason: Option<String>,
    /// What the company still lacks.
    pub missing: Vec<String>,
    /// When it was checked (RFC 3339).
    pub checked_at: Option<String>,
}

/// NF-e settings of a company.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeSettings {
    /// Company.
    pub company_id: String,
    /// State registration (IE).
    pub state_registration: Option<String>,
    /// 1 Simples Nacional, 4 MEI.
    pub crt: Option<i64>,
    /// Series of the NF-e.
    pub default_series: i64,
    /// Series of the NFC-e.
    pub nfce_default_series: i64,
    /// Deprecated: issue the NFC-e off-line when the SEFAZ is out.
    pub nfce_auto_offline: bool,
    /// Nature of the operation.
    pub default_nat_op: String,
    /// CSOSN.
    pub default_csosn: String,
    /// Credit rate of the Simples.
    #[serde(rename = "pCredSN")]
    pub p_cred_sn: Option<f64>,
    /// Origin of the goods.
    pub default_origin: i64,
    /// PIS CST.
    pub default_pis_cst: String,
    /// COFINS CST.
    pub default_cofins_cst: String,
    /// When NF-e was turned on (RFC 3339).
    pub enabled_at: Option<String>,
    /// What the company still lacks: `address_street`, `address_number`,
    /// `address_district`, `address_zip`, `address_city_code`,
    /// `address_state`, `state_registration`, `crt`.
    pub missing: Vec<String>,
    /// A refusal of the SEFAZ cadastro for the saved IE.
    pub registration_warning: Option<String>,
    /// Last answer of the readiness check (`None` when never checked).
    pub readiness: Option<NfeReadiness>,
}

/// Body of [`Companies::update_nfe_settings`](crate::Companies::update_nfe_settings).
/// Fields left out take their defaults.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeSettingsUpdateParams {
    /// State registration (IE); the one the SEFAZ has when left out and there
    /// is exactly one enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_registration: Option<String>,
    /// 1 Simples Nacional, 4 MEI.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crt: Option<u8>,
    /// Series of the NF-e (0 to 999).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_series: Option<u16>,
    /// Series of the NFC-e (0 to 999).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nfce_default_series: Option<u16>,
    /// Deprecated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nfce_auto_offline: Option<bool>,
    /// Nature of the operation (up to 60 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_nat_op: Option<String>,
    /// CSOSN.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_csosn: Option<Csosn>,
    /// Credit rate of the Simples; `Some(None)` clears it.
    #[serde(rename = "pCredSN", default, skip_serializing_if = "Option::is_none")]
    pub p_cred_sn: Option<Option<f64>>,
    /// Origin of the goods, 0 to 8.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_origin: Option<u8>,
    /// PIS CST (`49`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_pis_cst: Option<String>,
    /// COFINS CST (`49`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_cofins_cst: Option<String>,
}

/// Body of [`Invoices::send_email_with`](crate::Invoices::send_email_with).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceEmailParams {
    /// Another destination than the customer address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Replace the download link: the link of the e-mails already sent stops
    /// working.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regenerate_link: Option<bool>,
}

/// The marketplace of an NF-e sale (`infIntermed`). Not allowed with
/// `ind_pres` 5.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NfeIntermediary {
    /// CNPJ of the platform.
    pub cnpj: String,
    /// Your seller id there (`idCadIntTran`, 2 to 60 characters).
    pub id: String,
}

/// A marketplace saved for a company.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeMarketplace {
    /// Unique id.
    pub id: String,
    /// Company it belongs to.
    pub company_id: String,
    /// How you call it.
    pub name: String,
    /// CNPJ of the platform, without punctuation.
    pub cnpj: String,
    /// Your store id there.
    pub store_id: String,
    /// Creation timestamp (RFC 3339).
    pub created_at: String,
}

impl NfeMarketplace {
    /// The `intermediary` of an NF-e sold on this marketplace.
    pub fn intermediary(&self) -> NfeIntermediary {
        NfeIntermediary {
            cnpj: self.cnpj.clone(),
            id: self.store_id.clone(),
        }
    }
}

/// Body of [`NfeMarketplaces::save`](crate::NfeMarketplaces::save). The same
/// CNPJ updates the saved one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeMarketplaceSaveParams {
    /// How you call it (up to 60 characters).
    pub name: String,
    /// CNPJ of the platform; punctuation is accepted.
    pub cnpj: String,
    /// Your store id there (2 to 60 characters).
    pub store_id: String,
}
