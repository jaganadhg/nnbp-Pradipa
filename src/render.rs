//! The diagram and the precise description of a cognition, after p. 32.
use crate::ast::{Relation, Scope, Term};
use crate::check::roles::Role;
use crate::check::{Judgement, Step, relation_word};
use crate::parse::term_text;

fn relation_text(relation: Relation) -> String {
    relation_word(relation).replace('_', "-")
}

fn known_through(term: &Term) -> String {
    if term.through.is_empty() {
        return String::new();
    }
    let through: Vec<_> = term.through.iter().map(term_text).collect();
    format!(", known through {}", through.join(" and "))
}

fn ends(step: &Step) -> String {
    let word = if step.places { "in" } else { "with" };
    format!("{} {word} {}", step.what, step.locus)
}

fn step_text(step: &Step) -> String {
    let by = step.relation.map_or("not stated".into(), relation_text);
    format!("{} by {by}", ends(step))
}

/// The things between the two ends of an indirect relation.
fn middle(qualifier: &Term, steps: &[Step]) -> Vec<String> {
    let mut at = qualifier.name.text.as_str();
    let mut names = vec![];
    for step in &steps[..steps.len().saturating_sub(1)] {
        at = if step.what == at {
            &step.locus
        } else {
            &step.what
        };
        names.push(at.to_string());
    }
    names
}

/// The book's name for an indirect relation, where Text 11 gives one, or else its steps.
fn indirect_text(qualifier: &Term, steps: &[Step]) -> String {
    use Relation::*;
    let meaning = match steps {
        [a, b] if (a.relation, b.relation) == (Some(Contact), Some(Contact)) => {
            "being connected with what is connected with itself".to_string()
        }
        // Both ends are in the thing between them.
        [a, b]
            if (a.relation, b.relation, &a.locus)
                == (Some(Inherence), Some(Inherence), &b.locus) =>
        {
            "being inherent in the locus where it itself is inherent (co-locatedness)".to_string()
        }
        _ => steps.iter().map(step_text).collect::<Vec<_>>().join(", "),
    };
    format!(
        "indirect, through {}: {meaning}",
        middle(qualifier, steps).join(", ")
    )
}

/// An English form of the Sanskrit formula on p. 32.
pub fn describe(
    qualificand: &Term,
    qualifier: &Term,
    relation: Relation,
    judgement: &Judgement,
    mentioned: bool,
) -> String {
    if relation == Relation::None {
        return format!(
            "a non-qualified cognition in which {} and {} appear without any relation, so it cannot be put into words",
            qualifier.name.text, qualificand.name.text
        );
    }
    let mut qualifier_text = known_through(qualifier);
    if mentioned {
        qualifier_text = qualifier_text.replacen(", ", ", mentioned in words and ", 1);
    }
    let relation = match (relation, &judgement.owner) {
        (Relation::Indirect, _) => indirect_text(qualifier, &judgement.steps),
        (_, Some(owner)) => format!("{}, with {owner} as the owner", relation_text(relation)),
        (Relation::Contact, _) if !judgement.places => {
            "contact, which places neither in the other".into()
        }
        (Relation::Temporal, _) if !judgement.places => {
            "temporal, which makes them contemporaries".into()
        }
        (Relation::Saturation, _) => format!(
            "saturation, which joins {} to all of them together",
            qualifier.name.text
        ),
        _ => relation_text(relation),
    };
    format!(
        "a cognition whose qualificand is {}{}, whose qualifier is {}{}, and whose relation is {}",
        qualificand.name.text,
        known_through(qualificand),
        qualifier.name.text,
        qualifier_text,
        relation
    )
}

/// A doubt, after Texts 52 and 53.
pub fn describe_doubt(
    qualificand: &Term,
    aspects: &[String],
    relation: Relation,
    stronger: Option<&str>,
) -> String {
    let kind = match stronger {
        Some(side) => format!("a possibility, which is a doubt whose stronger side is {side}. Its"),
        None => "a doubt with equal sides. Its".into(),
    };
    format!(
        "{kind} qualificand is {}{}, its relation is {}, and its {} sides are {}",
        qualificand.name.text,
        known_through(qualificand),
        relation_text(relation),
        aspects.len(),
        aspects.join(", ")
    )
}

/// What `some` and `every` add to a cognition (Text 50).
pub fn scope(scope: Scope, roles: &[Role]) -> String {
    let [qualifier, qualificand, ..] = roles else {
        return String::new();
    };
    let class: Vec<_> = qualificand.delimitors.iter().map(|d| &*d.name).collect();
    let (what, class) = (&qualifier.bearer, class.join(" and "));
    match scope {
        Scope::Every => format!(" Wherever {class} is, {what} is."),
        Scope::Some => format!(" In some places where {class} is, {what} is."),
    }
}

/// The qualifier above, the qualificand below, the relation on the line between them.
/// An indirect relation shows the things in between, and is itself a dotted line (p. 44).
/// Two things that are only connected stand side by side (p. 54).
pub fn diagram(
    qualificand: &Term,
    qualifier: &Term,
    relation: Relation,
    judgement: &Judgement,
) -> String {
    let steps = &judgement.steps;
    if steps.is_empty() && !judgement.places {
        let (a, b) = (&qualifier.name.text, &qualificand.name.text);
        return format!(
            "[ {a} ]--- {} ---[ {b} ]\n{a}: qualifier{}\n{b}: qualificand{}",
            relation_text(relation),
            known_through(qualifier),
            known_through(qualificand)
        );
    }
    let mut boxes = vec![(
        qualifier.name.text.clone(),
        format!("  qualifier{}", known_through(qualifier)),
    )];
    boxes.extend(
        middle(qualifier, steps)
            .into_iter()
            .map(|n| (n, String::new())),
    );
    boxes.push((
        qualificand.name.text.clone(),
        format!("  qualificand{}", known_through(qualificand)),
    ));
    let labels: Vec<_> = if steps.is_empty() {
        vec![relation_text(relation)]
    } else {
        let label = |s: &Step| {
            let relation = s.relation.map_or("not stated".into(), relation_text);
            format!("{relation}: {}", ends(s))
        };
        steps.iter().map(label).collect()
    };
    let (corner, side) = if steps.is_empty() {
        ("", "")
    } else {
        (":..", ":  ")
    };
    if relation == Relation::None {
        // Two boxes and no line between them (p. 118).
        return format!("[ {} ]\n[ {} ]", qualifier.name.text, qualificand.name.text);
    }
    // ponytail: character count, so Devanagari may misalign in terminals; the SVG is unaffected
    let width = boxes
        .iter()
        .map(|(n, _)| n.chars().count())
        .max()
        .unwrap_or(0);
    let bar = (width + 4) / 2;
    let gap = width + 4 + 2 - bar - 1;
    let last = boxes.len() - 1;
    let mut lines = vec![];
    for (i, (name, note)) in boxes.iter().enumerate() {
        let edge = if i == 0 || i == last { corner } else { side };
        lines.push(format!("{edge}[ {name:^width$} ]{note}"));
        if let Some(label) = labels.get(i) {
            lines.push(format!("{side}{:bar$}|{:gap$}{label}", "", ""));
        }
    }
    if !steps.is_empty() {
        lines.push("The dotted line is the indirect relation.".into());
    }
    lines.join("\n")
}
