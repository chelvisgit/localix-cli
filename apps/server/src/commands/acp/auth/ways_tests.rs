use serde_json::Value;

use super::*;

fn ids(methods: &Value, key: &str) -> Vec<String> {
    let list = methods.as_array().cloned().unwrap_or_default();
    list.iter()
        .map(|method| method[key].as_str().unwrap_or_default().to_string())
        .collect()
}

#[test]
fn every_offered_id_names_back_the_way_it_was_made_from() {
    for way in offered(true) {
        assert_eq!(Way::named(&way.id()), Some(way));
    }
}

#[test]
fn the_browser_sign_ins_keep_their_ids_and_a_key_is_the_provider_and_key() {
    let ids = ids(&methods(Version::V2, false), "methodId");
    assert_eq!(ids[..2], ["chatgpt", "openrouter"]);
    assert!(ids.contains(&"openai:key".to_string()), "{ids:?}");
    assert!(ids.contains(&"anthropic:key".to_string()), "{ids:?}");
    assert!(!ids.contains(&TERMINAL.to_string()));
}

#[test]
fn every_provider_is_taken_by_its_key_id_and_an_unknown_one_is_not() {
    for provider in Provider::all() {
        let id = format!("{}:key", provider.id());
        assert_eq!(Way::named(&id), Some(Way::Key(provider)), "{id}");
    }
    assert_eq!(Way::named("no-such-provider:key"), None);
    assert_eq!(
        Way::named("openai"),
        None,
        "a browser sign-in is named by its own id"
    );
}

#[test]
fn v1_names_a_method_by_id_and_types_only_the_terminal_one() {
    let methods = methods(Version::V1, true);
    let list = methods.as_array().cloned().unwrap_or_default();
    let (last, rest) = list.split_last().unwrap_or_else(|| panic!("no methods"));
    assert_eq!(last["id"], TERMINAL);
    assert_eq!(last["type"], "terminal");
    assert_eq!(last["args"][0], "--login");
    assert!(
        rest.iter()
            .all(|method| method["id"].is_string() && method.get("type").is_none())
    );
}

#[test]
fn v2_types_every_method() {
    let methods = methods(Version::V2, true);
    let list = methods.as_array().cloned().unwrap_or_default();
    let (last, rest) = list.split_last().unwrap_or_else(|| panic!("no methods"));
    assert_eq!(
        (&last["methodId"], &last["type"]),
        (&Value::from(TERMINAL), &"terminal".into())
    );
    assert!(rest.iter().all(|method| method["type"] == "agent"));
}
