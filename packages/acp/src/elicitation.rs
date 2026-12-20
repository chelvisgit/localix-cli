//! `elicitation/create` and its answer, written by hand where flowapi cannot type them yet: the
//! schema gives each an object's own fields beside a union of variants (`message` beside `mode`,
//! the mode's fields beside its scope), which flowapi makes `serde_json::Value`. These are the same
//! shapes in v1 and v2; the tests hold each to both schemas' definitions (L11). The parts flowapi
//! does type (the form's schema, a request's id) are its types.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::v2::{ElicitationSchema, RequestId};

/// `elicitation/create`'s params: what the person reads, and what is asked.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct CreateElicitationRequest {
    pub message: String,
    #[serde(flatten)]
    pub mode: ElicitationMode,
}

/// What is asked: a form to fill, or an address to open.
#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub enum ElicitationMode {
    Form {
        #[serde(rename = "requestedSchema")]
        requested_schema: ElicitationSchema,
        #[serde(flatten)]
        scope: ElicitationScope,
    },
    Url {
        /// What `elicitation/complete` names once the interaction it opened is over.
        #[serde(rename = "elicitationId")]
        elicitation_id: String,
        url: String,
        #[serde(flatten)]
        scope: ElicitationScope,
    },
}

/// What the elicitation belongs to: a session (and maybe one of its tool calls), or a request the
/// client made, which it serves.
#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(untagged)]
pub enum ElicitationScope {
    Session {
        #[serde(rename = "sessionId")]
        session_id: String,
        #[serde(rename = "toolCallId", skip_serializing_if = "Option::is_none")]
        tool_call_id: Option<String>,
    },
    Request {
        #[serde(rename = "requestId")]
        request_id: RequestId,
    },
}

/// The client's answer to `elicitation/create`.
#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "action", rename_all = "lowercase")]
pub enum CreateElicitationResponse {
    /// The person gave what was asked: a form's values by field (none for an address).
    Accept {
        #[serde(default)]
        content: Option<BTreeMap<String, ElicitationContentValue>>,
    },
    Decline,
    Cancel,
}

/// A form field's value.
#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(untagged)]
pub enum ElicitationContentValue {
    String(String),
    Integer(i64),
    Number(f64),
    Boolean(bool),
    Strings(Vec<String>),
}

#[cfg(test)]
#[path = "elicitation_tests.rs"]
mod tests;
