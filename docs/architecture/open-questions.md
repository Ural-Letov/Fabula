# Open questions and decision backlog

Решения для [Milestone A](../production/milestone-a.md) ограничены первым прототипом. [ADR-0001](decisions/0001-milestone-a-rust.md) принят. Rust обязателен для A и подлежит пересмотру после работающего прототипа. [Грамматика](../language/milestone-a.md) остаётся экспериментальной. Долгосрочные вопросы перечислены ниже.

## Допущения Milestone A

При неоднозначности записывать здесь простейшую трактовку для A и способ её проверки. Эти допущения можно уточнять по результатам эксперимента. Расширение границ этапа требует разрешения основателя.

| Связь | Неоднозначность | Рабочая трактовка и способ проверки |
|---|---|---|
| AQ-02 | Когда `advance` возвращает управление | На одной реплике, выборе, завершении или остановке. Повторный вызов в ожидании или конечном состоянии ничего не меняет. Проверить A-03 |
| AQ-02 | Единица и граница лимита | Считать исполненные инструкции, включая условие и отдельный `goto`. События не расходуют лимит. Параметр передаётся при вызове, ноль останавливает готовый запуск сразу. При лимите N остановиться перед попыткой выполнить инструкцию N + 1. Проверить A-10 |
| AQ-03 | Какие блоки нужны в первом примере | Достаточно завершающего сцену `if/else` с обязательным выходом из обеих веток. В `option` допускаются присваивания и необязательный `goto` или `end`. Проверить продолжение после выбора и оба досрочных выхода |
| AQ-03 | Комментарии и набор экранирований | Вне строки `//` действует до конца строки. В строке поддержать `\"`, `\\`, `\n`, `\r`, `\t`. Проверить неизвестную последовательность и буквальный `//` |
| AQ-04 | Форма и область идентификатора | Один исходник составляет весь проект A. Один реестр на проект для четырёх видов узлов. После `@` — латинская буква, далее буквы, цифры, `_` и `.`. Сравнивать целиком с учётом регистра. Пропущенный ID обнаруживать при строгой валидации. Проверить A-05 |
| AQ-04 | Единицы координат | Хранить полуоткрытый диапазон исходных байтов UTF-8. Для диагностики считать строки и столбцы с единицы по скалярам Unicode, CRLF считать одним переносом. Проверить A-06 |
| AQ-05 | Область состояния и сравнения | На запуск одна таблица объявленных переменных. Для присваивания достаточно литерала, для условия — сравнения с литералом через `==` или целочисленное `>`. Проверить крайние знаковые литералы и несовместимость типов |
| AQ-06 | Как сравнить процессы без расширения CLI | Родитель запускает один тестовый сценарий в двух отдельных процессах. Упорядоченные отчёты сравнивает целиком. Эталоны к A-07 не привлекаются |
| AQ-06 | Первичная фиксация эталонов | Первую запись отсутствующих эталонов выполнять отдельной командой без перезаписи, с просмотром содержимого и отдельным коммитом. Любая замена требует явного разрешения Дани, отдельной команды и отдельного коммита. Обычные тесты не создают и не обновляют файлы |
| AQ-08 | Конкретная версия Rust | В `rust-toolchain.toml` закреплена проверенная на (b) версия 1.100.1 с rustfmt и Clippy. Сборку проверять с `Cargo.lock` |

### Локальные соглашения реализации A

- **AQ-02**. Внутренний CLI принимает путь и необязательный `--limit N` после него. Значение по умолчанию — 10 000 инструкций на один вызов. В тесте цикла CLI передаётся 3. Через API лимит указывается явно при каждом вызове.
- **AQ-03**. Первая ошибка останавливает компиляцию. Для повторного определения сообщение включает строку и столбец первого. Остальные ошибки автор увидит после исправления первой.
- **AQ-04**. В строковых ID библиотеки сохраняется `@`, например `choose("@travel")`. CLI принимает номер с единицы и переводит его в ID только среди показанных вариантов.
- **AQ-08**. Локальное имя пакета и бинарной цели — `fabula`. Номер версии в Cargo и вызов CLI остаются внутренними для A.

## Вопросы для следующих решений

| ID | Вопрос | Варианты/риски | Когда |
|---|---|---|---|
| AQ-01 | Язык ядра после A | [Технический пересмотр](../production/milestone-a-results.md) выполнен. Основателю оценить удобство разработки и выбрать дальнейший язык | После работающего прототипа |
| AQ-02 | Модель исполнения | Interpreter/IR/VM, шаги, async waits, deterministic test; не строить сложный компилятор без необходимости | P0 |
| AQ-03 | Синтаксис языка | Собственный DSL или существующий scripting frontend; грамматика, ошибки, namespaces, semantics | P0 |
| AQ-04 | Стабильные ID | Inline IDs, sidecar, AST tracking, ручное разрешение неоднозначностей; внешнее редактирование и поддержка модов | P0 |
| AQ-05 | State model | Типы/скоупы/сохранения, side effects, RNG, персистентные данные плагинов | P0 |
| AQ-06 | Debug protocol | In-process/events vs RPC, stop/step rules, source mapping, history cost | P0/P1 |
| AQ-07 | SDK baseline | Реестр команд и состояния, extension boundaries; стабильность, permissions, native ABI | За пределами A |
| AQ-08 | Repo/toolchain/platform | Для A один Cargo-пакет. Открыты долгосрочная структура, поддерживаемые платформы и поставка | После A |
| AQ-09 | Renderer/input/text/audio | wgpu/winit/Kira vs other; Unicode shaping, accessibility, localization, GPU preview integration | P1 |
| AQ-10 | Studio technology | Tauri + TS/Monaco/React Flow vs native egui etc; preview and process model | P1 |
| AQ-11 | DSL ↔ graph | Read-only graph first; dynamic jumps, unresolved nodes, roundtrip preservation comments/format | P1/P2 |
| AQ-12 | Mod packaging | Manifest, stable identity, dependency semantics, resource overlay, patch operations, save compatibility | P1/P2 |
| AQ-13 | Untrusted code | Threat model, sandbox, data-only initial payloads, permissions, integrity signing, resource quotas | P1/P2 |
| AQ-14 | Locale catalog | Format, locale tags/fallback, revisions, source text extraction, ICU/plural, translation package/review | P1/P2 |
| AQ-15 | Collaboration | Discovery/connect/auth, locking & storage, backups/conflict resolution, disconnect; CRDT for text; Git integration | P2 |
| AQ-16 | License/business model | Open-source core, editor licensing, assets/plugins rights, commercial use, distribution | Before public release |
| AQ-17 | Branding | Fabula conflicts, domain/org/crate/CLI names, trademark; slogans and technologies | Before public release |
| AQ-18 | Metrics | Performance and memory budget, authoring scale, accessibility, testing, objective competitor comparison | P1/P2 |
| AQ-19 | Packaging/updates | Build formats, platform installers, compatibility/migrations and distribution | P1/P2 |
| AQ-20 | Feedback/community | Contribution process, RFC scope, authorship, official kits/third-party quality | P2 |
| AQ-21 | AI provider privacy | Local/cloud choice, context scope, terms, approval workflow, glossary quality | P3 |

## Примечание по рискам
Самые трудоёмкие части — не скорость рендеринга, а корректные состояния, стабильные public contracts, безопасная расширяемость, text/render integration, совместные изменения, локализация при рефакторинге. Не обещать конвертацию произвольного кода в граф, перебор всех бесконечных маршрутов или универсальный rollback внешних side effects.

## Принятие решения
Для существенного решения использовать ADR template. Указать критерии, доказательства, trade-offs, ограничения и способ пересмотра. После утверждения актуализировать требования, AGENTS.md при необходимости и соответствующие specs.
