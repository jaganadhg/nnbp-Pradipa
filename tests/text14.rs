//! Texts 14 to 17, pp. 48-55: relations that place one thing in another, and ones that only connect.
use pradipa::{Message, Output, Severity, ast::Relation, compile};

const BASE: &str = "substance pot, ground, left_hand, right_hand, king, minister, stick, man, house\n\
    quality colour\nunlocated ether\nuniversal kingness, handness, stickness\n\
    kingness in king\nhandness in left_hand\nstickness in stick\n";

fn output(extra: &str) -> Output {
    compile(&format!("{BASE}{extra}\n"))
}
fn messages(extra: &str) -> Vec<Message> {
    output(extra).messages
}
fn rules(extra: &str) -> Vec<String> {
    messages(extra).into_iter().map(|m| m.rule).collect()
}
fn fixed(extra: &str) -> String {
    messages(extra)[0].fix.clone().unwrap().new
}
fn cognition(qualifier: &str, qualificand: &str, relation: &str) -> String {
    format!(
        "cognition \"t\":\n    qualificand: {qualificand}\n    qualifier: {qualifier}\n    relation: {relation}"
    )
}

#[test]
fn with_connects_and_in_places() {
    for (line, relation, places) in [
        ("pot in ground by contact", Relation::Contact, true),
        (
            "left_hand with right_hand by contact",
            Relation::Contact,
            false,
        ),
        (
            "minister with king by ownedness",
            Relation::Ownedness,
            false,
        ),
        ("ether with pot by contact", Relation::Contact, false),
        ("colour with king by ownedness", Relation::Ownedness, false),
    ] {
        let o = output(line);
        assert!(o.messages.is_empty(), "{line}: {:?}", o.messages);
        let r = o.residences.last().unwrap();
        assert_eq!((r.relation, r.places), (Some(relation), places), "{line}");
    }
}

#[test]
fn inherence_and_self_linking_always_place() {
    let m = &messages("colour with man by inherence")[0];
    assert_eq!(
        (&*m.rule, m.source.as_deref()),
        ("R12", Some("Text 15, p. 51"))
    );
    assert_eq!(m.text, "Inherence always places one thing in another.");
    assert_eq!(
        fixed("colour with man by inherence"),
        "colour in man by inherence"
    );
    let line = "absence of pot with ground by self_linking";
    assert_eq!(rules(line), ["R12"]);
    assert_eq!(fixed(line), "absence of pot in ground by self_linking");
    assert_eq!(messages("ether with pot by self_linking")[0].fix, None);
}

#[test]
fn ownedness_never_places() {
    let m = &messages("minister in king by ownedness")[0];
    assert_eq!(
        (&*m.rule, m.source.as_deref()),
        ("R13", Some("Text 16, p. 52"))
    );
    assert_eq!(
        fixed("minister in king by ownedness"),
        "minister with king by ownedness"
    );
}

#[test]
fn contact_still_joins_only_substances() {
    let m = &messages("colour with man by contact")[0];
    assert_eq!(
        (&*m.rule, &*m.text),
        ("R8", "colour cannot be related to man by contact.")
    );
    assert_eq!(
        fixed("colour with man by contact"),
        "colour in man by inherence"
    );
    assert_eq!(rules("pot with pot by contact"), ["R5"]);
}

#[test]
fn an_indirect_relation_written_with_in_gets_a_hint() {
    let base = "stick in man by contact\nman in house by contact\n";
    assert_eq!(
        rules(&format!("{base}stick with house through man")),
        [""; 0]
    );
    let line = format!("{base}stick in house through man");
    let m = messages(&line);
    assert_eq!(
        (m.len(), m[0].severity, &*m[0].rule),
        (1, Severity::Hint, "R14")
    );
    assert_eq!(m[0].source.as_deref(), Some("Text 17, pp. 54-55"));
    assert_eq!(fixed(&line), "stick with house through man");
    // Unlocated things may be related, but not placed.
    let base = "ether with man by contact\nman in house by contact\n";
    assert_eq!(
        rules(&format!("{base}ether with house through man")),
        [""; 0]
    );
    assert_eq!(rules(&format!("{base}ether in house through man")), ["R4"]);
}

#[test]
fn ownedness_in_a_cognition() {
    let c = cognition("king as kingness", "minister", "ownedness");
    let o = output(&format!("minister with king by ownedness\n{c}"));
    assert!(o.messages.is_empty(), "{:?}", o.messages);
    let c = &o.cognitions[0];
    assert!(c.valid && !c.places);
    assert!(
        c.description
            .ends_with("whose relation is ownedness, with king as the owner")
    );
    assert_eq!(
        c.diagram,
        "[ king ]--- ownedness ---[ minister ]\n\
         king: qualifier, known through kingness\n\
         minister: qualificand"
    );
    // "The king who has a minister" rests on the same relation.
    let c = cognition("minister", "king", "ownedness");
    let o = output(&format!("minister with king by ownedness\n{c}"));
    assert!(o.cognitions[0].valid);
    assert!(
        o.cognitions[0]
            .description
            .ends_with("with king as the owner")
    );

    let m = messages(&c);
    assert_eq!((m.len(), &*m[0].rule), (1, "R6"));
    assert_eq!(m[0].fix, None); // the compiler cannot tell who owns whom
    assert!(
        m[0].why
            .as_ref()
            .unwrap()
            .contains("owned thing comes first")
    );
}

#[test]
fn contact_that_only_connects_in_a_cognition() {
    let c = cognition("left_hand as handness", "right_hand", "contact");
    for line in [
        "left_hand with right_hand by contact",
        "right_hand with left_hand by contact",
    ] {
        let o = output(&format!("{line}\n{c}"));
        assert!(o.messages.is_empty(), "{:?}", o.messages);
        assert!(!o.cognitions[0].places);
        assert!(
            o.cognitions[0]
                .description
                .ends_with("contact, which places neither in the other")
        );
    }
    let o = output(&format!("left_hand in right_hand by contact\n{c}"));
    assert!(o.cognitions[0].places && o.cognitions[0].description.ends_with("is contact"));
}

#[test]
fn being_known_through_something_needs_it_inside() {
    let c = cognition("minister as king", "ground", "contact");
    let all = format!("minister in ground by contact\nminister with king by ownedness\n{c}");
    assert_eq!(rules(&all), ["R6"]);
}

#[test]
fn connections_can_be_steps() {
    let o = output(
        "minister with king by ownedness\nking in house by contact\nminister with house through king",
    );
    assert!(o.messages.is_empty(), "{:?}", o.messages);
    assert!(!o.residences.last().unwrap().steps[0].places);
}

#[test]
fn one_mistake_one_message() {
    let c = cognition("king as kingness", "minister", "ownedness");
    assert_eq!(
        rules(&format!("minister in king by ownedness\n{c}")),
        ["R13"]
    );
}

#[test]
fn syntax_help() {
    let first = |s: &str| messages(s).remove(0);
    assert!(
        first("minister with king")
            .text
            .contains("how they are related")
    );
    assert!(first("minister with").text.contains("unfinished"));
    assert!(first("substance with").text.contains("reserved word"));
    assert!(
        first("minister with king by onwedness")
            .text
            .contains("Did you mean `ownedness`")
    );
}
