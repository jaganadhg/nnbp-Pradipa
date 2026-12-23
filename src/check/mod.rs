//! The rules of the book, R1 to R32.
mod later;
pub mod roles;

use crate::ast::{Kind, Name, Relation, Span, Statement, Term, Thought};
use crate::parse::{closest, line_column, term_text};
use crate::{Fix, Message, Pair, Severity};
use roles::{Role, Structure};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Default, Clone, PartialEq, Serialize)]
pub struct Residence {
    pub what: String,
    pub locus: String,
    /// `None` when the program does not state it and no rule settles it.
    pub relation: Option<Relation>,
    /// Whether `what` is in `locus`, or only connected with it (Text 14).
    pub places: bool,
    /// True when the compiler supplied the relation, from Texts 5 and 8.
    pub filled_in: bool,
    /// The direct relations an indirect one is made of, in order. Empty for a direct one.
    pub steps: Vec<Step>,
    /// The loci that have it together, for saturation. `locus` lists them in one string.
    pub together: Vec<String>,
    /// The part, time or region that limits it (Text 34).
    pub at: Option<String>,
    /// The relational properties it gives to both things (Texts 22-25).
    pub roles: Vec<Role>,
    pub line: usize,
    #[serde(skip)]
    pub names: (Name, Name),
}

/// One direct relation inside an indirect one.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Step {
    pub what: String,
    pub locus: String,
    /// `None` when the program does not state it, which is an error.
    pub relation: Option<Relation>,
    pub places: bool,
}

/// What the checker found out about one cognition. Hints do not make it invalid.
#[derive(Debug, Default)]
pub struct Judgement {
    pub valid: bool,
    pub places: bool,
    /// Who owns the other, when the relation is ownedness.
    pub owner: Option<String>,
    pub steps: Vec<Step>,
    pub roles: Vec<Role>,
    /// One for each part of a collection. Otherwise empty.
    pub parts: Vec<Judgement>,
}

pub struct Checked {
    pub residences: Vec<Residence>,
    /// Absences, inferences, causations and awarenesses, in order.
    pub structures: Vec<Structure>,
    /// One entry per cognition, in order.
    pub judgements: Vec<Judgement>,
    pub messages: Vec<Message>,
}

#[derive(Clone, Copy)]
struct Declared {
    kind: Kind,
    unlocated: bool,
    contentful: bool,
}

pub(crate) struct Checker<'a> {
    source: &'a str,
    names: HashMap<&'a str, Declared>,
    residences: Vec<Residence>,
    /// Pairs already reported whose right relation is unknown. They get no second message.
    reported: Vec<(String, String)>,
    messages: Vec<Message>,
    /// Where the cognition being checked starts. A missing residence belongs before it.
    cognition_line: usize,
    structures: Vec<Structure>,
    /// The cognitions so far and whether each is valid, for `after` and `of`.
    thoughts: Vec<(&'a Thought, bool)>,
    /// Absences found to be contradicted, by position in `residences`.
    contradicted: Vec<usize>,
    /// Those of them that are wrong, and not only unclear.
    invalid: Vec<usize>,
}

pub fn check<'a>(source: &'a str, statements: &'a [Statement]) -> Checked {
    let mut c = Checker {
        source,
        names: HashMap::from([(
            "time",
            Declared {
                kind: Kind::Time,
                unlocated: false,
                contentful: false,
            },
        )]),
        residences: vec![],
        reported: vec![],
        messages: vec![],
        cognition_line: 0,
        structures: vec![],
        thoughts: vec![],
        contradicted: vec![],
        invalid: vec![],
    };
    let mut judgements = vec![];
    for statement in statements {
        let before = c.residences.len();
        match statement {
            Statement::Declare {
                kind,
                unlocated,
                contentful,
                names,
                parts,
            } => {
                let declared = Declared {
                    kind: *kind,
                    unlocated: *unlocated,
                    contentful: *contentful,
                };
                c.declare(declared, names, parts);
            }
            Statement::Reside {
                what,
                locus,
                relation,
                places,
                middle,
                at,
                span,
            } => {
                let relation = relation.map(|r| {
                    let start = span.end - relation_word(r).len();
                    (
                        r,
                        Span {
                            start,
                            end: span.end,
                        },
                    )
                });
                c.relate(what, locus, relation, *places, middle);
                c.one_direction(before, what, locus, *span);
                if let Some(at) = at {
                    c.limit(before, what, locus, at);
                }
                c.contradictions(what.span);
            }
            Statement::Deny {
                absence,
                locus,
                at,
                span,
            } => {
                c.deny(absence, locus, at.is_some(), *span);
                if let Some(at) = at {
                    c.limit(before, absence, locus, at);
                }
                c.contradictions(absence.span);
            }
            Statement::Is {
                what,
                other,
                not,
                span,
            } => {
                c.is(what, other, *not, *span);
                c.contradictions(what.span);
            }
            Statement::Cognition(thought) => {
                c.cognition_line = line_column(source, thought.span.start).0;
                let judgement = if thought.also.is_empty() {
                    c.think(thought)
                } else {
                    c.collection(thought)
                };
                c.thoughts.push((thought, judgement.valid));
                judgements.push(judgement);
            }
            Statement::Awareness { label, of, span } => {
                c.awareness(label, of, line_column(source, span.start).0);
            }
            Statement::Inference {
                label,
                subject,
                probandum,
                reason,
                span,
            } => {
                c.cognition_line = line_column(source, span.start).0;
                c.inference(label, subject, probandum, reason);
            }
            Statement::Causation {
                label,
                causes,
                effect,
                span,
            } => {
                c.cognition_line = line_column(source, span.start).0;
                c.causation(label, causes, effect);
            }
        }
    }
    c.contentless(statements);
    let roles: Vec<_> = c.residences.iter().map(|r| c.residence_roles(r)).collect();
    for (r, roles) in c.residences.iter_mut().zip(roles) {
        r.roles = roles;
    }
    let absences: Vec<_> = c
        .residences
        .iter()
        .enumerate()
        .filter(|(_, r)| r.names.0.absent_by.is_some())
        .map(|(i, r)| Structure {
            valid: !c.invalid.contains(&i),
            ..c.absence(r)
        })
        .collect();
    c.structures.extend(absences);
    c.structures.sort_by_key(|s| s.line);
    Checked {
        residences: c.residences,
        structures: c.structures,
        judgements,
        messages: c.messages,
    }
}

pub(crate) fn relation_word(relation: Relation) -> &'static str {
    match relation {
        Relation::Inherence => "inherence",
        Relation::Contact => "contact",
        Relation::SelfLinking => "self_linking",
        Relation::Indirect => "through",
        Relation::Ownedness => "ownedness",
        Relation::Temporal => "temporal",
        Relation::Saturation => "saturation",
        Relation::Contentness => "contentness",
        Relation::Containerness => "containerness",
        Relation::Identity => "identity",
        Relation::None => "none",
    }
}

/// The direct relations by which `what` can reside in `locus` (Text 5 and Text 8).
fn possible(what: Kind, locus: Kind) -> &'static [Relation] {
    use Kind::*;
    match (what, locus) {
        (_, Time) => &[Relation::Temporal],
        (Universal, Substance | Quality | Action) => &[Relation::Inherence],
        (Universal, _) => &[],
        (Quality | Action, Substance) => &[Relation::Inherence],
        // Inherence here means a whole in its parts.
        (Substance, Substance) => &[Relation::Contact, Relation::Inherence],
        _ => &[Relation::SelfLinking],
    }
}

/// The relation to fill in when a program does not state one, if the kinds settle it.
fn settled(what: Kind, locus: Kind) -> Option<Relation> {
    use Kind::*;
    match (possible(what, locus), what) {
        ([Relation::Inherence], _) => Some(Relation::Inherence),
        ([Relation::Temporal], _) => Some(Relation::Temporal),
        (_, Divisible | Indivisible | Absence | Similarity | Relational) => {
            Some(Relation::SelfLinking)
        }
        // Say, a pot in potness. Nothing in the book supports filling that in.
        _ => None,
    }
}

fn kind_text(kind: Kind) -> &'static str {
    match kind {
        Kind::Substance => "a substance",
        Kind::Quality => "a quality",
        Kind::Action => "an action",
        Kind::Universal => "a universal",
        Kind::Divisible => "a divisible property",
        Kind::Indivisible => "an indivisible property",
        Kind::Absence => "an absence",
        Kind::Time => "a time",
        Kind::Similarity => "a similarity",
        Kind::Relational => "a relational property",
    }
}

fn relation_text(relation: Relation) -> String {
    relation_word(relation).replace('_', "-")
}

/// ` by contact`, or ` through man, cart`, as the program writes it.
fn by(relation: Relation, middle: &[Name]) -> String {
    if relation == Relation::Indirect {
        let names: Vec<_> = middle.iter().map(|n| n.text.as_str()).collect();
        format!(" through {}", names.join(", "))
    } else {
        format!(" by {}", relation_word(relation))
    }
}

fn pair(what: &Name, locus: &Name, relation: Option<Relation>) -> Option<Pair> {
    Some(Pair {
        what: what.text.clone(),
        locus: locus.text.clone(),
        relation,
    })
}

impl<'a> Checker<'a> {
    fn message(&self, rule: &str, span: Span, text: String) -> Message {
        Message::new(self.source, rule, span, text)
    }

    fn declare(&mut self, declared: Declared, names: &'a [Name], parts: &[Name]) {
        let mut parts_declared = true;
        for part in parts {
            parts_declared &= self.is_declared(part);
        }
        for name in names {
            if self.names.contains_key(name.text.as_str()) {
                self.messages.push(Message {
                    why: Some("Each name is declared once.".into()),
                    ..self.message(
                        "R1",
                        name.span,
                        format!("{} is already declared.", name.text),
                    )
                });
            } else {
                self.names.insert(&name.text, declared);
                if declared.kind == Kind::Substance && parts_declared {
                    self.has_parts(name, parts);
                }
            }
        }
    }

    fn kind_if_declared(&self, name: &Name) -> Option<Kind> {
        self.names.get(name.text.as_str()).map(|d| d.kind)
    }

    /// Call only for declared names.
    fn kind(&self, name: &Name) -> Kind {
        match name {
            _ if name.absence_of.is_some() => Kind::Absence,
            _ if name.similar_to.is_some() => Kind::Similarity,
            _ if name.described.is_some() => Kind::Relational,
            _ => self.names[name.text.as_str()].kind,
        }
    }

    /// R1
    fn is_declared(&mut self, name: &Name) -> bool {
        if !name.group.is_empty() {
            return name.group.iter().filter(|n| !self.is_declared(n)).count() == 0;
        }
        if let Some(of) = name.absence_of.as_ref().or(name.similar_to.as_ref()) {
            let known = name.absent_as.iter().filter(|t| !self.is_declared(&t.name));
            return known.count() == 0 && self.is_declared(of);
        }
        if let Some(described) = &name.described {
            return self.is_declared(&described.by);
        }
        let found = self.names.contains_key(name.text.as_str());
        if !found {
            let similar = closest(&name.text, self.names.keys().copied());
            let why = match similar {
                Some(similar) => format!("Did you mean {similar}?"),
                None => {
                    "Name it on an earlier line, with its kind, such as substance or universal."
                        .into()
                }
            };
            let text = format!("{} is not declared yet.", name.text);
            self.messages.push(Message {
                why: Some(why),
                fix: similar.map(|similar| Fix::replace(self.source, name.span, similar)),
                ..self.message("R1", name.span, text)
            });
        }
        found
    }

    fn is_unlocated(&self, name: &Name) -> bool {
        self.names
            .get(name.text.as_str())
            .is_some_and(|d| d.unlocated)
    }

    /// R1 and R5: whether these are two declared things. R4 as well, if one is to be in the other.
    fn can_relate(&mut self, what: &Name, locus: &Name, places: bool) -> bool {
        if !self.is_declared(what) || !self.is_declared(locus) {
            return false;
        }
        let (rule, text, why, source) = if what.text == locus.text {
            let verb = if places { "reside in" } else { "be related to" };
            (
                "R5",
                format!("{} cannot {verb} itself.", what.text),
                "A relation joins two different things.".to_string(),
                "Text 7, p. 34",
            )
        } else if places && self.is_unlocated(what) {
            (
                "R4",
                format!("{} cannot reside in {}.", what.text, locus.text),
                format!(
                    "{} is unlocated, so it resides in nothing in particular.",
                    what.text
                ),
                "Text 1, p. 21",
            )
        } else {
            return true;
        };
        self.messages.push(Message {
            why: Some(why),
            source: Some(source.into()),
            pair: pair(what, locus, None).filter(|_| places),
            ..self.message(rule, what.span, text)
        });
        false
    }

    /// R2, R3, R8, R9 and R10: for a direct relation, whether `what` may reside in `locus` by this relation.
    fn relation_fits(&mut self, what: &Name, locus: &Name, stated: (Relation, Span)) -> bool {
        let (relation, span) = stated;
        let (kind, locus_kind) = (self.kind(what), self.kind(locus));
        let possible = possible(kind, locus_kind);
        let ordinary = matches!(
            relation,
            Relation::Inherence | Relation::Contact | Relation::SelfLinking
        );
        // The later relations have their own checks.
        if possible.contains(&relation) || !ordinary {
            return true;
        }
        if possible.is_empty() {
            self.universal_outside_an_individual(what, locus, Some(relation));
            return false;
        }
        let (a, b) = (kind_text(kind), kind_text(locus_kind));
        let (rule, why, source) = match (kind, relation) {
            _ if locus_kind == Kind::Time => (
                "R17",
                "Time is the locus of everything, by the temporal relation.".into(),
                "Text 18, p. 55",
            ),
            (Kind::Universal, _) | (Kind::Indivisible, _) => (
                if kind == Kind::Universal { "R2" } else { "R3" },
                format!(
                    "{} is {a}, and {a} resides only by {}.",
                    what.text,
                    relation_text(possible[0])
                ),
                "Text 5, p. 29",
            ),
            (_, Relation::Contact) => {
                let (name, kind) = if kind == Kind::Substance {
                    (locus, b)
                } else {
                    (what, a)
                };
                (
                    "R8",
                    format!(
                        "Contact joins only two substances, and {} is {kind}.",
                        name.text
                    ),
                    "Text 8, p. 36",
                )
            }
            (_, Relation::Inherence) => (
                "R9",
                format!(
                    "Inherence holds in five pairs only, such as a quality in a substance or a whole in its parts. This pair, {a} in {b}, is not one of them."
                ),
                "Text 8, pp. 35-36",
            ),
            _ => {
                let others: Vec<_> = possible.iter().map(|r| relation_text(*r)).collect();
                (
                    "R10",
                    format!(
                        "Self-linking holds only where contact and inherence are impossible. For {a} in {b}, {} is possible.",
                        others.join(" or ")
                    ),
                    "Text 8, p. 39",
                )
            }
        };
        let text = format!(
            "{} cannot reside in {} by {}.",
            what.text,
            locus.text,
            relation_text(relation)
        );
        let settled = settled(kind, locus_kind);
        let help = settled
            .or((kind == Kind::Substance && locus_kind == Kind::Substance)
                .then_some(Relation::Contact));
        self.messages.push(Message {
            why: Some(why),
            help: help.map(|r| format!("{} in {} by {}", what.text, locus.text, relation_word(r))),
            source: Some(source.into()),
            pair: pair(what, locus, Some(relation)),
            fix: settled.map(|r| Fix::replace(self.source, span, relation_word(r))),
            ..self.message(rule, span, text)
        });
        false
    }

    /// R9 for universals, which no relation can place outside an individual.
    fn universal_outside_an_individual(
        &mut self,
        what: &Name,
        locus: &Name,
        relation: Option<Relation>,
    ) {
        let text = format!("{} cannot reside in {}.", what.text, locus.text);
        let why = format!(
            "{} is a universal, and a universal resides in an individual. We take that to mean a substance, a quality or an action, and {} is {}.",
            what.text,
            locus.text,
            kind_text(self.kind(locus))
        );
        self.messages.push(Message {
            why: Some(why),
            source: Some("Text 8, p. 36".into()),
            pair: pair(what, locus, relation),
            ..self.message("R9", what.span, text)
        });
    }

    fn reside(&mut self, what: &Name, locus: &Name, stated: Option<(Relation, Span)>) {
        if !self.can_relate(what, locus, true) {
            return;
        }
        let (kind, locus_kind) = (self.kind(what), self.kind(locus));
        let fits = match stated {
            Some(stated) => self.relation_fits(what, locus, stated),
            None if possible(kind, locus_kind).is_empty() => {
                self.universal_outside_an_individual(what, locus, None);
                false
            }
            None => true,
        };
        // After a wrong relation, record the right one: one mistake, one message.
        let settled = settled(kind, locus_kind);
        if !fits && settled.is_none() {
            self.reported.push((what.text.clone(), locus.text.clone()));
            return;
        }
        let stated = stated.map(|(relation, _)| relation);
        if (kind, locus_kind, stated)
            == (Kind::Substance, Kind::Substance, Some(Relation::Inherence))
        {
            self.messages.push(Message {
                severity: Severity::Hint,
                why: Some("Between two substances, inherence holds only for a whole in its parts. If they only touch, write `by contact`.".into()),
                source: Some("Text 8, p. 36".into()),
                ..self.message("R9", what.span, format!("This says that {} is made of {}.", what.text, locus.text))
            });
        }
        self.residences.push(Residence {
            relation: settled.or(stated),
            filled_in: stated.is_none() && settled.is_some(),
            ..self.residence(what, locus, true)
        });
    }

    fn record(&mut self, what: &Name, locus: &Name, relation: Relation, places: bool) {
        self.residences.push(Residence {
            relation: Some(relation),
            ..self.residence(what, locus, places)
        });
    }

    fn residence(&self, what: &Name, locus: &Name, places: bool) -> Residence {
        Residence {
            what: what.text.clone(),
            locus: locus.text.clone(),
            places,
            line: line_column(self.source, what.span.start).0,
            names: (what.clone(), locus.clone()),
            ..Residence::default()
        }
    }

    /// A line that relates one thing to another.
    fn relate(
        &mut self,
        what: &Name,
        locus: &Name,
        relation: Option<(Relation, Span)>,
        places: bool,
        middle: &[Name],
    ) {
        let time = |n: &Name| self.kind_if_declared(n) == Some(Kind::Time);
        match relation {
            Some((Relation::Indirect, _)) if locus.group.is_empty() => {
                self.reside_through(what, locus, middle, places);
            }
            Some((Relation::Identity, span)) => self.identity_as_residence(what, locus, span),
            Some((r @ (Relation::Contentness | Relation::Containerness), span)) => {
                self.content(what, locus, places, (r, span));
            }
            _ if time(what) || time(locus) => self.in_time(what, locus, places, relation),
            Some((Relation::Temporal, _)) => self.contemporaries(what, locus, places),
            _ if !locus.group.is_empty() => self.saturate(what, locus, relation),
            Some((Relation::Saturation, _)) if places => self.saturate(what, locus, relation),
            Some(stated) if !places || stated.0 == Relation::Ownedness => {
                self.connect(what, locus, places, stated);
            }
            _ => self.reside(what, locus, relation),
        }
    }

    /// R17: anything can be in Time, and only by the temporal relation.
    fn in_time(
        &mut self,
        what: &Name,
        locus: &Name,
        places: bool,
        stated: Option<(Relation, Span)>,
    ) {
        if !self.can_relate(what, locus, false) {
            return;
        }
        // One time may be in another, as spring is in Time.
        let swapped = self.kind(what) == Kind::Time
            && (self.kind(locus) != Kind::Time || what.text == "time");
        let other = if swapped { locus } else { what };
        let right = !swapped && places;
        if !right || stated.is_some_and(|(r, _)| r != Relation::Temporal) {
            let time = if swapped { what } else { locus };
            let new = format!("{} in {} by temporal", other.text, time.text);
            let end = stated.map_or(locus.span.end, |(_, span)| span.end);
            let span = match stated {
                Some((_, span)) if right => span,
                _ => Span {
                    start: what.span.start,
                    end: locus.span.end,
                },
            };
            let whole = Span {
                start: what.span.start,
                end,
            };
            self.messages.push(Message {
                why: Some("Time is the locus of everything, by the temporal relation.".into()),
                help: Some(new.clone()),
                source: Some("Text 18, p. 55".into()),
                fix: other
                    .group
                    .is_empty()
                    .then(|| Fix::replace(self.source, whole, &new)),
                ..self.message(
                    "R17",
                    span,
                    format!("{} is related to Time in one way only.", other.text),
                )
            });
        }
        let time = if swapped { what } else { locus };
        self.record(other, time, Relation::Temporal, true);
        if let Some(last) = self.residences.last_mut() {
            last.filled_in = stated.is_none();
        }
    }

    /// R17: between other things, the temporal relation says that they are contemporaries.
    fn contemporaries(&mut self, what: &Name, locus: &Name, places: bool) {
        if !self.can_relate(what, locus, false) {
            return;
        }
        if places {
            let ends = Span {
                start: what.span.start,
                end: locus.span.end,
            };
            let new = format!("{} with {}", what.text, locus.text);
            self.messages.push(Message {
                severity: Severity::Hint,
                why: Some("By the temporal relation, one is not really in the other. `with` says so exactly.".into()),
                source: Some("Text 18, pp. 56-57".into()),
                fix: Some(Fix::replace(self.source, ends, &new)),
                ..self.message("R17", ends, format!("This says that {} and {} are contemporaries.", what.text, locus.text))
            });
        }
        self.record(what, locus, Relation::Temporal, false);
    }

    /// R15: saturation takes several loci, and nothing else does.
    fn is_shared(&mut self, what: &Name, locus: &Name, stated: Option<(Relation, Span)>) -> bool {
        let saturation = stated.filter(|(r, _)| *r == Relation::Saturation);
        let group = &locus.group;
        let repeated =
            (1..group.len()).find(|&i| group[..i].iter().any(|n| n.text == group[i].text));
        let mut message = match (saturation, repeated) {
            (None, _) => Message {
                why: Some("Every other relation joins one thing with one other. Write a line for each, or `by saturation` to mean all of them together.".into()),
                ..self.message("R15", locus.span, "Only saturation joins one thing to several.".into())
            },
            (_, Some(i)) => self.message("R15", group[i].span, format!("{} is listed more than once.", group[i].text)),
            (Some((_, span)), _) if group.is_empty() => {
                let settled = settled(self.kind(what), self.kind(locus));
                Message {
                    why: Some(format!("By saturation, {} is in several things together and in none of them alone. List them all, as in `pot1, pot2`.", what.text)),
                    fix: settled.map(|r| Fix::replace(self.source, span, relation_word(r))),
                    ..self.message("R15", span, format!("{} alone cannot have {} by saturation.", locus.text, what.text))
                }
            }
            _ => return true,
        };
        message.source = Some("Text 19, pp. 57-58".into());
        self.messages.push(message);
        false
    }

    /// R15 and R16: saturation, or several loci with some other relation.
    fn saturate(&mut self, what: &Name, locus: &Name, stated: Option<(Relation, Span)>) {
        let each = if locus.group.is_empty() {
            std::slice::from_ref(locus)
        } else {
            &locus.group
        };
        if each
            .iter()
            .filter(|l| !self.can_relate(what, l, true))
            .count()
            > 0
        {
            return;
        }
        let mut fits = self.is_shared(what, locus, stated);
        if fits {
            for l in each {
                fits &= self.is_in_each(what, l);
            }
        }
        if !fits {
            self.reported.push((what.text.clone(), locus.text.clone()));
            return;
        }
        self.record(what, locus, Relation::Saturation, true);
        if let Some(last) = self.residences.last_mut() {
            last.together = each.iter().map(|l| l.text.clone()).collect();
        }
    }

    /// R16: what is in several things together is also in each of them, by another relation.
    fn is_in_each(&mut self, what: &Name, locus: &Name) -> bool {
        let found = self.residences.iter().any(|r| {
            r.places && r.steps.is_empty() && r.what == what.text && r.locus == locus.text
        });
        if !found && !self.is_reported(what, locus) {
            let settled = settled(self.kind(what), self.kind(locus));
            let new = settled.map(|r| format!("{} in {}{}", what.text, locus.text, by(r, &[])));
            self.messages.push(Message {
                why: Some(
                    "To be in several things together, it must first be in each of them.".into(),
                ),
                help: new.clone(),
                source: Some("Text 19, p. 58".into()),
                pair: pair(what, locus, None),
                fix: new.map(|new| Fix {
                    line: line_column(self.source, what.span.start).0,
                    old: None,
                    new,
                }),
                ..self.message(
                    "R16",
                    locus.span,
                    format!(
                        "Nothing above says that {} resides in {} on its own.",
                        what.text, locus.text
                    ),
                )
            });
        }
        found
    }

    /// Relations stated with `with`, and ownedness however it is stated: R8, R12 and R13.
    fn connect(&mut self, what: &Name, locus: &Name, places: bool, stated: (Relation, Span)) {
        if !self.can_relate(what, locus, false) {
            return;
        }
        let (relation, span) = stated;
        let (kind, locus_kind) = (self.kind(what), self.kind(locus));
        let (rule, text, why, source) = match relation {
            Relation::Ownedness if places => (
                "R13",
                "Ownedness never places one thing in another.".to_string(),
                format!(
                    "It only connects {} with its owner, so write `with`.",
                    what.text
                ),
                "Text 16, p. 52",
            ),
            Relation::Inherence => (
                "R12",
                "Inherence always places one thing in another.".to_string(),
                "`with` only connects two things. Write `in` for inherence.".to_string(),
                "Text 15, p. 51",
            ),
            Relation::SelfLinking => (
                "R12",
                "Self-linking places one thing in another.".to_string(),
                "The book gives no case where it only connects. Write `in` for self-linking."
                    .to_string(),
                "Text 15, p. 50",
            ),
            Relation::Saturation => (
                "R12",
                "Saturation places one thing in several others.".to_string(),
                "`with` only connects two things. Write `in`, and list everything that has it."
                    .to_string(),
                "Text 19, p. 57",
            ),
            Relation::Contact if (kind, locus_kind) != (Kind::Substance, Kind::Substance) => {
                let (name, kind) = if kind == Kind::Substance {
                    (locus, locus_kind)
                } else {
                    (what, kind)
                };
                (
                    "R8",
                    format!(
                        "{} cannot be related to {} by contact.",
                        what.text, locus.text
                    ),
                    format!(
                        "Contact joins only two substances, and {} is {}.",
                        name.text,
                        kind_text(kind)
                    ),
                    "Text 8, p. 36",
                )
            }
            _ => return self.record(what, locus, relation, false),
        };
        // The nearest correct statement, if the kinds leave only one.
        let right = if relation == Relation::Ownedness {
            Some((relation, false))
        } else {
            let fits = possible(kind, locus_kind)
                .contains(&relation)
                .then_some(relation);
            fits.or(settled(kind, locus_kind))
                .filter(|_| !self.is_unlocated(what))
                .map(|r| (r, true))
        };
        let new = right.map(|(r, places)| {
            let word = if places { "in" } else { "with" };
            format!("{} {word} {}{}", what.text, locus.text, by(r, &[]))
        });
        let whole = Span {
            start: what.span.start,
            end: span.end,
        };
        self.messages.push(Message {
            why: Some(why),
            help: new.clone(),
            source: Some(source.into()),
            fix: new.map(|new| Fix::replace(self.source, whole, &new)),
            ..self.message(rule, span, text)
        });
        // One mistake, one message.
        match right {
            Some((r, places)) => self.record(what, locus, r, places),
            None => self.reported.push((what.text.clone(), locus.text.clone())),
        }
    }

    fn is_reported(&self, a: &Name, b: &Name) -> bool {
        let is = |x: &str, y: &str| self.reported.iter().any(|(w, l)| *w == x && *l == y);
        is(&a.text, &b.text) || is(&b.text, &a.text)
    }

    /// The direct relation the program states between two things, whichever resides.
    fn direct(&self, a: &Name, b: &Name) -> Option<&Residence> {
        let joins = |r: &Residence, x: &Name, y: &Name| r.what == x.text && r.locus == y.text;
        let all = || {
            self.residences
                .iter()
                .filter(|r| r.steps.is_empty() && (joins(r, a, b) || joins(r, b, a)))
        };
        // The same pair may be stated twice, and only once with its relation.
        all().find(|r| r.relation.is_some()).or(all().next())
    }

    /// The direct relations from `what` to `locus` by way of `middle`.
    fn steps(&self, what: &Name, locus: &Name, middle: &[Name]) -> Vec<Step> {
        if middle.is_empty() {
            return vec![];
        }
        let chain: Vec<_> = [what].into_iter().chain(middle).chain([locus]).collect();
        let step = |pair: &[&Name]| match self.direct(pair[0], pair[1]) {
            Some(r) => Step {
                what: r.what.clone(),
                locus: r.locus.clone(),
                relation: r.relation,
                places: r.places,
            },
            None => Step {
                what: pair[0].text.clone(),
                locus: pair[1].text.clone(),
                relation: None,
                places: true,
            },
        };
        chain.windows(2).map(step).collect()
    }

    fn reside_through(&mut self, what: &Name, locus: &Name, middle: &[Name], places: bool) {
        let messages = self.messages.len();
        let mut fits = self.can_relate(what, locus, places);
        for name in middle {
            fits &= self.is_declared(name);
        }
        if !fits || !self.chain_holds(what, locus, middle) {
            if self.messages.len() > messages {
                self.reported.push((what.text.clone(), locus.text.clone()));
            }
            return;
        }
        if places {
            let ends = Span {
                start: what.span.start,
                end: locus.span.end,
            };
            let new = format!("{} with {}", what.text, locus.text);
            self.messages.push(Message {
                severity: Severity::Hint,
                why: Some("Almost all indirect relations only connect two things. `with` says that, and `in` suggests that one contains the other.".into()),
                source: Some("Text 17, pp. 54-55".into()),
                fix: Some(Fix::replace(self.source, ends, &new)),
                ..self.message("R14", ends, format!("This says that {} is related to {}, and is not really in it.", what.text, locus.text))
            });
        }
        self.residences.push(Residence {
            relation: Some(Relation::Indirect),
            steps: self.steps(what, locus, middle),
            ..self.residence(what, locus, places)
        });
    }

    /// R11: an indirect relation is made of direct ones stated earlier.
    fn chain_holds(&mut self, what: &Name, locus: &Name, middle: &[Name]) -> bool {
        let chain: Vec<_> = [what].into_iter().chain(middle).chain([locus]).collect();
        let repeated =
            (1..chain.len()).find(|&i| chain[..i].iter().any(|n| n.text == chain[i].text));
        if let Some(i) = repeated {
            // Mark the name after `through`, which is the one to change.
            let name = chain[i.min(middle.len())];
            self.messages.push(Message {
                why: Some("An indirect relation joins more than two things, one after another. Name something else in between.".into()),
                source: Some("Text 12, p. 47".into()),
                ..self.message("R11", name.span, format!("{} appears more than once in this chain.", name.text))
            });
            return false;
        }
        let mut holds = true;
        for (i, step) in chain.windows(2).enumerate() {
            let (a, b) = (step[0], step[1]);
            let stated = self
                .direct(a, b)
                .map(|r| (r.relation, r.line, r.what == a.text));
            if matches!(stated, Some((Some(_), ..))) {
                continue;
            }
            holds = false;
            if self.is_reported(a, b) {
                continue;
            }
            // Which of the two resides: as stated, or else as their kinds allow.
            let resides = |x: &Name, y: &Name| {
                let unlocated = self.is_unlocated(x);
                let (x, y) = (self.kind(x), self.kind(y));
                let relation =
                    settled(x, y)
                        .or((x == Kind::Substance && y == Kind::Substance)
                            .then_some(Relation::Contact));
                relation.filter(|_| !unlocated)
            };
            let forward = stated.is_none_or(|(.., forward)| forward) && resides(a, b).is_some();
            let (x, y) = if forward || resides(b, a).is_none() {
                (a, b)
            } else {
                (b, a)
            };
            let line = resides(x, y).map(|r| format!("{} in {}{}", x.text, y.text, by(r, &[])));
            let (text, why) = match stated {
                Some((_, line, _)) => (
                    format!(
                        "Line {line} does not say by which relation {} resides in {}.",
                        x.text, y.text
                    ),
                    "An indirect relation is made of direct ones, so each of them must be known.",
                ),
                None => (
                    format!(
                        "Nothing above says how {} and {} are directly related.",
                        a.text, b.text
                    ),
                    "An indirect relation is made of direct ones, and this one is missing.",
                ),
            };
            let settled = settled(self.kind(x), self.kind(y)).is_some();
            let fix = line
                .clone()
                .filter(|_| settled && stated.is_none())
                .map(|new| Fix {
                    line: line_column(self.source, what.span.start).0,
                    old: None,
                    new,
                });
            // Mark the thing in between, on the side where the step is missing.
            let marked = if i < middle.len() { b } else { a };
            self.messages.push(Message {
                why: Some(why.into()),
                help: line,
                source: Some("Text 11, p. 43".into()),
                pair: stated.is_none().then(|| pair(x, y, None)).flatten(),
                fix,
                ..self.message("R11", marked.span, text)
            });
        }
        holds
    }

    /// The statement a cognition's relation rests on. One that places is preferred.
    fn find(
        &self,
        what: &Name,
        locus: &Name,
        relation: Relation,
        middle: &[Name],
    ) -> Option<&Residence> {
        let steps = self.steps(what, locus, middle);
        let joins = |r: &Residence, x: &Name, y: &Name| {
            // A group is the same in any order.
            let same = !y.group.is_empty()
                && r.together.len() == y.group.len()
                && y.group.iter().all(|n| r.together.contains(&n.text));
            r.what == x.text && (r.locus == y.text || same)
        };
        let all = || {
            self.residences.iter().filter(|r| {
                // Direct relations that only connect hold from either side.
                let either = !r.places
                    && r.steps.is_empty()
                    && !matches!(relation, Relation::Contentness | Relation::Containerness);
                r.relation == Some(relation)
                    && r.steps == steps
                    && (joins(r, what, locus) || either && joins(r, locus, what))
            })
        };
        all().find(|r| r.places).or(all().next())
    }

    /// R6: a relation that no earlier line states.
    fn not_stated(
        &mut self,
        what: &Name,
        locus: &Name,
        relation: Option<Relation>,
        middle: &[Name],
    ) {
        // A pair that was already reported gets no second message.
        if self.is_reported(what, locus) {
            return;
        }
        let (a, b) = (&what.text, &locus.text);
        let by = relation.map_or(String::new(), |r| by(r, middle));
        let spoken = by.replace('_', "-");
        let mut why = format!("Without that relation, {a} cannot qualify {b}.");
        let (text, help) = match relation {
            _ if what.absent_by.is_some() => (
                format!("{a} resides in {b}{spoken}"),
                self.denial(what, locus),
            ),
            Some(Relation::Identity) => (format!("{b} is {a}"), format!("{b} is {a}")),
            Some(Relation::Contentness | Relation::Containerness) => (
                format!("{a} and {b} are related{spoken}"),
                format!("{a} with {b}{by}"),
            ),
            Some(Relation::Temporal) if self.kind_if_declared(locus) != Some(Kind::Time) => (
                format!("{a} and {b} are contemporaries"),
                format!("{a} with {b}{by}"),
            ),
            Some(Relation::Indirect) => (
                format!("{a} is related to {b}{spoken}"),
                format!("{a} with {b}{by}"),
            ),
            Some(Relation::Ownedness) => {
                why += " The owned thing comes first.";
                (
                    format!("{a} and {b} are related{spoken}"),
                    format!("{b} with {a}{by}"),
                )
            }
            _ => (
                format!("{a} resides in {b}{spoken}"),
                format!("{a} in {b}{by}"),
            ),
        };
        // Which of the two owns the other is for the author to say.
        let fix = (relation != Some(Relation::Ownedness)).then(|| Fix {
            line: self.cognition_line,
            old: None,
            new: help.clone(),
        });
        self.messages.push(Message {
            why: Some(why),
            help: Some(help),
            source: Some("Text 7, p. 34".into()),
            pair: pair(what, locus, relation).filter(|p| {
                !matches!(
                    p.relation,
                    Some(
                        Relation::Indirect
                            | Relation::Ownedness
                            | Relation::Temporal
                            | Relation::Identity
                            | Relation::Contentness
                            | Relation::Containerness
                    )
                )
            }),
            fix,
            ..self.message("R6", what.span, format!("Nothing above says that {text}."))
        });
    }

    /// `x as y` needs y to reside in x, and not only to be connected with it.
    fn term(&mut self, term: &Term) -> bool {
        let mut valid = true;
        for known in &term.through {
            let through = &known.name;
            if !self.can_relate(through, &term.name, true) {
                valid = false;
                continue;
            }
            let stated = self
                .residences
                .iter()
                .any(|r| r.places && r.what == through.text && r.locus == term.name.text);
            if !stated {
                self.not_stated(through, &term.name, None, &[]);
            }
            valid &= stated && self.term(known);
        }
        valid
    }

    fn cognition(&mut self, thought: &Thought) -> Judgement {
        let (qualificand, qualifier) = (&thought.qualificand, &thought.sides[0]);
        let (stated, middle) = (
            (thought.relation, thought.relation_span),
            &thought.middle[..],
        );
        let (what, locus) = (&qualifier.name, &qualificand.name);
        let relation = stated.0;
        let timeless = self.kind_if_declared(locus) != Some(Kind::Time);
        let connects = matches!(
            relation,
            Relation::Indirect
                | Relation::Ownedness
                | Relation::Identity
                | Relation::Contentness
                | Relation::Containerness
        ) || relation == Relation::Temporal && timeless;
        let mut judgement = Judgement {
            places: !connects,
            steps: self.steps(what, locus, middle),
            ..Judgement::default()
        };
        if middle.iter().filter(|n| !self.is_declared(n)).count() > 0 {
            return judgement;
        }
        let Some(found) = self.find(what, locus, relation, middle) else {
            let shared = relation == Relation::Saturation || !locus.group.is_empty();
            let in_time = relation == Relation::Temporal;
            if self.can_relate(what, locus, !connects && !in_time)
                && (connects
                    || in_time
                    || if shared {
                        self.is_shared(what, locus, Some(stated))
                    } else {
                        self.relation_fits(what, locus, stated)
                    })
            {
                self.not_stated(what, locus, Some(relation), middle);
            }
            return judgement;
        };
        judgement.places = found.places;
        judgement.owner = (relation == Relation::Ownedness).then(|| found.locus.clone());
        judgement.valid = [self.term(qualificand), self.term(qualifier)] == [true, true];

        let kind = self.kind(what);
        // An absence already says what it is known through: the thing that is absent.
        let known = matches!(
            kind,
            Kind::Universal | Kind::Indivisible | Kind::Absence | Kind::Similarity
        );
        if qualifier.through.is_empty() && !known {
            let known = self
                .residences
                .iter()
                .find(|r| r.places && r.steps.is_empty() && r.locus == what.text);
            let term = known.map(|r| format!("{} as {}", what.text, r.what));
            let text = format!(
                "{} needs a qualifier of its own, given after `as`.",
                what.text
            );
            self.messages.push(Message {
                severity: Severity::Hint,
                why: Some(
                    "Only an unmentioned universal or indivisible property is known without one."
                        .into(),
                ),
                help: term.as_ref().map(|term| format!("qualifier: {term}")),
                source: Some("Text 6, p. 31".into()),
                fix: term.map(|term| Fix::replace(self.source, what.span, &term)),
                ..self.message("R7", what.span, text)
            });
        }
        judgement
    }
}
