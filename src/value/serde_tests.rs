use super::{Value, ValueType};
use std::{
    collections::{BTreeMap, HashMap},
    fmt::Debug,
};

fn test_serde_round_trip<V: Debug + Clone + PartialEq + Into<Value> + ValueType>(v: V) {
    // v: original value
    let vv: Value = v.clone().into(); // wrapped with Value
    let vvv: Value = serde_json::from_value(serde_json::to_value(&vv).unwrap()).unwrap(); // round tripped Value
    assert_eq!(vv, vvv);
    let vvvv: V = vvv.unwrap(); // round tripped primitive
    assert_eq!(v, vvvv);
}

#[test]
fn test_serde() {
    test_serde_round_trip(12345678_i32);
    test_serde_round_trip(1234.5678_f64);
    test_serde_round_trip("hello".to_string());
    test_serde_round_trip(serde_json::json!({
        "hello".to_owned(): "world".to_owned(),
    }));
    test_serde_round_trip(HashMap::from_iter([
        ("hello".to_owned(), serde_json::Number::from(12345678_u64)),
        (
            "world".to_owned(),
            serde_json::Number::from_f64(1234.5678).unwrap(),
        ),
    ]));
    test_serde_round_trip(BTreeMap::from_iter([
        ("hello".to_owned(), serde_json::Number::from(12345678_u64)),
        (
            "world".to_owned(),
            serde_json::Number::from_f64(1234.5678).unwrap(),
        ),
    ]));
}
