use pradipa::{Message, Output, Severity, compile, compile_json};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (json, path) = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["--json", path] => (true, path),
        [path] if !path.starts_with('-') => (false, path),
        _ => {
            eprintln!("Usage: pradipa [--json] FILE.pdp");
            return ExitCode::from(2);
        }
    };
    let source = match std::fs::read_to_string(path) {
        Ok(source) => source,
        Err(e) => {
            eprintln!("Cannot read {path}: {e}");
            return ExitCode::from(2);
        }
    };
    let output = compile(&source);
    if json {
        println!("{}", compile_json(&source));
    } else {
        print_output(&output);
    }
    let failed = output
        .messages
        .iter()
        .any(|m| m.severity == Severity::Error);
    ExitCode::from(failed as u8)
}

fn print_output(output: &Output) {
    for message in &output.messages {
        print_message(message);
    }
    for r in output.residences.iter().filter(|r| r.relation.is_none()) {
        println!("{} in {} (relation not stated)\n", r.what, r.locus);
    }
    for c in output.cognitions.iter().filter(|c| c.valid) {
        println!("\"{}\"\n{}\n{}.", c.label, c.diagram, c.description);
        if !c.analysis.is_empty() {
            println!("{}", c.analysis);
        }
        println!();
    }
    for s in output.structures.iter().filter(|s| s.valid) {
        println!("\"{}\"\n{}\n", s.label, s.description);
    }
}

fn print_message(m: &Message) {
    let hint = if m.severity == Severity::Hint {
        "hint, "
    } else {
        ""
    };
    println!("{hint}line {}: {}", m.line, m.text);
    if let Some(why) = &m.why {
        println!("  {why}");
    }
    if let Some(help) = &m.help {
        println!("  Try: {}", help.replace('\n', "\n       "));
    }
    if let Some(source) = &m.source {
        println!("  ({source})");
    }
    println!();
}
