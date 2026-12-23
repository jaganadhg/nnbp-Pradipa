//! Texts 18 and 19, pp. 55-59: the temporal relation and saturation (paryāpti).
use pradipa::{Message, Output, Severity, ast::Relation, compile};

const BASE: &str = "substance pot1, pot2, pot3, plato, socrates\nquality duality\n\
    universal potness\nunlocated ether\npotness in pot1\npotness in socrates\n\
    duality in pot1 by inherence\nduality in pot2 by inherence\n";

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
fn everything_is_in_time() {
    for what in ["pot1", "duality", "potness", "absence of pot1", "ether"] {
        for line in [
            format!("{what} in time by temporal"),
            format!("{what} in time"),
        ] {
            let o = output(&line);
            assert!(o.messages.is_empty(), "{line}: {:?}", o.messages);
            let r = o.residences.last().unwrap();
            assert_eq!(
                (r.relation, r.places),
                (Some(Relation::Temporal), true),
                "{line}"
            );
        }
    }
}

#[test]
fn time_is_a_locus_by_the_temporal_relation_only() {
    let m = &messages("pot1 in time by contact")[0];
    assert_eq!(
        (&*m.rule, m.source.as_deref()),
        ("R17", Some("Text 18, p. 55"))
    );
    for line in [
        "pot1 in time by contact",
        "pot1 with time by temporal",
        "pot1 with time by contact",
        "time in pot1 by contact",
        "time in pot1",
        "time with pot1 by temporal",
    ] {
        assert_eq!(rules(line), ["R17"], "{line}");
        assert_eq!(fixed(line), "pot1 in time by temporal", "{line}");
    }
    assert!(messages("substance time")[0].text.contains("reserved word"));
}

#[test]
fn contemporaries() {
    assert_eq!(rules("socrates with plato by temporal"), [""; 0]);
    let m = &messages("socrates in plato by temporal")[0];
    assert_eq!((m.severity, &*m.rule), (Severity::Hint, "R17"));
    assert_eq!(m.source.as_deref(), Some("Text 18, pp. 56-57"));
    assert_eq!(
        fixed("socrates in plato by temporal"),
        "socrates with plato by temporal"
    );

    let c = cognition("socrates as potness", "plato", "temporal");
    for line in [
        "socrates with plato by temporal",
        "plato with socrates by temporal",
    ] {
        let o = output(&format!("{line}\n{c}"));
        assert!(o.messages.is_empty(), "{:?}", o.messages);
        assert!(!o.cognitions[0].places);
        assert!(
            o.cognitions[0]
                .description
                .ends_with("temporal, which makes them contemporaries")
        );
    }
    let m = messages(&c);
    assert_eq!((m.len(), &*m[0].rule), (1, "R6"));
    assert_eq!(
        m[0].fix.as_ref().unwrap().new,
        "socrates with plato by temporal"
    );
}

#[test]
fn time_in_a_cognition() {
    let c = cognition("socrates as potness", "time", "temporal");
    let o = output(&format!("socrates in time\n{c}"));
    assert!(
        o.messages.is_empty() && o.cognitions[0].places,
        "{:?}",
        o.messages
    );
    assert_eq!(
        messages(&c)[0].fix.as_ref().unwrap().new,
        "socrates in time by temporal"
    );
}

#[test]
fn two_pots_together() {
    let o = output("duality in pot1, pot2 by saturation");
    assert!(o.messages.is_empty(), "{:?}", o.messages);
    let r = o.residences.last().unwrap();
    assert_eq!(
        (r.relation, &*r.locus),
        (Some(Relation::Saturation), "pot1, pot2")
    );
    assert_eq!(r.together, ["pot1", "pot2"]);
}

#[test]
fn saturation_needs_more_than_one_locus() {
    let m = &messages("duality in pot1 by saturation")[0];
    assert_eq!(
        (&*m.rule, m.source.as_deref()),
        ("R15", Some("Text 19, pp. 57-58"))
    );
    assert_eq!(m.text, "pot1 alone cannot have duality by saturation.");
    assert_eq!(
        fixed("duality in pot1 by saturation"),
        "duality in pot1 by inherence"
    );
    assert!(
        messages("duality in pot1, pot1 by saturation")[0]
            .text
            .contains("more than once")
    );
}

#[test]
fn the_property_must_be_in_each() {
    let m = messages("duality in pot1, pot3 by saturation");
    assert_eq!(
        (m.len(), &*m[0].rule, m[0].source.as_deref()),
        (1, "R16", Some("Text 19, p. 58"))
    );
    assert_eq!(
        m[0].text,
        "Nothing above says that duality resides in pot3 on its own."
    );
    assert_eq!(m[0].column, 18);
    let fix = m[0].fix.as_ref().unwrap();
    assert_eq!(
        (fix.old.as_ref(), &*fix.new),
        (None, "duality in pot3 by inherence")
    );
}

#[test]
fn only_saturation_takes_several_loci() {
    for line in [
        "duality in pot1, pot2 by inherence",
        "duality in pot1, pot2",
        "duality in pot1, pot2 through pot3",
    ] {
        let m = messages(line);
        assert_eq!((m.len(), &*m[0].rule), (1, "R15"), "{line}");
        assert!(m[0].text.contains("Only saturation"), "{}", m[0].text);
    }
    assert_eq!(rules("duality with pot1 by saturation"), ["R12"]);
    assert_eq!(rules("duality in pot1, pto2 by saturation"), ["R1"]);
}

#[test]
fn two_pots_in_a_cognition() {
    let line = "duality in pot1, pot2 by saturation";
    let c = cognition("duality as potness", "pot2, pot1", "saturation").replace(" as potness", "");
    let o = output(&format!("{line}\n{c}"));
    assert_eq!(o.messages.len(), 1, "{:?}", o.messages); // duality needs a qualifier of its own
    let found = &o.cognitions[0];
    assert!(found.valid);
    assert_eq!(found.qualificand.name.text, "pot2, pot1");
    assert!(
        found
            .description
            .ends_with("saturation, which joins duality to all of them together")
    );

    assert_eq!(messages(&c)[0].rule, "R6");
    assert_eq!(
        messages(&c)[0].fix.as_ref().unwrap().new,
        "duality in pot2, pot1 by saturation"
    );
    // "This one is not two."
    let one = cognition("duality", "pot1", "saturation");
    assert_eq!(rules(&format!("{line}\n{one}")), ["R15"]);
    let wrong = cognition("duality", "pot1, pot2", "inherence");
    assert_eq!(rules(&format!("{line}\n{wrong}")), ["R15"]);
}

#[test]
fn one_mistake_one_message() {
    let c = cognition("duality", "pot1, pot3", "saturation");
    let o = output(&format!("duality in pot1, pot3 by saturation\n{c}"));
    assert_eq!((o.messages.len(), o.cognitions[0].valid), (1, false));
}
