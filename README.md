# Fabula

**Visual Novel & Narrative Game Engine**

*Stories without boundaries.*

Рабочий документ проекта • Bootstrap v0.1 • 19.12.2026 • Pre-production

Fabula — самостоятельная модульная среда разработки визуальных новелл и повествовательных игр, ориентированная на код, расширяемость, наблюдаемость исполнения и удобство работы с большими историями.

В первом коммите собрана проектная документация. Fabula — рабочее название, юридическая и поисковая доступность не подтверждены. [ADR-0001](docs/architecture/decisions/0001-milestone-a-rust.md) принят. Rust используется как рабочий язык Milestone A с обязательным пересмотром после получения работающего прототипа.

## Начало работы
Прочитать [AGENTS.md](AGENTS.md), [передачу контекста](docs/context/codex-handoff.md) и [границы Milestone A](docs/production/milestone-a.md). [Грамматика DSL](docs/language/milestone-a.md) остаётся экспериментальной. Неоднозначности и рабочие допущения фиксируются в [открытых вопросах](docs/architecture/open-questions.md).

| Контрольная точка | Результат | Когда остановиться |
|---|---|---|
| (a) Документы | Уточнённые требования, принятый ADR и первый локальный коммит | Остановиться и отчитаться до установки инструментов |
| (b) [Окружение](docs/production/environment-milestone-a.md) | Показать команды установки до запуска, затем проверить инструменты и компоновку | Остановиться и отчитаться до создания пакета Fabula |
| (c) [Реализация](docs/production/milestone-a.md#план-работ) | Один Cargo-пакет, одна история, отдельный коммит на каждый шаг | Пересмотреть Rust после работающего прототипа. Выход за рамки A требует решения основателя |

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
