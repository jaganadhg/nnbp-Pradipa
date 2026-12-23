use pradipa::{compile, compile_json};
use std::process::Command;

const BOOK: &str = include_str!("../examples/book.pdp");
#[test]
fn descriptions() {
    let o = compile(BOOK);
    assert_eq!(
        o.cognitions[0].description,
        "a cognition whose qualificand is pot, whose qualifier is potness, and whose relation is inherence"
    );
    assert_eq!(
        o.cognitions[1].description,
        "a cognition whose qualificand is man, known through manhood, whose qualifier is stick, known through stickness, and whose relation is contact"
    );
}
#[test]
fn mentioned_qualifier() {
    let o = compile(&BOOK.replacen(
        "qualifier: potness\n",
        "qualifier: potness as potnessness\n",
        1,
    ));
    assert!(o.cognitions[0].mentioned);
    assert!(
        o.cognitions[0].description.contains(
            "whose qualifier is potness, mentioned in words and known through potnessness,"
        )
    );
}
#[test]
fn diagram_matches_page_32() {
    assert_eq!(
        compile(BOOK).cognitions[0].diagram,
        "[ potness ]  qualifier\n     |       inherence\n[   pot   ]  qualificand"
    );
}
#[test]
fn json_shape() {
    let v: serde_json::Value = serde_json::from_str(&compile_json(BOOK)).unwrap();
    assert_eq!(v["version"], 2);
    assert_eq!(v["cognitions"][2]["relation"], "self_linking");
    assert_eq!(v["cognitions"][0]["qualifier"]["name"]["text"], "potness");
}
#[test]
fn syntax_errors_stop_rule_checks() {
    let o = compile("substance\npotness in pot");
    assert!(o.messages.iter().all(|m| m.rule == "syntax"));
}
#[test]
fn command_line() {
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_pradipa"))
            .args(args)
            .output()
            .unwrap()
    };
    let ok = run(&["examples/book.pdp"]);
    assert!(ok.status.success());
    let text = String::from_utf8(ok.stdout).unwrap();
    assert!(text.contains("water in pot (relation not stated)"));
    assert!(text.contains("[ potness ]  qualifier"));
    assert_eq!(
        String::from_utf8(run(&["--json", "examples/book.pdp"]).stdout)
            .unwrap()
            .trim(),
        compile_json(BOOK)
    );
    let bad = std::env::temp_dir().join("pradipa_bad.pdp");
    std::fs::write(&bad, "potness in pot").unwrap();
    let failed = run(&[bad.to_str().unwrap()]);
    assert_eq!(failed.status.code(), Some(1));
    let text = String::from_utf8(failed.stdout).unwrap();
    assert!(text.contains("Name it on an earlier line"), "{text}");
    assert_eq!(run(&["no_such_file.pdp"]).status.code(), Some(2));
    assert_eq!(run(&[]).status.code(), Some(2));
}
#[test]
fn windows_byte_order_mark() {
    assert_eq!(compile(&format!("\u{feff}{BOOK}")), compile(BOOK));
}
