//! Texts 25 to 37, pp. 72-108: absences.
mod common;
use common::*;

const BASE: &str = "substance pot, cloth, ground, house, branch, root, monkey\n\
    substance tree has branch, root\nquality blue, white, fragrance\n\
    universal potness, clothness\npotness in pot\nclothness in cloth\n";

fn with(extra: &str) -> String {
    format!("{BASE}{extra}\n")
}
fn absence(extra: &str) -> serde_json::Value {
    let o = output(&with(extra));
    assert_eq!(o["messages"], serde_json::json!([]), "{extra}");
    o["structures"][0].clone()
}

#[test]
fn an_absence_has_a_counter_positive_and_a_base_relatum() {
    let a = absence("no pot in ground by contact");
    assert_eq!((&a["kind"], &a["valid"]), (&"absence".into(), &true.into()));
    assert_eq!(
        role(&a["roles"], 0),
        "counter_positiveness in pot / potness / contact"
    );
    assert_eq!(
        role(&a["roles"], 1),
        "base_relatumness in ground / ground-ness / -"
    );
    let text = a["description"].as_str().unwrap();
    for part in [
        "relational absence",
        "The counter-positiveness in pot is delimited by potness and by the relation of contact",
        "described by the absence",
    ] {
        assert!(text.contains(part), "{text}");
    }
    let o = output(&with("no pot in ground by contact"));
    let r = o["residences"].as_array().unwrap().last().unwrap();
    assert_eq!(r["what"], "absence of pot by contact");
    assert_eq!(r["relation"], "self_linking");
}

#[test]
fn the_denied_relation_must_be_named() {
    let m = message(&with("no pot in ground"));
    assert_eq!(m["rule"], "syntax");
    assert!(
        m["text"].as_str().unwrap().contains("by which relation"),
        "{m}"
    );
}

#[test]
fn present_by_one_relation_absent_by_another() {
    clean(&with(
        "pot in ground by contact\nno pot in ground by inherence",
    ));
    for code in [
        "pot in ground by contact\nno pot in ground by contact",
        "no pot in ground by contact\npot in ground by contact",
    ] {
        assert_eq!(rules(&with(code)), ["R21"], "{code}");
        assert_eq!(message(&with(code))["line"], 8);
    }
}

#[test]
fn present_in_one_form_absent_in_another() {
    let house = "cloth in house by contact\nwhite in cloth by inherence\n";
    clean(&with(&format!(
        "{house}no cloth as blue in house by contact"
    )));
    assert_eq!(
        rules(&with(&format!(
            "{house}no cloth as white in house by contact"
        ))),
        ["R21"]
    );
    // Learning that the cloth is blue makes the earlier absence false.
    let later = "cloth in house by contact\nno cloth as blue in house by contact\nblue in cloth by inherence";
    assert_eq!(rules(&with(later)), ["R21"]);
}

#[test]
fn both_together() {
    let one = "cloth in house by contact\nno cloth, pot in house by contact";
    clean(&with(one));
    let o = output(&with(one));
    assert_eq!(
        role(&o["structures"][0]["roles"], 0),
        "counter_positiveness in cloth, pot / both-ness / contact"
    );
    assert_eq!(
        rules(&with(&format!("{one}\npot in house by contact"))),
        ["R21"]
    );
}

#[test]
fn an_absence_in_a_cognition() {
    let c = |q: &str| {
        format!(
            "cognition \"t\":\n    qualificand: house\n    qualifier: {q}\n    relation: self_linking"
        )
    };
    clean(&with(&format!(
        "no pot in house by contact\n{}",
        c("absence of pot by contact")
    )));
    clean(&with(&format!(
        "no cloth as blue in house by contact\n{}",
        c("absence of cloth as blue by contact")
    )));
    let code = with(&c("absence of pot by contact"));
    assert_eq!(rules(&code), ["R6"]);
    assert_eq!(fixed(&code), "no pot in house by contact");
    let m = message(&with(&c("pot by contact")));
    assert_eq!(m["rule"], "syntax");
}

#[test]
fn nothing_is_absent_by_the_temporal_relation() {
    let code = with("no pot in ground by temporal");
    assert_eq!(rules(&code), ["R23"]);
    assert_eq!(message(&code)["source"], "Text 28, pp. 86-87");
}

#[test]
fn a_delimitor_has_delimitors() {
    // p. 110: there is no man with a stick.
    let code = "substance man, stick, house\nuniversal manhood, stickness\nmanhood in man\nstickness in stick\n\
        stick in man by contact\nno man as stick in house by contact\n";
    clean(code);
    let a = &output(code)["structures"][0];
    let d = &a["roles"][0]["delimitors"][0];
    assert_eq!(
        (&d["name"], &d["relation"]),
        (&"stick".into(), &"contact".into())
    );
    let inner = &d["delimited_by"][0];
    assert_eq!(
        (&inner["name"], &inner["relation"]),
        (&"stickness".into(), &"inherence".into())
    );
    assert_eq!(inner["delimited_by"], serde_json::json!([]));
    let text = a["description"].as_str().unwrap();
    assert!(
        text.contains(
            "The delimitorness in stick is delimited by stickness and by the relation of contact."
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "The delimitorness in stickness is delimited by the relation of inherence alone."
        ),
        "{text}"
    );
}

#[test]
fn the_absence_of_an_absence() {
    let text = |line: &str| absence(line)["description"].as_str().unwrap().to_string();
    let t = text("no absence of pot in ground by self_linking");
    assert!(t.contains("the same as pot"), "{t}");
    let t = text("no absence of absence of pot in ground by self_linking");
    assert!(t.contains("the same as absence of pot"), "{t}");
    let a = absence("no absence of pot in ground by self_linking");
    assert_eq!(
        role(&a["roles"], 0),
        "counter_positiveness in absence of pot / absence-hood of pot / self_linking"
    );
}

#[test]
fn partly_present() {
    let both = "monkey in tree by contact at branch\nno monkey in tree by contact at root";
    clean(&with(both));
    let o = output(&with(both));
    let rs = o["residences"].as_array().unwrap();
    assert_eq!(rs[rs.len() - 2]["at"], "branch");
    assert_eq!(rs[rs.len() - 2]["roles"][0]["at"], "branch");
    assert_eq!(rules(&with(&both.replace("root", "branch"))), ["R21"]);
    // One of them does not say where.
    assert_eq!(rules(&with(&both.replace(" at root", ""))), ["hint R21"]);
}

#[test]
fn what_can_delimit_a_place() {
    assert_eq!(rules(&with("monkey in tree by contact at house")), ["R22"]);
    assert_eq!(
        message(&with("monkey in tree by contact at house"))["source"],
        "Text 34, pp. 99-102"
    );
    // A universal is in the whole of its locus.
    assert_eq!(
        rules(&with(
            "universal treeness\ntreeness in tree by inherence at branch"
        )),
        ["R22"]
    );
    assert_eq!(rules(&with("pot with cloth by contact at branch")), ["R22"]);
    assert_eq!(rules(&with("monkey in tree by contact at brnch")), ["R1"]);
}

#[test]
fn times_and_regions() {
    let times = "time first_moment, later, spring\nsubstance magadha, mountain, barley\n";
    clean(&with(&format!(
        "{times}fragrance in ground by inherence at later\nno fragrance in ground by inherence at first_moment"
    )));
    clean(&with(&format!(
        "{times}barley in spring by temporal at magadha\nno barley in spring by temporal at mountain"
    )));
    // When the locus is a time, a place delimits, and not another time.
    assert_eq!(
        rules(&with(&format!(
            "{times}barley in spring by temporal at later"
        ))),
        ["R22"]
    );
    clean(&with(&format!(
        "{times}spring in time by temporal\npot in spring"
    )));
    assert_eq!(
        fixed(&with(&format!("{times}pot in spring by contact"))),
        "pot in spring by temporal"
    );
}

#[test]
fn parts_of_a_substance() {
    let o = output(&with(""));
    assert_eq!(o["messages"], serde_json::json!([]));
    assert!(
        o["residences"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["what"] == "tree" && r["locus"] == "root" && r["relation"] == "inherence")
    );
    assert_eq!(rules(&with("substance whole has blue")), ["R9"]);
}

#[test]
fn difference() {
    let a = absence("pot is not cloth");
    assert_eq!(
        role(&a["roles"], 0),
        "counter_positiveness in cloth / clothness / identity"
    );
    assert_eq!(
        role(&a["roles"], 1),
        "base_relatumness in pot / potness / -"
    );
    assert!(
        a["description"]
            .as_str()
            .unwrap()
            .contains("mutual absence")
    );
    assert_eq!(rules(&with("pot is not pot")), ["R24"]);
    assert_eq!(
        message(&with("pot is not pot"))["source"],
        "Text 37, pp. 107-108"
    );
    clean(&with("pot is pot"));
    assert_eq!(rules(&with("pot is cloth\ncloth is not pot")), ["R21"]);
    // There is no pot in the pot (p. 107).
    clean(&with("no pot in pot by contact"));
}

#[test]
fn identity_is_not_a_residence() {
    assert_eq!(fixed(&with("pot in cloth by identity")), "pot is cloth");
    assert_eq!(
        fixed(&with("no pot in cloth by identity")),
        "cloth is not pot"
    );
    let code = with("cloth is white");
    assert_eq!(rules(&code), ["R24"]);
    assert_eq!(fixed(&code), "white in cloth by inherence");
    clean(&with(
        "pot is cloth\ncognition \"t\":\n    qualificand: pot\n    qualifier: cloth as clothness\n    relation: identity",
    ));
    clean(&with(
        "pot is not cloth\ncognition \"t\":\n    qualificand: pot\n    qualifier: absence of cloth by identity\n    relation: self_linking",
    ));
}

#[test]
fn similarity() {
    let code = "substance moon, face\nsimilarity of moon in face by self_linking\n";
    clean(code);
    let o = output(code);
    let r = &o["residences"][0];
    assert_eq!(
        role(&r["roles"], 0),
        "counter_relatumness in moon / moon-ness / -"
    );
    assert_eq!(
        role(&r["roles"], 1),
        "base_relatumness in face / face-ness / -"
    );
    assert_eq!(
        fixed(&code.replace("self_linking", "contact")),
        "similarity of moon in face by self_linking"
    );
}

#[test]
fn a_contradicted_statement_is_reported_once() {
    let code = "pot in ground by contact\nno pot in ground by contact\n\
        cognition \"t\":\n    qualificand: ground\n    qualifier: absence of pot by contact\n    relation: self_linking";
    assert_eq!(rules(&with(code)), ["R21"]);
}

#[test]
fn a_contradicted_absence_is_not_valid() {
    for code in [
        "pot in ground by contact\nno pot in ground by contact",
        "no pot in ground by contact at branch",
    ] {
        let o = output(&with(code));
        assert_eq!(o["structures"][0]["valid"], false, "{code}");
    }
    // Only a hint: the absence may still hold in some part.
    let o = output(&with(
        "monkey in tree by contact at branch\nno monkey in tree by contact",
    ));
    assert_eq!(o["structures"][0]["valid"], true);
}

#[test]
fn other_ways_to_write_an_absence() {
    let text = |code: &str| message(&with(code))["text"].as_str().unwrap().to_string();
    let t = text("absence of pot by contact in ground");
    assert!(t.contains("no pot in ground by contact"), "{t}");
    let t = text("monkey in tree by contact at time");
    assert!(t.contains("After `at`"), "{t}");
}
