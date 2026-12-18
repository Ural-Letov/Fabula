# Fabula — repository instructions

## Mission and source of truth
Fabula (working name) is an independent, code-first, extensible engine and integrated authoring environment for visual novels and narrative games. The founder (Даня) owns product and architecture decisions. Do not treat this bootstrap as an implemented codebase or finalized technical specification.

Read [README.md](README.md) and [docs/product/vision.md](docs/product/vision.md) when starting work. Read the relevant documents for the task; [docs/production/vertical-slice.md](docs/production/vertical-slice.md) defines a proposed first delivery scope and [docs/architecture/open-questions.md](docs/architecture/open-questions.md) lists unresolved decisions.

Document status:
- **Confirmed direction**: an explicit user requirement or strongly endorsed product direction. It does not imply a detailed implementation has been chosen.
- **Proposed**: design candidate requiring discussion/approval.
- **Accepted** (ADR): the owner approved the decision within its stated scope. Implementation requires separate evidence.
- **Open**: no decision yet.
- **Deferred**: not part of the current proposed slice; reconsider later.
- **Implemented**: only when independently evidenced by working code/tests. Nothing is marked implemented in this bootstrap.

Do not silently promote proposals to decisions. When a major choice is approved, record it in an ADR under docs/architecture/decisions/ and update affected docs. If docs conflict, show the conflict and ask the founder to resolve it. Do not rely on conversation memory as the sole source of requirements.

## Engineering principles
- Code-first, not code-only: readable narrative scripts are the primary authoring source; visual tools complement them.
- Developer experience matters at 10,000+ lines of dialogue; navigation, diagnostics, and debugging must grow with story size.
- Keep narrative execution separate from rendering and the editor. Design headless tests and explicit state/event interfaces early.
- Extensibility and observability by design: official extensions should use the same public SDK mechanisms as community extensions where feasible.
- Preserve stable identities for scenes, dialogue, states, localization and mod hooks. Do not rely solely on text hashes or line numbers as identity.
- Modding must be opt-in/policy-controlled by the game's creator, reversible and non-destructive; treat untrusted packages and code as a security boundary.
- Collaboration is host-based/offline-friendly in intent; don't assume all file types can be merged by CRDTs.
- Localization must avoid manual keys per language, detect source revisions, preserve context, and enable review; translations are not automatically trustworthy.
- Prefer established libraries over reinventing infrastructure. Avoid premature optimization, plugin marketplaces, cloud dependencies, and generic game-engine scope creep.

## Workflow
1. Inspect repository and applicable instructions before editing. Report observed state (empty, prototype, or existing).
2. For major tasks, identify scope, acceptance criteria, alternatives, risks and unresolved decisions. Do not introduce new architecture, dependencies, licensing choices or compatibility commitments without discussing significant tradeoffs.
3. Implement a small, testable increment after scope is agreed. Preserve user changes and avoid unrelated refactors.
4. Run relevant tests and formatting/lint checks available in the chosen stack. Report what actually ran, failures, limitations and what remains untested. Never claim a test or feature succeeded without evidence.
5. Update relevant documentation and ADRs when behavior or contracts change. Do not mark later milestones complete automatically.
6. Do not commit, push, publish, deploy, delete user files or expose credentials unless authorized for that action.

## Naming and language
- Use practical descriptive names for internal modules; scientific product names are optional and reserved for demonstrated user-facing technologies.
- Keep public API/CLI/format names stable after release, and document migrations; see docs/product/naming-conventions.md.
- Discussions and current internal planning docs may be Russian. Code identifiers and public technical docs should preferably be English; specific public syntax is still open.
- Fabula is a working brand, not a cleared trademark; avoid making legal or market superiority claims.

## Milestone A
Read [the handoff](docs/context/codex-handoff.md), [Milestone A](docs/production/milestone-a.md) and [ADR-0001](docs/architecture/decisions/0001-milestone-a-rust.md). Rust is accepted for A only. Reassess it after the first working prototype. The [grammar](docs/language/milestone-a.md) remains experimental. Keep the scope fixed. Record ambiguities and the simplest working interpretation in [open questions](docs/architecture/open-questions.md).

- Stop and report after (a) documentation, ADR and the first local commit. Show installation commands before running them in (b). Stop and report again after (b) environment verification. In (c) make one local commit per implementation step.
- Use one Cargo package with `publish = false`, tracked `Cargo.lock` and `rust-toolchain.toml`, rustfmt and Clippy. Keep terminal I/O in the CLI. Use only the library's public API from the CLI.
- Separate semantic assertions, cross-process determinism checks and golden comparisons. Never update golden files without explicit owner permission. Use a dedicated command and a separate commit for an authorized update. Normal tests must never write golden files.
