mod support;

use std::{env, process::Command};

const CHILD_ANSWER: &str = "FABULA_TEST_CHILD_ANSWER";
const BEGIN: &str = "<fabula-report>";
const END: &str = "</fabula-report>";

fn child_report(answer: &str) -> String {
    let result = Command::new(env::current_exe().unwrap())
        .args(["--exact", "independent_runs", "--nocapture"])
        .env(CHILD_ANSWER, answer)
        .output()
        .unwrap();
    assert!(result.status.success(), "child failed: {result:?}");
    let stdout = String::from_utf8(result.stdout).unwrap();
    // Exclude the test harness banner and wall-clock measurements.
    let (_, tail) = stdout.split_once(BEGIN).expect("missing child report");
    let (report, _) = tail.split_once(END).expect("incomplete child report");
    assert!(!report.is_empty());
    report.to_owned()
}

#[test]
fn independent_runs() {
    if let Ok(answer) = env::var(CHILD_ANSWER) {
        let (report, trace) = support::station(&answer);
        println!("{BEGIN}{report}\ntrace={trace:?}{END}");
        return;
    }
    let reports = support::ROUTES.map(|answer| {
        let first = child_report(answer);
        let second = child_report(answer);
        assert_eq!(first, second, "different results for {answer}");
        first
    });
    assert_ne!(
        reports[0], reports[1],
        "the two routes must be distinguishable"
    );
}
