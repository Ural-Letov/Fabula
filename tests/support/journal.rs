use fabula::TraceEntry;
use std::{fmt::Write, path::PathBuf};

pub fn directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden")
}

pub fn path(answer: &str) -> PathBuf {
    directory().join(format!("{}.txt", answer.trim_start_matches('@')))
}

// Test-only representation. Pin the toolchain and retain the whole typed event
// so adding a field cannot silently escape review.
pub fn render(trace: &[TraceEntry]) -> String {
    let mut result = String::new();
    for TraceEntry {
        seq,
        scene_id,
        source_span,
        event,
    } in trace
    {
        writeln!(
            result,
            "{seq} {scene_id} {}[{}..{}] {event:?}",
            source_span.source_id, source_span.start, source_span.end
        )
        .unwrap();
    }
    result
}
