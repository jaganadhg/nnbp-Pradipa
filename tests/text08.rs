//! Text 8, pp. 35-39: direct relations and what each can join.
use pradipa::{Message, Severity, ast::Relation, compile};

const BASE: &str = "substance man, water, vessel, cloth, threads, house\n\
    quality colour\naction walking\nuniversal manhood, potness\n\
    divisible beasthood has cloth\nindivisible positiveness\n";

fn messages(extra: &str) -> Vec<Message> {
    compile(&format!("{BASE}{extra}\n")).messages
}
fn rules(extra: &str) -> Vec<String> {
    messages(extra).into_iter().map(|m| m.rule).collect()
}
fn filled(extra: &str) -> Option<Relation> {
    let output = compile(&format!("{BASE}{extra}\n"));
    assert!(output.messages.is_empty(), "{extra}: {:?}", output.messages);
    output.residences[0].relation
}

#[test]
fn the_books_three_examples() {
    for line in [
        "colour in man by inherence",
        "water in vessel by contact",
        "absence of cloth in house by self_linking",
        "walking in man by inherence",
        "manhood in man by inherence",
    ] {
        assert_eq!(rules(line), [""; 0], "{line}");
    }
}

#[test]
fn contact_joins_only_substances() {
    for line in [
        "colour in man by contact",
        "water in colour by contact",
        "absence of cloth in house by contact",
        "beasthood in man by contact",
    ] {
        assert_eq!(rules(line), ["R8"], "{line}");
    }
    let m = &messages("colour in man by contact")[0];
    assert_eq!(m.text, "colour cannot reside in man by contact.");
    assert_eq!(
        m.why.as_deref(),
        Some("Contact joins only two substances, and colour is a quality.")
    );
    assert_eq!(m.source.as_deref(), Some("Text 8, p. 36"));
    assert_eq!(m.fix.as_ref().unwrap().new, "colour in man by inherence");
    let m = &messages("water in colour by contact")[0];
    assert!(m.why.as_deref().unwrap().contains("colour is a quality"));
    assert_eq!(m.fix, None);
}

#[test]
fn inherence_holds_only_in_the_listed_pairs() {
    for line in [
        "absence of cloth in house by inherence",
        "beasthood in man by inherence",
        "colour in walking by inherence",
        "manhood in potness by inherence",
        "manhood in potness",
    ] {
        assert_eq!(rules(line), ["R9"], "{line}");
    }
    assert_eq!(rules("manhood in colour"), [""; 0]); // an individual need not be a substance
}

#[test]
fn a_whole_in_its_parts_is_accepted_with_a_hint() {
    let m = messages("cloth in threads by inherence");
    assert_eq!(m.len(), 1);
    assert_eq!((m[0].severity, m[0].rule.as_str()), (Severity::Hint, "R9"));
    assert!(
        m[0].text.contains("cloth is made of threads") && m[0].fix.is_none() && m[0].pair.is_none()
    );
}

#[test]
fn self_linking_only_where_the_others_are_impossible() {
    assert_eq!(rules("water in vessel by self_linking"), ["R10"]);
    assert_eq!(rules("colour in man by self_linking"), ["R10"]);
    assert_eq!(messages("water in vessel by self_linking")[0].fix, None); // contact or inherence?
    assert_eq!(
        messages("colour in man by self_linking")[0]
            .fix
            .as_ref()
            .unwrap()
            .new,
        "colour in man by inherence"
    );
}

#[test]
fn an_unstated_relation_is_filled_in_when_only_one_fits() {
    assert_eq!(filled("colour in man"), Some(Relation::Inherence));
    assert_eq!(filled("walking in man"), Some(Relation::Inherence));
    assert_eq!(
        filled("absence of cloth in house"),
        Some(Relation::SelfLinking)
    );
    assert_eq!(filled("beasthood in man"), Some(Relation::SelfLinking));
    assert_eq!(filled("water in vessel"), None);
}

#[test]
fn absence_in_a_cognition() {
    let cognition = "cognition \"no cloth\":\n    qualificand: house\n    qualifier: absence of cloth\n    relation: self_linking";
    assert_eq!(rules(cognition), ["R6"]);
    let output = compile(&format!("{BASE}absence of cloth in house\n{cognition}\n"));
    assert!(output.messages.is_empty(), "{:?}", output.messages);
    let c = &output.cognitions[0];
    assert!(
        c.description
            .contains("whose qualifier is absence of cloth")
    );
    assert_eq!(c.qualifier.name.absence_of.as_ref().unwrap().text, "cloth");
}

#[test]
fn absence_syntax() {
    assert_eq!(rules("absence of absence of cloth in house"), [""; 0]);
    assert_eq!(rules("absence of cloht in house"), ["R1"]);
    assert_eq!(
        messages("absence of cloht in house")[0]
            .fix
            .as_ref()
            .unwrap()
            .new,
        "absence of cloth in house"
    );
    assert!(
        messages("absence in house")[0]
            .text
            .contains("what is absent")
    );
    assert!(
        messages("absence cloth in house")[0]
            .text
            .contains("what is absent")
    );
    assert!(
        messages("substance absence")[0]
            .text
            .contains("reserved word")
    );
    assert!(
        messages("substance absence of cloth")[0]
            .text
            .contains("reserved word")
    );
}

#[test]
fn one_wrong_relation_gives_one_message() {
    let cognition = "cognition \"t\":\n    qualificand: vessel\n    qualifier: water as positiveness\n    relation: contact";
    assert_eq!(
        rules(&format!(
            "positiveness in water\nwater in vessel by self_linking\n{cognition}"
        )),
        ["R10"]
    );
}
