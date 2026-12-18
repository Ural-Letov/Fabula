use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

const STATION: &str = "examples/station.txt";
const OPENING: &str = "narrator: Поезд \"Север\" отправляется через минуту.\neva: Поедешь со мной?\n1. Поехать\n2. Остаться\n";

fn cli(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fabula"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn cli_exposes_only_player_output_for_both_routes() {
    for (input, ending) in [
        ("1\n", "eva: Смотри, уже видно море.\n"),
        ("2\r\n", "narrator: На пустом перроне зашуршал дождь.\n"),
    ] {
        let out = cli(&[STATION], input);
        assert!(out.status.success());
        assert!(out.stderr.is_empty());
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            format!("{OPENING}{ending}")
        );
    }
}

#[test]
fn bad_numbers_retry_without_reprinting_and_eof_fails() {
    let retried = cli(&[STATION], "0\n3\n?\n1\n");
    assert!(retried.status.success());
    assert_eq!(retried.stdout, cli(&[STATION], "1\n").stdout);
    assert_eq!(
        String::from_utf8(retried.stderr).unwrap().lines().count(),
        3
    );
    let eof = cli(&[STATION], "");
    assert!(!eof.status.success());
    assert_eq!(eof.stdout, OPENING.as_bytes());
    assert!(
        String::from_utf8(eof.stderr)
            .unwrap()
            .contains("input ended")
    );
}

#[test]
fn validation_limit_and_usage_failures_go_to_stderr() {
    for (args, message) in [
        (
            vec!["tests/fixtures/broken.txt"],
            "broken.txt:3:10: Validation: '@missing'",
        ),
        (
            vec!["tests/fixtures/cycle.txt", "--limit", "3"],
            "instruction limit (3) exceeded in @second",
        ),
        (
            vec![STATION, "--limit", "0"],
            "instruction limit (0) exceeded in @station",
        ),
        (vec![STATION, "--limit", "-1"], "Usage:"),
        (vec![], "Usage:"),
    ] {
        let out = cli(&args, "");
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(err.contains(message), "{err}");
    }
}
