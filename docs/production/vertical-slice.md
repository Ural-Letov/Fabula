# Vertical slice v0.1 — proposed

Revision 2026-12-19. Goal: prove the distinctive workflow, not ship a competitor-complete engine. Owner confirmation required before full implementation. Separately distinguish technical PoC from public vertical slice.

## Milestone A — first executable prototype (headless)
The [agreed Milestone A scope and acceptance tests](milestone-a.md) cover one short story with two endings, strict validation, bounded execution, cross-process determinism and separate golden tests. The CLI consumes only the library's public API. Player Output, Execution Trace and Diagnostics remain separate.

See the [experimental DSL](../language/milestone-a.md), [accepted ADR-0001](../architecture/decisions/0001-milestone-a-rust.md), [environment plan](environment-milestone-a.md) and [prototype results and Rust review](milestone-a-results.md). Milestones B and C remain separate proposals.

## Milestone B — minimal SDK/presentation foundation
- Register at least one external command and a managed state value through public API.
- Minimal presentation with background, sprite/text, input, basic transition and audio as agreed; UI and narrative logic separate.
- Dialogue localization: extract by stable ID, import second locale, select language, mark changed original stale and fallback for missing translation.
- Basic package/data model groundwork. If feasible import a data-only mod that extends one scene or translation; disable restores base. Full mod manager not required here.
- Save/state snapshot scope explicitly agreed; complex rollback and persistence migrations later.

## Milestone C — public-facing vertical slice
| Required candidate | Evidence |
|---|---|
| Narrative runtime | Play a complete mini-story with meaningful branch |
| Editor | Code editor, syntax and diagnostics/navigation; run from source |
| Read-only graph | Accurate static transitions, source links, unresolved edges marked |
| Live debugger | Pause/step/continue, state inspection/edit, condition reason and execution history |
| Minimal SDK | Official kit (prefer Phone Kit Lite: messages and notifications) working via public mechanisms without changing core |
| Showcase | Short original demo (5–10 minutes is a target, not a requirement), debug walkthrough and SDK integration |
| Localization groundwork | Reorder/insert preserves IDs; edited source marks stale; secondary language demonstration |
| Headless tests | Deterministic paths and minimal diagnostics |

### Optional, only if not delaying core
- Demonstrate install & activate one data-only mod or language pack without replacing original files.
- Prototype host session with distinct-file edits (architecture design first).
- Basic save/restore across the demo; an advanced timeline.

### Explicitly deferred
Full graph round-trip editor, exhaustive route exploration, advanced time travel, 3D, skeletal animation, plugin marketplace/hub, CRDT same-file multiedit, full cinematic timeline, full localization review UI, translation memory/AI providers, cloud services, native untrusted plugins, Steam Workshop.

## Public demo sequence (proposal)
0:00–0:15 original scene; 0:15–0:30 code; 0:30–0:45 graph; 0:45–1:20 live debug and transition reason; 1:20–1:55 install/use simple SDK kit; end with name/link and invitation. Show only features actually working. A later long-form video can compare 10k+ script navigation and fan localization/modding.

## Quality gates
Before demo: reproducible build/run, tests and no critical known data-loss/security bugs in the shown workflows, documented limitations and platform. Freeze scope when first prototype is approved; change via explicit decision when needed.
