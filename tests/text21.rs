//! Texts 21 to 24, pp. 61-72: contents, direction, locatedness and locusness.
mod common;
use common::*;

const BASE: &str = "substance pot, ground, berry, vessel\nuniversal potness\n\
    potness in pot by inherence\ncontentful desire\n";

fn with(extra: &str) -> String {
    format!("{BASE}pot with desire by containerness\n{extra}\n")
}

#[test]
fn contents() {
    clean(&with("desire with pot by contentness"));
    let o = output(&with(""));
    let r = o["residences"].as_array().unwrap().last().unwrap();
    assert_eq!(r["relation"], "containerness");
    assert_eq!(r["places"], false);
    assert_eq!(role(&r["roles"], 0), "contentness in pot / potness / -");
    assert_eq!(
        role(&r["roles"], 1),
        "containerness in desire / desire-ness / -"
    );
}

#[test]
fn the_relation_is_the_property_of_the_base_relatum() {
    let code = with("pot with desire by contentness");
    assert_eq!(rules(&code), ["R18"]);
    assert_eq!(fixed(&code), "pot with desire by containerness");
    assert_eq!(message(&code)["source"], "Text 21, pp. 61-64");
    assert_eq!(
        fixed(&with("desire with pot by containerness")),
        "desire with pot by contentness"
    );
}

#[test]
fn contents_only_connect() {
    let code = with("pot in desire by containerness");
    assert_eq!(rules(&code), ["R18"]);
    assert_eq!(fixed(&code), "pot with desire by containerness");
    assert_eq!(rules(&with("pot with ground by contentness")), ["R18"]);
}

#[test]
fn a_desire_is_of_something() {
    assert_eq!(rules(BASE), ["hint R18"]);
    assert_eq!(rules("contentful desire"), ["hint R18"]);
}

#[test]
fn contents_in_a_cognition() {
    clean(&with(
        "cognition \"desired\":\n    qualificand: desire\n    qualifier: pot as potness\n    relation: containerness",
    ));
}

#[test]
fn one_direction() {
    let code = with("berry in vessel by contact\nvessel in berry by contact");
    assert_eq!(rules(&code), ["R19"]);
    assert_eq!(message(&code)["source"], "Text 22, pp. 64-65");
    assert_eq!(fixed(&code), "vessel with berry by contact");
    assert_eq!(output(&code)["residences"].as_array().unwrap().len(), 3);
    // By another relation it is a different matter.
    assert_eq!(
        rules(&with(
            "berry in vessel by contact\nvessel in berry by inherence"
        )),
        ["hint R9"]
    );
}

#[test]
fn every_residence_has_a_pair_of_properties() {
    let o = output(&with("pot in ground by contact"));
    let r = o["residences"].as_array().unwrap().last().unwrap();
    assert_eq!(
        role(&r["roles"], 0),
        "locatedness in pot / potness / contact"
    );
    // The locus side is delimited by no relation (Text 40).
    assert_eq!(
        role(&r["roles"], 1),
        "locusness in ground / ground-ness / -"
    );
    assert_eq!(r["roles"][0]["described_by"], serde_json::json!([1]));
    assert_eq!(r["roles"][1]["described_by"], serde_json::json!([0]));
}

fn cognition(qualificand: &str, qualifier: &str) -> String {
    with(&format!(
        "berry in vessel by contact\ncognition \"t\":\n    qualificand: {qualificand}\n    qualifier: {qualifier}\n    relation: self_linking"
    ))
}

#[test]
fn located_and_locus_as_qualificands() {
    for (a, b) in [
        ("berry", "locatedness described by vessel"),
        ("berry", "locatedness described by locusness in vessel"),
        ("vessel", "locusness described by berry"),
        ("vessel", "locusness described by locatedness in berry"),
    ] {
        clean(&cognition(a, b));
        assert_eq!(output(&cognition(a, b))["cognitions"][0]["valid"], true);
    }
}

#[test]
fn an_empty_vessel_is_not_a_locus() {
    let code = cognition("ground", "locusness described by berry");
    assert_eq!(rules(&code), ["R20"]);
    assert_eq!(message(&code)["source"], "Text 23, pp. 66-70");
    assert_eq!(output(&code)["cognitions"][0]["valid"], false);
    assert_eq!(
        rules(&cognition("berry", "locusness described by vessel")),
        ["R20"]
    );
    // Properties of one pair describe each other.
    assert_eq!(
        rules(&cognition(
            "berry",
            "locatedness described by locatedness in vessel"
        )),
        ["R20"]
    );
    let code =
        cognition("berry", "locatedness described by vessel").replace("self_linking", "contact");
    assert_eq!(rules(&code), ["R20"]);
    assert_eq!(fixed(&code), "    relation: self_linking");
    assert_eq!(
        rules(&cognition("berry", "locatedness described by vesel")),
        ["R1"]
    );
}
