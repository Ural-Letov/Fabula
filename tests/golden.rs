#[path = "support/journal.rs"]
mod journal;
mod support;

use std::fs;

#[test]
fn rendered_trace_detects_operand_and_order_changes_in_memory() {
    let (_, mut trace) = support::station("@travel");
    let original = journal::render(&trace);
    let mut changed = trace.clone();
    for entry in &mut changed {
        if let fabula::Event::ConditionEvaluated { rhs, .. } = &mut entry.event {
            *rhs = fabula::Value::Int(7);
        }
    }
    assert_ne!(original, journal::render(&changed));
    trace.swap(0, 1);
    assert_ne!(original, journal::render(&trace));
}

fn compare(answer: &str) {
    let path = journal::path(answer);
    let expected = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()));
    let (_, trace) = support::station(answer);
    let actual = journal::render(&trace);
    let mut want = expected.split('\n');
    let mut got = actual.split('\n');
    for line in 1.. {
        let pair = (want.next(), got.next());
        if pair == (None, None) {
            break;
        }
        assert_eq!(
            pair.0,
            pair.1,
            "{} line {line}: expected (left), actual (right)",
            path.display()
        );
    }
}

#[test]
fn travel_trace() {
    compare(support::ROUTES[0]);
}

#[test]
fn stay_trace() {
    compare(support::ROUTES[1]);
}
