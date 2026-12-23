//! Text 20 and Texts 38 to 43: causes, inference and the delimitors of any relational property.
mod common;
use common::*;

const MOUNTAIN: &str = "substance mountain, fire, smoke\nuniversal mountainhood, fireness, smokeness\n\
    mountainhood in mountain\nfireness in fire\nsmokeness in smoke\nsmoke in mountain by contact\n";
const INFERENCE: &str = "inference \"fire on the mountain\":\n    subject: mountain\n    probandum: fire by contact\n    reason: smoke by contact\n";

#[test]
fn an_inference() {
    let code = format!("{MOUNTAIN}{INFERENCE}");
    clean(&code);
    let i = &output(&code)["structures"][0];
    assert_eq!(
        (&i["kind"], &i["valid"]),
        (&"inference".into(), &true.into())
    );
    assert_eq!(
        role(&i["roles"], 0),
        "probandumness in fire / fireness / contact"
    );
    assert_eq!(
        role(&i["roles"], 1),
        "probansness in smoke / smokeness / contact"
    );
    assert_eq!(
        role(&i["roles"], 2),
        "subjectness in mountain / mountainhood / -"
    );
}

#[test]
fn the_reason_is_in_the_subject() {
    let code = format!("{MOUNTAIN}{INFERENCE}").replace("smoke in mountain by contact\n", "");
    assert_eq!(rules(&code), ["R25"]);
    assert_eq!(message(&code)["source"], "Text 41, p. 114");
    assert_eq!(fixed(&code), "smoke in mountain by contact");
    let code =
        format!("{MOUNTAIN}{INFERENCE}").replace("probandum: fire by contact", "probandum: fire");
    assert_eq!(rules(&code), ["R25"]);
    assert_eq!(fixed(&code), "    probandum: fire by contact");
    let code = format!("{MOUNTAIN}{INFERENCE}").replace("fire by contact", "fireness by contact");
    assert_eq!(rules(&code), ["R2"]);
}

#[test]
fn fields_belong_to_their_block() {
    let code = format!("{MOUNTAIN}{INFERENCE}    relation: contact\n");
    assert!(
        message(&code)["text"]
            .as_str()
            .unwrap()
            .contains("An inference has no `relation`")
    );
    let code = format!("{MOUNTAIN}inference \"t\":\n    subject: mountain\n");
    assert!(
        message(&code)["text"]
            .as_str()
            .unwrap()
            .contains("does not state its probandum or reason")
    );
}

#[test]
fn a_divisible_delimitor_has_its_own() {
    // pp. 115-116: the old man will die, because he is human.
    let code = "substance old_man\nquality death, stopping, breath\nuniversal humanness\nhumanness in old_man\n\
        divisible deathhood has stopping, breath\ndeathhood in death\n\
        inference \"mortal\":\n    subject: old_man\n    probandum: death as deathhood\n    reason: humanness\n";
    clean(code);
    let d = &output(code)["structures"][0]["roles"][0]["delimitors"][0];
    assert_eq!(d["name"], "deathhood");
    assert_eq!(d["delimited_by"][0]["name"], "deathhood-ness");
    // The same when the program does not say what death is known through.
    let short = output(&code.replace("death as deathhood", "death"));
    assert_eq!(&short["structures"][0]["roles"][0]["delimitors"][0], d);
}

#[test]
fn a_causal_complex() {
    // pp. 60-61
    let code = "substance pot, potter, clay, stick\nuniversal stickness\nstickness in stick\n\
        causation \"a pot is made\":\n    cause: potter\n    cause: clay\n    cause: stick by contact\n    effect: pot by inherence\n";
    clean(code);
    let c = &output(code)["structures"][0];
    assert_eq!(c["kind"], "causation");
    assert_eq!(
        role(&c["roles"], 0),
        "effectness in pot / pot-ness / inherence"
    );
    assert_eq!(
        role(&c["roles"], 3),
        "causeness in stick / stickness / contact"
    );
    assert_eq!(c["roles"][0]["described_by"], serde_json::json!([1, 2, 3]));
    assert!(
        c["description"]
            .as_str()
            .unwrap()
            .contains("together by saturation")
    );
    assert_eq!(rules(&code.replace("effect: pot", "effect: clay")), ["R5"]);
}

#[test]
fn several_delimitors() {
    // pp. 125-127
    let code = "substance hill, mud\nuniversal hillness, mudhood\nquality beauty\nhillness in hill\nmudhood in mud\n\
        mud in hill by contact\nbeauty in hill\n\
        cognition \"a mud hill is beautiful\":\n    qualificand: hill as mud, hillness\n    qualifier: beauty\n    relation: inherence\n";
    assert_eq!(rules(code), ["hint R7"]);
    let c = &output(code)["cognitions"][0];
    assert_eq!(
        role(&c["roles"], 0),
        "qualifierness in beauty / beauty-ness / inherence"
    );
    assert_eq!(
        role(&c["roles"], 1),
        "qualificandness in hill / mud+hillness / -"
    );
    assert_eq!(
        c["roles"][1]["delimitors"][0]["delimited_by"][0]["name"],
        "mudhood"
    );
    assert!(
        c["analysis"]
            .as_str()
            .unwrap()
            .contains("together by saturation")
    );
}
