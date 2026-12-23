//! The rules of Texts 21 to 53, R18 to R30.
use super::*;
use crate::ast::{Property, Scope, Sided};

/// Where a term ends, with everything after its `as`.
fn term_end(term: &Term) -> usize {
    term.through
        .last()
        .map_or(term.name.span.end, |t| term_end(t).max(t.name.span.end))
}

/// Two limits leave room for each other only when both are given and differ.
fn overlap(a: Option<&String>, b: Option<&String>) -> bool {
    a.is_none() || b.is_none() || a == b
}

impl<'a> Checker<'a> {
    /// `substance tree has branch`: a whole is in its parts by inherence (Text 8).
    pub(super) fn has_parts(&mut self, whole: &Name, parts: &[Name]) {
        for part in parts {
            if self.kind(part) == Kind::Substance {
                self.record(whole, part, Relation::Inherence, true);
                continue;
            }
            let why = format!(
                "{} is {}. In this language only a substance can be a whole or a part.",
                part.text,
                kind_text(self.kind(part))
            );
            let text = format!("{} cannot be a part of {}.", part.text, whole.text);
            self.messages.push(Message {
                why: Some(why),
                source: Some("Text 8, p. 36".into()),
                ..self.message("R9", part.span, text)
            });
        }
    }

    fn is_contentful(&self, name: &Name) -> bool {
        let declared = self.names.get(name.text.as_str());
        declared.is_some_and(|d| d.contentful)
    }

    /// R18: contentness and containerness join a desire or cognition with its content.
    pub(super) fn content(
        &mut self,
        what: &Name,
        locus: &Name,
        places: bool,
        stated: (Relation, Span),
    ) {
        if !self.can_relate(what, locus, false) {
            return;
        }
        let (relation, span) = stated;
        // The relation is the property of the thing it ends in (p. 62).
        let mut right = vec![];
        if self.is_contentful(what) {
            right.push(Relation::Contentness);
        }
        if self.is_contentful(locus) {
            right.push(Relation::Containerness);
        }
        if right.contains(&relation) && !places {
            return self.record(what, locus, relation, false);
        }
        let source = Some("Text 21, pp. 61-64".into());
        let Some(&other) = right.first() else {
            self.messages.push(Message {
                why: Some("Only things such as knowledge and desire have a content. Declare them with `contentful`, as in `contentful desire`.".into()),
                source,
                ..self.message("R18", what.span, format!("Neither {} nor {} has a content.", what.text, locus.text))
            });
            self.reported.push((what.text.clone(), locus.text.clone()));
            return;
        };
        let new = if right.contains(&relation) {
            relation
        } else {
            other
        };
        let line = format!(
            "{} with {} by {}",
            what.text,
            locus.text,
            relation_word(new)
        );
        let (text, why) = if new == relation {
            (
                format!("{} is not really in {}.", what.text, locus.text),
                "Contentness and containerness only connect two things, so write `with`.".into(),
            )
        } else {
            (
                format!(
                    "{} is not related to {} by {}.",
                    what.text,
                    locus.text,
                    relation_word(relation)
                ),
                format!(
                    "The relation is named after what is in the thing it ends in. {} has {}.",
                    locus.text,
                    relation_word(new)
                ),
            )
        };
        let whole = Span {
            start: what.span.start,
            end: span.end,
        };
        self.messages.push(Message {
            why: Some(why),
            help: Some(line.clone()),
            source,
            fix: Some(Fix::replace(self.source, whole, &line)),
            ..self.message("R18", span, text)
        });
        self.record(what, locus, new, false);
    }

    /// R18: a desire is always a desire of something.
    pub(super) fn contentless(&mut self, statements: &[Statement]) {
        for statement in statements {
            let Statement::Declare {
                contentful: true,
                names,
                ..
            } = statement
            else {
                continue;
            };
            for name in names {
                let has_content = |r: &Residence| match r.relation {
                    Some(Relation::Contentness) => r.what == name.text,
                    Some(Relation::Containerness) => r.locus == name.text,
                    _ => false,
                };
                let said = |(a, b): &(String, String)| *a == name.text || *b == name.text;
                if self.residences.iter().any(has_content) || self.reported.iter().any(said) {
                    continue;
                }
                self.messages.push(Message {
                    severity: Severity::Hint,
                    why: Some(format!("Knowledge and desire are always of something. Say what, as in `pot with {} by containerness`.", name.text)),
                    source: Some("Text 21, p. 63".into()),
                    ..self.message("R18", name.span, format!("Nothing says what {} is of.", name.text))
                });
            }
        }
    }

    /// R19: if a berry is in a vessel, the vessel is not in the berry by the same relation.
    pub(super) fn one_direction(&mut self, before: usize, what: &Name, locus: &Name, span: Span) {
        let Some(new) = self.residences.get(before) else {
            return;
        };
        let relation = new.relation;
        let opposite = self.residences[..before].iter().find(|r| {
            new.places
                && r.places
                && r.relation.is_some()
                && r.relation == relation
                && r.steps.is_empty()
                && r.what == new.locus
                && r.locus == new.what
        });
        let Some(line) = opposite.map(|r| r.line) else {
            return;
        };
        self.residences.truncate(before);
        let connects = relation == Some(Relation::Contact);
        let new = connects.then(|| format!("{} with {} by contact", what.text, locus.text));
        self.messages.push(Message {
            why: Some("A relation has a direction. By one relation, only the thing it starts from is in the other.".into()),
            help: new.clone(),
            source: Some("Text 22, pp. 64-65".into()),
            pair: pair(what, locus, relation),
            fix: new.map(|new| Fix::replace(self.source, span, &new)),
            ..self.message("R19", what.span, format!("{} cannot also be in {}, because line {line} puts {} in {}.", what.text, locus.text, locus.text, what.text))
        });
    }

    /// R22: `at` names what limits a partial residence: a part, a time or a place.
    pub(super) fn limit(&mut self, before: usize, what: &Name, locus: &Name, at: &Name) {
        if !self.is_declared(at) {
            return;
        }
        let Some(r) = self.residences.get(before) else {
            return;
        };
        let (placed, at_kind) = (r.places && r.steps.is_empty(), self.kind(at));
        let is_part = self.residences.iter().any(|r| {
            r.what == locus.text && r.locus == at.text && r.relation == Some(Relation::Inherence)
        });
        let (text, why) = if !placed {
            (
                "`at` limits only how one thing is in another.".to_string(),
                "These two things are only connected.".to_string(),
            )
        } else if self.kind(what) == Kind::Universal {
            (
                format!("{} is in the whole of {}.", what.text, locus.text),
                "A universal is never in a part of its locus only, so leave out `at`.".into(),
            )
        } else if self.kind(locus) == Kind::Time && at_kind == Kind::Time {
            (
                format!("{} cannot limit what is in {}.", at.text, locus.text),
                "What is in a time is limited by a place. What is in a place is limited by a time."
                    .into(),
            )
        } else if self.kind(locus) != Kind::Time && at_kind != Kind::Time && !is_part {
            (
                format!(
                    "Nothing above says that {} is a part of {}.",
                    at.text, locus.text
                ),
                format!(
                    "After `at`, name a part of {}, or a time. State parts as in `substance {} has {}`.",
                    locus.text, locus.text, at.text
                ),
            )
        } else {
            self.residences[before].at = Some(at.text.clone());
            return;
        };
        let source = if self.kind(what) == Kind::Universal {
            "Text 33, pp. 98-99"
        } else {
            "Text 34, pp. 99-102"
        };
        self.messages.push(Message {
            why: Some(why),
            source: Some(source.into()),
            ..self.message("R22", at.span, text)
        });
        // One mistake, one message: say nothing more about a line that is already wrong.
        self.contradicted.push(before);
        self.invalid.push(before);
    }

    /// `no pot in ground by contact`, as the program writes it.
    pub(super) fn denial(&self, absence: &Name, locus: &Name) -> String {
        let absent = Term {
            name: absence.absence_of.as_deref().cloned().unwrap_or_default(),
            through: absence.absent_as.clone(),
        };
        let relation = absence.absent_by.unwrap_or(Relation::SelfLinking);
        if relation == Relation::Identity {
            format!("{} is not {}", locus.text, absent.name.text)
        } else {
            let relation = relation_word(relation);
            format!("no {} in {} by {relation}", term_text(&absent), locus.text)
        }
    }

    /// Texts 25-28: the absence is in the locus. Rules R23 and R24.
    pub(super) fn deny(&mut self, absence: &Name, locus: &Name, limited: bool, span: Span) {
        if !self.is_declared(absence) || !self.is_declared(locus) {
            return;
        }
        let relation = absence.absent_by.unwrap_or(Relation::SelfLinking);
        let word = Span {
            start: span.end - relation_word(relation).len(),
            end: span.end,
        };
        if relation == Relation::Identity {
            let new = self.denial(absence, locus);
            self.messages.push(Message {
                why: Some(
                    "Identity is not a way of being in something. To deny it, write `is not`."
                        .into(),
                ),
                help: Some(new.clone()),
                source: Some("Text 37, pp. 107-108".into()),
                fix: Some(Fix::replace(self.source, span, &new)),
                ..self.message(
                    "R24",
                    word,
                    "Identity never places one thing in another.".into(),
                )
            });
        } else if relation == Relation::Temporal && !limited {
            self.messages.push(Message {
                why: Some("By the temporal relation, everything is everywhere. Name the relation you mean to deny, such as contact.".into()),
                source: Some("Text 28, pp. 86-87".into()),
                ..self.message("R23", word, "Nothing is absent by the temporal relation.".into())
            });
            self.reported
                .push((absence.text.clone(), locus.text.clone()));
            return;
        }
        let relation = settled(Kind::Absence, self.kind(locus)).unwrap_or(Relation::SelfLinking);
        self.record(absence, locus, relation, true);
    }

    /// R24: identity, and difference, which is its absence (Texts 36 and 37).
    pub(super) fn is(&mut self, what: &Name, other: &Name, not: bool, span: Span) {
        if !self.is_declared(what) || !self.is_declared(other) {
            return;
        }
        if not {
            if what.text == other.text {
                self.messages.push(Message {
                    why: Some(
                        "Everything is identical with itself and different from everything else."
                            .into(),
                    ),
                    source: Some("Text 37, pp. 107-108".into()),
                    ..self.message(
                        "R24",
                        span,
                        format!("{} cannot differ from itself.", what.text),
                    )
                });
                return;
            }
            let absent = Term {
                name: other.clone(),
                through: vec![],
            };
            let absence = crate::parse::to_denied(absent, Some(Relation::Identity), other.span);
            let kind = self.kind(what);
            let relation = settled(Kind::Absence, kind).unwrap_or(Relation::SelfLinking);
            self.record(&absence, what, relation, true);
            // The statement starts with the locus of the difference.
            return;
        }
        let (a, b) = (self.kind(what), self.kind(other));
        if a == b {
            return self.record(other, what, Relation::Identity, false);
        }
        let new = settled(b, a)
            .map(|r| format!("{} in {}{}", other.text, what.text, by(r, &[])))
            .or(settled(a, b).map(|r| format!("{} in {}{}", what.text, other.text, by(r, &[]))));
        self.messages.push(Message {
            why: Some(format!(
                "Identity joins a thing with itself. {} is {} and {} is {}.",
                what.text,
                kind_text(a),
                other.text,
                kind_text(b)
            )),
            help: new.clone(),
            source: Some("Text 36, pp. 105-106".into()),
            fix: new.map(|new| Fix::replace(self.source, span, &new)),
            ..self.message(
                "R24",
                span,
                format!("{} and {} cannot be one thing.", what.text, other.text),
            )
        });
        self.reported.push((what.text.clone(), other.text.clone()));
    }

    /// R24, for `pot in cloth by identity`.
    pub(super) fn identity_as_residence(&mut self, what: &Name, locus: &Name, span: Span) {
        if !self.is_declared(what) || !self.is_declared(locus) {
            return;
        }
        let new = format!("{} is {}", what.text, locus.text);
        let whole = Span {
            start: what.span.start,
            end: span.end,
        };
        self.messages.push(Message {
            why: Some("By identity, the two are one and the same. Write `is`.".into()),
            help: Some(new.clone()),
            source: Some("Text 36, pp. 105-106".into()),
            fix: Some(Fix::replace(self.source, whole, &new)),
            ..self.message(
                "R24",
                span,
                "Identity never places one thing in another.".into(),
            )
        });
        self.record(locus, what, Relation::Identity, false);
    }

    /// The statement, if any, that puts `what` in `locus` by this relation.
    fn present(&self, what: &Name, locus: &str, relation: Relation) -> Vec<&Residence> {
        self.residences
            .iter()
            .enumerate()
            .filter(|(i, r)| {
                let same = r.what == what.text && r.locus == locus;
                let either =
                    relation == Relation::Identity && r.what == locus && r.locus == what.text;
                r.relation == Some(relation)
                    && r.steps.is_empty()
                    && (same || either)
                    && !self.contradicted.contains(i)
            })
            .map(|(_, r)| r)
            .collect()
    }

    /// R21: where the absence of a thing is, by the same relation and in the same form,
    /// the thing is not (Text 25), unless both are partial (Texts 33-35).
    pub(super) fn contradictions(&mut self, span: Span) {
        let here = line_column(self.source, span.start).0;
        for i in 0..self.residences.len() {
            let r = &self.residences[i];
            let absence = &r.names.0;
            let (Some(of), Some(relation)) = (&absence.absence_of, absence.absent_by) else {
                continue;
            };
            if self.contradicted.contains(&i) {
                continue;
            }
            let things = if of.group.is_empty() {
                std::slice::from_ref(&**of)
            } else {
                &of.group[..]
            };
            // A blue cloth is there only if the cloth there is blue.
            let formed = absence.absent_as.iter().all(|t| {
                let found = |r: &Residence| {
                    r.places && r.what == t.name.text && things.iter().any(|x| x.text == r.locus)
                };
                self.residences.iter().any(found)
            });
            let present: Option<Vec<_>> = things
                .iter()
                .map(|x| {
                    let all = self.present(x, &r.locus, relation);
                    all.into_iter()
                        .find(|p| overlap(p.at.as_ref(), r.at.as_ref()))
                })
                .collect();
            let Some(present) = present.filter(|_| formed) else {
                continue;
            };
            // Only one of the two says where it holds.
            let partial = present.iter().any(|p| p.at.is_some() != r.at.is_some());
            let lines = present.iter().map(|p| p.line).chain([r.line]);
            let line = lines.filter(|l| *l != here).max().unwrap_or(r.line);
            let absent = term_text(&Term {
                name: (**of).clone(),
                through: absence.absent_as.clone(),
            });
            let (text, why, source) = if relation == Relation::Identity {
                (
                    format!("{} cannot both be {absent} and differ from it.", r.locus),
                    format!("Line {line} says the opposite."),
                    "Text 37, pp. 107-108",
                )
            } else if partial {
                (
                    format!("Say where in {} this holds.", r.locus),
                    format!(
                        "Line {line} speaks of the same two things. A thing and its absence can share a locus only if `at` limits each of them."
                    ),
                    "Text 34, pp. 99-102",
                )
            } else {
                (
                    format!(
                        "{absent} cannot be both in {} and absent from it by {}.",
                        r.locus,
                        relation_text(relation)
                    ),
                    format!(
                        "Line {line} says the opposite. Another relation, another form, or a different part or time after `at` would make both true."
                    ),
                    if absence.absent_as.is_empty() {
                        "Text 25, pp. 72-73"
                    } else {
                        "Text 26, pp. 75-77"
                    },
                )
            };
            let severity = if partial {
                Severity::Hint
            } else {
                Severity::Error
            };
            let message = Message {
                severity,
                why: Some(why),
                source: Some(source.into()),
                ..self.message("R21", span, text)
            };
            self.messages.push(message);
            self.contradicted.push(i);
            if !partial {
                self.invalid.push(i);
            }
        }
    }

    /// A cognition of any kind.
    pub(super) fn think(&mut self, thought: &Thought) -> Judgement {
        let qualifier = &thought.sides[0];
        let mut judgement = if thought.relation == Relation::None {
            self.unrelated(thought)
        } else if thought.sides.len() > 1 {
            self.doubt(thought)
        } else if qualifier.name.described.is_some() {
            self.described(thought)
        } else {
            self.cognition(thought)
        };
        judgement.valid &= self.arises(thought) && self.stronger(thought);
        if thought.scope == Some(Scope::Every) && judgement.valid {
            judgement.valid = self.every(thought);
        }
        let mut known = thought.qualificand.through.iter();
        let repeated = known.find(|t| t.name.text == qualifier.name.text);
        if let Some(t) = repeated.filter(|_| thought.relation != Relation::None) {
            let (a, b) = (&t.name.text, &thought.qualificand.name.text);
            self.messages.push(Message {
                severity: Severity::Hint,
                why: Some("What follows `as` is already known, and it tells the thing apart from others. The qualifier should say something new.".into()),
                source: Some("Text 49, p. 129".into()),
                ..self.message("R28", qualifier.name.span, format!("{b} is already known through {a}."))
            });
        }
        if judgement.valid && thought.relation != Relation::None {
            judgement.roles = self.thought_roles(thought);
        }
        judgement
    }

    /// R26: in a non-qualified cognition the things appear and their relation does not.
    fn unrelated(&mut self, thought: &Thought) -> Judgement {
        let mut valid = true;
        for term in [&thought.qualificand].into_iter().chain(&thought.sides) {
            valid &= self.is_declared(&term.name);
            if term.through.is_empty() {
                continue;
            }
            valid = false;
            let known = Span {
                start: term.name.span.end,
                end: term_end(term),
            };
            self.messages.push(Message {
                why: Some("With `relation: none`, nothing appears as the qualifier of anything. `as` would say that it does.".into()),
                source: Some("Text 44, pp. 118-120".into()),
                fix: Some(Fix::replace(self.source, known, "")),
                ..self.message("R26", term.name.span, format!("Here {} is not known through anything.", term.name.text))
            });
        }
        Judgement {
            valid,
            places: true,
            ..Judgement::default()
        }
    }

    /// R20: a berry is located only through its locus, and a vessel is a locus only
    /// through what is in it.
    fn described(&mut self, thought: &Thought) -> Judgement {
        let mut judgement = Judgement {
            places: true,
            ..Judgement::default()
        };
        let (bearer, name) = (&thought.qualificand.name, &thought.sides[0].name);
        let Some(described) = &name.described else {
            return judgement;
        };
        if !self.is_declared(bearer) || !self.is_declared(&described.by) {
            return judgement;
        }
        let source = Some("Text 23, pp. 66-70".to_string());
        if thought.relation != Relation::SelfLinking {
            self.messages.push(Message {
                why: Some("Text 23 does not name the relation by which such a property is in a thing. We use self-linking, as the book does for delimitorness.".into()),
                source: Some("Text 20, p. 60".into()),
                fix: Some(Fix::replace(
                    self.source,
                    thought.relation_span,
                    "self_linking",
                )),
                ..self.message(
                    "R20",
                    thought.relation_span,
                    format!(
                        "This property is not in {} by {}.",
                        bearer.text,
                        relation_text(thought.relation)
                    ),
                )
            });
            return judgement;
        }
        if described.by_property == Some(described.property) {
            self.messages.push(Message {
                why: Some(
                    "Locatedness and locusness are a pair, and each describes the other.".into(),
                ),
                source,
                ..self.message(
                    "R20",
                    name.span,
                    "This property cannot describe another of its own kind.".into(),
                )
            });
            return judgement;
        }
        let (what, locus) = if described.property == Property::Locatedness {
            (bearer, &described.by)
        } else {
            (&described.by, bearer)
        };
        let found = self
            .residences
            .iter()
            .any(|r| r.places && r.what == what.text && r.locus == locus.text);
        if found {
            judgement.valid = self.term(&thought.qualificand);
        } else if !self.is_reported(what, locus) {
            let settled = settled(self.kind(what), self.kind(locus));
            let line = |r| format!("{} in {}{}", what.text, locus.text, by(r, &[]));
            self.messages.push(Message {
                why: Some("A thing is located, or is a locus, only through the other thing. An empty vessel is still a vessel, but it is not a locus.".into()),
                help: Some(line(settled.unwrap_or(Relation::Contact))),
                source,
                fix: settled.map(|r| Fix { line: self.cognition_line, old: None, new: line(r) }),
                ..self.message("R20", name.span, format!("Nothing above says that {} is in {}.", what.text, locus.text))
            });
        }
        judgement
    }

    /// R30: a doubt puts opposed qualifiers in one thing (Text 52).
    fn doubt(&mut self, thought: &Thought) -> Judgement {
        let mut judgement = Judgement {
            places: true,
            ..Judgement::default()
        };
        let main = &thought.qualificand;
        let source = Some("Text 52, pp. 132-134".to_string());
        let messages = self.messages.len();
        let sides = &thought.sides;
        let repeated = (1..sides.len())
            .find(|&i| sides[..i].iter().any(|s| s.name.text == sides[i].name.text));
        if let Some(i) = repeated {
            self.messages.push(Message {
                why: Some(
                    "A doubt has different sides, such as `manhood or absence of manhood`.".into(),
                ),
                source,
                ..self.message(
                    "R30",
                    sides[i].name.span,
                    format!("{} is on both sides of this doubt.", sides[i].name.text),
                )
            });
            return judgement;
        }
        if !main.name.group.is_empty() {
            self.messages.push(Message {
                why: Some("In a doubt there is one qualificand with several qualifiers. Write one cognition for each thing.".into()),
                source,
                ..self.message("R30", main.name.span, "A doubt is about one thing.".into())
            });
            return judgement;
        }
        let mut valid = self.term(main) && self.is_declared(&main.name);
        for side in Self::aspects(thought).iter().step_by(2) {
            valid = valid
                && self.can_relate(&side.name, &main.name, true)
                && self.relation_fits(
                    &side.name,
                    &main.name,
                    (thought.relation, thought.relation_span),
                )
                && self.term(side);
        }
        judgement.valid = valid && self.messages.len() == messages;
        judgement
    }

    /// R30: the stronger side is one of the sides (Text 53).
    fn stronger(&mut self, thought: &Thought) -> bool {
        let Some(stronger) = &thought.stronger else {
            return true;
        };
        let doubt = thought.sides.len() > 1;
        let known = |s: &Term| s.name.text == stronger.name.text;
        if doubt
            && Self::aspects(thought)
                .iter()
                .chain(&thought.sides)
                .any(known)
        {
            return true;
        }
        let (text, why) = if doubt {
            (
                format!("{} is not a side of this doubt.", stronger.name.text),
                "Name one of the qualifiers that `or` joins, or the absence of one.",
            )
        } else {
            (
                "Only a doubt has a stronger side.".into(),
                "This cognition has one qualifier, so it is certain. A doubt joins its sides with `or`.",
            )
        };
        self.messages.push(Message {
            why: Some(why.into()),
            source: Some("Text 53, pp. 134-135".into()),
            ..self.message("R30", stronger.name.span, text)
        });
        false
    }

    /// The last cognition above with this label, and whether it is valid.
    fn earlier(&mut self, label: &Name, rule: &str, source: &str) -> Option<(&'a Thought, bool)> {
        let mut above = self.thoughts.iter().rev();
        if let Some(&found) = above.find(|(t, _)| t.label == label.text) {
            return Some(found);
        }
        let labels = self.thoughts.iter().map(|(t, _)| t.label.as_str());
        let similar = closest(&label.text, labels);
        let text = format!("No cognition above is called “{}”.", label.text);
        self.messages.push(Message {
            why: Some(
                similar.map_or("Write the earlier cognition first.".into(), |s| {
                    format!("Did you mean “{s}”?")
                }),
            ),
            source: Some(source.into()),
            fix: similar.map(|s| Fix::replace(self.source, label.span, &format!("\"{s}\""))),
            ..self.message(rule, label.span, text)
        });
        None
    }

    /// R31: one cognition of several things, each with its own qualifier (Text 52).
    pub(super) fn collection(&mut self, thought: &Thought) -> Judgement {
        let messages = self.messages.len();
        let parts: Vec<_> = [thought].into_iter().chain(&thought.also).collect();
        let mut judgements: Vec<_> = parts.iter().map(|p| self.think(p)).collect();
        // A mistake in `after` is found once for each part.
        let mut found: Vec<Message> = vec![];
        for m in self.messages.split_off(messages) {
            if !found.contains(&m) {
                found.push(m);
            }
        }
        self.messages.extend(found);

        let name = |p: &Thought| p.qualificand.name.text.clone();
        let odd = parts
            .iter()
            .find(|p| p.sides.len() > 1 || p.relation == Relation::None);
        let repeated = (1..parts.len()).find(|&i| {
            let same = |p: &&Thought| {
                name(p) == name(parts[i]) && p.sides[0].name.text == parts[i].sides[0].name.text
            };
            parts[..i].iter().any(same)
        });
        let problem = if let Some(p) = odd {
            let (text, why) = if p.relation == Relation::None {
                (
                    "First sight cannot be a part of this cognition.",
                    "Each part has a qualificand with its own qualifier. With `relation: none`, nothing qualifies anything.",
                )
            } else {
                (
                    "A doubt cannot be a part of this cognition.",
                    "In a doubt one thing has several qualifiers. Here each thing has its own. Write the doubt as a separate cognition.",
                )
            };
            Some((p.sides[0].name.span, text.to_string(), why))
        } else if let Some(i) = repeated {
            let text = format!(
                "{} is already in {} in this cognition.",
                parts[i].sides[0].name.text,
                name(parts[i])
            );
            Some((
                parts[i].qualificand.name.span,
                text,
                "Each part says something different. Remove this one, or change it.",
            ))
        } else if parts.iter().all(|p| name(p) == name(thought)) {
            let text = format!("Every part of this cognition is about {}.", name(thought));
            Some((
                parts[1].qualificand.name.span,
                text,
                "A collection has several qualificands. For one thing with two qualifiers, put the one already known after `as`.",
            ))
        } else {
            None
        };
        let valid = problem.is_none() && judgements.iter().all(|j| j.valid);
        if let Some((span, text, why)) = problem {
            self.messages.push(Message {
                why: Some(why.into()),
                source: Some("Text 52, pp. 133-134".into()),
                ..self.message("R31", span, text)
            });
        }
        let mut roles = vec![];
        if valid {
            for j in &judgements {
                let start = roles.len();
                roles.extend(j.roles.iter().cloned().map(|mut role| {
                    role.described_by.iter_mut().for_each(|i| *i += start);
                    role
                }));
            }
        }
        let first = &mut judgements[0];
        Judgement {
            valid,
            places: first.places,
            owner: first.owner.clone(),
            steps: first.steps.clone(),
            roles,
            parts: judgements,
        }
    }

    /// R32: awareness has an earlier, qualified cognition as its content (Text 45, step 6).
    pub(super) fn awareness(&mut self, label: &str, of: &Name, line: usize) {
        let source = "Text 45, p. 122";
        let itself = self
            .structures
            .iter()
            .any(|s| s.kind == "awareness" && s.label == of.text)
            && !self.thoughts.iter().any(|(t, _)| t.label == of.text);
        let problem = if itself {
            Some(format!("“{}” is itself an awareness.", of.text))
        } else {
            match self.earlier(of, "R32", source) {
                Some((t, _)) if t.relation == Relation::None && t.also.is_empty() => {
                    Some(format!("“{}” is not a qualified cognition.", of.text))
                }
                Some((_, true)) => None,
                // The mistake is already reported.
                _ => Some(String::new()),
            }
        };
        let valid = problem.is_none();
        if let Some(text) = problem.filter(|t| !t.is_empty()) {
            self.messages.push(Message {
                why: Some("First sight comes first, then the qualified cognition, and then awareness of that qualified cognition.".into()),
                source: Some(source.into()),
                ..self.message("R32", of.span, text)
            });
        }
        // The book does not say what delimits these two, so the roles leave it out.
        let role = |property, bearer: &str, by| Role {
            property,
            bearer: bearer.into(),
            delimitors: vec![],
            relation: None,
            at: None,
            main: true,
            described_by: vec![by],
        };
        let roles = if valid {
            vec![
                role(Property::Contentness, &of.text, 1),
                role(Property::Containerness, label, 0),
            ]
        } else {
            vec![]
        };
        self.structures.push(Structure {
            kind: "awareness",
            label: label.into(),
            valid,
            roles,
            description: format!(
                "An awareness whose content is the cognition “{0}”. The contentness in “{0}” and the containerness in “{label}” describe each other.",
                of.text
            ),
            line,
        });
    }

    /// R27: a qualified cognition arises only after its qualifier is known (Texts 45, 46).
    fn arises(&mut self, thought: &Thought) -> bool {
        let Some(after) = &thought.after else {
            return true;
        };
        let Some((earlier, _)) = self.earlier(after, "R27", "Text 45, pp. 120-121") else {
            return false;
        };
        let parts = || [earlier].into_iter().chain(&earlier.also);
        let qualifier = &thought.sides[0];
        let appears = |name: &str| {
            parts().any(|p| {
                p.qualificand.name.text == name || p.sides.iter().any(|s| s.name.text == name)
            })
        };
        // Black cattle can qualify a shed only once the cattle are known as black.
        let unknown = qualifier.through.iter().find(|t| {
            let known = parts().any(|p| {
                p.relation != Relation::None
                    && p.qualificand.name.text == qualifier.name.text
                    && p.sides.iter().any(|s| s.name.text == t.name.text)
            });
            !known && matches!(self.kind_if_declared(&t.name), Some(k) if k != Kind::Universal)
        });
        let (text, why, source) = if !appears(&qualifier.name.text) {
            (
                format!(
                    "{} does not appear in “{}”.",
                    qualifier.name.text, after.text
                ),
                "To know a thing through a qualifier, one must first know the qualifier. Someone who does not know white cannot know that a cloth is white.",
                "Text 45, pp. 120-121",
            )
        } else if let Some(t) = unknown {
            (
                format!(
                    "In “{}”, {} is not yet known through {}.",
                    after.text, qualifier.name.text, t.name.text
                ),
                "First the qualifier is known, then the thing qualified by it, and only then can that qualified thing qualify something else.",
                "Text 46, pp. 123-124",
            )
        } else {
            return true;
        };
        self.messages.push(Message {
            why: Some(why.into()),
            source: Some(source.into()),
            ..self.message("R27", after.span, text)
        });
        false
    }

    /// R29: what is said of every man must not be absent where manhood is (Text 50).
    fn every(&mut self, thought: &Thought) -> bool {
        let main = &thought.qualificand;
        let (what, relation) = (&thought.sides[0].name.text, thought.relation);
        let class = self.delimitors(&main.name, &main.through);
        let exception = self.residences.iter().find(|r| {
            let absence = &r.names.0;
            absence
                .absence_of
                .as_ref()
                .is_some_and(|of| of.text == *what)
                && absence.absent_as.is_empty()
                && absence.absent_by == Some(relation)
                && r.at.is_none()
                && class.iter().all(|d| {
                    let has = |x: &Residence| x.places && x.what == d.name && x.locus == r.locus;
                    self.residences.iter().any(has)
                })
        });
        let Some((locus, line)) = exception.map(|r| (r.locus.clone(), r.line)) else {
            return true;
        };
        let names: Vec<_> = class.iter().map(|d| d.name.as_str()).collect();
        let start = self.source[..main.name.span.start].rfind("every");
        self.messages.push(Message {
            why: Some(format!("`every` says that {what} is wherever {} is. {} is in {locus}, and line {line} says that {what} is absent there.", names.join(" and "), names.join(" and "))),
            source: Some("Text 50, pp. 129-131".into()),
            fix: start.map(|start| Fix::replace(self.source, Span { start, end: start + "every".len() }, "some")),
            ..self.message("R29", main.name.span, format!("This is not so for every {}.", main.name.text))
        });
        false
    }

    /// The relation of one side of an inference, with where the program writes it.
    fn side_relation(&mut self, side: &Sided, subject: &Name) -> Option<(Relation, Span)> {
        let end = term_end(&side.term);
        let name = &side.term.name;
        if let Some(relation) = side.by {
            let word = relation_word(relation);
            let start = self.source[end..].find(word).map_or(end, |i| end + i);
            let end = start + word.len();
            return Some((relation, Span { start, end }));
        }
        let (kind, locus) = (self.kind(name), self.kind(subject));
        let span = Span { start: end, end };
        if let Some(relation) = settled(kind, locus) {
            return Some((relation, name.span));
        }
        let touches = (kind, locus) == (Kind::Substance, Kind::Substance);
        let relation = touches.then_some("by contact");
        self.messages.push(Message {
            why: Some("The relation limits what is claimed, and this pair of things could be related in more than one way.".into()),
            help: relation.map(|r| format!("{} {r}", term_text(&side.term))),
            source: Some("Text 40, pp. 112-113".into()),
            fix: relation.map(|r| Fix::replace(self.source, span, &format!(" {r}"))),
            ..self.message("R25", name.span, format!("Say by which relation {} is in {}.", name.text, subject.text))
        });
        None
    }

    /// R25: the reason is known to be in the subject; the probandum is to be established.
    pub(super) fn inference(
        &mut self,
        label: &str,
        subject: &Term,
        probandum: &Sided,
        reason: &Sided,
    ) {
        let locus = &subject.name;
        let messages = self.messages.len();
        let mut relations = vec![];
        if self.is_declared(locus) {
            self.term(subject);
            for side in [probandum, reason] {
                let name = &side.term.name;
                if !self.can_relate(name, locus, true) {
                    continue;
                }
                let Some(stated) = self.side_relation(side, locus) else {
                    continue;
                };
                if self.relation_fits(name, locus, stated) && self.term(&side.term) {
                    relations.push(stated.0);
                }
            }
        }
        if let ([_, relation], true) = (&relations[..], self.messages.len() == messages) {
            let name = &reason.term.name;
            if self.find(name, locus, *relation, &[]).is_none() && !self.is_reported(name, locus) {
                let new = if name.absent_by.is_some() {
                    self.denial(name, locus)
                } else {
                    format!("{} in {}{}", name.text, locus.text, by(*relation, &[]))
                };
                self.messages.push(Message {
                    why: Some(format!("The inference runs: {} has {}, because it has {}. The reason must already be known to be there.", locus.text, probandum.term.name.text, name.text)),
                    help: Some(new.clone()),
                    source: Some("Text 41, p. 114".into()),
                    pair: pair(name, locus, Some(*relation)),
                    fix: Some(Fix { line: self.cognition_line, old: None, new }),
                    ..self.message("R25", name.span, format!("Nothing above says that {} is in {} by {}.", name.text, locus.text, relation_text(*relation)))
                });
            }
        }
        let valid = relations.len() == 2 && self.messages.len() == messages;
        let roles = if valid {
            self.inference_roles(
                subject,
                (&probandum.term, relations[0]),
                (&reason.term, relations[1]),
            )
        } else {
            vec![]
        };
        self.structures.push(Structure {
            kind: "inference",
            label: label.into(),
            valid,
            description: format!(
                "An inference: {} has {}, because it has {}. {}",
                locus.text,
                probandum.term.name.text,
                reason.term.name.text,
                roles::explain(&roles)
            ),
            roles,
            line: self.cognition_line,
        });
    }

    /// Texts 20, 27 and 38-40: causes and their effect.
    pub(super) fn causation(&mut self, label: &str, causes: &[Sided], effect: &Sided) {
        let messages = self.messages.len();
        let made = &effect.term.name;
        if self.is_declared(made) {
            self.term(&effect.term);
        }
        for cause in causes {
            let name = &cause.term.name;
            if name.text == made.text {
                self.messages.push(Message {
                    why: Some("A relation joins two different things.".into()),
                    source: Some("Text 7, p. 34".into()),
                    ..self.message(
                        "R5",
                        name.span,
                        format!("{} cannot be its own cause.", name.text),
                    )
                });
            } else if self.is_declared(name) {
                self.term(&cause.term);
            }
        }
        let valid = self.messages.len() == messages;
        let roles = if valid {
            self.causation_roles(causes, effect)
        } else {
            vec![]
        };
        let description = if valid {
            Self::causation_text(&roles)
        } else {
            String::new()
        };
        self.structures.push(Structure {
            kind: "causation",
            label: label.into(),
            valid,
            roles,
            description,
            line: self.cognition_line,
        });
    }
}
