# SDK & extensibility

Статус: **Confirmed direction** — публичный расширяемый SDK; **Proposed** — все конкретные контракты.

## Goal
Third-party developers implement mechanics with public interfaces, not source patches to engine. Built-in and official features should consume the same public APIs where feasible; avoid privileged shortcuts that users cannot reproduce. The engine is specialized, not a closed template.

| Interface family | Potential capability |
|---|---|
| Narrative | Register commands, functions/conditions, controlled transitions, execution waits |
| State | Register schema/types, managed state update, persistence versioning, inspection |
| Events | Publish/subscribe with lifecycle/order/ownership rules |
| Scene/Presentation | Register components, UI, effects, assets and input handled by runtime |
| Editor | Commands, panels, graph representation, inspector and LSP metadata |
| Diagnostics | Validation and errors with source location |
| Debug | Inspection of registered state, lifecycle/events, history, optional snapshot support |
| Localization | Mark translatable units, context, provider interface |
| Package/mod | Manifest, dependencies, declared hooks, overrides, game-level extension policy |

## Extension lifecycle (candidate)
Discover → validate manifest/schema/compatibility → resolve dependencies → authorize privileges → load → register → start → event handling → save/restore if supported → stop/unload. Specify behavior for partial failures; do not hot-unload unsafe extensions without evidence.

A plugin can provide one or several interfaces; not every plugin needs an editor UI. Versioning and migrations essential. Namespace stable IDs; structured diagnostics; define how custom commands appear in graph.
Native library can execute arbitrary code; untrusted player mods must not be silently treated like trusted developer plugins. Decide sandbox or data-only policy and enforce it. Manifest permissions are only a declaration unless enforced.

## Types of extensions
- Plugin: adds capabilities.
- Component: reusable gameplay/UI element.
- Theme: presentation customization.
- Template: starter project/configuration + selected extensions.
- Mod: user-installable game content/mechanics, scoped to target game and author policy.
- Language pack: translation content, optionally localized assets.

## Official kits
| Kit | Desired content | Scope |
|---|---|---|
| Phone Kit | Messages, contacts, notifications, apps/calls/gallery | Lite candidate: messages/notifications only |
| Relationship Kit | Trust, moods, flags and character routes | Later |
| Life Simulation Kit | Calendar, schedules, activities, stats/needs | Later |
| Investigation Kit | Evidence, journal, interrogation, links | Later |
| Exploration Kit | Interactive locations, items/inventory | Later |

First official kit is an executable SDK example and a contract test. Ideally an external package; no runtime source patches or undocumented privileged path. Could choose relationship instead of phone if it better proves minimal API; founder decides. Maintain version compatibility and samples/docs as SDK matures.

## Public contract work before release
- Define module isolation and API language.
- Pick minimum command and state interfaces, source diagnostics and event protocol.
- Define serialization/migrations, schema/version semantics, namespace rules.
- Define trusted vs untrusted code, filesystem/network/cpu restrictions, dependency/installer behavior.
- Provide automated sample tests and clear errors. Avoid claiming all extensions support rollback, live reload or cross-platform delivery.
