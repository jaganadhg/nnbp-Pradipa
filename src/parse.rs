//! Source text to statements. Each top-level statement is parsed on its own, so one
//! mistake never hides another.
use crate::ast::{
    Described, Kind, Name, Property, Relation, Scope, Sided, Span, Statement, Term, Thought,
};
use crate::check::relation_word;
use crate::{Fix, Message};
use cfgrammar::{NewlineCache, TIdx};
use lrlex::{
    DefaultLexeme, DefaultLexerTypes, LRNonStreamingLexer, LRNonStreamingLexerDef, lrlex_mod,
};
use lrpar::{Lexeme, Lexer, lrpar_mod};
use unicode_normalization::UnicodeNormalization;

lrlex_mod!("pradipa.l");
lrpar_mod!("pradipa.y");

type Token = DefaultLexeme<u32>;

/// What the grammar returns. The fields of a block may come in any order, so they are
/// sorted out afterwards.
#[derive(Debug)]
pub enum Raw {
    Statement(Statement),
    Block {
        block: Block,
        label: String,
        fields: Vec<(Span, Field)>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Block {
    Cognition,
    Inference,
    Causation,
    Awareness,
}

#[derive(Debug)]
pub enum Field {
    Qualificand(Term, Option<Scope>),
    Qualifier(Vec<Sided>),
    Relation(Relation, Vec<Name>),
    After(Name),
    /// Starts another part of a collection.
    And,
    Of(Name),
    Stronger(Sided),
    Subject(Term),
    Probandum(Sided),
    Reason(Sided),
    Cause(Sided),
    Effect(Sided),
}

impl Field {
    fn name(&self) -> &'static str {
        match self {
            Field::Qualificand(..) => "qualificand",
            Field::Qualifier(..) => "qualifier",
            Field::Relation(..) => "relation",
            Field::After(..) => "after",
            Field::And => "and",
            Field::Of(..) => "of",
            Field::Stronger(..) => "stronger",
            Field::Subject(..) => "subject",
            Field::Probandum(..) => "probandum",
            Field::Reason(..) => "reason",
            Field::Cause(..) => "cause",
            Field::Effect(..) => "effect",
        }
    }
}

impl Block {
    fn name(self) -> &'static str {
        match self {
            Block::Cognition => "cognition",
            Block::Inference => "inference",
            Block::Causation => "causation",
            Block::Awareness => "awareness",
        }
    }
    /// The fields it must have, and then those it may have.
    fn fields(self) -> (&'static [&'static str], &'static [&'static str]) {
        match self {
            Block::Cognition => (
                &["qualificand", "qualifier", "relation"],
                &["after", "stronger", "and"],
            ),
            Block::Inference => (&["subject", "probandum", "reason"], &[]),
            Block::Causation => (&["cause", "effect"], &[]),
            Block::Awareness => (&["of"], &[]),
        }
    }
    fn help(self) -> &'static str {
        match self {
            Block::Cognition => COGNITION_HELP,
            Block::Inference => INFERENCE_HELP,
            Block::Causation => CAUSATION_HELP,
            Block::Awareness => AWARENESS_HELP,
        }
    }
}

pub(crate) fn declare(kind: Kind, names: Vec<Name>, parts: Vec<Name>) -> Statement {
    Statement::Declare {
        kind,
        unlocated: false,
        contentful: false,
        names,
        parts,
    }
}

pub(crate) fn relate(
    what: Name,
    locus: Name,
    relation: Option<Relation>,
    places: bool,
    middle: Vec<Name>,
    span: cfgrammar::Span,
) -> Statement {
    Statement::Reside {
        what,
        locus,
        relation,
        places,
        middle,
        at: None,
        span: to_span(span),
    }
}

pub(crate) fn limit(mut statement: Statement, limit: Name) -> Statement {
    if let Statement::Reside { at, .. } | Statement::Deny { at, .. } = &mut statement {
        *at = Some(limit);
    }
    statement
}

pub(crate) fn to_span(span: cfgrammar::Span) -> Span {
    Span {
        start: span.start(),
        end: span.end(),
    }
}

pub(crate) fn to_name(text: &str, span: cfgrammar::Span) -> Name {
    Name {
        text: text.nfc().collect(),
        span: to_span(span),
        ..Name::default()
    }
}

pub(crate) fn to_absence(of: Name, span: cfgrammar::Span) -> Name {
    let absent = Term {
        name: of,
        through: vec![],
    };
    to_denied(absent, None, to_span(span))
}

/// The absence of `term`, in that form and by that relation.
pub(crate) fn to_denied(term: Term, by: Option<Relation>, span: Span) -> Name {
    let relation = by.map_or(String::new(), |r| format!(" by {}", relation_word(r)));
    Name {
        text: format!("absence of {}{relation}", term_text(&term)),
        span,
        absence_of: Some(Box::new(term.name)),
        absent_as: term.through,
        absent_by: by,
        ..Name::default()
    }
}

/// In a field, `absence of cloth as blue by contact` is the absence of a blue cloth.
pub(crate) fn to_sided(term: Term, by: Option<Relation>, span: cfgrammar::Span) -> Sided {
    match term.name.absence_of {
        Some(of) if by.is_some() => {
            let absent = Term {
                name: *of,
                through: term.through,
            };
            let term = Term {
                name: to_denied(absent, by, to_span(span)),
                through: vec![],
            };
            Sided { term, by: None }
        }
        absence_of => Sided {
            term: Term {
                name: Name {
                    absence_of,
                    ..term.name
                },
                ..term
            },
            by,
        },
    }
}

pub(crate) fn to_similarity(to: Name, span: cfgrammar::Span) -> Name {
    Name {
        text: format!("similarity of {}", to.text),
        span: to_span(span),
        similar_to: Some(Box::new(to)),
        ..Name::default()
    }
}

pub(crate) fn to_described(
    property: Property,
    by_property: Option<Property>,
    by: Name,
    span: cfgrammar::Span,
) -> Name {
    let word = |p| {
        if p == Property::Locatedness {
            "locatedness"
        } else {
            "locusness"
        }
    };
    let describer = by_property.map_or(String::new(), |p| format!("{} in ", word(p)));
    Name {
        text: format!("{} described by {describer}{}", word(property), by.text),
        span: to_span(span),
        described: Some(Box::new(Described {
            property,
            by,
            by_property,
        })),
        ..Name::default()
    }
}

pub(crate) fn to_group(names: Vec<Name>, span: cfgrammar::Span) -> Name {
    let texts: Vec<_> = names.iter().map(|n| n.text.as_str()).collect();
    Name {
        text: texts.join(", "),
        span: to_span(span),
        group: names,
        ..Name::default()
    }
}

/// A term as the program writes it.
pub(crate) fn term_text(term: &Term) -> String {
    if term.through.is_empty() {
        return term.name.text.clone();
    }
    let through: Vec<_> = term.through.iter().map(term_text).collect();
    format!("{} as {}", term.name.text, through.join(", "))
}

/// Line and column of a byte offset, both from 1. Columns count characters.
pub fn line_column(source: &str, byte: usize) -> (usize, usize) {
    let before = &source[..byte];
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    (
        before.matches('\n').count() + 1,
        before[line_start..].chars().count() + 1,
    )
}

fn lex(source: &str) -> Vec<Token> {
    thread_local! {
        // Building the lexer compiles its regular expressions, so do it once.
        static LEXER: LRNonStreamingLexerDef<DefaultLexerTypes<u32>> = pradipa_l::lexerdef();
    }
    LEXER.with(|l| {
        l.lexer(source)
            .iter()
            .map(|t| t.expect("the BAD rule matches every other character"))
            .collect()
    })
}

/// The statements that parsed, and at most one message for each that did not.
pub fn parse(source: &str) -> (Vec<Statement>, Vec<Message>) {
    let tokens = lex(source);
    let mut statements = vec![];
    let mut messages = vec![];
    for group in layout(source, &tokens) {
        match group.and_then(|tokens| parse_group(source, tokens)) {
            Ok(statement) => statements.push(statement),
            Err(message) => messages.push(message),
        }
    }
    (statements, messages)
}

fn error(source: &str, span: Span, text: impl Into<String>, help: Option<&str>) -> Message {
    Message {
        help: help.map(Into::into),
        ..Message::new(source, "syntax", span, text)
    }
}

fn kind(token: &Token) -> &'static str {
    pradipa_y::token_epp(TIdx(token.tok_id())).unwrap_or("")
}

/// A zero-width token that the layout step adds.
fn marker(name: &str, at: usize) -> Token {
    let id = (0..)
        .find(|&i| pradipa_y::token_epp(TIdx(i)) == Some(name))
        .expect("the grammar defines every layout token");
    Token::new(id, at, 0)
}

/// Splits tokens into top-level statements and marks indentation. A statement starts at
/// each unindented line.
fn layout(source: &str, tokens: &[Token]) -> Vec<Result<Vec<Token>, Message>> {
    let mut groups: Vec<Result<Vec<Token>, Message>> = vec![];
    let mut levels = vec![0];
    for line in tokens.split_inclusive(|t| kind(t) == "NEWLINE") {
        let first = line[0].span().start();
        if kind(&line[0]) == "NEWLINE" {
            continue;
        }
        let line_start = source[..first].rfind('\n').map_or(0, |i| i + 1);
        let indent = &source[line_start..first];
        let width = indent.len();
        let first_span = to_span(line[0].span());
        let hidden = invisible(&source[first..first_span.end]);
        if (width == 0 && hidden.is_none()) || groups.is_empty() {
            close(groups.last_mut(), &mut levels, 0);
            groups.push(Ok(vec![]));
        }
        let group = groups.last_mut().expect("a group was just added");
        let indent_span = Span {
            start: line_start,
            end: first,
        };
        let problem = if indent.contains('\t') {
            Some(Message {
                fix: Some(Fix::line(source, indent_span, |_, tabs, rest| {
                    tabs.replace('\t', "    ") + rest
                })),
                ..error(
                    source,
                    indent_span,
                    "This line starts with a tab. Indent with spaces.",
                    None,
                )
            })
        } else {
            hidden.map(|text| Message {
                fix: Some(clean_line(source, first_span)),
                ..error(source, first_span, text, None)
            })
        };
        if let Some(problem) = problem {
            if group.is_ok() {
                *group = Err(problem);
            }
            continue;
        }
        if width > levels[levels.len() - 1] {
            levels.push(width);
            if let Ok(tokens) = group {
                tokens.push(marker("INDENT", first));
            }
        } else {
            close(Some(group), &mut levels, width);
            if levels[levels.len() - 1] != width && group.is_ok() {
                *group = Err(error(
                    source,
                    first_span,
                    "This line's indentation does not match the lines above it.",
                    None,
                ));
            }
        }
        if let Ok(tokens) = group {
            tokens.extend_from_slice(line);
            if kind(&line[line.len() - 1]) != "NEWLINE" {
                tokens.push(marker("NEWLINE", line[line.len() - 1].span().end()));
            }
        }
    }
    close(groups.last_mut(), &mut levels, 0);
    groups
}

/// A message for a character the reader cannot see, common in text pasted from web pages.
fn invisible(word: &str) -> Option<String> {
    let c = word.chars().next()?;
    let hidden = c.is_whitespace()
        || c.is_control()
        || matches!(
            c,
            '\u{AD}' | '\u{200B}'..='\u{200F}' | '\u{2060}' | '\u{FEFF}'
        );
    (hidden && !matches!(c, ' ' | '\t' | '\r' | '\n')).then(|| {
        format!(
            "There is an invisible character here (U+{:04X}). Delete it and type an ordinary space.",
            c as u32
        )
    })
}

/// The line with invisible characters and curly or single quotes replaced by plain ones.
fn clean_line(source: &str, span: Span) -> Fix {
    let clean = |text: &str| -> String {
        text.chars()
            .filter_map(|c| match c {
                c if CURLY_QUOTES.contains(c) || SINGLE_QUOTES.contains(c) => Some('"'),
                c if invisible(c.encode_utf8(&mut [0; 4])).is_none() => Some(c),
                c => c.is_whitespace().then_some(' '),
            })
            .collect()
    };
    Fix::line(source, span, |a, b, c| clean(a) + &clean(b) + &clean(c))
}

/// The candidate a misspelled word most likely meant, if any is close.
pub(crate) fn closest<'a>(
    word: &str,
    candidates: impl Iterator<Item = &'a str>,
) -> Option<&'a str> {
    let letters = word.chars().count();
    let allowed = match letters {
        0..=2 => 0,
        3..=5 => 1,
        _ => 2,
    };
    candidates
        .map(|c| {
            (
                if swapped(word, c) {
                    1
                } else {
                    distance(word, c)
                },
                c,
            )
        })
        .filter(|(d, _)| (1..=allowed).contains(d))
        .min()
        .map(|(_, c)| c)
}

/// Whether two neighbouring letters are the only difference, as in `cloht`.
fn swapped(a: &str, b: &str) -> bool {
    let (a, mut b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    match a.iter().zip(&b).position(|(x, y)| x != y) {
        Some(i) if i + 1 < b.len() => {
            b.swap(i, i + 1);
            a == b
        }
        _ => false,
    }
}

/// Levenshtein distance.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let substitute = diagonal + usize::from(x != *y);
            diagonal = row[j + 1];
            row[j + 1] = substitute.min(diagonal + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

/// Leaves every indentation level deeper than `width`.
fn close(group: Option<&mut Result<Vec<Token>, Message>>, levels: &mut Vec<usize>, width: usize) {
    let mut dedents = 0;
    while levels[levels.len() - 1] > width {
        levels.pop();
        dedents += 1;
    }
    if let Some(Ok(tokens)) = group {
        let at = tokens.last().map_or(0, |t| t.span().start());
        tokens.extend((0..dedents).map(|_| marker("DEDENT", at)));
    }
}

fn parse_group(source: &str, tokens: Vec<Token>) -> Result<Statement, Message> {
    let start = tokens[0].span().start();
    let lexemes = tokens.iter().copied().map(Ok).collect();
    let lexer =
        LRNonStreamingLexer::<DefaultLexerTypes<u32>>::new(source, lexemes, NewlineCache::new());
    let (result, errors) = pradipa_y::parse(&lexer);
    match (result, errors.first()) {
        (Some(Ok(Raw::Statement(statement))), None) => Ok(statement),
        (
            Some(Ok(Raw::Block {
                block,
                label,
                fields,
            })),
            None,
        ) => read_block(source, start, block, label, fields),
        (_, Some(lrpar::LexParseError::ParseError(e))) => {
            let bad = e.lexeme();
            let at = tokens
                .iter()
                .position(|t| t.span() == bad.span() && t.tok_id() == bad.tok_id())
                .unwrap_or(tokens.len());
            Err(explain(source, &tokens, at))
        }
        _ => Err(error(
            source,
            Span { start, end: start },
            "I could not read this statement.",
            None,
        )),
    }
}

const COGNITION_HELP: &str =
    "cognition \"a pot\":\n    qualificand: pot\n    qualifier: potness\n    relation: inherence";
const INFERENCE_HELP: &str = "inference \"fire on the mountain\":\n    subject: mountain\n    probandum: fire by contact\n    reason: smoke by contact";
const CAUSATION_HELP: &str =
    "causation \"a pot is made\":\n    cause: stick by contact\n    effect: pot by inherence";
const AWARENESS_HELP: &str = "awareness \"I know it is a pot\":\n    of: \"a pot\"";

/// Sorts the fields of a block, whatever their order.
fn read_block(
    source: &str,
    start: usize,
    block: Block,
    label: String,
    fields: Vec<(Span, Field)>,
) -> Result<Statement, Message> {
    let end = fields.last().map_or(start, |(span, _)| span.end);
    let span = Span { start, end };
    let word = |start: usize, word: &str| Span {
        start,
        end: start + word.len(),
    };
    let complain = |span, text: String| Err(error(source, span, text, Some(block.help())));
    let (required, optional) = block.fields();
    // Awareness has only the field `of`, which is not a word for what it states.
    let said = |name: &'static str| if name == "of" { "content" } else { name };
    let missing = |seen: &[&str], part: Option<usize>| {
        let missing = required.iter().copied().filter(|n| !seen.contains(n));
        let missing: Vec<_> = missing.map(said).collect();
        if missing.is_empty() {
            return Ok(());
        }
        let (at, subject) = match part {
            Some(at) => (word(at, "and"), "The part after `and`".to_string()),
            None => (word(start, block.name()), format!("This {}", block.name())),
        };
        let text = format!("{subject} does not state its {}.", missing.join(" or "));
        Err(error(source, at, text, Some(block.help())))
    };
    let mut seen: Vec<&str> = vec![];
    let mut part = None;
    for (span, field) in &fields {
        let name = field.name();
        let at = word(span.start, name);
        if !required.contains(&name) && !optional.contains(&name) {
            let a = match block {
                Block::Inference | Block::Awareness => "An",
                _ => "A",
            };
            return complain(at, format!("{a} {} has no `{name}`.", block.name()));
        }
        if name == "and" {
            missing(&seen, part)?;
            // `after` belongs to the whole cognition, so it is still stated only once.
            seen.retain(|n| *n == "after");
            part = Some(span.start);
            continue;
        }
        if seen.contains(&name) && name != "cause" {
            return complain(
                at,
                format!("This {} states its {} twice.", block.name(), said(name)),
            );
        }
        seen.push(name);
        // Only an absence takes `by` here. Other qualifiers use the relation field.
        let sides = match field {
            Field::Qualifier(sides) => &sides[..],
            Field::Stronger(side) => std::slice::from_ref(side),
            _ => &[],
        };
        if let Some(side) = sides.iter().find(|s| s.by.is_some()) {
            return complain(
                side.term.name.span,
                "Give the relation on its own line, as in `relation: contact`.".into(),
            );
        }
    }
    missing(&seen, part)?;

    let blank = Thought {
        label: label.clone(),
        qualificand: Term::default(),
        sides: vec![],
        relation: Relation::None,
        middle: vec![],
        scope: None,
        stronger: None,
        after: None,
        also: vec![],
        relation_span: span,
        span,
    };
    let mut thought = blank.clone();
    let (mut parts, mut after, mut content) = (vec![], None, Name::default());
    let empty = || Sided {
        term: Term::default(),
        by: None,
    };
    let (mut first, mut second, mut causes) = (empty(), empty(), vec![]);
    for (field_span, field) in fields {
        match field {
            Field::Qualificand(term, scope) => {
                (thought.qualificand, thought.scope) = (term, scope);
            }
            Field::Qualifier(sides) => {
                thought.sides = sides.into_iter().map(|s| s.term).collect();
            }
            Field::Relation(relation, middle) => {
                let name = relation_word(relation);
                let text = &source[field_span.start..field_span.end];
                let colon = text.find(':').unwrap_or(0);
                let at = text[colon..].find(name).unwrap_or(0) + colon;
                thought.relation_span = word(field_span.start + at, name);
                (thought.relation, thought.middle) = (relation, middle);
            }
            Field::After(name) => after = Some(name),
            Field::And => parts.push(std::mem::replace(&mut thought, blank.clone())),
            Field::Of(name) => content = name,
            Field::Stronger(side) => thought.stronger = Some(side.term),
            Field::Subject(term) => thought.qualificand = term,
            Field::Probandum(side) | Field::Effect(side) => first = side,
            Field::Reason(side) => second = side,
            Field::Cause(side) => causes.push(side),
        }
    }
    Ok(match block {
        Block::Cognition => {
            parts.push(thought);
            for part in &mut parts {
                part.after.clone_from(&after);
            }
            let mut thought = parts.remove(0);
            thought.also = parts;
            Statement::Cognition(Box::new(thought))
        }
        Block::Awareness => Statement::Awareness {
            label,
            of: content,
            span,
        },
        Block::Inference => Statement::Inference {
            label,
            subject: thought.qualificand,
            probandum: first,
            reason: second,
            span,
        },
        Block::Causation => Statement::Causation {
            label,
            causes,
            effect: first,
            span,
        },
    })
}

const DECLARATIONS: [&str; 8] = [
    "CONTENTFUL",
    "SUBSTANCE",
    "QUALITY",
    "ACTION",
    "UNIVERSAL",
    "DIVISIBLE",
    "INDIVISIBLE",
    "UNLOCATED",
];
const FIELDS: [&str; 11] = [
    "OF",
    "QUALIFICAND",
    "QUALIFIER",
    "RELATION",
    "AFTER",
    "STRONGER",
    "SUBJECT",
    "PROBANDUM",
    "REASON",
    "CAUSE",
    "EFFECT",
];
const CURLY_QUOTES: &str = "“”„‟";
const SINGLE_QUOTES: &str = "'‘’‚`";
/// Too short, or too close to ordinary names, to be a likely meaning of a misspelled word.
const NOT_GUESSED: [&str; 10] = [
    "no", "is", "not", "at", "none", "or", "and", "some", "every", "cause",
];
const KEYWORDS: [&str; 53] = [
    "and",
    "awareness",
    "contentful",
    "contentness",
    "containerness",
    "identity",
    "no",
    "is",
    "not",
    "at",
    "similarity",
    "locatedness",
    "locusness",
    "described",
    "none",
    "or",
    "some",
    "every",
    "after",
    "stronger",
    "inference",
    "subject",
    "probandum",
    "reason",
    "causation",
    "cause",
    "effect",
    "time",
    "temporal",
    "saturation",
    "with",
    "ownedness",
    "through",
    "absence",
    "of",
    "substance",
    "quality",
    "action",
    "universal",
    "divisible",
    "indivisible",
    "unlocated",
    "has",
    "in",
    "by",
    "as",
    "cognition",
    "qualificand",
    "qualifier",
    "relation",
    "inherence",
    "contact",
    "self_linking",
];
const NOT_WORDS: [&str; 8] = [
    "NAME", "STRING", "COLON", "COMMA", "NEWLINE", "BAD", "INDENT", "DEDENT",
];

/// Turns the token the parser stopped at into advice a beginner can act on.
fn explain(source: &str, tokens: &[Token], at: usize) -> Message {
    let kinds: Vec<_> = tokens.iter().map(kind).collect();
    let word_at = |i: usize| &source[tokens[i].span().start()..tokens[i].span().end()];
    // The first word matters even if the parser stopped later, unless it is plainly a name.
    let candidates = if matches!(kinds.get(1), Some(&"IN" | &"WITH" | &"IS")) {
        vec![at]
    } else {
        vec![0, at]
    };
    let misspelled = candidates
        .into_iter()
        .filter(|&i| kinds.get(i) == Some(&"NAME"))
        .find_map(|i| {
            let lower = word_at(i).to_lowercase();
            let exact = KEYWORDS.into_iter().find(|k| *k == lower);
            let keyword = exact.or_else(|| {
                closest(
                    &lower,
                    KEYWORDS.into_iter().filter(|k| !NOT_GUESSED.contains(k)),
                )
            })?;
            Some((i, keyword, exact.is_some()))
        });
    let first = match misspelled {
        Some((0, keyword, _)) => kind(&lex(keyword)[0]),
        _ => kinds[0],
    };
    let help = match first {
        "NAME" | "ABSENCE" if kinds.contains(&"THROUGH") => "stick with house through man",
        "NAME" | "ABSENCE" if kinds.contains(&"WITH") => "minister with king by ownedness",
        "DIVISIBLE" => "divisible beasthood has bristle, tail",
        "INDIVISIBLE" => "indivisible positiveness",
        "UNIVERSAL" => "universal potness",
        "UNLOCATED" => "unlocated ether",
        "SUBSTANCE" => "substance pot, man",
        "QUALITY" => "quality colour",
        "ACTION" => "action walking",
        "ABSENCE" => "absence of cloth in house by self_linking",
        "CONTENTFUL" => "contentful desire",
        "TIME" => "pot in time by temporal",
        "NO" => "no pot in ground by contact",
        "SIMILARITY" => "similarity of moon in face by self_linking",
        "INFERENCE" | "SUBJECT" | "PROBANDUM" | "REASON" => INFERENCE_HELP,
        "CAUSATION" | "CAUSE" | "EFFECT" => CAUSATION_HELP,
        "AWARENESS" | "OF" => AWARENESS_HELP,
        "COGNITION" | "QUALIFICAND" | "QUALIFIER" | "RELATION" | "AFTER" | "STRONGER" => {
            COGNITION_HELP
        }
        _ if kinds.contains(&"IS") => "pot is not cloth",
        _ => "potness in pot by inherence",
    };
    if let Some((i, keyword, wrong_case)) = misspelled {
        let text = if wrong_case {
            format!("Keywords are lowercase. Write `{keyword}`.")
        } else {
            format!(
                "`{}` is not a keyword. Did you mean `{keyword}`?",
                word_at(i)
            )
        };
        let span = to_span(tokens[i].span());
        return Message {
            fix: Some(Fix::replace(source, span, keyword)),
            ..error(source, span, text, Some(help))
        };
    }
    let found = kinds.get(at).copied().unwrap_or("");
    let previous = at.checked_sub(1).map_or("", |i| kinds[i]);
    let token = tokens.get(at).unwrap_or(&tokens[tokens.len() - 1]);
    let word = &source[token.span().start()..token.span().end()];

    let field = if previous == "COLON" && at >= 2 {
        kinds[at - 2]
    } else {
        ""
    };
    let wants_relation = previous == "BY" || field == "RELATION";
    let wants_name = DECLARATIONS.contains(&previous)
        || [
            "COMMA", "IN", "HAS", "AS", "OF", "THROUGH", "WITH", "NO", "IS", "NOT", "AT", "OR",
            "EVERY", "SOME",
        ]
        .contains(&previous)
        || (FIELDS.contains(&field) && !["RELATION", "AFTER", "OF"].contains(&field))
        || at == 0;

    let text = match found {
        "BAD" if CURLY_QUOTES.contains(word) => {
            format!("Use straight quotes (\") instead of `{word}`.")
        }
        "BAD" if word == "\"" => "This label has no closing quote.".to_string(),
        "BAD" if SINGLE_QUOTES.contains(word) => {
            format!("Put labels in double quotes (\"), without `{word}`.")
        }
        "BAD" if invisible(word).is_some() => invisible(word).unwrap_or_default(),
        "BAD" => format!("I did not expect the character `{word}` here."),
        _ if FIELDS.contains(&found) && at == 0 && kinds.get(1) == Some(&"COLON") => {
            let block = match help {
                INFERENCE_HELP => "an inference",
                CAUSATION_HELP => "a causation",
                AWARENESS_HELP => "an awareness",
                _ => "a cognition",
            };
            format!("`{word}` belongs inside {block}. Indent it under one.")
        }
        "AND" if at == 0 || !wants_name => {
            "Inside a cognition, `and` goes on a line of its own and starts another part. Elsewhere, join names with a comma.".to_string()
        }
        "NAME" if field == "RELATION" => format!(
            "`{word}` is not a relation. Use inherence, contact, self_linking, ownedness, temporal, saturation, contentness, containerness or identity, or `through` and the things in between."
        ),
        "THROUGH" if previous == "BY" => {
            "Write `through` without `by`, as in `stick with house through man`.".to_string()
        }
        "NEWLINE" if previous == "THROUGH" => {
            "Say what is in between, as in `through man`.".to_string()
        }
        "NAME" if wants_relation => {
            format!(
                "`{word}` is not a relation. Use inherence, contact, self_linking, ownedness, temporal, saturation, contentness, containerness or identity."
            )
        }
        _ if previous == "ABSENCE" => "Say what is absent, as in `absence of cloth`.".to_string(),
        "NEWLINE" | "AT" if first == "NO" && !kinds[..at].contains(&"BY") => {
            "Say by which relation it is absent, as in `no pot in ground by contact`.".to_string()
        }
        "BY" if first == "ABSENCE" && !kinds[..at].contains(&"IN") => {
            "To say by which relation it is absent, write `no pot in ground by contact`."
                .to_string()
        }
        _ if previous == "AT" => {
            "After `at`, name a part, a time or a place that you have declared.".to_string()
        }
        _ if field == "AFTER" => {
            "Name the earlier cognition in quotes, as in `after: \"first\"`.".to_string()
        }
        _ if field == "OF" => {
            "Name the cognition in quotes, as in `of: \"a pot\"`.".to_string()
        }
        _ if previous == "SIMILARITY" => {
            "Say what it is similar to, as in `similarity of moon`.".to_string()
        }
        "NEWLINE" if kinds.get(1) == Some(&"WITH") && previous == "NAME" && at == 3 => {
            "Say how they are related, using `by` or `through`.".to_string()
        }
        "INDENT" if ["COGNITION", "INFERENCE", "CAUSATION", "AWARENESS"].contains(&first) => {
            "Line up these fields with each other.".to_string()
        }
        "INDENT" => "This line is indented, but it does not belong to a block such as a cognition."
            .to_string(),
        "HAS" if first == "INDIVISIBLE" => "An indivisible property has no parts.".to_string(),
        "NEWLINE" if first == "DIVISIBLE" && !kinds.contains(&"HAS") => {
            "A divisible property needs its parts.".to_string()
        }
        "NEWLINE" | "DEDENT" | "" => "This statement is unfinished.".to_string(),
        _ if wants_name && !NOT_WORDS.contains(&found) => {
            format!("`{word}` is a reserved word, so it cannot be a name.")
        }
        _ => format!("I did not expect `{word}` here."),
    };
    let mut span = to_span(token.span());
    if ["NEWLINE", "DEDENT", ""].contains(&found) {
        // Something is missing, so there is nothing to mark.
        span.end = span.start;
    }
    let cleanable = found == "BAD"
        && (CURLY_QUOTES.contains(word)
            || SINGLE_QUOTES.contains(word)
            || invisible(word).is_some());
    let fix = if cleanable {
        Some(clean_line(source, span))
    } else if found == "THROUGH" && previous == "BY" {
        let start = tokens[at - 1].span().start();
        Some(Fix::replace(source, Span { start, ..span }, "through"))
    } else if found == "HAS" && first == "INDIVISIBLE" {
        // Remove ` has ...` up to the end of the parts.
        let parts = Span {
            start: tokens[at - 1].span().end(),
            end: tokens[tokens.len() - 2].span().end(),
        };
        Some(Fix::replace(source, parts, ""))
    } else {
        None
    };
    Message {
        fix,
        ..error(source, span, text, Some(help))
    }
}
