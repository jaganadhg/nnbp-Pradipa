//! Awareness of a cognition (Text 45, step 6) and a cognition of a collection (Text 52).
mod common;
use common::*;
use serde_json::json;

const WORLD: &str = "substance pot, cloth, ground
quality white
universal potness, clothness, whiteness
potness in pot by inherence
clothness in cloth by inherence
whiteness in white by inherence
white in cloth by inherence
pot in ground by contact
";
const SIGHT: &str = "cognition \"sight\":
    qualificand: cloth
    qualifier: white
    relation: none
";
const WHITE: &str = "cognition \"white cloth\":
    qualificand: cloth
    qualifier: white as whiteness
    relation: inherence
    after: \"sight\"
";
const AWARE: &str = "awareness \"I know it\":
    of: \"white cloth\"
";
const BOTH: &str = "cognition \"both\":
    qualificand: pot
    qualifier: potness
    relation: inherence
    and
    qualificand: cloth
    qualifier: clothness
    relation: inherence
";

fn with(parts: &[&str]) -> String {
    format!("{WORLD}{}", parts.concat())
}
fn text(code: &str) -> String {
    message(code)["text"].as_str().unwrap_or("").into()
}

#[test]
fn awareness_has_a_qualified_cognition_as_its_content() {
    let code = with(&[SIGHT, WHITE, AWARE]);
    clean(&code);
    let s = &output(&code)["structures"][0];
    assert_eq!(
        (&s["kind"], &s["valid"]),
        (&json!("awareness"), &json!(true))
    );
    assert_eq!(role(&s["roles"], 0), "contentness in white cloth /  / -");
    assert_eq!(role(&s["roles"], 1), "containerness in I know it /  / -");
    assert_eq!(s["roles"][0]["described_by"], json!([1]));
    // The book does not say what delimits these, so neither do we.
    assert!(!s["description"].as_str().unwrap().contains("undelimited"));
}

#[test]
fn awareness_may_come_later() {
    let between = "cognition \"a pot\":\n    qualificand: pot\n    qualifier: potness\n    relation: inherence\n";
    clean(&with(&[SIGHT, WHITE, between, AWARE]));
}

#[test]
fn awareness_needs_an_earlier_cognition() {
    let early = with(&[SIGHT, AWARE, WHITE]);
    assert_eq!(rules(&early), ["R32"]);
    assert_eq!(message(&early)["source"], "Text 45, p. 122");
    let typo = with(&[SIGHT, WHITE, &AWARE.replace("white cloth", "white clot")]);
    assert_eq!(rules(&typo), ["R32"]);
    assert_eq!(fixed(&typo), "    of: \"white cloth\"");
}

#[test]
fn awareness_is_not_of_first_sight_or_of_another_awareness() {
    let first = with(&[SIGHT, &AWARE.replace("white cloth", "sight")]);
    assert_eq!(rules(&first), ["R32"]);
    assert_eq!(output(&first)["structures"][0]["valid"], false);
    let again = "awareness \"again\":\n    of: \"I know it\"\n";
    let twice = with(&[SIGHT, WHITE, AWARE, again]);
    assert_eq!(rules(&twice), ["R32"]);
    assert!(
        text(&twice).contains("is itself an awareness"),
        "{}",
        text(&twice)
    );
}

#[test]
fn awareness_of_a_broken_cognition_is_not_valid_and_adds_no_message() {
    let code = with(&[WHITE, AWARE]); // `after` names nothing
    assert_eq!(rules(&code), ["R27"]);
    assert_eq!(output(&code)["structures"][0]["valid"], false);
}

#[test]
fn a_collection_is_one_cognition_with_separate_qualificandnesses() {
    clean(&with(&[BOTH]));
    let o = output(&with(&[BOTH]));
    assert_eq!(o["cognitions"].as_array().unwrap().len(), 1);
    let c = &o["cognitions"][0];
    assert_eq!(
        (&c["kind"], &c["valid"]),
        (&json!("collection"), &json!(true))
    );
    assert_eq!(c["qualificand"]["name"]["text"], "pot, cloth");
    let parts = c["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[1]["qualifier"]["name"]["text"], "clothness");
    assert_eq!(role(&c["roles"], 1), "qualificandness in pot / potness / -");
    assert_eq!(
        role(&c["roles"], 3),
        "qualificandness in cloth / clothness / -"
    );
    // Each is described by its own qualifierness only. In a doubt there is just one.
    assert_eq!(c["roles"][1]["described_by"], json!([0]));
    assert_eq!(c["roles"][2]["described_by"], json!([3]));
    assert_eq!(c["roles"][3]["described_by"], json!([2]));
    let diagram = c["diagram"].as_str().unwrap();
    assert!(diagram.contains("potness") && diagram.contains("clothness"));
    // Every other cognition has no parts.
    assert_eq!(output(&with(&[SIGHT]))["cognitions"][0]["parts"], json!([]));
}

#[test]
fn each_part_of_a_collection_is_checked() {
    let code = with(&[&BOTH.replace("qualifier: clothness", "qualifier: whiteness")]);
    assert_eq!(rules(&code).len(), 1);
    let c = &output(&code)["cognitions"][0];
    assert_eq!(c["valid"], false);
    assert_eq!(
        (&c["parts"][0]["valid"], &c["parts"][1]["valid"]),
        (&json!(true), &json!(false))
    );
}

#[test]
fn a_collection_is_about_several_things() {
    let one = BOTH
        .replace("cloth\n", "pot\n")
        .replace("clothness", "potness");
    assert_eq!(rules(&with(&[&one])), ["R31"]);
    assert_eq!(message(&with(&[&one]))["source"], "Text 52, pp. 133-134");
    let repeated = format!(
        "{BOTH}    and\n    qualificand: pot\n    qualifier: potness\n    relation: inherence\n"
    );
    assert_eq!(rules(&with(&[&repeated])), ["R31"]);
    let doubt = BOTH.replace("qualifier: clothness", "qualifier: clothness or potness");
    assert_eq!(rules(&with(&[&doubt])), ["R31"]);
    let sight = BOTH.replace(
        "qualifier: clothness\n    relation: inherence",
        "qualifier: clothness\n    relation: none",
    );
    assert_eq!(rules(&with(&[&sight])), ["R31"]);
}

#[test]
fn after_belongs_to_the_whole_collection() {
    let after = format!("{BOTH}    after: \"sight\"\n");
    let both_seen =
        "cognition \"sight\":\n    qualificand: pot\n    qualifier: potness\n    relation: none\n";
    // Clothness was not seen, whichever part `after` is written in.
    assert_eq!(rules(&with(&[both_seen, &after])), ["R27"]);
    // A missing cognition is reported once, not once for each part.
    assert_eq!(rules(&with(&[&after])), ["R27"]);
    // A later cognition can arise from any part of a collection.
    let later = "cognition \"later\":\n    qualificand: cloth\n    qualifier: clothness\n    relation: inherence\n    after: \"both\"\n";
    clean(&with(&[BOTH, later]));
    clean(&with(&[BOTH, &AWARE.replace("white cloth", "both")]));
}

#[test]
fn mistakes_in_the_new_syntax_are_explained() {
    let says = |code: &str, words: &str| {
        assert_eq!(rules(&with(&[code])), ["syntax"], "{code}");
        assert!(
            text(&with(&[code])).contains(words),
            "{code}\n{}",
            text(&with(&[code]))
        );
    };
    says("awareness \"a\":\n    of: white\n", "in quotes");
    says(
        "awareness \"a\":\n    qualificand: pot\n",
        "An awareness has no `qualificand`",
    );
    says(
        "awareness \"a\":\n    of: \"b\"\n    of: \"b\"\n",
        "states its content twice",
    );
    says(
        "awarenes \"a\":\n    of: \"b\"\n",
        "Did you mean `awareness`?",
    );
    says("of: \"b\"\n", "belongs inside an awareness");
    says(
        &BOTH.replace("    qualifier: clothness\n", ""),
        "The part after `and` does not state its qualifier",
    );
    says(
        &format!("{BOTH}    and\n"),
        "The part after `and` does not state its qualificand",
    );
    says(
        &BOTH.replace("    and\n", ""),
        "states its qualificand twice",
    );
    says(
        "cognition \"a\":\n    qualificand: pot and cloth\n",
        "line of its own",
    );
    says("substance and\n", "reserved word");
    says(
        "inference \"a\":\n    subject: pot\n    and\n    reason: pot\n",
        "An inference has no `and`",
    );
}

/// A message says so when a claim is ours and not the book's.
#[test]
fn messages_do_not_credit_our_choices_to_the_book() {
    let berry = "substance berry, vessel\nberry in vessel by contact\ncognition \"c\":\n    qualificand: berry\n    qualifier: locatedness described by vessel\n    relation: contact\n";
    let cases = [
        (
            "universal potness, clothness\npotness in clothness\n",
            "We take that to mean a substance, a quality or an action",
            "Text 8, p. 36",
        ),
        (
            "quality blue\nsubstance tree has blue\n",
            "In this language only a substance can be a whole or a part",
            "Text 8, p. 36",
        ),
        (
            berry,
            "Text 23 does not name the relation",
            "Text 20, p. 60",
        ),
    ];
    for (code, why, source) in cases {
        let m = message(code);
        assert!(m["why"].as_str().unwrap().contains(why), "{m}");
        assert_eq!(m["source"], source);
    }
}
