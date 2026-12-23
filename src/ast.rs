//! What a program says, before any rule is checked.
use serde::Serialize;

/// Byte offsets into the source.
#[derive(Debug, Default, Clone, Copy, PartialEq, Serialize)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

/// A name, in Unicode NFC so that identical-looking names are equal.
#[derive(Debug, Default, Clone, PartialEq, Serialize)]
pub struct Name {
    pub text: String,
    pub span: Span,
    /// For `absence of cloth`, the cloth. An absence can itself be absent (Text 32).
    pub absence_of: Option<Box<Name>>,
    /// For the absence of a blue cloth, blue: the form in which it is absent (Text 26).
    pub absent_as: Vec<Term>,
    /// The relation by which it is absent (Text 28).
    pub absent_by: Option<Relation>,
    /// For `similarity of moon`, the moon (Text 25).
    pub similar_to: Option<Box<Name>>,
    /// For `locatedness described by vessel` (Text 24).
    pub described: Option<Box<Described>>,
    /// For `pot1, pot2` as one locus, each of them. Only saturation has such a locus (Text 19).
    pub group: Vec<Name>,
}

/// A relational property with the thing that describes it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Described {
    pub property: Property,
    pub by: Name,
    /// The property in `by` that does the describing, when the full form is used.
    pub by_property: Option<Property>,
}

/// `name`, or `name as through`, or `name as one, two`.
#[derive(Debug, Default, Clone, PartialEq, Serialize)]
pub struct Term {
    pub name: Name,
    pub through: Vec<Term>,
}

/// A term with its own relation, as in `probandum: fire by contact`.
#[derive(Debug, Clone, PartialEq)]
pub struct Sided {
    pub term: Term,
    pub by: Option<Relation>,
}

/// Relational properties. They come in pairs and describe each other (Text 31).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Property {
    Locatedness,
    Locusness,
    Contentness,
    Containerness,
    CounterRelatumness,
    BaseRelatumness,
    CounterPositiveness,
    Qualifierness,
    Qualificandness,
    Causeness,
    Effectness,
    Subjectness,
    Probandumness,
    Probansness,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Substance,
    Quality,
    Action,
    Universal,
    Divisible,
    Indivisible,
    /// Never declared: `absence of x` says what it is.
    Absence,
    /// `time` itself is never declared, because there is only one (Text 18). Its parts are.
    Time,
    /// Never declared: `similarity of x` says what it is.
    Similarity,
    /// Never declared: a relational property such as locatedness.
    Relational,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    Inherence,
    Contact,
    SelfLinking,
    /// Made of other relations, with other things in between (Text 11).
    Indirect,
    /// Between what is owned and its owner (Text 16). It places neither in the other.
    Ownedness,
    /// In Time, or between contemporaries (Text 18).
    Temporal,
    /// *Paryāpti*: in several things together, and not in each alone (Text 19).
    Saturation,
    /// *Viṣayatā*: from a desire or cognition to its content (Text 21).
    Contentness,
    /// *Viṣayitā*: from the content to the desire or cognition (Text 21).
    Containerness,
    /// *Tādātmya*: a thing with itself (Text 36).
    Identity,
    /// In a non-qualified cognition no relation appears (Text 44).
    None,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Declare {
        kind: Kind,
        unlocated: bool,
        /// Always has a content, as desire does (Text 21).
        contentful: bool,
        names: Vec<Name>,
        parts: Vec<Name>,
    },
    Reside {
        what: Name,
        locus: Name,
        relation: Option<Relation>,
        /// True for `in`, false for `with`, which only connects (Text 14).
        places: bool,
        /// The things in between, when the relation is indirect.
        middle: Vec<Name>,
        /// The part, time or region that limits it (Text 34).
        at: Option<Name>,
        /// Ends with the relation, when there is one.
        span: Span,
    },
    /// `no pot in ground by contact`. The absence is in the locus.
    Deny {
        absence: Name,
        locus: Name,
        at: Option<Name>,
        span: Span,
    },
    /// `pot is not cloth`, or without `not`.
    Is {
        what: Name,
        other: Name,
        not: bool,
        span: Span,
    },
    Cognition(Box<Thought>),
    Inference {
        label: String,
        subject: Term,
        probandum: Sided,
        reason: Sided,
        span: Span,
    },
    Causation {
        label: String,
        causes: Vec<Sided>,
        effect: Sided,
        span: Span,
    },
    /// Awareness of a cognition, which is its content (Text 45, step 6).
    Awareness {
        label: String,
        of: Name,
        span: Span,
    },
}

/// Whether something is said of some or of every locus of a property (Text 50).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    Some,
    Every,
}

/// A cognition as written.
#[derive(Debug, Clone, PartialEq)]
pub struct Thought {
    pub label: String,
    pub qualificand: Term,
    /// The qualifier, or the sides of a doubt (Text 52).
    pub sides: Vec<Term>,
    pub relation: Relation,
    pub middle: Vec<Name>,
    pub scope: Option<Scope>,
    /// The stronger side of a doubt (Text 53).
    pub stronger: Option<Term>,
    /// The cognition it arises from (Text 45).
    pub after: Option<Name>,
    /// The other parts of a cognition of a collection (Text 52). They have the same label
    /// and `after`, and no further parts.
    pub also: Vec<Thought>,
    pub relation_span: Span,
    pub span: Span,
}
