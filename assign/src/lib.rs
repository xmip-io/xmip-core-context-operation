#![forbid(unsafe_code)]

use context::Context;

use xcore::{ScalarValue, Word};

/// What an assignment sets.
#[derive(Clone, Debug, PartialEq)]
pub enum AssignmentValue {
    /// The literal itself.
    Literal(ScalarValue),
    /// The value the Message Context holds under this key, copied as it is.
    Context(String),
    /// What this expression computes. A Work Process computes it over what
    /// its step reads, and hands the work on with the literal it came to;
    /// nothing here evaluates one, so one left as it is assigns nothing.
    Computed(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Assignment {
    pub target_key: Word,
    pub value: AssignmentValue,
}

/// Apply `assignments`, each of them read of `context` as it came, so none
/// sees what another set: a literal is set, and a context value is copied.
/// A source that is missing, or holds `Null`, is absent — one thing,
/// as a filter reads it (ADR-0046, amendment 2026-09-24) — so it assigns
/// nothing and the target is left as it was.
#[must_use]
pub fn apply(context: Context, assignments: &[Assignment]) -> Context {
    #[expect(
        clippy::needless_collect,
        reason = "every assignment reads the context as it came, so all are read before one is set"
    )]
    let set: Vec<(Word, ScalarValue)> = assignments
        .iter()
        .filter_map(|assignment| {
            let value = match &assignment.value {
                AssignmentValue::Literal(value) => value.clone(),
                AssignmentValue::Context(key) => context
                    .get(key)
                    .filter(|value| **value != ScalarValue::Null)?
                    .clone(),
                AssignmentValue::Computed(_) => return None,
            };
            Some((assignment.target_key.clone(), value))
        })
        .collect();
    set.into_iter().fold(context, |context, (key, value)| {
        context.with_value(key, value)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_literal_is_set_and_a_context_value_is_copied() {
        let context = Context::new().with_value("source", ScalarValue::Text("edi".into()));
        let assigned = apply(
            context,
            &[
                Assignment {
                    target_key: "priority".into(),
                    value: AssignmentValue::Literal(ScalarValue::Integer(1)),
                },
                Assignment {
                    target_key: "origin".into(),
                    value: AssignmentValue::Context("source".to_string()),
                },
            ],
        );
        assert_eq!(assigned.get("priority"), Some(&ScalarValue::Integer(1)));
        assert_eq!(
            assigned.get("origin"),
            Some(&ScalarValue::Text("edi".into()))
        );
    }

    #[test]
    fn each_is_read_of_the_context_as_it_came() {
        let context = Context::new()
            .with_value("A", ScalarValue::Integer(1))
            .with_value("B", ScalarValue::Integer(2));
        let copy = |target: &str, source: &str| Assignment {
            target_key: target.to_string().into(),
            value: AssignmentValue::Context(source.to_string()),
        };
        let swapped = apply(context, &[copy("A", "B"), copy("B", "A")]);
        assert_eq!(swapped.get("A"), Some(&ScalarValue::Integer(2)));
        assert_eq!(swapped.get("B"), Some(&ScalarValue::Integer(1)));
    }

    #[test]
    fn a_missing_or_null_source_assigns_nothing() {
        let context = Context::new()
            .with_value("note", ScalarValue::Null)
            .with_value("kept", ScalarValue::Text("as it was".into()));
        let copy = |target: &str, source: &str| Assignment {
            target_key: target.to_string().into(),
            value: AssignmentValue::Context(source.to_string()),
        };

        let assigned = apply(
            context,
            &[
                copy("copy", "absent"),
                copy("noted", "note"),
                copy("kept", "absent"),
            ],
        );

        assert!(!assigned.contains_key("copy"), "missing is absent");
        assert!(!assigned.contains_key("noted"), "Null is absent");
        assert_eq!(
            assigned.get("kept"),
            Some(&ScalarValue::Text("as it was".into()))
        );
    }
}
