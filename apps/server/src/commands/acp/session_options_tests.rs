use serde_json::json;

use super::*;

fn initial(value: Value) -> rpc::Result<Vec<(String, String)>> {
    rpc::params::<Initial>(value)?.values()
}

#[test]
fn a_select_value_is_taken_and_a_boolean_or_another_type_is_refused() {
    let taken = initial(json!({"configOptions":[{"configId":"mode","type":"id","value":"plan"}]}));
    assert_eq!(taken.ok(), Some(vec![("mode".into(), "plan".into())]));
    let boolean = json!({"configOptions":[{"configId":"fast","type":"boolean","value":true}]});
    assert!(initial(boolean).is_err());
    let other = json!({"configOptions":[{"configId":"x","type":"range","value":3}]});
    assert!(initial(other).is_err());
}

#[test]
fn a_session_with_no_initial_values_takes_none() {
    assert_eq!(initial(json!({"cwd":"/tmp"})).ok(), Some(vec![]));
}
