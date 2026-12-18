# Narrative language — initial requirements

Статус: **Proposed**, examples illustrative only. Working descriptor: Fabula Script. Syuzhet — candidate L2, not public contract.

## Authoring
- DSL readable for scenario writers, primary text authoring for programmers.
- Dialogues and narration, named scenes, labels, choices, conditions, variables, transitions, staging commands, resource references.
- The language isolates narrative instructions from complex custom logic; extension commands registered through SDK.
- Three conceptual tiers: declarative narrative script, embedded scripting for gameplay, deeper extensions (native/WASM etc — open).
- Stable source identities, source spans/diagnostics, namespace collision handling, imports and multi-file project.
- Literal text normally extractable for localization without manual key maintenance. Dynamic text, interpolations, translation variants require explicit semantics.
- Headless testing, breakpoint mapping, static graph extraction and LSP should share frontend services.

Longer-term sketch outside Milestone A. See the [experimental grammar](milestone-a.md) for executable examples planned for A.

```text
scene rooftop:
    background "city_evening"
    show alice at center
    alice: "Ты всё-таки пришёл."
    player: "Я же обещал."
    choice:
        "Остаться":
            alice.trust += 5
            goto confession
        "Уйти":
            goto departure
```

Extension command example (not accepted grammar):

```text
scene investigation:
    detective: "Что-то здесь не сходится."
    evidence.add "letter_01"
    investigation.open_board
    await investigation.completed
    goto conclusion
```

## First prototype
The [experimental Milestone A grammar](milestone-a.md) uses UTF-8, braces, block `if/else`, `//` comments and escaped strings. Strict validation requires project-wide unique IDs on `scene`, `say`, `choice` and `option`. A dot is an ordinary identifier character. Only scenes can be jump targets. Variables must be declared as `int` (i64) or `bool`. Arithmetic is outside A. Every instruction retains its source span. See the [acceptance tests](../production/milestone-a.md#приёмка).

## Deferred / open beyond Milestone A
Syntax style, expression grammar, types/scopes, loops/functions, exceptions, concurrency, event semantics, namespaces, references, encoding and IDs, persistence, file extensions, plugin semantics, localization extraction. Graph rendering may mark dynamic transitions as unresolved; don't claim exhaustive static analysis.

## Invariants to test
- Source errors name the correct file/span and are actionable.
- Unknown labels/duplicate IDs produce diagnostics.
- Same input, initial state and given choices lead to same headless result when no undeclared effects exist.
- Runtime logs state mutation and chosen route.
- Moving an identified instruction does not silently rebind translations/mod hooks to another text unit.
