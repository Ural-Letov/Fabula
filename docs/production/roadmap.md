# Production roadmap

Status: **Proposed**, milestone-based, no guaranteed dates. Solo founder with AI help; avoid expanding scope before evidence.

| Phase | Objective | Exit checkpoint |
|---|---|---|
| 0 — Pre-production | Bootstrap, evaluate stack/grammar/identity and boundaries | Owner approves small PoC and core ADRs |
| 1 — Technical PoC | Headless small narrative interpreter and debug trace | CLI story with choices, state, deterministic tests |
| 2 — Runtime & SDK foundation | Presentation, state/events, core extension API, locale IDs | A simple plugin extends story without core patches |
| 3 — Public vertical slice | Code-first editor, graph, live debug, one demo kit, short VN | Actual workflow demo and reproducible sample |
| 4 — Alpha expansion | Richer authoring, saves, reliable plugin/mod packages, basic localization UI | Compatibility, package policies and verified workflows |
| 5 — Collaborative & localization alpha | Host-based shared workspace; translation review/language packs | Multi-user distinct-file collaboration and safe translations |
| 6 — Beta & ecosystem | Stability, docs, build targets, contribution process, kits and usability | External users create/ship small games, bugs resolved |
| 7 — Long-term | Timelines, route simulation, CRDT, advanced modding, integrations, Hub if justified | Based on real usage; no automatic commitment |

Core principles and requirement IDs in requirements.md apply at all phases. Modding and collaboration are key product commitments even though full delivery is after slice; data IDs, package boundaries, storage and sync policies must be considered early enough to avoid rewrites.

## Current sequence for Milestone A
Follow the [checkpoint plan](milestone-a.md#план-работ). Stop and report after the documentation commit and again after environment verification. Show installation commands before running them. During implementation, commit each step separately. Reassess Rust after the first working prototype under [ADR-0001](../architecture/decisions/0001-milestone-a-rust.md). Later phases require separate approval.

## Working method
Use small issues with objective acceptance criteria and explicit non-goals. Keep docs/ADRs in Git with source. Review each milestone; avoid building a sprawling infrastructure or choosing a library based only on hype. No speculative estimate should be treated as a deadline.
