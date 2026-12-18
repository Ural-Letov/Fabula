use fabula::{Status, TraceEntry, compile, start};

pub const ROUTES: [&str; 2] = ["@travel", "@stay"];

/// Run through the public API without a terminal or a replay mechanism.
pub fn station(answer: &str) -> (String, Vec<TraceEntry>) {
    let source = include_str!("../../examples/station.txt");
    assert!(!source.contains('\r'), "the station fixture must use LF");
    let story = compile("station.txt", source).unwrap();
    let mut run = start(&story);
    let mut replies = std::iter::once(answer);
    let mut output = Vec::new();
    for _ in 0..32 {
        let step = run.advance(100);
        if let Some(item) = step.output {
            output.push(item);
        }
        match step.status {
            Status::Ready => {}
            Status::WaitingForChoice => run
                .choose(replies.next().expect("unexpected extra choice"))
                .unwrap(),
            Status::Stopped(reason) => panic!("unexpected stop: {reason:?}"),
            Status::Ended => {
                assert!(replies.next().is_none(), "story ended before choice");
                let report = format!(
                    "output={output:?}\nstate={:?}\nscene={:?}\nstatus={:?}",
                    run.state(),
                    run.scene_id(),
                    run.status()
                );
                return (report, run.trace().to_vec());
            }
        }
    }
    panic!("station did not end within 32 advances");
}
