use fabula::{
    DiagnosticKind, Event, PlayerOutput, Runtime, Status, StopReason, TransitionReason,
    Value::{Bool, Int},
    compile, start,
    syntax::Operator,
};

const STATION: &str = include_str!("../examples/station.txt");
const STOPPED: Status = Status::Stopped(StopReason::InstructionLimitExceeded);

fn dialogue(run: &mut Runtime<'_>, limit: usize, expected: &str) {
    let step = run.advance(limit);
    assert_eq!(step.status, Status::Ready);
    let Some(PlayerOutput::Dialogue { id, .. }) = step.output else {
        panic!("expected a line")
    };
    assert_eq!(id, expected);
}

fn departure(run: &mut Runtime<'_>) {
    dialogue(run, 1, "@radio.last_call");
    dialogue(run, 1, "@invite");
    let step = run.advance(1);
    assert_eq!(step.status, Status::WaitingForChoice);
    let Some(PlayerOutput::Choice { id, options }) = step.output else {
        panic!("expected a choice")
    };
    assert_eq!(id, "@departure");
    assert_eq!(
        options
            .iter()
            .map(|o| (o.id.as_str(), o.label.as_str()))
            .collect::<Vec<_>>(),
        [("@travel", "Поехать"), ("@stay", "Остаться")]
    );
}

#[test]
fn station_routes_explain_each_decision() {
    let story = compile("station", STATION).unwrap();
    for (option, n, aboard, line, scene, reason) in [
        (
            "@travel",
            1,
            true,
            "@window",
            "@train",
            TransitionReason::ConditionTrue,
        ),
        (
            "@stay",
            -1,
            false,
            "@silence",
            "@platform",
            TransitionReason::ConditionFalse,
        ),
    ] {
        let mut run = start(&story);
        assert_eq!(run.scene_id(), "@station");
        assert_eq!(run.state()["trust"], Int(0));
        departure(&mut run);
        run.choose(option).unwrap();
        assert_eq!(run.state(), story.initial_state());
        dialogue(&mut run, 10, line);
        assert_eq!(run.advance(1).status, Status::Ended);
        assert_eq!(run.scene_id(), scene);
        assert_eq!(run.state()["trust"], Int(n));
        assert_eq!(run.state()["aboard"], Bool(aboard));
        let mut writes = Vec::new();
        let mut cause = Vec::new();
        for (index, entry) in run.trace().iter().enumerate() {
            assert_eq!(entry.seq, index + 1);
            let span = &entry.source_span;
            assert_eq!(&*span.source_id, "station");
            let raw = &STATION[span.start..span.end];
            match &entry.event {
                Event::ChoicePresented { id, options } => {
                    assert_eq!(id, "@departure");
                    assert_eq!(options, &["@travel", "@stay"]);
                    cause.push("show");
                }
                Event::ChoiceSelected { id, option_id } => {
                    assert_eq!(id, "@departure");
                    assert_eq!(option_id, option);
                    assert!(raw.starts_with(&format!("option {option} ")));
                    cause.push("answer");
                }
                Event::StateWritten { name, old, new } => {
                    assert!(raw.starts_with("set "));
                    writes.push((name.as_str(), *old, *new));
                    cause.push("write");
                }
                Event::ConditionEvaluated {
                    name,
                    lhs,
                    operator,
                    rhs,
                    result,
                } => {
                    assert_eq!(name, "trust");
                    assert_eq!(
                        (*lhs, *operator, *rhs, *result),
                        (Int(n), Operator::Greater, Int(0), aboard)
                    );
                    cause.push("test");
                }
                Event::Transition {
                    target,
                    reason: actual,
                } => {
                    assert_eq!(entry.scene_id, "@station");
                    assert_eq!(target, scene);
                    assert_eq!(*actual, reason);
                    assert_eq!(raw, format!("goto {scene}"));
                    cause.push("jump");
                }
                Event::SceneEntered if entry.scene_id == scene => cause.push("enter"),
                Event::StoryEnded => cause.push("end"),
                _ => {}
            }
        }
        let mut expected = vec![("trust", Int(0), Int(n))];
        if aboard {
            expected.push(("aboard", Bool(false), Bool(true)));
        }
        assert_eq!(writes, expected);
        cause.dedup_by(|a, b| *a == "write" && *b == "write");
        assert_eq!(
            cause,
            ["show", "answer", "write", "test", "jump", "enter", "end"]
        );
    }
}

#[test]
fn a_new_threshold_changes_the_route_and_boolean_comparisons_read_live_state() {
    for (predicate, answer, line, operator, value) in [
        (
            "trust > 1",
            "@travel",
            "@silence",
            Operator::Greater,
            Int(1),
        ),
        (
            "aboard == true",
            "@travel",
            "@window",
            Operator::Equal,
            Bool(true),
        ),
        (
            "aboard == true",
            "@stay",
            "@silence",
            Operator::Equal,
            Bool(false),
        ),
        ("trust == -1", "@stay", "@window", Operator::Equal, Int(-1)),
    ] {
        let story = compile("s", &STATION.replace("trust > 0", predicate)).unwrap();
        let mut run = start(&story);
        departure(&mut run);
        run.choose(answer).unwrap();
        dialogue(&mut run, 10, line);
        assert!(run.trace().iter().any(|e| matches!(e.event,
            Event::ConditionEvaluated{lhs,operator:op,..} if lhs==value && op==operator)));
    }
}

#[test]
fn invalid_input_and_repeated_waits_are_inert() {
    let story = compile("s", STATION).unwrap();
    let mut run = start(&story);
    assert_eq!(run.choose("@stay").unwrap_err().kind, DiagnosticKind::Input);
    departure(&mut run);
    let waiting = run.trace().to_vec();
    assert_eq!(
        run.choose("@missing").unwrap_err().kind,
        DiagnosticKind::Input
    );
    assert_eq!(run.advance(0).output, None);
    assert_eq!(run.status(), Status::WaitingForChoice);
    assert_eq!(run.trace(), waiting);
    assert_eq!(run.state(), story.initial_state());
    run.choose("@stay").unwrap();
    let accepted = run.trace().to_vec();
    assert!(run.choose("@travel").is_err());
    assert_eq!(run.trace(), accepted);
    dialogue(&mut run, 4, "@silence");
    assert_eq!(run.advance(1).status, Status::Ended);
    let ended = run.trace().to_vec();
    assert_eq!(run.advance(0).status, Status::Ended);
    assert!(run.choose("@stay").is_err());
    assert_eq!(run.trace(), ended);
}

#[test]
fn option_exit_discards_continuation_and_empty_option_falls_through() {
    let story = compile(
        "s",
        r#"scene @s {
        choice @c {
            option @jump "1" { goto @t }
            option @done "2" { end }
            option @pass "3" {}
        }
        say @after a "a"
        end
    } scene @t { end }"#,
    )
    .unwrap();
    let mut run = start(&story);
    run.advance(1);
    run.choose("@jump").unwrap();
    assert_eq!(run.advance(2).status, Status::Ended);
    assert_eq!(run.scene_id(), "@t");
    assert!(run.trace().iter().any(|e| matches!(
        e.event,
        Event::Transition {
            reason: TransitionReason::Direct,
            ..
        }
    )));
    let mut run = start(&story);
    run.advance(1);
    run.choose("@done").unwrap();
    assert_eq!(run.advance(1).status, Status::Ended);
    assert_eq!(run.scene_id(), "@s");
    let mut run = start(&story);
    run.advance(1);
    run.choose("@pass").unwrap();
    dialogue(&mut run, 1, "@after");
}

#[test]
fn first_second_cycle_stops_before_the_fourth_jump_and_stays_stopped() {
    let story = compile(
        "cycle",
        "scene @first {goto @second} scene @second {goto @first}",
    )
    .unwrap();
    let mut run = start(&story);
    let result = run.advance(3);
    assert_eq!(result.status, STOPPED);
    assert_eq!(result.output, None);
    assert_eq!(run.status(), STOPPED);
    assert_eq!(run.scene_id(), "@second");
    let visited: Vec<_> = run
        .trace()
        .iter()
        .filter(|e| e.event == Event::SceneEntered)
        .map(|e| e.scene_id.as_str())
        .collect();
    assert_eq!(visited, ["@first", "@second", "@first", "@second"]);
    let saved = run.trace().to_vec();
    assert_eq!(run.advance(100), result);
    assert!(run.choose("@any").is_err());
    assert_eq!(run.trace(), saved);
}

#[test]
fn limit_is_per_call_and_preserves_partial_work_inside_branches() {
    let story = compile(
        "budget",
        r#"var x:int=0 scene @s {
        say @a p "hello"
        if x == 0 { set x=5 goto @t } else {end}
    } scene @t { end }"#,
    )
    .unwrap();
    let mut zero = start(&story);
    let before = zero.trace().to_vec();
    assert_eq!(zero.advance(0).status, STOPPED);
    assert_eq!(zero.trace(), before);
    for (limit, x, scene, status) in [
        (1, 0, "@s", STOPPED),
        (2, 5, "@s", STOPPED),
        (3, 5, "@t", STOPPED),
        (4, 5, "@t", Status::Ended),
    ] {
        let mut run = start(&story);
        dialogue(&mut run, 1, "@a");
        assert_eq!(run.advance(limit).status, status);
        assert_eq!(run.state()["x"], Int(x));
        assert_eq!(run.scene_id(), scene);
        assert_eq!(
            run.trace()
                .iter()
                .any(|e| matches!(e.event, Event::StateWritten { new: Int(5), .. })),
            limit >= 2
        );
    }
}

#[test]
fn nested_write_span_and_no_op_write_survive_crlf() {
    for newline in ["\r\n", "\n"] {
        let text = STATION
            .replace("set trust = 1", "set trust = 0")
            .replace('\n', newline);
        let story = compile("station", &text).unwrap();
        let mut run = start(&story);
        departure(&mut run);
        run.choose("@travel").unwrap();
        assert_eq!(run.advance(1).status, STOPPED);
        let write = run
            .trace()
            .iter()
            .find(|e| {
                matches!(
                    e.event,
                    Event::StateWritten {
                        old: Int(0),
                        new: Int(0),
                        ..
                    }
                )
            })
            .unwrap();
        let span = &write.source_span;
        assert_eq!(&text[span.start..span.end], "set trust = 0");
        assert_eq!(run.state()["aboard"], Bool(false));
    }
}
