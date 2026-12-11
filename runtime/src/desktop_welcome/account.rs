use super::{contract, WelcomeHost};
use serde::Serialize;
use tokio::sync::broadcast;

#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
enum UpdateKind {
    Snapshot,
    CredentialsChanged,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AccountLinks {
    usage_url: String,
    top_up_url: String,
}

impl AccountLinks {
    fn new(origin: &str) -> Self {
        Self {
            usage_url: format!("{origin}/usage"),
            top_up_url: format!("{origin}/top_up"),
        }
    }
}

#[derive(Serialize)]
struct AccountView<'a> {
    status: &'static str,
    links: &'a AccountLinks,
    attempt: Option<()>,
}

fn view(stored: bool, links: &AccountLinks) -> AccountView<'_> {
    AccountView {
        status: if stored {
            "credential-stored"
        } else {
            "signed-out"
        },
        links,
        attempt: None,
    }
}

#[derive(Serialize)]
struct Update<'a> {
    #[serde(rename = "type")]
    kind: UpdateKind,
    state: AccountView<'a>,
}

pub(crate) struct AccountWatch {
    links: AccountLinks,
    changes: broadcast::Receiver<Option<bool>>,
}

impl AccountWatch {
    pub(crate) async fn next(&mut self) -> Option<String> {
        // Invalid records or a lost delta end this generation. Neither is expiry.
        let stored = match self.changes.recv().await.ok()? {
            None => false,
            Some(true) => true,
            Some(false) => return None,
        };
        serde_json::to_string(&Update {
            kind: UpdateKind::CredentialsChanged,
            state: view(stored, &self.links),
        })
        .ok()
    }
}

impl WelcomeHost {
    fn account_links(&self) -> Result<AccountLinks, String> {
        let selected = self.selection()?;
        let origin = selected
            .origin
            .as_ref()
            .map_err(Clone::clone)?
            .as_deref()
            .ok_or(contract::WEB_RPC_FAILED)?;
        Ok(AccountLinks::new(origin))
    }

    pub fn account_view(&self) -> Result<serde_json::Value, String> {
        let links = self.account_links()?;
        let store = self.store.as_ref().ok_or(contract::WEB_RPC_FAILED)?;
        serde_json::to_value(view(store.account_stored()?, &links))
            .map_err(|_| contract::WEB_RPC_FAILED.into())
    }

    pub(crate) fn watch_account(&self) -> Result<(String, AccountWatch), String> {
        let links = self.account_links()?;
        let (stored, changes) = self
            .store
            .as_ref()
            .ok_or(contract::WEB_RPC_FAILED)?
            .watch_account()?;
        let first = serde_json::to_string(&Update {
            kind: UpdateKind::Snapshot,
            state: view(stored, &links),
        })
        .map_err(|_| contract::WEB_RPC_FAILED)?;
        Ok((first, AccountWatch { links, changes }))
    }
}
