//! Pradipa: a small language for the structures of Navya-Nyāya.
pub mod ast;
pub mod check;
pub mod parse;
pub mod render;

use ast::{Kind, Name, Relation, Scope, Span, Statement, Term};
use check::roles::{Role, Structure};
use check::{Residence, Step};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Hint,
}

/// The two things a rule message is about, so that a page can draw them.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pair {
    pub what: String,
    pub locus: String,
    pub relation: Option<Relation>,
}

/// A change that settles the message. It touches one line.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fix {
    pub line: usize,
    /// The line to replace, or `None` to insert `new` before `line`.
    pub old: Option<String>,
    pub new: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Message {
    pub severity: Severity,
    /// "syntax", or "R1" to "R32".
    pub rule: String,
    /// What is wrong, in one sentence.
    pub text: String,
    /// Why it is wrong.
    pub why: Option<String>,
    /// The correct form.
    pub help: Option<String>,
    /// Where the book says so, for example "Text 5, p. 29".
    pub source: Option<String>,
    pub pair: Option<Pair>,
    pub fix: Option<Fix>,
    /// From 1.
    pub line: usize,
    /// From 1, counted in characters.
    pub column: usize,
    /// Characters to mark. Zero when something is missing at that point.
    pub length: usize,
}

impl Message {
    fn new(source: &str, rule: &str, span: Span, text: impl Into<String>) -> Self {
        let (line, column) = parse::line_column(source, span.start);
        Message {
            severity: Severity::Error,
            rule: rule.into(),
            text: text.into(),
            why: None,
            help: None,
            source: None,
            pair: None,
            fix: None,
            line,
            column,
            length: source[span.start..span.end].chars().count(),
        }
    }
}

impl Fix {
    /// Replaces the line around `span` with the result of `change(before, marked, after)`.
    fn line(source: &str, span: Span, change: impl Fn(&str, &str, &str) -> String) -> Self {
        let start = source[..span.start].rfind('\n').map_or(0, |i| i + 1);
        let end = source[span.end..]
            .find('\n')
            .map_or(source.len(), |i| span.end + i);
        let old = source[start..end].trim_end_matches('\r');
        Fix {
            line: parse::line_column(source, span.start).0,
            old: Some(old.into()),
            new: change(
                &source[start..span.start],
                &source[span.start..span.end],
                &source[span.end..start + old.len()],
            ),
        }
    }

    fn replace(source: &str, span: Span, new: &str) -> Self {
        Self::line(source, span, |before, _, after| {
            format!("{before}{new}{after}")
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Declaration {
    pub name: String,
    pub kind: Kind,
    pub unlocated: bool,
    /// Always has a content, as desire does (Text 21).
    pub contentful: bool,
    pub parts: Vec<String>,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Cognition {
    pub label: String,
    /// `determinate`, `non_qualified` (Text 44), `doubt` or `collection` (Text 52), or
    /// `possibility` (Text 53).
    pub kind: &'static str,
    /// The parts of a collection, each with its own qualificand and qualifier. Otherwise empty.
    /// The collection's own qualificand and qualifier then name them all together, its roles
    /// are those of every part, and its relation and steps are those of the first part.
    pub parts: Vec<Cognition>,
    pub qualificand: Term,
    /// In a doubt, every side in one name. `aspects` has them one by one.
    pub qualifier: Term,
    /// The sides of a doubt, each with its absence. Otherwise empty.
    pub aspects: Vec<String>,
    /// The side of the doubt that has more in its favour.
    pub stronger: Option<String>,
    /// Whether it is said of some or of every locus of the qualificand's property (Text 50).
    pub scope: Option<Scope>,
    /// The cognition it arises from (Text 45).
    pub after: Option<String>,
    pub relation: Relation,
    /// Whether the qualifier is in the qualificand, or only connected with it (Text 14).
    pub places: bool,
    /// The direct relations an indirect one is made of, in order. Empty for a direct one.
    pub steps: Vec<Step>,
    /// The qualifier is a universal or indivisible property that is itself put into words,
    /// so it has its own qualifier (Text 6).
    pub mentioned: bool,
    pub valid: bool,
    pub description: String,
    /// The relational properties in it. Those of the qualificand and qualifier come first.
    pub roles: Vec<Role>,
    /// The roles in words.
    pub analysis: String,
    pub diagram: String,
    pub line: usize,
}

/// Everything the compiler knows about a program. The JSON form is for other tools.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Output {
    /// Version of this format.
    pub version: u32,
    pub declarations: Vec<Declaration>,
    pub residences: Vec<Residence>,
    pub cognitions: Vec<Cognition>,
    pub structures: Vec<Structure>,
    pub messages: Vec<Message>,
}

pub fn compile(source: &str) -> Output {
    // Some Windows editors start files with an invisible byte order mark.
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let (statements, messages) = parse::parse(source);
    let mut output = Output {
        version: 2,
        declarations: vec![],
        residences: vec![],
        cognitions: vec![],
        structures: vec![],
        messages,
    };
    if !output.messages.is_empty() {
        // A declaration that failed to parse would make every later use look wrong.
        return output;
    }
    let checked = check::check(source, &statements);
    output.residences = checked.residences;
    output.structures = checked.structures;
    output.messages = checked.messages;

    let line = |byte| parse::line_column(source, byte).0;
    let mut judgements = checked.judgements.into_iter();
    for statement in statements {
        match statement {
            Statement::Declare {
                kind,
                unlocated,
                contentful,
                names,
                parts,
            } => output
                .declarations
                .extend(names.into_iter().map(|name| Declaration {
                    line: line(name.span.start),
                    name: name.text,
                    kind,
                    unlocated,
                    contentful,
                    parts: parts.iter().map(|p| p.text.clone()).collect(),
                })),
            Statement::Cognition(thought) => {
                let judgement = judgements.next().unwrap_or_default();
                let declarations = &output.declarations;
                let mentioned = |qualifier: &Term| {
                    let mentions = |d: &Declaration| {
                        d.name == qualifier.name.text
                            && matches!(d.kind, Kind::Universal | Kind::Indivisible)
                    };
                    !qualifier.through.is_empty() && declarations.iter().any(mentions)
                };
                let cognition = if thought.also.is_empty() {
                    cognition(*thought, judgement, &mentioned, &line)
                } else {
                    collection(*thought, judgement, &mentioned, &line)
                };
                output.cognitions.push(cognition);
            }
            _ => {}
        }
    }
    output
}

/// A term that names several at once.
fn joined(terms: &[Term], by: &str) -> Term {
    let names: Vec<_> = terms.iter().map(parse::term_text).collect();
    Term {
        name: Name {
            text: names.join(by),
            ..terms[0].name.clone()
        },
        through: vec![],
    }
}

/// One cognition of several things, each with its own qualifier (Text 52).
fn collection(
    mut thought: ast::Thought,
    mut judgement: check::Judgement,
    mentioned: &impl Fn(&Term) -> bool,
    line: &impl Fn(usize) -> usize,
) -> Cognition {
    let also = std::mem::take(&mut thought.also);
    let parts: Vec<_> = [thought]
        .into_iter()
        .chain(also)
        .zip(std::mem::take(&mut judgement.parts))
        .map(|(thought, judgement)| cognition(thought, judgement, mentioned, line))
        .collect();
    let all = |term: fn(&Cognition) -> &Term| {
        joined(
            &parts.iter().map(|p| term(p).clone()).collect::<Vec<_>>(),
            ", ",
        )
    };
    let each = |text: fn(&Cognition) -> &str| parts.iter().map(text).collect::<Vec<_>>();
    let descriptions = each(|p| p.description.trim_start_matches("a cognition "));
    let mut analysis = each(|p| &p.analysis).join(" ");
    if judgement.valid {
        analysis += " Each qualificandness is described only by its own qualifierness. In a doubt there is one qualificandness for all of them.";
    }
    Cognition {
        kind: "collection",
        qualificand: all(|p| &p.qualificand),
        qualifier: all(|p| &p.qualifier),
        scope: None,
        mentioned: false,
        valid: judgement.valid,
        description: format!(
            "one cognition of several things: one {}",
            descriptions.join("; and one ")
        ),
        roles: judgement.roles,
        analysis,
        diagram: each(|p| &p.diagram).join("\n\n"),
        parts: parts.clone(),
        ..parts[0].clone()
    }
}

fn cognition(
    thought: ast::Thought,
    judgement: check::Judgement,
    mentioned: &impl Fn(&Term) -> bool,
    line: &impl Fn(usize) -> usize,
) -> Cognition {
    let mentioned = mentioned(&thought.sides[0]);
    let doubt = thought.sides.len() > 1;
    let kind = match (thought.relation, doubt, &thought.stronger) {
        (Relation::None, ..) => "non_qualified",
        (_, true, Some(_)) => "possibility",
        (_, true, None) => "doubt",
        _ => "determinate",
    };
    let aspects = if doubt {
        let aspects = check::Checker::aspects(&thought);
        aspects.into_iter().map(|a| a.name.text).collect()
    } else {
        vec![]
    };
    let qualifier = if doubt {
        joined(&thought.sides, " or ")
    } else {
        thought.sides[0].clone()
    };
    let stronger = thought.stronger.map(|t| t.name.text);
    let mut description = render::describe(
        &thought.qualificand,
        &qualifier,
        thought.relation,
        &judgement,
        mentioned,
    );
    if doubt {
        description = render::describe_doubt(
            &thought.qualificand,
            &aspects,
            thought.relation,
            stronger.as_deref(),
        );
    }
    let mut analysis = check::roles::explain(&judgement.roles);
    if let (Some(scope), true) = (thought.scope, judgement.valid) {
        analysis += &render::scope(scope, &judgement.roles);
    }
    Cognition {
        description,
        diagram: render::diagram(
            &thought.qualificand,
            &qualifier,
            thought.relation,
            &judgement,
        ),
        analysis,
        kind,
        parts: vec![],
        label: thought.label,
        qualificand: thought.qualificand,
        qualifier,
        aspects,
        stronger,
        scope: thought.scope,
        after: thought.after.map(|a| a.text),
        relation: thought.relation,
        mentioned,
        places: judgement.places,
        steps: judgement.steps,
        roles: judgement.roles,
        valid: judgement.valid,
        line: line(thought.span.start),
    }
}

/// `compile`, as JSON.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn compile_json(source: &str) -> String {
    serde_json::to_string(&compile(source)).expect("Output has only plain data")
}
