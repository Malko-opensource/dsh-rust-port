//! Provider registration and URL routing of `ForgeService`
//! (`packages/experimental/forge/src/index.ts`): admission rules, `describe`,
//! `repositoryFromRemote`, `changeRequestFromUrl`, `changeRequestUrl`, `fileUrl`,
//! `viewerSources`, and the viewer-read capability check. Provider calls that go to the
//! network stay with the host; [`ForgeRegistry::registration`] gives the error the original
//! throws when no provider serves a forge.

use super::poller::{missing, Delivery, Poller, ProviderShape};
use super::types::{ChangeRequestRef, ForgeDescription, ForgeFailure, ForgeRepository};
use indexmap::IndexMap;

/// The viewer lists a provider offers (`ForgeViewerCapability`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewerCapability {
    pub hosts: Vec<String>,
    /// `review-requested`, `authored`, `involved`.
    pub filters: Vec<String>,
    pub max_items: u64,
}

/// The synchronous part of `ForgeProvider`.
pub trait ForgeProvider {
    fn forge(&self) -> &str;
    fn hosts(&self) -> &[String];
    fn label(&self) -> &str;
    /// `pull-request` or `merge-request`.
    fn change_request_noun(&self) -> &str;
    fn snapshot_batch_size(&self) -> Option<f64> {
        None
    }
    fn brief_batch_size(&self) -> Option<f64> {
        None
    }
    /// Whether the provider implements `fetchBriefs`.
    fn reads_briefs(&self) -> bool {
        false
    }
    fn viewer(&self) -> Option<ViewerCapability> {
        None
    }
    /// Whether both `listForViewer` and `countForViewer` exist.
    fn reads_viewer_lists(&self) -> bool {
        false
    }
    fn repository_from_remote(&self, url: &str) -> Option<ForgeRepository>;
    fn change_request_from_url(&self, url: &str) -> Option<ChangeRequestRef>;
    fn change_request_url(&self, reference: &ChangeRequestRef) -> String;
    fn file_url(&self, reference: &ChangeRequestRef, commit: &str, path: &str) -> String;
}

/// A viewer-list source (`ForgeViewerSource`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewerSource {
    pub forge: String,
    pub viewer: ViewerCapability,
}

/// Events the registry announces (`forge/providers-changed`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ForgeEvent {
    ProvidersChanged(String),
}

/// Registry of forge providers and the shared poller.
pub struct ForgeRegistry {
    providers: IndexMap<String, Box<dyn ForgeProvider>>,
    pub poller: Poller,
    pub events: Vec<ForgeEvent>,
}

fn is_safe_integer(value: f64) -> bool {
    value.is_finite() && value.trunc() == value && value.abs() <= 9_007_199_254_740_991.0
}

fn shape_of(provider: &dyn ForgeProvider) -> ProviderShape {
    ProviderShape {
        snapshot_batch_size: provider.snapshot_batch_size().map(|s| s as usize),
        brief_batch_size: provider.brief_batch_size().map(|s| s as usize),
        reads_briefs: provider.reads_briefs(),
    }
}

impl ForgeRegistry {
    pub fn new(poller: Poller) -> Self {
        Self {
            providers: IndexMap::new(),
            poller,
            events: Vec::new(),
        }
    }

    /// `ctx.forge.register(provider)`.
    pub fn register(&mut self, provider: Box<dyn ForgeProvider>, now: f64) -> Result<(), String> {
        let forge = provider.forge().to_string();
        if self.providers.contains_key(&forge) {
            return Err(format!(
                "forge: a provider for \"{forge}\" is already registered"
            ));
        }
        self.admit(provider, now)
    }

    /// `handle.replace(next)`.
    pub fn replace(
        &mut self,
        forge: &str,
        next: Box<dyn ForgeProvider>,
        now: f64,
    ) -> Result<(), String> {
        if !self.providers.contains_key(forge) {
            return Err(format!(
                "forge: the withdrawn registration of \"{forge}\" cannot replace its provider"
            ));
        }
        if next.forge() != forge {
            return Err(format!(
                "forge: the registration of \"{forge}\" cannot serve \"{}\"",
                next.forge()
            ));
        }
        self.admit(next, now)
    }

    /// The disposer of a registration.
    pub fn unregister(&mut self, forge: &str, now: f64) -> Vec<Delivery> {
        if self.providers.shift_remove(forge).is_none() {
            return Vec::new();
        }
        let deliveries = self.poller.provider_withdrawn(forge, now);
        self.events
            .push(ForgeEvent::ProvidersChanged(forge.to_string()));
        deliveries
    }

    fn admit(&mut self, provider: Box<dyn ForgeProvider>, now: f64) -> Result<(), String> {
        for (key, size) in [
            ("snapshotBatchSize", provider.snapshot_batch_size()),
            ("briefBatchSize", provider.brief_batch_size()),
        ] {
            if let Some(size) = size {
                if !is_safe_integer(size) || size <= 0.0 {
                    return Err(format!(
                        "forge: {key} of the \"{}\" provider must be a positive safe integer",
                        provider.forge()
                    ));
                }
            }
        }
        for other in self.providers.values() {
            if other.forge() == provider.forge() {
                continue;
            }
            let taken: Vec<String> = other.hosts().iter().map(|h| h.to_lowercase()).collect();
            if let Some(host) = provider
                .hosts()
                .iter()
                .find(|candidate| taken.contains(&candidate.to_lowercase()))
            {
                return Err(format!(
                    "forge: host \"{host}\" is already served by the \"{}\" provider",
                    other.forge()
                ));
            }
        }
        let forge = provider.forge().to_string();
        self.poller
            .provider_admitted(&forge, shape_of(provider.as_ref()), now);
        // A replacement keeps the family's place in registration order, as Map.set does.
        self.providers.insert(forge.clone(), provider);
        self.events.push(ForgeEvent::ProvidersChanged(forge));
        Ok(())
    }

    /// `describe(forge)`.
    pub fn describe(&self, forge: &str) -> Option<ForgeDescription> {
        let provider = self.providers.get(forge)?;
        Some(ForgeDescription {
            forge: forge.to_string(),
            label: provider.label().to_string(),
            change_request_noun: provider.change_request_noun().to_string(),
        })
    }

    /// `repositoryFromRemote(url)`: the first provider (registration order) that matches.
    pub fn repository_from_remote(&self, url: &str) -> Option<ForgeRepository> {
        self.providers
            .values()
            .find_map(|provider| provider.repository_from_remote(url))
    }

    /// `changeRequestFromUrl(url)`.
    pub fn change_request_from_url(&self, url: &str) -> Option<ChangeRequestRef> {
        self.providers
            .values()
            .find_map(|provider| provider.change_request_from_url(url))
    }

    /// The registered provider of `forge`, or the error the original throws.
    pub fn registration(&self, forge: &str) -> Result<&dyn ForgeProvider, String> {
        self.providers
            .get(forge)
            .map(|p| p.as_ref())
            .ok_or_else(|| format!("forge: {}", missing(forge).message))
    }

    /// `changeRequestUrl(ref)`.
    pub fn change_request_url(&self, reference: &ChangeRequestRef) -> Result<String, String> {
        Ok(self
            .registration(&reference.repository.forge)?
            .change_request_url(reference))
    }

    /// `fileUrl(ref, commit, path)`.
    pub fn file_url(
        &self,
        reference: &ChangeRequestRef,
        commit: &str,
        path: &str,
    ) -> Result<String, String> {
        Ok(self
            .registration(&reference.repository.forge)?
            .file_url(reference, commit, path))
    }

    /// `viewerSources()`: providers that declare and read viewer lists, in registration order.
    pub fn viewer_sources(&self) -> Vec<ViewerSource> {
        self.providers
            .values()
            .filter(|p| p.reads_viewer_lists())
            .filter_map(|p| {
                Some(ViewerSource {
                    forge: p.forge().to_string(),
                    viewer: p.viewer()?,
                })
            })
            .collect()
    }

    /// `viewerReads`: `Ok` when the provider of `forge` reads `filter` (or every list) on `host`.
    pub fn viewer_reads(
        &self,
        forge: &str,
        host: &str,
        filter: Option<&str>,
    ) -> Result<Result<(), ForgeFailure>, String> {
        let provider = self.registration(forge)?;
        let unsupported =
            ForgeFailure::new("unsupported", "This provider does not read viewer lists");
        let (Some(viewer), true) = (provider.viewer(), provider.reads_viewer_lists()) else {
            return Ok(Err(unsupported));
        };
        if !viewer.hosts.iter().any(|h| h == host) {
            return Ok(Err(ForgeFailure::new(
                "unsupported",
                format!("This provider does not list change requests on {host}"),
            )));
        }
        if let Some(filter) = filter {
            if !viewer.filters.iter().any(|f| f == filter) {
                return Ok(Err(ForgeFailure::new(
                    "unsupported",
                    format!("This provider does not read the {filter} list"),
                )));
            }
        }
        Ok(Ok(()))
    }
}

/// The `failed` result of an optional action the provider lacks (`act`): `This provider <missing>`.
pub fn action_missing(missing: &str) -> ForgeFailure {
    ForgeFailure::new("failed", format!("This provider {missing}"))
}
