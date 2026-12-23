//! Texts 11 and 12, pp. 43-47: indirect relations.
use pradipa::{Message, Output, ast::Relation, compile};

const BASE: &str = "substance stick, man, house, cart, cloth, threads, water\n\
    quality thread_colour\nuniversal stickness\nunlocated ether\n\
    stickness in stick\nstick in man by contact\nman in house by contact\n\
    thread_colour in threads\n";

fn output(extra: &str) -> Output {
    compile(&format!("{BASE}{extra}\n"))
}
fn messages(extra: &str) -> Vec<Message> {
    output(extra).messages
}
fn rules(extra: &str) -> Vec<String> {
    messages(extra).into_iter().map(|m| m.rule).collect()
}
fn cognition(qualifier: &str, qualificand: &str, relation: &str) -> String {
    format!(
        "cognition \"t\":\n    qualificand: {qualificand}\n    qualifier: {qualifier}\n    relation: {relation}"
    )
}

#[test]
fn the_books_two_examples() {
    let o = output("stick with house through man");
    assert!(o.messages.is_empty(), "{:?}", o.messages);
    let r = o.residences.last().unwrap();
    assert_eq!(r.relation, Some(Relation::Indirect));
    let steps: Vec<_> = r
        .steps
        .iter()
        .map(|s| (&*s.what, &*s.locus, s.relation))
        .collect();
    let contact = Some(Relation::Contact);
    assert_eq!(
        steps,
        [("stick", "man", contact), ("man", "house", contact)]
    );

    // The cloth is in the threads, so the second step runs the other way.
    let o = output("cloth in threads by inherence\nthread_colour with cloth through threads");
    assert_eq!(o.messages.len(), 1); // the whole-and-parts hint
    let step = &o.residences.last().unwrap().steps[1];
    assert_eq!((&*step.what, &*step.locus), ("cloth", "threads"));
}

#[test]
fn a_missing_step_is_named_with_the_line_to_add() {
    let m = messages("stick with cart through man");
    assert_eq!(m.len(), 1);
    assert_eq!(m[0].rule, "R11");
    assert_eq!(
        m[0].text,
        "Nothing above says how man and cart are directly related."
    );
    assert_eq!(m[0].help.as_deref(), Some("man in cart by contact"));
    assert_eq!(m[0].fix, None); // contact or inherence?
    assert_eq!(m[0].source.as_deref(), Some("Text 11, p. 43"));
    assert_eq!((m[0].column, m[0].length), (25, 3));

    // Only inherence can join these, so the line can be added in one step.
    let source = BASE.replace("thread_colour in threads\n", "")
        + "cloth in threads by inherence\nthread_colour with cloth through threads\n";
    let m = compile(&source).messages.pop().unwrap();
    let fix = m.fix.unwrap();
    assert_eq!(
        (fix.line, fix.old, &*fix.new),
        (9, None, "thread_colour in threads by inherence")
    );

    // The suggestion puts the property in its locus, whichever is written first.
    let m = messages("stick with stickness through cart").pop().unwrap();
    assert_eq!(m.help.as_deref(), Some("stickness in cart by inherence"));
}

#[test]
fn a_step_needs_its_relation() {
    let m = messages("water in cart\nwater with man through cart\n");
    assert_eq!(m[0].rule, "R11");
    assert_eq!(
        m[0].text,
        "Line 9 does not say by which relation water resides in cart."
    );
    assert_eq!(m[0].help.as_deref(), Some("water in cart by contact"));
    assert_eq!(m.len(), 2); // cart and man are not related either
}

#[test]
fn every_step_is_direct() {
    let chain =
        "stick with house through man\nhouse in cart by contact\nstick with cart through house";
    assert_eq!(rules(chain), ["R11"]);
}

#[test]
fn chains_can_be_longer() {
    let o = output("house in cart by contact\nstick with cart through man, house");
    assert!(o.messages.is_empty(), "{:?}", o.messages);
    assert_eq!(o.residences.last().unwrap().steps.len(), 3);
}

#[test]
fn a_chain_names_each_thing_once() {
    for line in [
        "stick with house through stick",
        "stick with house through house",
        "stick with house through man, man",
    ] {
        let m = messages(line);
        assert_eq!((m.len(), &*m[0].rule), (1, "R11"), "{line}");
        assert!(m[0].text.contains("more than once"), "{}", m[0].text);
    }
}

#[test]
fn earlier_rules_still_hold() {
    assert_eq!(rules("stick with stick through man"), ["R5"]);
    assert_eq!(rules("ether in house through man"), ["R4"]);
    assert_eq!(rules("stick with house through mna"), ["R1"]);
}

#[test]
fn one_mistake_one_message() {
    let c = cognition("stick as stickness", "cart", "through man");
    assert_eq!(rules(&format!("stick with cart through man\n{c}")), ["R11"]);
    assert_eq!(
        rules("water in cart by self_linking\ncart in man by contact\nwater with man through cart"),
        ["R10"]
    );
}

#[test]
fn indirect_cognition() {
    let c = cognition("stick as stickness", "house", "through man");
    let o = output(&format!("stick with house through man\n{c}"));
    assert!(o.messages.is_empty(), "{:?}", o.messages);
    let c = &o.cognitions[0];
    assert_eq!(
        (c.valid, c.relation, c.steps.len()),
        (true, Relation::Indirect, 2)
    );
    assert!(
        c.description.ends_with("whose relation is indirect, through man: being connected with what is connected with itself"),
        "{}", c.description
    );
    assert_eq!(
        c.diagram,
        ":..[ stick ]  qualifier, known through stickness\n\
         :      |      contact: stick in man\n\
         :  [  man  ]\n\
         :      |      contact: man in house\n\
         :..[ house ]  qualificand\n\
         The dotted line is the indirect relation."
    );
}

#[test]
fn names_of_other_chains() {
    let base = "cloth in threads by inherence\nthread_colour with cloth through threads\n";
    let o = output(&(base.to_string() + &cognition("thread_colour", "cloth", "through threads")));
    assert!(o.cognitions[0].description.ends_with(
        "indirect, through threads: being inherent in the locus where it itself is inherent (co-locatedness)"
    ), "{}", o.cognitions[0].description);
    let base = "stickness with man through stick\n";
    let o = output(&(base.to_string() + &cognition("stickness", "man", "through stick")));
    assert!(
        o.cognitions[0].description.ends_with(
            "indirect, through stick: stickness in stick by inherence, stick in man by contact"
        ),
        "{}",
        o.cognitions[0].description
    );
}

#[test]
fn a_cognition_needs_the_same_chain_stated() {
    let c = cognition("stick as stickness", "house", "through man");
    let m = messages(&c);
    assert_eq!((m.len(), &*m[0].rule), (1, "R6"));
    assert_eq!(
        m[0].text,
        "Nothing above says that stick is related to house through man."
    );
    assert_eq!(
        m[0].fix.as_ref().unwrap().new,
        "stick with house through man"
    );
    // An indirect relation is not a direct one.
    let c = cognition("stick as stickness", "house", "contact");
    assert_eq!(rules(&format!("stick with house through man\n{c}")), ["R6"]);
}

#[test]
fn syntax_help() {
    let first = |s: &str| messages(s).remove(0);
    assert!(
        first("stick with house through")
            .text
            .contains("what is in between")
    );
    let m = first("stick in house by through man");
    assert!(m.text.contains("without `by`"), "{}", m.text);
    assert_eq!(m.fix.unwrap().new, "stick in house through man");
    assert!(first("substance through").text.contains("reserved word"));
    assert!(
        first(&cognition("stick", "house", "man"))
            .text
            .contains("through")
    );
}

#[test]
fn a_comment_does_not_move_the_marked_relation() {
    let c = cognition("thread_colour", "man", "contact # not contact");
    let m = messages(&c);
    assert_eq!((&*m[0].rule, m[0].column), ("R8", 15));
}

#[test]
fn a_cognition_on_a_broken_chain_is_not_valid() {
    let c = cognition("stick as stickness", "cart", "through man");
    let o = output(&format!("stick with cart through man\n{c}"));
    assert!(!o.cognitions[0].valid);
    // The same holds for a direct relation that was already reported.
    let c = cognition("water as stickness", "cart", "contact");
    let o = output(&format!(
        "stickness in water\nwater in cart by self_linking\n{c}"
    ));
    assert_eq!((o.messages.len(), o.cognitions[0].valid), (1, false));
}
