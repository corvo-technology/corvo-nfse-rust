//! The [`Corvo`] client entry point and its builder.

use std::env;
use std::time::Duration;

use crate::error::CorvoError;
use crate::resources::accountant_package::AccountantPackage;
use crate::resources::billing::Billing;
use crate::resources::certificates::Certificates;
use crate::resources::companies::Companies;
use crate::resources::credits::Credits;
use crate::resources::customers::{Cnpj, Customers};
use crate::resources::dps_sequence::DpsSequenceResource;
use crate::resources::fiscal_portal::FiscalPortal;
use crate::resources::fiscal_profiles::{FiscalProfiles, ServiceTaxProfiles};
use crate::resources::health::Health;
use crate::resources::imports::Imports;
use crate::resources::integrations::{IntegrationConnections, IntegrationOperations, Integrations};
use crate::resources::invoice_package::InvoicePackage;
use crate::resources::invoices::Invoices;
use crate::resources::plans::Plans;
use crate::resources::schedules::Schedules;
use crate::resources::service_favorites::ServiceFavorites;
use crate::resources::webhooks::Webhooks;
use crate::resources::workspaces::Workspaces;
use crate::resources::{MeiLimitResource, NfeMarketplaces, Settings};
use crate::transport::{workspace_header, Transport};

/// Default public API base URL (production).
pub const DEFAULT_BASE_URL: &str = "https://api.corvo.tech";

/// The Corvo NFS-e API client.
///
/// Composes resource namespaces over a shared HTTP transport:
/// `corvo.invoices()`, `corvo.companies()`, and so on.
///
/// ```no_run
/// # async fn run() -> Result<(), corvo_nfse::CorvoError> {
/// use corvo_nfse::Corvo;
///
/// let corvo = Corvo::builder()
///     .api_key("corvo_test_...")
///     .base_url("https://api.corvo.tech")
///     .build()?;
/// let companies = corvo.companies().list(Default::default()).await?;
/// # Ok(())
/// # }
/// ```
///
/// Cloning is cheap: clones share the connection pool.
#[derive(Debug, Clone)]
pub struct Corvo {
    transport: Transport,
}

impl Corvo {
    /// Create a client from an API key and base URL.
    ///
    /// Environment fallbacks (`CORVO_API_KEY`, `CORVO_BASE_URL`) are available
    /// through [`Corvo::builder`] / [`Corvo::from_env`]; this constructor takes
    /// both values explicitly.
    pub fn new(
        api_key: impl Into<String>,
        base_url: impl Into<String>,
    ) -> Result<Self, CorvoError> {
        Self::builder().api_key(api_key).base_url(base_url).build()
    }

    /// Create a client configured entirely from the environment
    /// (`CORVO_API_KEY`, `CORVO_BASE_URL`).
    ///
    /// Fails with [`CorvoError::Config`] when `CORVO_API_KEY` is not set.
    pub fn from_env() -> Result<Self, CorvoError> {
        Self::builder().build()
    }

    /// Start building a client with explicit options.
    pub fn builder() -> CorvoBuilder {
        CorvoBuilder::default()
    }

    /// A client that acts in the workspace `workspace_id` (header
    /// `Corvo-Workspace`), sharing this one's connections and key. This client
    /// does not change.
    ///
    /// It replaces the default of
    /// [`CorvoBuilder::workspace_id`] and is also the per-call form. The key
    /// must be `full_access`; a workspace that does not use your plan answers
    /// 404. The `/workspaces*`, `/plans` and health routes never send the
    /// header. A blank or malformed id makes the calls fail with
    /// [`CorvoError::Config`], without sending anything.
    ///
    /// ```no_run
    /// # async fn run(corvo: corvo_nfse::Corvo) -> Result<(), corvo_nfse::CorvoError> {
    /// let id = "11111111-1111-4111-8111-111111111111";
    /// // One call:
    /// let invoice = corvo.with_workspace(id).invoices().get("inv_1").await?;
    ///
    /// // Several calls, or a paginator: keep the derived client.
    /// let client = corvo.with_workspace(id);
    /// let companies = client.companies().iterate(Default::default()).collect().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn with_workspace(&self, workspace_id: impl Into<String>) -> Corvo {
        Corvo {
            transport: self.transport.with_workspace(Some(workspace_id.into())),
        }
    }

    /// A client that sends no `Corvo-Workspace` header, so it acts in the
    /// workspace of the key, even when this one has a default.
    pub fn without_workspace(&self) -> Corvo {
        Corvo {
            transport: self.transport.with_workspace(None),
        }
    }

    /// Workspaces that use your plan. Never sends `Corvo-Workspace`.
    pub fn workspaces(&self) -> Workspaces<'_> {
        Workspaces::new(&self.transport)
    }

    /// Companies (emitters) resource.
    pub fn companies(&self) -> Companies<'_> {
        Companies::new(&self.transport)
    }

    /// Digital certificates resource.
    pub fn certificates(&self) -> Certificates<'_> {
        Certificates::new(&self.transport)
    }

    /// Invoices resource.
    pub fn invoices(&self) -> Invoices<'_> {
        Invoices::new(&self.transport)
    }

    /// Plans resource (public price catalog).
    pub fn plans(&self) -> Plans<'_> {
        Plans::new(&self.transport)
    }

    /// Webhooks resource (including deliveries).
    pub fn webhooks(&self) -> Webhooks<'_> {
        Webhooks::new(&self.transport)
    }

    /// Credits resource.
    pub fn credits(&self) -> Credits<'_> {
        Credits::new(&self.transport)
    }

    /// Billing resource.
    pub fn billing(&self) -> Billing<'_> {
        Billing::new(&self.transport)
    }

    /// Saved customers resource.
    pub fn customers(&self) -> Customers<'_> {
        Customers::new(&self.transport)
    }

    /// CNPJ lookup.
    pub fn cnpj(&self) -> Cnpj<'_> {
        Cnpj::new(&self.transport)
    }

    /// Favorite services of a company.
    pub fn service_favorites(&self) -> ServiceFavorites<'_> {
        ServiceFavorites::new(&self.transport)
    }

    /// Accountant package (monthly ZIP e-mailed to the accountant).
    pub fn accountant_package(&self) -> AccountantPackage<'_> {
        AccountantPackage::new(&self.transport)
    }

    /// Monthly invoice package (summary and ZIP download).
    pub fn invoice_package(&self) -> InvoicePackage<'_> {
        InvoicePackage::new(&self.transport)
    }

    /// Scheduled and recurring invoices.
    pub fn schedules(&self) -> Schedules<'_> {
        Schedules::new(&self.transport)
    }

    /// Spreadsheet imports.
    pub fn imports(&self) -> Imports<'_> {
        Imports::new(&self.transport)
    }

    /// Fiscal profiles of a company.
    pub fn fiscal_profiles(&self) -> FiscalProfiles<'_> {
        FiscalProfiles::new(&self.transport)
    }

    /// Service tax profiles of a company.
    pub fn service_tax_profiles(&self) -> ServiceTaxProfiles<'_> {
        ServiceTaxProfiles::new(&self.transport)
    }

    /// DPS numbering of a company.
    pub fn dps_sequence(&self) -> DpsSequenceResource<'_> {
        DpsSequenceResource::new(&self.transport)
    }

    /// Payment platforms Corvo can connect to.
    pub fn integrations(&self) -> Integrations<'_> {
        Integrations::new(&self.transport)
    }

    /// Connections with payment platforms.
    pub fn integration_connections(&self) -> IntegrationConnections<'_> {
        IntegrationConnections::new(&self.transport)
    }

    /// Operations (sales) of integrations.
    pub fn integration_operations(&self) -> IntegrationOperations<'_> {
        IntegrationOperations::new(&self.transport)
    }

    /// Status of the national NFS-e portal.
    pub fn fiscal_portal(&self) -> FiscalPortal<'_> {
        FiscalPortal::new(&self.transport)
    }

    /// Workspace settings of the office mode.
    pub fn settings(&self) -> Settings<'_> {
        Settings::new(&self.transport)
    }

    /// Yearly MEI revenue limit of a company.
    pub fn mei_limit(&self) -> MeiLimitResource<'_> {
        MeiLimitResource::new(&self.transport)
    }

    /// Marketplaces of a company (NF-e intermediary).
    pub fn nfe_marketplaces(&self) -> NfeMarketplaces<'_> {
        NfeMarketplaces::new(&self.transport)
    }

    /// Health checks (no API key required).
    pub fn health(&self) -> Health<'_> {
        Health::new(&self.transport)
    }
}

/// Builder for [`Corvo`], resolving defaults from the environment.
///
/// Resolution order: explicit option, then environment variable, then default.
/// `api_key` falls back to `CORVO_API_KEY` (required), `base_url` to
/// `CORVO_BASE_URL` (default [`DEFAULT_BASE_URL`]), and `prefix` to `v1`.
#[derive(Debug, Default, Clone)]
pub struct CorvoBuilder {
    api_key: Option<String>,
    base_url: Option<String>,
    prefix: Option<String>,
    timeout: Option<Duration>,
    allow_insecure_http: bool,
    workspace_id: Option<String>,
}

impl CorvoBuilder {
    /// Act in this workspace by default (header `Corvo-Workspace`), in every
    /// call whose route accepts it. Without it the workspace of the key is
    /// used. There is no environment variable for it. See
    /// [`Corvo::with_workspace`].
    pub fn workspace_id(mut self, workspace_id: impl Into<String>) -> Self {
        self.workspace_id = Some(workspace_id.into());
        self
    }

    /// Set the API key (`corvo_test_…` / `corvo_live_…`).
    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// Set the base URL (self-hosted installs).
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Set the API prefix (default `v1`).
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// Set the request timeout (default 30 seconds).
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Allow `http://` base URLs outside loopback/private hosts (default
    /// `false`). Never enable this in production.
    pub fn allow_insecure_http(mut self, allow: bool) -> Self {
        self.allow_insecure_http = allow;
        self
    }

    /// Build the client, resolving env fallbacks. Returns
    /// [`CorvoError::Config`] when no API key is available, or
    /// [`CorvoError::InvalidUrl`] when the base URL is unusable.
    pub fn build(self) -> Result<Corvo, CorvoError> {
        let api_key = self
            .api_key
            .filter(|s| !s.is_empty())
            .or_else(|| env::var("CORVO_API_KEY").ok().filter(|s| !s.is_empty()))
            .ok_or_else(|| {
                CorvoError::Config(
                    "api_key is required — pass .api_key(...) or set CORVO_API_KEY".to_owned(),
                )
            })?;
        let base_url = self
            .base_url
            .filter(|s| !s.is_empty())
            .or_else(|| env::var("CORVO_BASE_URL").ok().filter(|s| !s.is_empty()))
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_owned());
        let transport = Transport::new(
            api_key,
            &base_url,
            self.prefix.as_deref(),
            self.timeout.map(|t| t.as_millis() as u64),
            self.allow_insecure_http,
        )?;
        if let Some(id) = &self.workspace_id {
            workspace_header(id)?;
        }
        Ok(Corvo {
            transport: transport.with_workspace(self.workspace_id),
        })
    }
}
