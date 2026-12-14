//! Port of `viewer-states.ts`: the conditions one viewer read can end in, and whether the page may
//! ask again.

/// One condition a viewer read can end in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ViewerState {
    ShareNotFound,
    ShareStopped,
    ShareExpired,
    OwnerOffline,
    SignInExpired,
    AccessDenied,
    RelayUnreachable,
}

/// Whether the page may ask again, or the answer is the peer's verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ViewerStateReach {
    Retryable,
    Terminal,
}

/// Every state, in the original's `VIEWER_STATE_REACH` key order.
pub const VIEWER_STATES: [ViewerState; 7] = [
    ViewerState::ShareNotFound,
    ViewerState::ShareStopped,
    ViewerState::ShareExpired,
    ViewerState::OwnerOffline,
    ViewerState::SignInExpired,
    ViewerState::AccessDenied,
    ViewerState::RelayUnreachable,
];

impl ViewerState {
    /// Wire name of the state.
    pub const fn name(self) -> &'static str {
        match self {
            Self::ShareNotFound => "share-not-found",
            Self::ShareStopped => "share-stopped",
            Self::ShareExpired => "share-expired",
            Self::OwnerOffline => "owner-offline",
            Self::SignInExpired => "sign-in-expired",
            Self::AccessDenied => "access-denied",
            Self::RelayUnreachable => "relay-unreachable",
        }
    }

    /// State named `name`, if any.
    pub fn from_name(name: &str) -> Option<Self> {
        VIEWER_STATES.into_iter().find(|state| state.name() == name)
    }
}

impl ViewerStateReach {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Retryable => "retryable",
            Self::Terminal => "terminal",
        }
    }
}

/// `VIEWER_STATE_REACH[state]`.
pub const fn viewer_state_reach(state: ViewerState) -> ViewerStateReach {
    match state {
        ViewerState::OwnerOffline | ViewerState::RelayUnreachable => ViewerStateReach::Retryable,
        _ => ViewerStateReach::Terminal,
    }
}
