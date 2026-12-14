//! Port of `identity/{types,keys,mock}.ts`: the provider-neutral identity triple, its canonical ACL
//! key, and the deterministic mock provider used by tests and loopback demos.

/// Provider, tenant, and subject triple that identifies one person across providers.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct IdentityTriple {
    pub provider_id: String,
    pub tenant_id: String,
    pub subject_id: String,
}

/// Provider-neutral viewer identity resolved by a Relay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdentityActor {
    pub provider_id: String,
    pub tenant_id: String,
    pub subject_id: String,
    pub display_name: String,
    /// Provider-issued avatar URL, when the provider publishes one.
    pub avatar_url: Option<String>,
}

/// A value carrying an identity triple (`T extends IdentityTriple` in the original).
pub trait HasIdentity: Clone {
    fn provider_id(&self) -> &str;
    fn tenant_id(&self) -> &str;
    fn subject_id(&self) -> &str;
    fn with_tenant(&self, tenant_id: &str) -> Self;
}

impl HasIdentity for IdentityTriple {
    fn provider_id(&self) -> &str {
        &self.provider_id
    }
    fn tenant_id(&self) -> &str {
        &self.tenant_id
    }
    fn subject_id(&self) -> &str {
        &self.subject_id
    }
    fn with_tenant(&self, tenant_id: &str) -> Self {
        Self {
            tenant_id: tenant_id.to_owned(),
            ..self.clone()
        }
    }
}

impl HasIdentity for IdentityActor {
    fn provider_id(&self) -> &str {
        &self.provider_id
    }
    fn tenant_id(&self) -> &str {
        &self.tenant_id
    }
    fn subject_id(&self) -> &str {
        &self.subject_id
    }
    fn with_tenant(&self, tenant_id: &str) -> Self {
        Self {
            tenant_id: tenant_id.to_owned(),
            ..self.clone()
        }
    }
}

/// Tenant id recorded for a provider that issues no tenant of its own.
pub const IDENTITY_TENANT_PLACEHOLDER: &str = "default";

/// Build the canonical identity key stored in share ACLs.
pub fn identity_key_of(identity: &impl HasIdentity) -> String {
    [
        encode_uri_component(identity.provider_id()),
        encode_uri_component(identity.tenant_id()),
        encode_uri_component(identity.subject_id()),
    ]
    .join(":")
}

/// Parse a canonical identity key created by [`identity_key_of`].
pub fn identity_from_key(key: &str) -> Option<IdentityTriple> {
    let parts: Vec<&str> = key.split(':').collect();
    if parts.len() != 3 {
        return None;
    }
    let mut decoded = Vec::with_capacity(3);
    for part in parts {
        decoded.push(decode_uri_component(part)?);
    }
    if decoded.iter().any(String::is_empty) {
        return None;
    }
    let subject_id = decoded.pop()?;
    let tenant_id = decoded.pop()?;
    let provider_id = decoded.pop()?;
    Some(IdentityTriple {
        provider_id,
        tenant_id,
        subject_id,
    })
}

/// Normalize one adapter-produced identity before Relay state stores it.
/// `tenant_fallback` defaults to [`IDENTITY_TENANT_PLACEHOLDER`] in the original.
pub fn normalize_identity<T: HasIdentity>(identity: &T, tenant_fallback: &str) -> Option<T> {
    if identity.provider_id().is_empty() || identity.subject_id().is_empty() {
        return None;
    }
    if !identity.tenant_id().is_empty() {
        return Some(identity.clone());
    }
    if tenant_fallback.is_empty() {
        return None;
    }
    Some(identity.with_tenant(tenant_fallback))
}

/// Validate one adapter-produced identity whose provider must issue a tenant id.
pub fn require_identity_tenant<T: HasIdentity>(identity: &T) -> Option<T> {
    if identity.provider_id().is_empty()
        || identity.tenant_id().is_empty()
        || identity.subject_id().is_empty()
    {
        None
    } else {
        Some(identity.clone())
    }
}

/// `encodeURIComponent` for well-formed text.
pub fn encode_uri_component(text: &str) -> String {
    const HEX: &[u8] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(text.len());
    for &b in text.as_bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(char::from(b));
        } else {
            out.push('%');
            out.push(char::from(HEX[usize::from(b >> 4)]));
            out.push(char::from(HEX[usize::from(b & 15)]));
        }
    }
    out
}

/// `decodeURIComponent`, or `None` where the original throws `URIError`.
pub fn decode_uri_component(text: &str) -> Option<String> {
    let b = text.as_bytes();
    let mut bytes = Vec::with_capacity(b.len());
    let mut at = 0;
    while at < b.len() {
        if b[at] == b'%' {
            let hex = b.get(at + 1..at + 3)?;
            let value = std::str::from_utf8(hex)
                .ok()
                .filter(|h| h.bytes().all(|c| c.is_ascii_hexdigit()))
                .and_then(|h| u8::from_str_radix(h, 16).ok())?;
            bytes.push(value);
            at += 3;
        } else {
            bytes.push(b[at]);
            at += 1;
        }
    }
    String::from_utf8(bytes).ok()
}

/// One fixed local identity used by tests and loopback demos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MockIdentityPersona {
    pub id: String,
    pub tenant_id: Option<String>,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
}

/// Request facts needed to build one provider authorization redirect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdentityAuthorizationRequest {
    pub state: String,
    pub redirect_uri: String,
    pub scopes: Vec<String>,
    pub login_hint: Option<String>,
}

/// Request facts needed to exchange a provider callback code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdentityExchangeRequest {
    pub code: String,
    pub redirect_uri: String,
}

/// Deterministic provider for tests; not an authentication boundary.
#[derive(Clone, Debug)]
pub struct MockIdentityProvider {
    pub id: String,
    pub scopes: Vec<String>,
    personas: Vec<MockIdentityPersona>,
}

impl MockIdentityProvider {
    pub fn new(id: &str, personas: Vec<MockIdentityPersona>) -> Result<Self, String> {
        if id.is_empty() {
            return Err("mock identity provider id must not be empty".into());
        }
        if personas.is_empty() {
            return Err("mock identity provider requires at least one persona".into());
        }
        Ok(Self {
            id: id.to_owned(),
            scopes: Vec::new(),
            personas,
        })
    }

    /// Redirect back to the Relay callback with the selected fixed persona code.
    pub fn authorization_url(
        &self,
        request: &IdentityAuthorizationRequest,
    ) -> Result<url::Url, String> {
        let selected = match &request.login_hint {
            Some(hint) => hint.clone(),
            None => self.personas[0].id.clone(),
        };
        let mut url = url::Url::parse(&request.redirect_uri)
            .map_err(|_| format!("Invalid URL: {}", request.redirect_uri))?;
        search_params_set(&mut url, "code", &selected);
        search_params_set(&mut url, "state", &request.state);
        Ok(url)
    }

    /// Resolve a fixed persona code into a provider-neutral actor.
    pub fn exchange(&self, request: &IdentityExchangeRequest) -> Result<IdentityActor, String> {
        let persona = self
            .personas
            .iter()
            .find(|candidate| candidate.id == request.code)
            .ok_or("mock identity callback code is unknown")?;
        let actor = IdentityActor {
            provider_id: self.id.clone(),
            subject_id: persona.id.clone(),
            tenant_id: persona.tenant_id.clone().unwrap_or_else(|| "mock".into()),
            display_name: persona
                .display_name
                .clone()
                .unwrap_or_else(|| persona.id.clone()),
            avatar_url: persona.avatar_url.clone(),
        };
        normalize_identity(&actor, "mock")
            .ok_or_else(|| "mock identity persona id must not be empty".into())
    }
}

/// `URLSearchParams.set`: replace the first pair named `name`, drop the others, keep its place.
fn search_params_set(url: &mut url::Url, name: &str, value: &str) {
    let mut pairs: Vec<(String, String)> = url.query_pairs().into_owned().collect();
    match pairs.iter().position(|(key, _)| key == name) {
        Some(first) => {
            pairs[first].1 = value.to_owned();
            let mut index = 0;
            pairs.retain(|(key, _)| {
                let keep = index <= first || key != name;
                index += 1;
                keep
            });
        }
        None => pairs.push((name.to_owned(), value.to_owned())),
    }
    url.query_pairs_mut().clear().extend_pairs(pairs);
}
