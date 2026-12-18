# Fabula

**Visual Novel & Narrative Game Engine**

*Stories without boundaries.*

Milestone A · Headless-прототип · 19.12.2026

Fabula — самостоятельная модульная среда разработки визуальных новелл и повествовательных игр, ориентированная на код, расширяемость, наблюдаемость исполнения и удобство работы с большими историями.

В Milestone A работают библиотека и терминальный клиент. В [«Последнем поезде»](examples/station.txt) один выбор меняет переменные, а условие определяет финал. Rust принят для этого прототипа. [Результаты и пересмотр ADR-0001](docs/production/milestone-a-results.md) относятся только к A. Название Fabula рабочее.

## Запуск истории

Проверено на Windows x64 с MSVC и Windows SDK. [План настройки](docs/production/environment-milestone-a.md) описывает подготовку системы. В [rust-toolchain.toml](rust-toolchain.toml) закреплён Rust 1.100.1 с rustfmt и Clippy. В пакете нет сторонних зависимостей. При первом запуске rustup может понадобиться сеть для загрузки инструментов.

В PowerShell из корня проекта выполнить

```powershell
cargo run --locked -- examples/station.txt
```

Ввести номер и нажать Enter. Вариант `1` ведёт в поезд, `2` оставляет героя на перроне. Для повторного прохождения запустить команду заново. Можно передать номер через stdin.

```powershell
"1" | cargo run --locked -- examples/station.txt
"2" | cargo run --locked -- examples/station.txt
```

Свой сценарий можно передать вместо `examples/station.txt`. [Экспериментальная грамматика](docs/language/milestone-a.md) описывает один файл UTF-8. Ошибки сценария выводятся в stderr до первой реплики. Параметр `--limit N` после пути ограничивает число инструкций за вызов `advance` (по умолчанию 10 000). Например, `cargo run --locked -- tests/fixtures/cycle.txt --limit 3` должен завершиться с ошибкой в `@second`.

## Сборка и проверки

```powershell
cargo build --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Проверки можно запускать по группам. Последняя команда печатает текущие трассы в режиме просмотра, без записи файлов.

```powershell
cargo test --locked --test syntax --test validation --test runtime --test cli
cargo test --locked --test determinism
cargo test --locked --test golden
cargo run --locked --example create_goldens
```

Golden-тесты читают `tests/golden/travel.txt` и `tests/golden/stay.txt`. Отсутствие или несовпадение эталона приводит к ошибке. Любое обновление требует явного разрешения основателя, отдельной команды, просмотра разницы и отдельного коммита. Команда первичной записи с `--create` отказывается работать при существующем каталоге.

## Разработка

Начать с [AGENTS.md](AGENTS.md), [передачи контекста](docs/context/codex-handoff.md), [плана и приёмки Milestone A](docs/production/milestone-a.md) и [рабочих допущений](docs/architecture/open-questions.md). Публичные для CLI операции показаны в [src/main.rs](src/main.rs), тест без терминала — в [tests/runtime.rs](tests/runtime.rs). Выход за рамки A требует отдельного решения основателя.

## Карта документов

| Документ | Содержание |
|---|---|
| [Vision](docs/product/vision.md) | Цель, аудитория, позиционирование |
| [Manifesto](docs/product/manifesto.md) | Продуктовые принципы |
| [Requirements](docs/product/requirements.md) | Требования и критерии, статус и приоритет |
| [Naming conventions](docs/product/naming-conventions.md) | Архитектура бренда и именование |
| [Technology registry](docs/product/technology-registry.md) | Кандидаты, риски, idea pool |
| [Competitive research](docs/product/competitive-analysis.md) | Гипотезы и план проверки конкурентов |
| [Architecture](docs/architecture/overview.md) | Предлагаемое устройство, стек |
| [Open questions](docs/architecture/open-questions.md) | Решения, которые предстоит принять |
| [ADR template](docs/architecture/decisions/TEMPLATE.md) | Фиксация утверждённых решений |
| [Narrative language](docs/language/specification.md) | Требования к языку, иллюстративный синтаксис |
| [SDK](docs/sdk/specification.md) | Контракты расширений и границы безопасности |
| [Studio](docs/editor/design.md) | UX, граф, совместная разработка, локализация |
| [Debugger](docs/debugger/specification.md) | Наблюдаемость, события, проверка маршрутов |
| [Roadmap](docs/production/roadmap.md) | Этапы, приоритеты, контрольные точки |
| [Vertical slice](docs/production/vertical-slice.md) | Предлагаемый минимальный срез |
| [Project history](docs/context/project-history.md) | Сжатая история решений и мотивация |
| [Codex handoff](docs/context/codex-handoff.md) | Первый запрос и инструкции |

## Статусы решений
**Confirmed direction** — явно заданная или поддержанная основателем цель. **Proposed** — предложение. **Accepted** в ADR — принятое решение в указанных границах. **Open** — вопрос открыт. **Deferred** — отложено. **Implemented** — доказано рабочим кодом и проверками.

При расхождениях обсуждать их с владельцем проекта и обновлять документацию после принятия решения. Не путать приоритет продукта с обязательным объёмом первого релиза.
