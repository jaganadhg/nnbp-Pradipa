//! What a learner sees for a mistake: where it is, why it is wrong, and the fix.
use pradipa::{Message, Pair, ast::Relation, compile};

const BASE: &str = "substance pot, man, stick\nuniversal potness, stickness\nunlocated ether\n";

fn first(source: &str) -> Message {
    compile(source).messages.remove(0)
}

/// The source text that the message points at.
fn marked(source: &str) -> String {
    let m = first(source);
    let line = source.lines().nth(m.line - 1).unwrap();
    line.chars().skip(m.column - 1).take(m.length).collect()
}

/// Applies the first message's fix, as the playground does.
fn fixed(source: &str) -> String {
    let fix = first(source).fix.expect("a fix");
    let mut lines: Vec<String> = source.lines().map(Into::into).collect();
    match &fix.old {
        Some(old) => {
            assert_eq!(&lines[fix.line - 1], old);
            lines[fix.line - 1] = fix.new;
        }
        None => lines.insert(fix.line - 1, fix.new),
    }
    lines.join("\n") + "\n"
}

fn cognition(qualificand: &str, qualifier: &str, relation: &str) -> String {
    format!(
        "cognition \"t\":\n    qualificand: {qualificand}\n    qualifier: {qualifier}\n    relation: {relation}\n"
    )
}

#[test]
fn a_wrong_relation_is_marked_explained_and_fixed() {
    let src = format!("{BASE}potness in pot by contact  # mine\n");
    let m = first(&src);
    assert_eq!(m.text, "potness cannot reside in pot by contact.");
    assert_eq!(
        m.why.as_deref(),
        Some("potness is a universal, and a universal resides only by inherence.")
    );
    assert_eq!(
        m.pair,
        Some(Pair {
            what: "potness".into(),
            locus: "pot".into(),
            relation: Some(Relation::Contact)
        })
    );
    assert_eq!(marked(&src), "contact");
    assert_eq!(
        fixed(&src),
        format!("{BASE}potness in pot by inherence  # mine\n")
    );
}

#[test]
fn a_wrong_relation_in_a_cognition_is_fixed_there() {
    let src = format!(
        "{BASE}potness in pot\n{}",
        cognition("pot", "potness", "contact")
    );
    assert_eq!(marked(&src), "contact");
    assert_eq!(first(&src).line, 8);
    assert!(compile(&fixed(&src)).messages.is_empty());
}

#[test]
fn a_missing_residence_can_be_added() {
    let src = format!(
        "{BASE}stickness in stick\n{}",
        cognition("man", "stick as stickness", "contact")
    );
    let fix = first(&src).fix.unwrap();
    assert_eq!(
        (fix.line, fix.old, fix.new.as_str()),
        (5, None, "stick in man by contact")
    );
    assert!(compile(&fixed(&src)).messages.is_empty());
}

#[test]
fn a_hint_can_be_followed() {
    let src = format!(
        "{BASE}stickness in stick\nstick in man by contact\n{}",
        cognition("man", "stick", "contact")
    );
    assert!(compile(&fixed(&src)).messages.is_empty());
}

#[test]
fn misspelled_names_and_keywords() {
    let src = format!("{BASE}potnes in pot\n");
    assert_eq!(marked(&src), "potnes");
    assert!(first(&src).why.unwrap().contains("Did you mean potness?"));
    assert!(compile(&fixed(&src)).messages.is_empty());
    for (wrong, right) in [
        ("substence pot", "substance pot\n"),
        ("Substance pot", "substance pot\n"),
        ("a in b by inherance", "a in b by inherence\n"),
        ("indivisible x has y  # note", "indivisible x  # note\n"),
    ] {
        assert_eq!(fixed(wrong), right);
    }
    // Nothing is close, so nothing is suggested.
    assert_eq!(first(&format!("{BASE}jar in pot\n")).fix, None);
    // A declared name that resembles a keyword is left alone.
    assert!(!first("actin in pot by").text.contains("action"));
}

#[test]
fn pasted_text_is_cleaned_in_one_step() {
    let good = "cognition \"a pot\":\n";
    for bad in [
        "cognition “a pot”:",
        "cognition ‘a pot’:",
        "cognition\u{a0}\"a pot\":",
    ] {
        assert_eq!(fixed(bad), good);
    }
    assert_eq!(
        fixed("cognition \"x\":\n\tqualificand: a\n"),
        "cognition \"x\":\n    qualificand: a\n"
    );
}

#[test]
fn an_unfinished_line_marks_its_end() {
    let m = first("substance pot\npot in\n");
    assert_eq!((m.line, m.column, m.length), (2, 7, 0));
}
