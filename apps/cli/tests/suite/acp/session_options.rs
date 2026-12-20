//! v2's `session/options` and the initial values `session/new` takes, which the agent promises
//! together with `capabilities.session.options` (v2 session-config-options).

use serde_json::{Value, json};

use super::{Client, root};
use crate::common::home::Home;
use crate::common::model::Model;

/// The `mode` option, and one of its values other than the current one.
fn another_mode(options: &Value) -> (Value, String) {
    let options = options.as_array().unwrap();
    let mode = options
        .iter()
        .find(|option| option["configId"] == "mode")
        .unwrap()
        .clone();
    let other = (mode["options"].as_array().unwrap().iter())
        .map(|value| value["value"].as_str().unwrap().to_string())
        .find(|value| *value != mode["currentValue"])
        .unwrap();
    (mode, other)
}

#[test]
fn a_client_asks_the_options_before_a_session_and_opens_one_with_its_own() {
    let (home, model) = (Home::new(), Model::start(vec![]));
    let mut agent = Client::start(&home, &model);
    let hello = agent.initialize(2);
    assert_eq!(
        hello["result"]["capabilities"]["session"]["options"],
        json!({})
    );
    let cwd = root(&home)["cwd"].clone();
    agent.call(2, "session/options", json!({"cwd":cwd}));
    let offered = agent.response(2)["result"].clone();
    assert!(offered["availableCommands"].is_array(), "{offered}");
    let (_, other) = another_mode(&offered["configOptions"]);

    let mut new = root(&home);
    new["configOptions"] = json!([{"configId":"mode","type":"id","value":other}]);
    agent.call(3, "session/new", new);
    let created = agent.response(3)["result"].clone();
    let (mode, _) = another_mode(&created["configOptions"]);
    assert_eq!(
        mode["currentValue"],
        json!(other),
        "the session opened in the mode given"
    );

    let session = created["sessionId"].clone();
    agent.call(4, "session/options", json!({"cwd":cwd,"sessionId":session}));
    let (mode, _) = another_mode(&agent.response(4)["result"]["configOptions"]);
    assert_eq!(
        mode["currentValue"],
        json!(other),
        "an open session's own options"
    );
    agent.finish();
}

#[test]
fn a_value_no_option_offers_opens_no_session() {
    let (home, model) = (Home::new(), Model::start(vec![]));
    let mut agent = Client::start(&home, &model);
    agent.initialize(2);
    for value in [
        json!({"configId":"mode","type":"id","value":"no-such-mode"}),
        json!({"configId":"mode","type":"boolean","value":true}),
    ] {
        let mut new = root(&home);
        new["configOptions"] = json!([value]);
        agent.call(2, "session/new", new);
        assert_eq!(agent.response(2)["error"]["code"], -32602, "{value}");
    }
    agent.call(3, "session/list", json!({}));
    let listed = agent.response(3)["result"]["sessions"].clone();
    assert_eq!(listed, json!([]), "a refused session/new opened nothing");
    agent.finish();
}
