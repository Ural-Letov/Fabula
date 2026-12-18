# Architecture overview

Статус общей архитектуры — **Proposed**. Главная цель — сменяемые компоненты, проверяемые контракты и наблюдаемое исполнение.

## Границы первого прототипа

Для [Milestone A](../production/milestone-a.md) принят [ADR-0001](decisions/0001-milestone-a-rust.md). Один Cargo-пакет объединяет библиотеку и CLI. Библиотека проводит разбор и строгую валидацию, исполняет инструкции с `source_span` и хранит состояние в упорядоченных коллекциях. CLI использует только публичный API библиотеки. Player Output, Execution Trace и Diagnostics разделены. У каждого вызова `advance` настраиваемый лимит инструкций. При его превышении возвращается значение остановки с сохранением трассы.

Дальнейшая схема описывает перспективу продукта. В A нет SDK, Directive, snapshot/restore, полноценного Replay API, Studio, сети или графики.

## Концептуальные слои

```text
Studio (IDE / story graph / debugger / preview / direction)
CLI / LSP / headless test harness
             ↓ public services, debug protocol
SDK / extension contracts + tooling APIs
             ↓
Narrative core (script frontend → IR → execution)
State / events / registry / asset references
             ↓ commands/effects
Presentation (renderer, audio, input, UI, animation)
Host/platform, package storage, project services
```

Runtime не знает о Studio; Studio использует документированные интерфейсы runtime, language services и SDK. Сценарий и логика не зависят от кадровой частоты; UI/звуковой backend адаптирует команды и сообщает завершения. Схема не навязывает одну жёсткую иерархию зависимостей.

| Подсистема | Ответственность |
|---|---|
| Language frontend | Lexer/parser, исходные позиции, AST/IR, диагностика, символы |
| Narrative execution | Диалоги, choices, переходы, ожидания, зарегистрированные команды |
| State | Типизированные/проверяемые данные, чтение/изменения, снимки, сохранения |
| Events/Debug | Структурированная трассировка исполнения, pause/step, инспекция |
| Presentation | Композиция 2D, слои, UI, текст, эффекты, аудио, события ввода |
| Assets | Логические ID, ресурсные пакеты, загрузка, локализованные варианты |
| SDK | Регистрация команд/типов, states, events, UI, ресурсы, tooling integration |
| Project system | Манифесты, стабильные IDs, версии, сборка, import/export |
| Packages/mods | VFS/overlay, resolution, schema and permissions, game extension points |
| Locale | Catalog by ID/revision, fallback, extraction, import/validation |
| Workspace | Host, авторизация, sync/revision, локальная копия, reconnect |
| Toolchain | CLI, build, headless validation/test, LSP/diagnostics |

### Предлагаемый поток исполнения для будущего вертикального среза
1. Сценарий разбирается в AST/IR с привязкой к источнику.
2. Runtime исполняет одну повествовательную инструкцию или переходит в ожидание ввода.
3. Изменения состояния проходят через контролируемый интерфейс и отражаются в структурированных событиях.
4. Presenter/CLI отображает текущую реплику/choices, регистрирует выбор.
5. Debugger получает текущую сцену, source span, данные условий, состояния до/после и историю.
6. Внешняя механика подключена через SDK и пользуется теми же контрактами.

Ведущая гипотеза — детерминированное повествовательное ядро, где RNG/время/внешние эффекты изолированы или записываются для replay. Полный детерминизм, откат рендеринга/аудио, сериализация плагинов и произвольный код потребуют отдельных решений.

## Технологический стек (кандидаты)

| Область | Кандидат | Почему / чего проверить |
|---|---|---|
| Runtime | Rust принят для A | Обязательный пересмотр после работающего прототипа по ADR-0001. Альтернативы для оценки — C# и C++ |
| Rendering | wgpu + winit | Не писать собственный backend низкого уровня; проверить text, GUI, render-in-editor, платформы |
| Audio | Kira | Микширование/переходы; проверить совместимость и поддержку |
| Data | Serde + TOML/JSON | Читаемые форматы, версионирование |
| Script extensions | Lua/mlua (или Rhai/другая VM) | Удобство и ограничения, API, save/replay/sandbox |
| Studio | Tauri + TypeScript | UI/Monaco/graph; сложность встраивания runtime/renderer; сравнить с egui/другими |
| Code editor | Monaco + LSP | Инструменты анализа; проверить подключение debugger/source maps |
| Graph | React Flow (при Web UI) | Автоматическая визуализация, производительность 10k+ строк |
| Native extensions | Rust source API, C ABI или WASM | Stable ABI/изоляция/распределение; native ABI Rust нестабилен; не выбирать без исследования |
| Collaboration | Host-based LAN, Yrs/Automerge позднее | Locks for binary, CRDT for compatible text; изучить sync/permissions/security |
| Package storage | Версионированный manifest + архив/VFS | Безопасное монтирование, зависимости, game-specific policy |

Все библиотеки и платформы требуют актуальной проверки совместимости и лицензий перед выбором. Цель первой поставки — Windows как возможный старт, кроссплатформенность желательна, точные цели открыты.

## Репозиторий
Стартовать с одного монорепозитория. Не создавать сразу пустые crates под каждый будущий сервис. Учесть логическое разделение runtime/language/tooling/SDK, физически дробить по реальной необходимости. Условные имена: fabula-core, fabula-runtime, fabula-script, fabula-cli, fabula-analysis, studio/, kits/, examples/. Working brand может измениться; не публиковать публичные идентификаторы до утверждения.

## Моды и DLC
- Base game остаётся неизменной; подключённые content packages видны через логическое пространство ресурсов.
- Mod manager: импорт + активация/выключение; profile/load order и совместимость.
- Manifest: package identity/version, game target, game/engine/API requirements, dependencies, requested permissions, resource/extension declarations.
- Сценарные расширения адресуются стабильными ID и явными hooks/patch operations; ресурсный overlay сам по себе не изменяет структуру сюжета безопасно.
- Стабильность сохранений при включении/отключении пакетов требует версий/миграций и предупреждений. Конфликты семантики нельзя гарантированно определить автоматически.
- Проверка входных архивов (путь, symlink, размер, ресурсы), политика доступа, ограничение исполнения, отсутствие неявного сетевого/файлового доступа. Нативный код нельзя считать безопасным из-за TOML permissions; нужна реально обеспечиваемая изоляция. На старте предпочесть data-only демо.
- Автор игры задаёт моддинг-политику; не предполагать, что все игры обязаны разрешать произвольные изменения.

## Локализация — данные, не дубликат игры
- Стабильная identity, не основанная только на номере строки, пути и тексте. Source revision/hash отдельно.
- Locale catalog: ID → translation, source revision, status, context. Вставки/перестановки сохраняют соответствие; изменённая реплика stale, новая missing.
- Устойчивость ID при внешнем редакторе — ключевой открытый вопрос: явные ID, sidecar/reconciliation или другой подход. Нельзя обещать идеальное скрытое сопоставление произвольного текста.
- Runtime получает локализованный текст по ID, явно задан fallback. Не исполнять перевод как непроверяемый скрипт.
- Перевод — самостоятельный пакет, не требует передачи исходного кода всей игры. Интеграция через mod loader и импорт официальных локализаций.
- Unicode shaping, шрифты, переносы, RTL и plural/format проверяются до заявлений поддержки конкретных языков.
