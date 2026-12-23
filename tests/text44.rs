//! Texts 44 to 53, pp. 118-135: kinds of cognition.
mod common;
use common::*;

const BASE: &str = "substance shed, cattle, this, rama, man, socrates\nquality black, devotion, honour, learning\n\
    universal cattleness, manhood, posthood, mortality\ncattleness in cattle\nblack in cattle\n\
    cattle in shed by contact\nmanhood in man\nmanhood in socrates\nmortality in man\n\
    devotion in rama\nhonour in rama\nlearning in man\n";

fn cognition(label: &str, fields: &str) -> String {
    let lines: Vec<_> = fields
        .split(';')
        .map(|f| format!("    {}\n", f.trim()))
        .collect();
    format!("cognition \"{label}\":\n{}", lines.concat())
}
fn with(extra: &str) -> String {
    format!("{BASE}{extra}")
}
/// Errors only. These tests are not about the R7 hint.
fn errors(code: &str) -> Vec<String> {
    rules(code).into_iter().filter(|r| r != "hint R7").collect()
}

#[test]
fn a_first_perception_relates_nothing() {
    let code = with(&cognition(
        "first",
        "qualificand: cattle; qualifier: black; relation: none",
    ));
    clean(&code);
    let c = &output(&code)["cognitions"][0];
    assert_eq!(
        (&c["kind"], &c["relation"], &c["valid"]),
        (&"non_qualified".into(), &"none".into(), &true.into())
    );
    assert_eq!(c["roles"], serde_json::json!([]));
    assert!(
        c["description"]
            .as_str()
            .unwrap()
            .contains("cannot be put into words")
    );
    assert!(!c["diagram"].as_str().unwrap().contains('|'));
    let code = with(&cognition(
        "first",
        "qualificand: cattle as cattleness; qualifier: black; relation: none",
    ));
    assert_eq!(rules(&code), ["R26"]);
    assert_eq!(fixed(&code), "    qualificand: cattle");
    let same = with(&cognition(
        "first",
        "qualificand: cattle as black; qualifier: black; relation: none",
    ));
    assert_eq!(rules(&same), ["R26"]);
}

#[test]
fn the_qualifier_is_known_first() {
    let first = cognition(
        "first",
        "qualificand: cattle; qualifier: black; relation: none",
    );
    let second = cognition(
        "second",
        "qualificand: cattle; qualifier: black; relation: inherence; after: \"first\"",
    );
    let third = cognition(
        "third",
        "qualificand: shed; qualifier: cattle as black; relation: contact; after: \"second\"",
    );
    let code = with(&format!("{first}{second}{third}"));
    assert_eq!(errors(&code), [""; 0]);
    assert_eq!(output(&code)["cognitions"][2]["after"], "second");
    // Black cattle in the shed cannot follow directly on the first perception.
    let code = with(&format!(
        "{first}{}",
        third.replace("\"second\"", "\"first\"")
    ));
    assert_eq!(errors(&code), ["R27"]);
    assert_eq!(message(&code)["source"], "Text 46, pp. 123-124");
    let code = with(&format!(
        "{first}{}",
        second.replace("qualifier: black", "qualifier: cattleness")
    ));
    assert_eq!(errors(&code), ["R27"]);
    assert_eq!(errors(&with(&second)), ["R27"]);
}

#[test]
fn qualifierness_and_qualificandness() {
    let code = with(&cognition(
        "t",
        "qualificand: man as manhood; qualifier: mortality; relation: inherence",
    ));
    let c = &output(&code)["cognitions"][0];
    assert_eq!(c["kind"], "determinate");
    assert_eq!(
        role(&c["roles"], 0),
        "qualifierness in mortality /  / inherence"
    );
    assert_eq!(role(&c["roles"], 1), "qualificandness in man / manhood / -");
    assert_eq!(c["roles"][0]["main"], true);
}

#[test]
fn the_main_qualifier_is_the_one_predicated() {
    let code = with(&cognition(
        "t",
        "qualificand: rama as devotion; qualifier: honour; relation: inherence",
    ));
    let c = &output(&code)["cognitions"][0];
    assert_eq!(
        role(&c["roles"], 0),
        "qualifierness in honour / honour-ness / inherence"
    );
    assert_eq!(c["roles"][1]["main"], true);
    // The subordinate pair.
    assert_eq!(
        role(&c["roles"], 2),
        "qualifierness in devotion / devotion-ness / inherence"
    );
    assert_eq!(c["roles"][2]["main"], false);
    assert_eq!(c["roles"][3]["bearer"], "rama");
    let again = with(&cognition(
        "t",
        "qualificand: rama as devotion; qualifier: devotion; relation: inherence",
    ));
    assert_eq!(errors(&again), ["hint R28"]);
    assert_eq!(output(&again)["messages"][1]["source"], "Text 49, p. 129");
}

#[test]
fn some_and_every() {
    let every = cognition(
        "t",
        "qualificand: every man; qualifier: mortality; relation: inherence",
    );
    clean(&with(&every));
    let c = output(&with(&every))["cognitions"][0].clone();
    assert_eq!(c["scope"], "every");
    assert!(
        c["analysis"]
            .as_str()
            .unwrap()
            .contains("Wherever manhood is, mortality is."),
        "{c}"
    );
    let counter = "no mortality in socrates by inherence\n";
    let code = with(&format!("{counter}{every}"));
    assert_eq!(rules(&code), ["R29"]);
    assert_eq!(message(&code)["source"], "Text 50, pp. 129-131");
    assert_eq!(fixed(&code), "    qualificand: some man");
    clean(&with(&format!(
        "{counter}{}",
        every.replace("every", "some")
    )));
}

#[test]
fn doubt() {
    let fields = "qualificand: this; qualifier: manhood or absence of manhood; relation: inherence";
    let code = with(&cognition("a man or not", fields));
    clean(&code);
    let c = &output(&code)["cognitions"][0];
    assert_eq!(c["kind"], "doubt");
    assert_eq!(
        c["aspects"],
        serde_json::json!(["manhood", "absence of manhood"])
    );
    // One qualificandness, described by both.
    assert_eq!(c["roles"].as_array().unwrap().len(), 3);
    assert_eq!(c["roles"][0]["property"], "qualificandness");
    assert_eq!(c["roles"][0]["described_by"], serde_json::json!([1, 2]));
    let post = with(&cognition(
        "a post or a man",
        &fields.replace("absence of manhood", "posthood"),
    ));
    clean(&post);
    assert_eq!(
        output(&post)["cognitions"][0]["aspects"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
}

#[test]
fn doubt_needs_different_sides_and_one_thing() {
    let same = with(&cognition(
        "t",
        "qualificand: this; qualifier: manhood or manhood; relation: inherence",
    ));
    assert_eq!(rules(&same), ["R30"]);
    let two = with(&cognition(
        "t",
        "qualificand: this, man; qualifier: manhood or posthood; relation: inherence",
    ));
    assert_eq!(rules(&two), ["R30"]);
    let wrong = with(&cognition(
        "t",
        "qualificand: this; qualifier: manhood or posthood; relation: contact",
    ));
    assert_eq!(rules(&wrong), ["R2"]);
}

#[test]
fn possibility() {
    let code = with(&cognition(
        "t",
        "qualificand: this; qualifier: manhood or absence of manhood; relation: inherence; stronger: manhood",
    ));
    clean(&code);
    let c = &output(&code)["cognitions"][0];
    assert_eq!(
        (&c["kind"], &c["stronger"]),
        (&"possibility".into(), &"manhood".into())
    );
    let other = code.replace("stronger: manhood", "stronger: posthood");
    assert_eq!(rules(&other), ["R30"]);
    assert_eq!(message(&other)["source"], "Text 53, pp. 134-135");
    let sure = with(&cognition(
        "t",
        "qualificand: man; qualifier: manhood; relation: inherence; stronger: manhood",
    ));
    assert_eq!(rules(&sure), ["R30"]);
}
