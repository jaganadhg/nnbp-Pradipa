%grmtools{yacckind: Grmtools}
%start Statement
%token BAD
%expect-unused 'BAD'
%%
Statement -> Result<Raw, ()>:
      Line 'NEWLINE' { Ok(Raw::Statement($1?)) }
    | Block 'STRING' 'COLON' 'NEWLINE' 'INDENT' Fields 'DEDENT' {
          let label = $lexer.span_str($2.map_err(|_| ())?.span());
          Ok(Raw::Block { block: $1?, label: label.trim_matches('"').to_string(), fields: $6? })
      }
    ;

Block -> Result<Block, ()>:
      'COGNITION' { Ok(Block::Cognition) }
    | 'INFERENCE' { Ok(Block::Inference) }
    | 'CAUSATION' { Ok(Block::Causation) }
    | 'AWARENESS' { Ok(Block::Awareness) }
    ;

Line -> Result<Statement, ()>:
      Kind Names { Ok(declare($1?, $2?, vec![])) }
    | 'SUBSTANCE' Names { Ok(declare(Kind::Substance, $2?, vec![])) }
    | 'SUBSTANCE' Name 'HAS' Names { Ok(declare(Kind::Substance, vec![$2?], $4?)) }
    | 'TIME' Names { Ok(declare(Kind::Time, $2?, vec![])) }
    | 'UNLOCATED' Names {
          Ok(Statement::Declare { kind: Kind::Substance, unlocated: true, contentful: false, names: $2?, parts: vec![] })
      }
    | 'CONTENTFUL' Names {
          Ok(Statement::Declare { kind: Kind::Quality, unlocated: false, contentful: true, names: $2?, parts: vec![] })
      }
    | 'DIVISIBLE' Name 'HAS' Names { Ok(declare(Kind::Divisible, vec![$2?], $4?)) }
    | Placed { $1 }
    | Placed 'AT' Name { Ok(limit($1?, $3?)) }
    | Thing 'IS' Thing { Ok(Statement::Is { what: $1?, other: $3?, not: false, span: to_span($span) }) }
    | Thing 'IS' 'NOT' Thing { Ok(Statement::Is { what: $1?, other: $4?, not: true, span: to_span($span) }) }
    ;

Placed -> Result<Statement, ()>:
      Thing 'IN' Locus { Ok(relate($1?, $3?, None, true, vec![], $span)) }
    | Thing 'IN' Locus 'BY' Relation { Ok(relate($1?, $3?, Some($5?), true, vec![], $span)) }
    | Thing 'IN' Locus 'THROUGH' Things {
          Ok(relate($1?, $3?, Some(Relation::Indirect), true, $5?, $span))
      }
    | Thing 'WITH' Thing 'BY' Relation { Ok(relate($1?, $3?, Some($5?), false, vec![], $span)) }
    | Thing 'WITH' Thing 'THROUGH' Things {
          Ok(relate($1?, $3?, Some(Relation::Indirect), false, $5?, $span))
      }
    | 'NO' Denied 'IN' Thing 'BY' Relation {
          let term: Term = $2?;
          let span = term.name.span;
          Ok(Statement::Deny { absence: to_denied(term, Some($6?), span), locus: $4?, at: None, span: to_span($span) })
      }
    ;

Denied -> Result<Term, ()>:
      Term { $1 }
    | Group { Ok(Term { name: $1?, through: vec![] }) }
    ;

Kind -> Result<Kind, ()>:
      'QUALITY' { Ok(Kind::Quality) }
    | 'ACTION' { Ok(Kind::Action) }
    | 'UNIVERSAL' { Ok(Kind::Universal) }
    | 'INDIVISIBLE' { Ok(Kind::Indivisible) }
    ;

Relation -> Result<Relation, ()>:
      'INHERENCE' { Ok(Relation::Inherence) }
    | 'CONTACT' { Ok(Relation::Contact) }
    | 'SELF_LINKING' { Ok(Relation::SelfLinking) }
    | 'OWNEDNESS' { Ok(Relation::Ownedness) }
    | 'TEMPORAL' { Ok(Relation::Temporal) }
    | 'SATURATION' { Ok(Relation::Saturation) }
    | 'CONTENTNESS' { Ok(Relation::Contentness) }
    | 'CONTAINERNESS' { Ok(Relation::Containerness) }
    | 'IDENTITY' { Ok(Relation::Identity) }
    ;

Fields -> Result<Vec<(Span, Field)>, ()>:
      Field { Ok(vec![$1?]) }
    | Fields Field { let mut fields = $1?; fields.push($2?); Ok(fields) }
    ;

Field -> Result<(Span, Field), ()>:
      'QUALIFICAND' 'COLON' Scope Term 'NEWLINE' { Ok((to_span($span), Field::Qualificand($4?, $3?))) }
    | 'QUALIFICAND' 'COLON' Term 'NEWLINE' { Ok((to_span($span), Field::Qualificand($3?, None))) }
    | 'QUALIFICAND' 'COLON' Group 'NEWLINE' {
          Ok((to_span($span), Field::Qualificand(Term { name: $3?, through: vec![] }, None)))
      }
    | 'QUALIFIER' 'COLON' Sides 'NEWLINE' { Ok((to_span($span), Field::Qualifier($3?))) }
    | 'RELATION' 'COLON' Relation 'NEWLINE' { Ok((to_span($span), Field::Relation($3?, vec![]))) }
    | 'RELATION' 'COLON' 'NONE' 'NEWLINE' { Ok((to_span($span), Field::Relation(Relation::None, vec![]))) }
    | 'RELATION' 'COLON' 'THROUGH' Things 'NEWLINE' {
          Ok((to_span($span), Field::Relation(Relation::Indirect, $4?)))
      }
    | 'AFTER' 'COLON' 'STRING' 'NEWLINE' {
          let span = $3.map_err(|_| ())?.span();
          Ok((to_span($span), Field::After(to_name($lexer.span_str(span).trim_matches('"'), span))))
      }
    | 'OF' 'COLON' 'STRING' 'NEWLINE' {
          let span = $3.map_err(|_| ())?.span();
          Ok((to_span($span), Field::Of(to_name($lexer.span_str(span).trim_matches('"'), span))))
      }
    | 'AND' 'NEWLINE' { Ok((to_span($span), Field::And)) }
    | 'STRONGER' 'COLON' Sided 'NEWLINE' { Ok((to_span($span), Field::Stronger($3?))) }
    | 'SUBJECT' 'COLON' Term 'NEWLINE' { Ok((to_span($span), Field::Subject($3?))) }
    | 'PROBANDUM' 'COLON' Sided 'NEWLINE' { Ok((to_span($span), Field::Probandum($3?))) }
    | 'REASON' 'COLON' Sided 'NEWLINE' { Ok((to_span($span), Field::Reason($3?))) }
    | 'CAUSE' 'COLON' Sided 'NEWLINE' { Ok((to_span($span), Field::Cause($3?))) }
    | 'EFFECT' 'COLON' Sided 'NEWLINE' { Ok((to_span($span), Field::Effect($3?))) }
    ;

Scope -> Result<Option<Scope>, ()>:
      'SOME' { Ok(Some(Scope::Some)) }
    | 'EVERY' { Ok(Some(Scope::Every)) }
    ;

Sides -> Result<Vec<Sided>, ()>:
      Sided { Ok(vec![$1?]) }
    | Sides 'OR' Sided { let mut sides = $1?; sides.push($3?); Ok(sides) }
    ;

Sided -> Result<Sided, ()>:
      Term { Ok(to_sided($1?, None, $span)) }
    | Term 'BY' Relation { Ok(to_sided($1?, Some($3?), $span)) }
    ;

Term -> Result<Term, ()>:
      Thing { Ok(Term { name: $1?, through: vec![] }) }
    | Thing 'AS' Known { Ok(Term { name: $1?, through: $3? }) }
    | Relational 'DESCRIBED' 'BY' Thing { Ok(Term { name: to_described($1?, None, $4?, $span), through: vec![] }) }
    | Relational 'DESCRIBED' 'BY' Relational 'IN' Thing {
          Ok(Term { name: to_described($1?, Some($4?), $6?, $span), through: vec![] })
      }
    ;

Relational -> Result<Property, ()>:
      'LOCATEDNESS' { Ok(Property::Locatedness) }
    | 'LOCUSNESS' { Ok(Property::Locusness) }
    ;

Known -> Result<Vec<Term>, ()>:
      Things { Ok($1?.into_iter().map(|name| Term { name, through: vec![] }).collect()) }
    | Thing 'AS' Known { Ok(vec![Term { name: $1?, through: $3? }]) }
    ;

Locus -> Result<Name, ()>:
      Thing { $1 }
    | Group { $1 }
    ;

Group -> Result<Name, ()>:
      Thing 'COMMA' Things { let mut names = vec![$1?]; names.extend($3?); Ok(to_group(names, $span)) }
    ;

Thing -> Result<Name, ()>:
      Name { $1 }
    | 'TIME' { Ok(to_name("time", $span)) }
    | 'ABSENCE' 'OF' Thing { Ok(to_absence($3?, $span)) }
    | 'SIMILARITY' 'OF' Thing { Ok(to_similarity($3?, $span)) }
    ;

Things -> Result<Vec<Name>, ()>:
      Thing { Ok(vec![$1?]) }
    | Things 'COMMA' Thing { let mut things = $1?; things.push($3?); Ok(things) }
    ;

Names -> Result<Vec<Name>, ()>:
      Name { Ok(vec![$1?]) }
    | Names 'COMMA' Name { let mut names = $1?; names.push($3?); Ok(names) }
    ;

Name -> Result<Name, ()>:
      'NAME' { Ok(to_name($lexer.span_str($span), $span)) }
    ;
%%
use crate::ast::{Kind, Name, Property, Relation, Scope, Sided, Span, Statement, Term};
use crate::parse::{
    Block, Field, Raw, declare, limit, relate, to_absence, to_denied, to_described, to_group, to_name, to_sided,
    to_similarity, to_span,
};
