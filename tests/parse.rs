use pradipa::parse::parse;

fn error(src: &str) -> pradipa::Message {
    let (_, m) = parse(src);
    assert_eq!(m.len(), 1, "{m:?}");
    m[0].clone()
}
#[test]
fn book_example_parses() {
    let (s, m) = parse(include_str!("../examples/book.pdp"));
    assert!(m.is_empty(), "{m:?}");
    assert_eq!(s.len(), 13); // 4 declarations, 6 residences, 3 cognitions
}
#[test]
fn every_bad_statement_is_reported() {
    let (_, m) = parse("substance\nsubstance pot\npot in\n");
    assert_eq!(m.iter().map(|m| m.line).collect::<Vec<_>>(), [1, 3]);
}
#[test]
fn windows_and_missing_final_newline() {
    let unix = include_str!("../examples/book.pdp");
    assert!(parse(&unix.replace('\n', "\r\n")).1.is_empty());
    assert!(parse(unix.trim_end()).1.is_empty());
}
#[test]
fn empty_and_comments() {
    for s in ["", "\n\n", "# only a comment", "  # indented comment\n"] {
        assert_eq!(parse(s), (vec![], vec![]));
    }
}
#[test]
fn reserved_word() {
    assert!(error("substance contact").text.contains("reserved word"));
}
#[test]
fn curly_quotes() {
    assert!(error("cognition “a pot”:").text.contains('“'));
}
#[test]
fn tab_indent() {
    let m = error("cognition \"x\":\n\tqualificand: pot\n");
    assert_eq!(m.line, 2);
    assert!(m.text.contains("tab"));
}
#[test]
fn divisible_needs_parts() {
    assert!(error("divisible beasthood").text.contains("parts"));
}
#[test]
fn indivisible_has_no_parts() {
    assert!(
        error("indivisible positiveness has x")
            .text
            .contains("no parts")
    );
}
#[test]
fn missing_and_repeated_fields() {
    assert!(
        error("cognition \"x\":\n    qualificand: pot\n    qualifier: potness\n")
            .text
            .contains("relation")
    );
    assert!(error("cognition \"x\":\n    qualificand: a\n    qualificand: b\n    qualifier: c\n    relation: contact\n").text.contains("twice"));
}
#[test]
fn devanagari_names() {
    assert!(
        parse("substance घट\nuniversal घटत्व\nघटत्व in घट")
            .1
            .is_empty()
    );
}
#[test]
fn never_panics_while_typing() {
    let src = include_str!("../examples/book.pdp");
    for (i, _) in src.char_indices() {
        parse(&src[..i]);
        parse(&src[i..]);
    }
}
#[test]
fn stray_character_is_never_ignored() {
    let (statements, messages) = parse("substance a; b\nsubstance c");
    assert_eq!(statements.len(), 1);
    assert_eq!(messages.len(), 1);
    assert!(messages[0].text.contains('`') && messages[0].text.contains(';'));
}
#[test]
fn unclosed_label() {
    assert!(error("cognition \"a pot:").text.contains("closing quote"));
}
#[test]
fn names_may_contain_devanagari_joiners() {
    for name in ["क्\u{200D}ष", "क्\u{200C}ष"] {
        assert_eq!(parse(&format!("substance {name}")).1, vec![], "{name:?}");
    }
}
#[test]
fn names_may_not_contain_braces() {
    assert!(error("substance pot{2}").text.contains('{'));
}
#[test]
fn invisible_characters_are_named() {
    let m = error("substance\u{a0}pot");
    assert!(
        m.text.contains("invisible") && m.text.contains("U+00A0"),
        "{}",
        m.text
    );
    let m = error("cognition \"x\":\n\u{a0}\u{a0}qualificand: a\n\u{a0}\u{a0}qualifier: b\n");
    assert_eq!(m.line, 2);
    assert!(m.text.contains("invisible"));
}
#[test]
fn single_quotes() {
    for src in ["cognition ‘a pot’:", "cognition 'a pot':"] {
        assert!(error(src).text.contains("double quotes"));
    }
}
#[test]
fn uneven_fields() {
    let m =
        error("cognition \"x\":\n    qualificand: a\n     qualifier: b\n    relation: contact\n");
    assert_eq!(m.line, 3);
    assert!(m.text.contains("Line up"), "{}", m.text);
}
#[test]
fn capitalised_keywords() {
    let m = error("Substance pot");
    assert!(m.text.contains("Write `substance`"), "{}", m.text);
    assert_eq!(
        (m.column, m.help.as_deref()),
        (1, Some("substance pot, man"))
    );
    assert!(error("a in b By contact").text.contains("Write `by`"));
    assert!(parse("substance Contact").1.is_empty());
}
