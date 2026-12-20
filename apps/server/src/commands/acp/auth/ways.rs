//! The ways a client can sign llx in, and the ACP methods `initialize` offers for them, built as
//! the schema's own types (`acp::v1::AuthMethod`, `acp::v2::AuthMethod`; L11). A browser sign-in
//! keeps the id 0.10.0 gave it (`chatgpt`, `openrouter`); a key is `<provider>:key` for any
//! provider llx knows, offered for the popular ones and taken for all; the terminal sign-in is
//! `terminal`, offered when the client can run it.

use std::collections::BTreeMap;

use acp::{v1, v2};
use serde_json::Value;

use super::super::wire::Version;
use crate::providers::Provider;

/// The terminal method's id: the client runs `llx acp --login` in a terminal of its own.
pub(in super::super) const TERMINAL: &str = "terminal";

/// What follows a provider's id in its key method's.
const KEY: &str = ":key";

/// The browser sign-ins: the method's id, what the client shows, and the provider.
const BROWSER: [(&str, &str, &str, &str); 2] = [
    (
        "chatgpt",
        "Sign in with ChatGPT",
        "Opens ChatGPT in your browser; llx uses your ChatGPT plan.",
        "openai",
    ),
    (
        "openrouter",
        "Sign in to OpenRouter",
        "Opens OpenRouter in your browser and saves the key it issues.",
        "openrouter",
    ),
];

/// How a method signs in.
#[derive(Debug, PartialEq)]
pub(in super::super) enum Way {
    /// The client ran `llx acp --login`; the login only checks it took.
    Terminal,
    /// OAuth in a browser, back to a local callback.
    Browser(Provider),
    /// A key the person types into the client's form.
    Key(Provider),
}

impl Way {
    /// The way the method `id` names, when it names one.
    pub(in super::super) fn named(id: &str) -> Option<Self> {
        if id == TERMINAL {
            return Some(Self::Terminal);
        }
        if let Some(provider) = id.strip_suffix(KEY) {
            return Provider::named(provider).map(Self::Key);
        }
        let (_, _, _, provider) = BROWSER.iter().find(|entry| entry.0 == id)?;
        Provider::named(provider).map(Self::Browser)
    }

    /// Its method's id.
    fn id(&self) -> String {
        match self {
            Self::Terminal => TERMINAL.to_string(),
            Self::Browser(provider) => (BROWSER.iter())
                .find(|entry| entry.3 == provider.id())
                .map_or_else(|| provider.id().to_string(), |entry| entry.0.to_string()),
            Self::Key(provider) => format!("{}{KEY}", provider.id()),
        }
    }

    /// What the client shows: a name, and how it signs in.
    fn words(&self) -> (String, String) {
        match self {
            Self::Terminal => (
                "Sign in from the terminal".into(),
                "Any provider llx knows: a ChatGPT account, an API key or a local model.".into(),
            ),
            Self::Browser(provider) => (BROWSER.iter())
                .find(|entry| entry.3 == provider.id())
                .map_or_else(
                    || (provider.name(), "Signs in in a browser.".into()),
                    |entry| (entry.1.into(), entry.2.into()),
                ),
            Self::Key(provider) => {
                let name = provider.name();
                let how = format!("Asks for a {name} API key and keeps it in llx's config.");
                (format!("{name} API key"), how)
            }
        }
    }
}

/// The ways offered: the browser sign-ins, a key for each popular provider, and the terminal one
/// when the client can run it.
fn offered(terminal: bool) -> Vec<Way> {
    let browsers = BROWSER.iter().filter_map(|entry| Provider::named(entry.3));
    let keys = (models::POPULAR.iter()).filter_map(|id| Provider::named(id));
    (browsers.map(Way::Browser))
        .chain(keys.map(Way::Key))
        .chain(terminal.then_some(Way::Terminal))
        .collect()
}

/// `initialize`'s `authMethods`, as `version` types them.
pub(in super::super) fn methods(version: Version, terminal: bool) -> Value {
    let ways = offered(terminal);
    let typed = match version {
        Version::V1 => serde_json::to_value(ways.iter().map(v1_method).collect::<Vec<_>>()),
        Version::V2 => serde_json::to_value(ways.iter().map(v2_method).collect::<Vec<_>>()),
    };
    // A list of the schema's own types always serializes.
    typed.unwrap_or_default()
}

fn v1_method(way: &Way) -> v1::AuthMethod {
    let (name, description) = way.words();
    let (id, description) = (way.id(), Some(Some(description)));
    match way {
        Way::Terminal => v1::AuthMethod::AllOf(v1::AuthMethodAllOf {
            meta: None,
            args: Some(vec!["--login".into()]),
            description,
            env: None,
            id,
            name,
            r#type: v1::AuthMethodAllOfType::Terminal,
            extra: BTreeMap::new(),
        }),
        Way::Browser(_) | Way::Key(_) => v1::AuthMethod::AuthMethodAgent(v1::AuthMethodAgent {
            meta: None,
            description,
            id,
            name,
            extra: BTreeMap::new(),
        }),
    }
}

fn v2_method(way: &Way) -> v2::AuthMethod {
    let (name, description) = way.words();
    let (method_id, description) = (way.id(), Some(Some(description)));
    match way {
        Way::Terminal => v2::AuthMethod::AllOf(v2::AuthMethodAllOf {
            meta: None,
            args: Some(vec!["--login".into()]),
            description,
            env: None,
            method_id,
            name,
            r#type: v2::AuthMethodAllOfType::Terminal,
            extra: BTreeMap::new(),
        }),
        Way::Browser(_) | Way::Key(_) => v2::AuthMethod::AllOf2(v2::AuthMethodAllOf2 {
            meta: None,
            description,
            method_id,
            name,
            r#type: v2::AuthMethodAllOf2Type::Agent,
            extra: BTreeMap::new(),
        }),
    }
}

#[cfg(test)]
#[path = "ways_tests.rs"]
mod tests;
