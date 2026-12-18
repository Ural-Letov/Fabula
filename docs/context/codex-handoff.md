# Codex handoff — start here

Bootstrap v0.1 · Fabula (working name)

### Purpose
Carry the context of the long ChatGPT planning discussion into the local project. No executable implementation is being delivered. The folder should become the source of truth; chat is useful for discussions, not for guarantees of persistent context.

### Current instructions after architectural review
The initial read-only review is complete. [ADR-0001](../architecture/decisions/0001-milestone-a-rust.md) accepts Rust for Milestone A only, with mandatory reassessment after the working prototype. Follow [the checkpoint plan](../production/milestone-a.md#план-работ) and [experimental grammar](../language/milestone-a.md). Stop and report after (a) the documentation commit and (b) environment verification. Show installation commands before executing them. Keep one commit per step in (c). Never update golden files without explicit owner permission, a dedicated command and a separate commit.

### Original first prompt (historical context)
```text
Изучи AGENTS.md, README.md и документацию в docs/.
Начни с read-only ревизии нынешней локальной папки: сообщи,
какие исходники, инструменты или настройки действительно существуют.
Сопоставь подтверждённые цели пользователя, предложения и
открытые решения; не принимай последние автоматически.

Фокус ближайшего этапа: минимальный headless runtime Fabula,
исполняющий одну короткую историю с диалогом, выбором,
изменением состояния, условием, переходом и журналом исполнения.
Всё остальное — за рамками первоначального прототипа.

Оцени Rust и альтернативы применительно к задачам проекта.
Предложи минимальный технический план, структуру репозитория,
варианты языка/IR, state/events, стратегию стабильных ID
и проверяемые критерии. Назови риски и вопросы, которые должен
решить я. Уточни, где потребуется эксперимент.
Не меняй файлы и не начинай реализацию до согласования плана.
Не утверждай, что предлагаемые библиотеки или API уже выбраны.
```

### How to continue after approval
Use one issue/phase per task:
- Mention applicable requirement and ADR IDs.
- List scope/non-goals, expected changes and acceptance tests.
- Ask for implementation + evidence from running tests.
- Review diff; approve important contract choices; update docs.
- Maintain tasks/sessions using repo context rather than copying all chat text every time.

### Context and caveats
The working name Fabula is not legally cleared. No timeframe, license, public file extensions, runtime ABI or exact technology brands are fixed. The proposed vertical slice is larger than the first headless PoC. Keep the current work within Milestone A.

Documentation in Russian with English technical identifiers is intentional. Public technical docs can later be written in English. See project-history.md for a compressed record of the discussions, including the reasoning behind the key features and what remains merely proposed.
