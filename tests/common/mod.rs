//! Helpers for the tests of Texts 20 to 53. They read the JSON, as other programs do.
#![allow(dead_code)]
use serde_json::Value;

pub fn output(code: &str) -> Value {
    serde_json::from_str(&pradipa::compile_json(code)).unwrap()
}
pub fn rules(code: &str) -> Vec<String> {
    let o = output(code);
    let list = o["messages"].as_array().unwrap();
    list.iter()
        .map(|m| {
            let hint = if m["severity"] == "hint" { "hint " } else { "" };
            format!("{hint}{}", m["rule"].as_str().unwrap())
        })
        .collect()
}
/// The first message.
pub fn message(code: &str) -> Value {
    output(code)["messages"][0].clone()
}
pub fn fixed(code: &str) -> String {
    message(code)["fix"]["new"]
        .as_str()
        .unwrap_or("NO FIX")
        .into()
}
/// Role `i` as one line: property, bearer, delimitors, relation.
pub fn role(roles: &Value, i: usize) -> String {
    let r = &roles[i];
    let names: Vec<_> = r["delimitors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["name"].as_str().unwrap())
        .collect();
    format!(
        "{} in {} / {} / {}",
        r["property"].as_str().unwrap(),
        r["bearer"].as_str().unwrap(),
        names.join("+"),
        r["relation"].as_str().unwrap_or("-")
    )
}
pub fn clean(code: &str) {
    assert_eq!(rules(code), [""; 0], "{code}\n{}", output(code)["messages"]);
}
