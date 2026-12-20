use std::collections::BTreeMap;

use flowschema::Schema;
use serde_json::{Value, json};

use super::*;
use crate::v2::{ElicitationSchemaProperties, ElicitationSchemaType};

/// What keeps `value` from being definition `name` of the schema `file` (under `schema/`).
fn mismatches(file: &str, name: &str, value: &Value) -> Vec<String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("schema")
        .join(file);
    let mut schema: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let root = schema.as_object_mut().unwrap();
    root.remove("anyOf");
    root.remove("allOf");
    root.insert("$ref".into(), json!(format!("#/$defs/{name}")));
    let compiled = Schema::new(&schema);
    assert!(
        compiled.unchecked().is_empty(),
        "{file} {name}: {:?}",
        compiled.unchecked()
    );
    compiled.mismatches(value)
}

/// `value` is definition `name` in v1 and in v2.
fn both(name: &str, value: &Value) {
    for file in ["v1/schema.json", "v2/schema.json"] {
        let found = mismatches(file, name, value);
        assert!(found.is_empty(), "not {file} {name}: {found:?}\n{value}");
    }
}

fn form(properties: Value) -> ElicitationSchema {
    ElicitationSchema {
        meta: None,
        description: None,
        properties: serde_json::from_value::<ElicitationSchemaProperties>(properties).unwrap(),
        required: Some(Some(vec!["key".into()])),
        title: None,
        r#type: ElicitationSchemaType::Object,
        extra: BTreeMap::new(),
    }
}

#[test]
fn each_kind_of_request_is_one_both_versions_type() {
    let key = json!({"key": {"type": "string", "title": "API key", "minLength": 1}});
    let asks = [
        ElicitationMode::Form {
            requested_schema: form(key),
            scope: ElicitationScope::Request {
                request_id: RequestId::String("login-1".into()),
            },
        },
        ElicitationMode::Url {
            elicitation_id: "sign-in-1".into(),
            url: "https://auth.example.com/authorize?state=x".into(),
            scope: ElicitationScope::Request {
                request_id: RequestId::Integer(7.into()),
            },
        },
        ElicitationMode::Url {
            elicitation_id: "sign-in-2".into(),
            url: "https://example.com/".into(),
            scope: ElicitationScope::Session {
                session_id: "s1".into(),
                tool_call_id: Some("call-1".into()),
            },
        },
    ];
    for mode in asks {
        let request = CreateElicitationRequest {
            message: "Sign in".into(),
            mode,
        };
        both(
            "CreateElicitationRequest",
            &serde_json::to_value(&request).unwrap(),
        );
    }
}

#[test]
fn each_answer_the_schemas_allow_is_read() {
    let answers = [
        (
            json!({"action": "accept", "content": {"key": "sk-1", "n": 2, "on": true}}),
            true,
        ),
        (json!({"action": "accept"}), true),
        (json!({"action": "decline"}), false),
        (json!({"action": "cancel"}), false),
    ];
    for (answer, accepted) in answers {
        both("CreateElicitationResponse", &answer);
        let read: CreateElicitationResponse = serde_json::from_value(answer.clone()).unwrap();
        assert_eq!(
            matches!(read, CreateElicitationResponse::Accept { .. }),
            accepted,
            "{answer}"
        );
    }
    let read: CreateElicitationResponse =
        serde_json::from_value(json!({"action": "accept", "content": {"key": "sk-1"}})).unwrap();
    let CreateElicitationResponse::Accept {
        content: Some(content),
    } = read
    else {
        panic!("{read:?}");
    };
    assert_eq!(
        content["key"],
        ElicitationContentValue::String("sk-1".into())
    );
}
