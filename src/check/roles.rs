//! Relational properties (*sāpekṣa-dharma*) and what delimits them: Texts 23-31 and 38-42.
//!
//! A relational property comes to a thing only through something else, so it is delimited by
//! the thing's own property, and by the relation in which the thing stands (Texts 40 and 41).
use super::{Checker, Residence, relation_text, settled};
use crate::ast::{Kind, Name, Property, Relation, Sided, Term, Thought};
use crate::parse::to_denied;
use serde::Serialize;

/// Something that delimits, such as potness.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Delimitor {
    pub name: String,
    /// The relation by which it is in the thing, where that is known.
    pub relation: Option<Relation>,
    /// What delimits its own delimitorness. Empty when nothing does (Text 39).
    pub delimited_by: Vec<Delimitor>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Role {
    pub property: Property,
    /// The thing it is in.
    pub bearer: String,
    pub delimitors: Vec<Delimitor>,
    /// The delimiting relation. Properties on the side of the locus have none (Text 40).
    pub relation: Option<Relation>,
    /// The part, time or region that delimits it (Text 34).
    pub at: Option<String>,
    /// False for a qualifier that is already known, and for what it qualifies (Text 51).
    pub main: bool,
    /// Positions in the same list. Such properties describe each other (Text 31).
    pub described_by: Vec<usize>,
}

/// An absence, inference, causation or awareness, taken apart.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Structure {
    pub kind: &'static str,
    pub label: String,
    pub valid: bool,
    pub roles: Vec<Role>,
    pub description: String,
    pub line: usize,
}

fn delimitor(name: String) -> Delimitor {
    Delimitor {
        name,
        relation: None,
        delimited_by: vec![],
    }
}

/// `CounterPositiveness` as "counter-positiveness".
fn property_text(property: Property) -> String {
    let mut text = String::new();
    for c in format!("{property:?}").chars() {
        if c.is_uppercase() && !text.is_empty() {
            text.push('-');
        }
        text.extend(c.to_lowercase());
    }
    text
}

fn list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [start @ .., last] => format!("{} and {last}", start.join(", ")),
    }
}

/// How a delimitor is itself delimited, for those that are (Text 39).
fn delimitorness(d: &Delimitor, sentences: &mut Vec<String>) {
    if d.delimited_by.is_empty() {
        return;
    }
    let by = |d: &Delimitor| {
        let mut by: Vec<_> = d
            .delimited_by
            .iter()
            .map(|d| format!("by {}", d.name))
            .collect();
        by.extend(relation(d.relation));
        list(&by)
    };
    sentences.push(format!(
        "The delimitorness in {} is delimited {}.",
        d.name,
        by(d)
    ));
    for inner in &d.delimited_by {
        if inner.delimited_by.is_empty() && inner.relation.is_some() {
            sentences.push(format!(
                "The delimitorness in {} is delimited {} alone.",
                inner.name,
                by(inner)
            ));
        }
        delimitorness(inner, sentences);
    }
}

fn relation(relation: Option<Relation>) -> Option<String> {
    relation.map(|r| format!("by the relation of {}", relation_text(r)))
}

fn together(names: &[String]) -> String {
    format!(
        "Delimitorness is in {} together by saturation.",
        list(names)
    )
}

/// The roles in sentences, one for each.
pub(crate) fn explain(roles: &[Role]) -> String {
    let mut sentences = vec![];
    for r in roles {
        let mut by: Vec<_> = r
            .delimitors
            .iter()
            .map(|d| format!("by {}", d.name))
            .collect();
        by.extend(r.at.iter().map(|at| format!("by {at}")));
        by.extend(relation(r.relation));
        let delimited = if by.is_empty() {
            "is undelimited".to_string()
        } else {
            format!("is delimited {}", list(&by))
        };
        let describers: Vec<_> = r
            .described_by
            .iter()
            .map(|&i| {
                format!(
                    "the {} in {}",
                    property_text(roles[i].property),
                    roles[i].bearer
                )
            })
            .collect();
        let described = if describers.is_empty() {
            String::new()
        } else {
            format!(", and is described by {}", list(&describers))
        };
        sentences.push(format!(
            "The {} in {} {delimited}{described}.",
            property_text(r.property),
            r.bearer
        ));
        if r.delimitors.len() > 1 {
            let names: Vec<_> = r.delimitors.iter().map(|d| d.name.clone()).collect();
            sentences.push(together(&names));
        }
        for d in &r.delimitors {
            delimitorness(d, &mut sentences);
        }
    }
    sentences.dedup();
    sentences.join(" ")
}

impl Checker<'_> {
    /// The relation by which one thing is in another, if it is stated or settled.
    fn placed_by(&self, what: &Name, locus: &Name) -> Option<Relation> {
        self.residences
            .iter()
            .find(|r| {
                r.places && r.relation.is_some() && r.what == what.text && r.locus == locus.text
            })
            .map_or_else(
                || settled(self.kind(what), self.kind(locus)),
                |r| r.relation,
            )
    }

    /// What delimits the relational properties of a thing: the qualifiers the program gives
    /// it, or else its own universal, or else the word with -ness added (Texts 29 and 30).
    pub(crate) fn delimitors(&self, name: &Name, through: &[Term]) -> Vec<Delimitor> {
        if !name.group.is_empty() {
            let both = if name.group.len() == 2 { "both" } else { "all" };
            return vec![delimitor(format!("{both}-ness"))];
        }
        if !through.is_empty() {
            let known = |t: &Term| Delimitor {
                name: t.name.text.clone(),
                relation: self.placed_by(&t.name, name),
                delimited_by: self.delimitors(&t.name, &t.through),
            };
            return through.iter().map(known).collect();
        }
        match self.kind(name) {
            // Nothing qualifies these unless the program says so (Texts 6 and 39).
            Kind::Universal | Kind::Indivisible | Kind::Relational => return vec![],
            Kind::Absence => {
                return vec![delimitor(name.text.replacen("absence", "absence-hood", 1))];
            }
            Kind::Similarity => {
                return vec![delimitor(name.text.replacen(
                    "similarity",
                    "similarity-hood",
                    1,
                ))];
            }
            _ => {}
        }
        let kind = |r: &Residence| self.names.get(r.what.as_str()).map(|d| d.kind);
        let own: Vec<_> = self
            .residences
            .iter()
            .filter(|r| {
                r.places
                    && r.locus == name.text
                    && matches!(
                        kind(r),
                        Some(Kind::Universal | Kind::Indivisible | Kind::Divisible)
                    )
            })
            .collect();
        // ponytail: with several universals, the one spelled like the thing (manhood in man)
        // is taken as its own. `as` overrides it.
        let start: String = name.text.chars().take(3).collect();
        let like = own.iter().find(|r| r.what.starts_with(&start));
        let universal = own.iter().find(|r| kind(r) == Some(Kind::Universal));
        match like.or(universal).or(own.first()) {
            // A divisible one has a delimitor of its own (Text 42).
            Some(r) => vec![Delimitor {
                relation: r.relation,
                delimited_by: self.delimitors(&r.names.0, &[]),
                ..delimitor(r.what.clone())
            }],
            None => vec![delimitor(format!("{}-ness", name.text))],
        }
    }

    fn role(
        &self,
        property: Property,
        name: &Name,
        through: &[Term],
        relation: Option<Relation>,
        described_by: Vec<usize>,
    ) -> Role {
        Role {
            property,
            bearer: name.text.clone(),
            delimitors: self.delimitors(name, through),
            relation,
            at: None,
            main: true,
            described_by,
        }
    }

    /// The pair of properties that a stated relation brings with it.
    pub(crate) fn residence_roles(&self, r: &Residence) -> Vec<Role> {
        use Property::*;
        let (what, locus) = (&r.names.0, &r.names.1);
        let pair = |a, b| {
            vec![
                self.role(a, what, &[], r.relation, vec![1]),
                self.role(b, locus, &[], None, vec![0]),
            ]
        };
        let mut roles = if let Some(of) = &what.absence_of {
            vec![
                self.role(
                    CounterPositiveness,
                    of,
                    &what.absent_as,
                    what.absent_by,
                    vec![1],
                ),
                self.role(BaseRelatumness, locus, &[], None, vec![0]),
            ]
        } else if let Some(to) = &what.similar_to {
            vec![
                self.role(CounterRelatumness, to, &[], None, vec![1]),
                self.role(BaseRelatumness, locus, &[], None, vec![0]),
            ]
        } else if let Some(Relation::Contentness | Relation::Containerness) = r.relation {
            let (content, container) = if r.relation == Some(Relation::Containerness) {
                (what, locus)
            } else {
                (locus, what)
            };
            vec![
                self.role(Contentness, content, &[], None, vec![1]),
                self.role(Containerness, container, &[], None, vec![0]),
            ]
        } else if r.places {
            pair(Locatedness, Locusness)
        } else {
            pair(CounterRelatumness, BaseRelatumness)
        };
        roles[0].at.clone_from(&r.at);
        roles
    }

    /// The sides of a doubt: each qualifier with its absence (Text 52). A plain cognition
    /// has only its qualifier.
    pub(crate) fn aspects(thought: &Thought) -> Vec<Term> {
        if thought.sides.len() < 2 {
            return thought.sides.clone();
        }
        let mut aspects: Vec<Term> = vec![];
        for side in &thought.sides {
            let positive = match &side.name.absence_of {
                Some(of) => Term {
                    name: (**of).clone(),
                    through: side.name.absent_as.clone(),
                },
                None => side.clone(),
            };
            if aspects.iter().any(|a| a.name.text == positive.name.text) {
                continue;
            }
            let span = positive.name.span;
            let absence = Term {
                name: to_denied(positive.clone(), None, span),
                through: vec![],
            };
            aspects.extend([positive, absence]);
        }
        aspects
    }

    pub(crate) fn thought_roles(&self, thought: &Thought) -> Vec<Role> {
        use Property::*;
        let main = &thought.qualificand;
        if thought.sides.len() > 1 {
            // One qualificandness, described by every side.
            let aspects = Self::aspects(thought);
            let described = (1..=aspects.len()).collect();
            let mut roles =
                vec![self.role(Qualificandness, &main.name, &main.through, None, described)];
            for side in &aspects {
                let relation = if side.name.absence_of.is_some() {
                    Relation::SelfLinking
                } else {
                    thought.relation
                };
                roles.push(self.role(
                    Qualifierness,
                    &side.name,
                    &side.through,
                    Some(relation),
                    vec![0],
                ));
            }
            return roles;
        }
        let qualifier = &thought.sides[0];
        let mut roles = vec![
            self.role(
                Qualifierness,
                &qualifier.name,
                &qualifier.through,
                Some(thought.relation),
                vec![1],
            ),
            self.role(Qualificandness, &main.name, &main.through, None, vec![0]),
        ];
        // What is already known about the qualificand is not the main qualifier (Text 51).
        for known in &main.through {
            if matches!(self.kind(&known.name), Kind::Universal | Kind::Indivisible) {
                continue;
            }
            let i = roles.len();
            let relation = self.placed_by(&known.name, &main.name);
            let pair = [
                self.role(
                    Qualifierness,
                    &known.name,
                    &known.through,
                    relation,
                    vec![i + 1],
                ),
                self.role(Qualificandness, &main.name, &[], None, vec![i]),
            ];
            roles.extend(pair.map(|role| Role {
                main: false,
                ..role
            }));
        }
        roles
    }

    pub(crate) fn absence(&self, r: &Residence) -> Structure {
        let (absence, locus) = (&r.names.0, &r.locus);
        let label = if absence.absent_by == Some(Relation::Identity) {
            let of = absence.absence_of.as_ref().map_or("", |of| &of.text);
            format!("{locus} is not {of}")
        } else {
            let at =
                r.at.as_ref()
                    .map_or(String::new(), |at| format!(" at {at}"));
            let absent = absence.text.replacen("absence of", "no", 1);
            let (thing, relation) = absent.rsplit_once(" by ").unwrap_or((&absent, ""));
            format!("{thing} in {locus} by {relation}{at}")
        };
        let kind = if absence.absent_by == Some(Relation::Identity) {
            "mutual absence, which is difference"
        } else {
            "relational absence"
        };
        let mut description = format!(
            "A {kind}. {} Both are described by the absence.",
            explain(&r.roles)
        );
        let twice = absence
            .absence_of
            .as_ref()
            .and_then(|of| of.absence_of.as_ref());
        if let Some(thing) = twice {
            description += &format!(
                " An absence of an absence is the same as {}, though not everyone accepts this (Text 32).",
                thing.text
            );
        }
        Structure {
            kind: "absence",
            label,
            valid: true,
            roles: r.roles.clone(),
            description,
            line: r.line,
        }
    }

    pub(crate) fn inference_roles(
        &self,
        subject: &Term,
        probandum: (&Term, Relation),
        reason: (&Term, Relation),
    ) -> Vec<Role> {
        use Property::*;
        let role = |property, (term, relation): (&Term, Relation), by| {
            self.role(
                property,
                &term.name,
                &term.through,
                Some(relation),
                vec![by],
            )
        };
        vec![
            role(Probandumness, probandum, 1),
            role(Probansness, reason, 0),
            self.role(Subjectness, &subject.name, &subject.through, None, vec![]),
        ]
    }

    pub(crate) fn causation_roles(&self, causes: &[Sided], effect: &Sided) -> Vec<Role> {
        use Property::*;
        let role = |property, side: &Sided, by| {
            self.role(property, &side.term.name, &side.term.through, side.by, by)
        };
        let mut roles = vec![role(Effectness, effect, (1..=causes.len()).collect())];
        roles.extend(causes.iter().map(|cause| role(Causeness, cause, vec![0])));
        roles
    }

    /// Delimitorness is in the delimitors of all the causes together (Text 20).
    pub(crate) fn causation_text(roles: &[Role]) -> String {
        let names: Vec<_> = roles[1..]
            .iter()
            .flat_map(|r| r.delimitors.iter().map(|d| d.name.clone()))
            .collect();
        let shared = if roles.len() > 2 {
            format!(" {}", together(&names))
        } else {
            String::new()
        };
        format!("A causation. {}{shared}", explain(roles))
    }
}
