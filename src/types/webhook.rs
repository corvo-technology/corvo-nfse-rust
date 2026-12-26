//! Webhook types.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::types::common::Environment;

/// The NFS-e events a webhook can subscribe to; the NF-e and NFC-e ones are in
/// [`NFE_WEBHOOK_EVENTS`]. `webhook.test` is only sent by `webhooks().test()`
/// and cannot be subscribed.
pub const WEBHOOK_EVENTS: [&str; 12] = [
    "nfse.invoice.authorized",
    "nfse.invoice.rejected",
    "nfse.invoice.failed",
    "nfse.invoice.reconciliation_required",
    "nfse.invoice.manual_review",
    "nfse.invoice.documents_ready",
    "nfse.invoice.email_sent",
    "nfse.invoice.email_failed",
    "nfse.invoice.fiscal_discrepancy",
    "nfse.invoice.cancelled",
    "nfse.invoice.cancellation_rejected",
    "nfse.invoice.taker_rejected",
];

/// The events of the NF-e and NFC-e a webhook can subscribe to (`nfe.*` and
/// `nfce.*`), next to the NFS-e ones of [`WEBHOOK_EVENTS`].
pub const NFE_WEBHOOK_EVENTS: &[&str] = &[
    "nfe.document.authorized",
    "nfe.document.rejected",
    "nfe.document.denied",
    "nfe.document.failed",
    "nfe.document.reconciliation_required",
    "nfe.document.manual_review",
    "nfe.document.documents_ready",
    "nfe.document.email_sent",
    "nfe.document.email_failed",
    "nfe.document.cancelled",
    "nfe.document.cancellation_rejected",
    "nfe.document.corrected",
    "nfe.inutilization.completed",
    "nfe.inutilization.rejected",
    "nfce.document.authorized",
    "nfce.document.rejected",
    "nfce.document.denied",
    "nfce.document.failed",
    "nfce.document.reconciliation_required",
    "nfce.document.manual_review",
    "nfce.document.documents_ready",
    "nfce.document.email_sent",
    "nfce.document.email_failed",
    "nfce.document.cancelled",
    "nfce.document.cancellation_rejected",
    "nfce.inutilization.completed",
    "nfce.inutilization.rejected",
    "nfce.contingency.deadline_near",
    "nfe.contingency.entered",
    "nfe.contingency.exited",
];

/// A registered webhook endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Webhook {
    /// Unique id.
    pub id: String,
    /// Target URL.
    pub url: String,
    /// Subscribed event types.
    pub events: Vec<String>,
    /// Whether the endpoint is active.
    pub active: bool,
    /// Environment the webhook is tied to (`test` or `live`): it only receives
    /// that key's events.
    #[serde(default)]
    pub environment: Option<Environment>,
    /// Creation timestamp (RFC 3339).
    pub created_at: String,
    /// Last update timestamp (RFC 3339).
    pub updated_at: String,
}

/// A newly created webhook, including its signing secret.
///
/// The `secret` is returned only once, at creation time. Store it to verify
/// signatures with [`verify_signature`](crate::verify_signature).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookWithSecret {
    /// Unique id.
    pub id: String,
    /// Target URL.
    pub url: String,
    /// Subscribed event types.
    pub events: Vec<String>,
    /// Whether the endpoint is active.
    pub active: bool,
    /// Environment the webhook is tied to (`test` or `live`).
    #[serde(default)]
    pub environment: Option<Environment>,
    /// Creation timestamp (RFC 3339).
    pub created_at: String,
    /// Last update timestamp (RFC 3339).
    pub updated_at: String,
    /// The signing secret, shown only at creation.
    pub secret: String,
}

/// Parameters for creating a webhook.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookCreateParams {
    /// Target URL that will receive the events.
    pub url: String,
    /// Event types to subscribe to; see [`WEBHOOK_EVENTS`] and [`NFE_WEBHOOK_EVENTS`].
    pub events: Vec<String>,
}

/// The body your endpoint receives. Parse it from the raw bytes, after
/// [`verify_signature`](crate::verify_signature).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookEvent {
    /// Event id: deduplicate by it.
    pub id: String,
    /// Event type, or `webhook.test`.
    #[serde(rename = "type")]
    pub event_type: String,
    /// `test` or `live`.
    pub environment: Environment,
    /// When the event happened (RFC 3339).
    pub created_at: String,
    /// Data of the event, by type.
    pub data: Value,
    /// Workspace where the event happened. Absent only on events stored before
    /// contract 0.7.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
}

/// A delivery attempt (or record) of a webhook event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookDelivery {
    /// Unique id.
    pub id: String,
    /// Owning tenant id.
    pub tenant_id: String,
    /// Webhook configuration id.
    pub webhook_config_id: String,
    /// The NFS-e the event is about (`nfse.*` events).
    #[serde(default)]
    pub invoice_id: Option<String>,
    /// The NF-e the event is about (`nfe.*` events); `invoice_id` is absent for
    /// them.
    #[serde(default)]
    pub document_id: Option<String>,
    /// Event type delivered.
    pub event_type: String,
    /// Environment (`test` or `live`).
    pub environment: String,
    /// Target URL.
    pub url: String,
    /// Only on a delivery to your webhooks for an event of a workspace that
    /// uses your plan: that workspace.
    #[serde(default)]
    pub workspace_id: Option<String>,
    /// The JSON payload that was sent (a [`WebhookEvent`]).
    #[serde(default)]
    pub payload: Option<Value>,
    /// HTTP status code returned by the target, if any.
    #[serde(default)]
    pub status_code: Option<i64>,
    /// Response body returned by the target, if any.
    #[serde(default)]
    pub response_body: Option<String>,
    /// Error message when delivery failed.
    #[serde(default)]
    pub error_message: Option<String>,
    /// Delivery status: `pending`, `sent`, `delayed`, `failed` or `manual_retry`.
    pub status: String,
    /// Delivery duration in milliseconds, if measured.
    #[serde(default)]
    pub duration_ms: Option<i64>,
    /// Number of retries attempted so far.
    pub retry_count: i64,
    /// When the next retry is scheduled (RFC 3339).
    #[serde(default)]
    pub next_retry_at: Option<String>,
    /// Last error recorded, if any.
    #[serde(default)]
    pub last_error: Option<String>,
    /// Creation timestamp (RFC 3339).
    pub created_at: String,
}

/// Aggregated delivery counters over a recent window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookDeliveryStats {
    /// Total deliveries in the window.
    pub total: i64,
    /// Deliveries that succeeded.
    pub sent: i64,
    /// Deliveries that failed.
    pub failed: i64,
    /// Deliveries still pending.
    pub pending: i64,
    /// Deliveries delayed for retry.
    pub delayed: i64,
}

/// Filters for listing webhook deliveries.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookDeliveryListParams {
    /// Only deliveries from the last N hours (at least 0.01, at most 720 = 30
    /// days).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hours: Option<f64>,
    /// Only deliveries in this environment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment: Option<Environment>,
    /// Only deliveries about this NFS-e.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_id: Option<String>,
    /// Only deliveries about this NF-e.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    /// Only this event, for example `nfse.invoice.authorized`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<String>,
    /// Only deliveries in this status: `pending`, `sent`, `delayed`, `failed`
    /// or `manual_retry`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Page size (1–1000, default 50).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u16>,
    /// Opaque cursor from a previous page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

/// Result of deleting a webhook.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookDeleteResult {
    /// Whether the webhook was deleted.
    pub deleted: bool,
}

/// Result of sending a test event to a webhook.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookTestResult {
    /// Whether the test delivery reached the target.
    pub sent: bool,
    /// Why it failed, when `sent` is `false`.
    #[serde(default)]
    pub error: Option<String>,
    /// HTTP status the target answered with, when it answered.
    #[serde(default)]
    pub status_code: Option<i64>,
}

/// Result of retrying a webhook delivery.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookDeliveryRetryResult {
    /// Whether a retry was scheduled.
    pub retried: bool,
}
