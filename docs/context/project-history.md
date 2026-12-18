# Project history — condensed handoff

**Update after the bootstrap (2026-12-19).** The founder accepted Rust for [Milestone A](../production/milestone-a.md) with mandatory reassessment after the first working prototype. See [ADR-0001](../architecture/decisions/0001-milestone-a-rust.md). The historical discussion below records the earlier proposal stage.

Source: the conversation about the VN engine preceding bootstrap, including user's requirements, assistant proposals and quoted feedback from Gemini, Z.ai and Claude. This is a curated context, not a verbatim transcript. Other personal conversations are intentionally omitted.

## Why this project exists
The founder is a programmer and also interested in writing, visual art and direction. Has used Unity/C# and studies C++/C#. Wants an achievable standalone project with a strong technical identity, eventually tested by making an original narrative game. In prior discussion about agentic AI, the founder was interested in delegating tedious engineering, tests, tooling and documentation, not giving up product decisions or artistic authorship.

The founder sees space between Ren'Py (personally experienced pain adding custom mechanics, manual debugger work, scale of long scripts) and universal engines plus narrative plugins (too general for this type of game). Rust is interesting, but speed/FPS alone is not a sufficient reason for VN; SDK and flexibility are central. OrbitEngine on Rust was discussed; founder observed low GitHub/itch popularity at the time. This does not establish a market gap by itself. Compare actual workflows before claims.

## Evolution of direction
1. Initial concepts: script text plus visualization of branching/states, modular SDK, independent layers (logic/resources/UI), runtime/editor separation. Proposal: standalone runtime + SDK + Studio, headless execution/LSP.
2. Founder explicitly endorsed code-first as essential because existing developers know code editors; at 10k lines, manual navigation is painful. Do not frame visual editor as replacement. Competitive claim should be usability with large stories.
3. Founder strongly endorsed a debugger in real time, because they remembered building tracking manually in Ren'Py. Live state, breakpoint/history/condition reason, plugin state registration are design targets. Deeper time travel and route exploration discussed but not guaranteed.
4. Founder wants official plugins/templates, particularly phone and life-sim; community can contribute ideas and feel involved. Sample Phone Kit Lite demonstrates SDK via its own public interfaces; official relationship/investigation/exploration ideas also discussed.
5. Technical/historical aesthetic inspiration: unusual cuts, flashbacks, audio/visual juxtaposition as in narrative media the founder appreciates. Not a request to reproduce existing stories/assets; an independent layer/timeline tool can support original work.
6. User added native modding: install/enable in two actions without destructive replacement (Ren'Py mods often needed file copying in their experience). Assistant proposed packages, VFS, manifests, stable scene/dialogue IDs, overlay and extension points, game policy/security.
7. User added collaboration: several people share a project simultaneously, LAN/host as feasible first approach, no obligatory hosted server. Assistant proposed locks/sync first, CRDT for text later, distinguish binaries and Git.
8. User raised localization: small teams lack qualified translators; manual keys per language onerous; ordered lines fragile; volunteer translations require review. Proposed generated stable identity + source revision, extraction, context preview, glossary, human review and language packs; optional local/cloud translation providers later. Need support for multiple languages/presentation and external editors. No chosen storage format.
9. Naming process: literature names (Vellum, Fabula, Verso, Loom), science names (Nabla, Axiom, Manifold, Eigen), narratology (Syuzhet, Chronotope, Diegesis, Poiesis). Gemini favored Nabla for design; Claude/Z.ai favored Fabula for semantics. Cross-model discussion prompted L0–L3 branding system, descriptive internal module names, external conflict checks/public-contract caveat, separate idea pool. Fabula became preferred working brand; user supplied Windows path .fabula, making name practical for starting local work. No formal trademark clearance or final name lock-in.
10. User asked how to transfer chat to Codex; chosen handoff is persistent docs + AGENTS.md rather than rely on memory/full transcript. Bootstrap should not implement code, or silently decide all remaining architecture.

## Founder's explicit priorities
- Modern specialized engine, flexible SDK, code support always retained.
- Manage large texts with good navigation; visuals augment code.
- Live debugger and visual branching as key differentiators.
- Official kits, plugins and participatory community.
- Reversible mods, easy two-click install/activate; no original replacement.
- Shared workspace via LAN/host, simultaneous teamwork.
- Ease translating/updating and reviewing volunteer contributions; avoid brittle line position or manual repetitive keys.
- Show a real vertical slice/own original VN, first local contacts then international audience.

## Previous assistant proposals retained as proposals
Rust/wgpu/winit/Kira/Serde/Lua/Tauri/Monaco/React Flow; LSP; own DSL; headless testing and deterministic VM; public SDK and official plugin integration; mod VFS/permissions; Yrs/Automerge later; localization JSON/XLIFF/PO/CSV/TMX; timeline, community RFC and Hub. Previous details about competitor releases or names are not independently validated. No final language, engine code, license, public ABI, storage format, UI visual design, deadlines or repository configuration has been approved here.

## Context boundaries
Use product docs as source of truth once founder approves/corrects them; do not infer user intent on ambiguous technical details. Keep architectural decisions in ADRs. New chats can consult this document for rationale without reading a very long transcript.
