use pradipa::{
    ast::Relation,
    check::{Checked, check},
    parse::parse,
};

const BASE: &str = "substance pot, man, stick\nuniversal potness, stickness\nindivisible positiveness\nunlocated ether\n";
fn run(extra: &str) -> Checked {
    let src = format!("{BASE}{extra}");
    let (s, m) = parse(&src);
    assert!(m.is_empty(), "{m:?}");
    check(&src, &s)
}
fn rules(extra: &str) -> Vec<String> {
    run(extra).messages.into_iter().map(|m| m.rule).collect()
}
fn cog(qd: &str, qr: &str, rel: &str) -> String {
    format!("cognition \"t\":\n    qualificand: {qd}\n    qualifier: {qr}\n    relation: {rel}\n")
}
#[test]
fn book_example_is_clean() {
    let src = include_str!("../examples/book.pdp");
    let c = check(src, &parse(src).0);
    assert!(c.messages.is_empty(), "{:?}", c.messages);
    assert!(c.judgements.len() == 3 && c.judgements.iter().all(|j| j.valid));
}
#[test]
fn r1() {
    assert_eq!(rules("potness in jar"), ["R1"]);
    assert_eq!(rules("quality pot"), ["R1"]);
    assert_eq!(rules("divisible beasthood has tail"), ["R1"]);
}
#[test]
fn r2() {
    assert_eq!(rules("potness in pot by contact"), ["R2"]);
    assert!(rules("potness in pot by inherence").is_empty());
}
#[test]
fn r3() {
    assert_eq!(rules("positiveness in pot by inherence"), ["R3"]);
    assert!(rules("positiveness in pot by self_linking").is_empty());
}
#[test]
fn r4() {
    assert_eq!(rules("ether in pot"), ["R4"]);
    assert!(rules("positiveness in ether").is_empty());
}
#[test]
fn r5() {
    assert_eq!(rules("pot in pot"), ["R5"]);
    assert!(rules("stick in man by contact").is_empty());
}
#[test]
fn r6() {
    assert_eq!(rules(&cog("pot", "potness", "inherence")), ["R6"]);
    assert!(
        rules(&format!(
            "potness in pot\n{}",
            cog("pot", "potness", "inherence")
        ))
        .is_empty()
    );
    // a residence with no stated relation does not support a stated one
    assert_eq!(
        rules(&format!(
            "stickness in stick\nstick in man\n{}",
            cog("man", "stick as stickness", "contact")
        )),
        ["R6"]
    );
    // `as` needs a residence too
    assert_eq!(
        rules(&format!(
            "stick in man by contact\n{}",
            cog("man", "stick as stickness", "contact")
        )),
        ["R6"]
    );
}
#[test]
fn r7_is_a_hint() {
    let c = run(&format!(
        "stick in man by contact\n{}",
        cog("man", "stick", "contact")
    ));
    assert_eq!(c.messages[0].rule, "R7");
    assert!(c.judgements.len() == 1 && c.judgements[0].valid);
    assert!(
        rules(&format!(
            "stick in man by contact\nstickness in stick\n{}",
            cog("man", "stick as stickness", "contact")
        ))
        .is_empty()
    );
}
#[test]
fn one_mistake_gives_one_message() {
    assert_eq!(
        rules(&format!(
            "potness in pot by contact\n{}",
            cog("pot", "potness", "inherence")
        )),
        ["R2"]
    );
}
#[test]
fn relation_is_filled_in() {
    let c = run("potness in pot\npositiveness in pot\nstick in man");
    let r: Vec<_> = c
        .residences
        .iter()
        .map(|r| (r.relation, r.filled_in))
        .collect();
    assert_eq!(
        r,
        [
            (Some(Relation::Inherence), true),
            (Some(Relation::SelfLinking), true),
            (None, false)
        ]
    );
}
#[test]
fn same_looking_names_match() {
    assert!(rules("substance ghat\u{0323}a\npotness in gha\u{1E6D}a").is_empty());
}
#[test]
fn message_matches_the_spec() {
    let m = &run("potness in pot by contact").messages[0];
    assert_eq!(m.text, "potness cannot reside in pot by contact.");
    assert_eq!(
        m.why.as_deref(),
        Some("potness is a universal, and a universal resides only by inherence.")
    );
    assert_eq!(m.help.as_deref(), Some("potness in pot by inherence"));
    assert_eq!(m.source.as_deref(), Some("Text 5, p. 29"));
    assert_eq!(m.line, 5);
}
#[test]
fn undeclared_name_does_not_guess_a_kind() {
    let m = &run("humanhood in man").messages[0];
    assert_eq!(m.help, None);
    assert!(
        m.why
            .as_deref()
            .unwrap()
            .contains("such as substance or universal")
    );
}
#[test]
fn r7_suggests_only_known_names() {
    let hint = |extra: &str| {
        let c = run(&format!(
            "stick in man by contact\n{extra}{}",
            cog("man", "stick", "contact")
        ));
        c.messages[0].help.clone()
    };
    assert_eq!(
        hint("stickness in stick\n").as_deref(),
        Some("qualifier: stick as stickness")
    );
    assert_eq!(hint(""), None);
}
