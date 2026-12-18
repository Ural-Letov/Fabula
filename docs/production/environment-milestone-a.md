# План подготовки окружения Milestone A

**Контрольная точка (b) · 19.12.2026** · [ADR-0001](../architecture/decisions/0001-milestone-a-rust.md) · [Критерии приёмки](milestone-a.md)

Цель (b) — проверить инструменты и компоновку на временном примере. **До запуска показать Дане точные команды установки**, включая аргументы и компоненты. После проверки остановиться с отчётом. Создание пакета Fabula относится к (c). План ниже не является отчётом о выполнении.

## 1. Исходное состояние

При первоначальной ревизии обнаружены Windows x64, PowerShell, Git, WinGet и GCC. В PATH не найдены `rustup`, `rustc`, `cargo`, `cl` и `link`. В стандартных каталогах не обнаружены `vswhere.exe` и библиотеки Windows SDK. Это не исключает нестандартной установки.

Перед установкой повторить проверку в новом PowerShell.

```powershell
Get-Command -Name rustup,rustc,cargo,cl,link -CommandType Application -ErrorAction SilentlyContinue
Test-Path -LiteralPath "$HOME\.cargo\bin\rustup.exe"
Test-Path -LiteralPath "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
Test-Path -LiteralPath "${env:ProgramFiles(x86)}\Windows Kits\10\Lib"
```

Если есть Visual Studio Installer, проверить уже установленные компоненты через него. Отсутствие `cl` в обычном PowerShell само по себе не доказывает отсутствие MSVC.

## 2. Подготовить инструменты

1. Для локального эксперимента предлагается `stable-x86_64-pc-windows-msvc`. Сначала проверить наличие инструментов MSVC x64/x86 и Windows SDK. Если их нет, добавить через Visual Studio Installer в подходящей редакции. Подходит нагрузка «Разработка классических приложений на C++» либо отдельные компоненты MSVC и SDK. [Руководство rustup по MSVC](https://rust-lang.github.io/rustup/installation/windows-msvc.html) и [инструкция Microsoft](https://learn.microsoft.com/en-us/windows/dev-environment/rust/setup) описывают варианты установки.
2. Установить [rustup для Windows x64](https://rust-lang.org/tools/install/) со стабильным набором инструментов. При существующей установке rustup использовать её. Выбор MSVC соответствует стандартной конфигурации Windows. Наличие GCC не подтверждает готовность MSVC. Отдельная конфигурация GNU в план не входит.
3. Открыть новый PowerShell. Если команды недоступны, проверить наличие `%USERPROFILE%\.cargo\bin` в PATH. Проверить активную цепочку, версии и компоненты.

```powershell
rustup show active-toolchain
rustc -Vv
cargo --version
rustup component list --installed
cargo fmt --version
cargo clippy --version
```

Ожидается `host: x86_64-pc-windows-msvc`. Если уже настроен другой набор, можно установить нужный через `rustup toolchain install stable-x86_64-pc-windows-msvc` и указывать `+stable-x86_64-pc-windows-msvc` после `cargo` и `rustc` для команд проекта, сохранив глобальную настройку. Для отсутствующих компонентов выбранной цепочки использовать `rustup component add rustfmt clippy --toolchain stable-x86_64-pc-windows-msvc`.

## 3. Проверить компоновку до создания проекта

Во временном каталоге вне Fabula собрать и запустить стандартный пример без зависимостей. Команды выполнять последовательно и остановиться при первой ошибке. Проверка нужна потому, что вывод версий не проверяет компоновщик и системные библиотеки.

```powershell
$probe = Join-Path ([System.IO.Path]::GetTempPath()) ("fabula-probe-" + [guid]::NewGuid())
cargo new --bin --vcs none --name fabula_probe "$probe"
cargo run --offline --manifest-path "$probe\Cargo.toml"
cargo test --offline --manifest-path "$probe\Cargo.toml"
cargo fmt --manifest-path "$probe\Cargo.toml" -- --check
cargo clippy --offline --manifest-path "$probe\Cargo.toml" --all-targets -- -D warnings
```

Успех — все команды завершились с кодом 0 и программа напечатала приветствие. Ноль тестов у шаблона допустим. При ошибке `link.exe` или отсутствии системных библиотек вернуться к проверке MSVC и SDK. Временный пример не включать в дерево Fabula.

**Конец (b).** Зафиксировать версии, активную цепочку, путь временного примера, результат запуска, тестов, rustfmt и Clippy. Указать фактические изменения окружения и оставшиеся проблемы. Остановиться и отчитаться.

## Справка для (c) после перехода к реализации

В существующем репозитории создать один пакет с локальным именем и `publish = false`, `src/lib.rs` и `src/main.rs`. В `rust-toolchain.toml` указать проверенную на (b) версию Rust и компоненты `rustfmt`, `clippy`. Сгенерировать `Cargo.lock` через Cargo. Оба файла включить в Git. Каталог сборки `target/` в коммиты не включать. Сценарий `examples/station.txt` и проверки добавлять по [шагам плана](milestone-a.md#план-работ).

Когда появятся пакет и тесты, выполнить из корня следующие команды. Вариант вызова CLI с путём к файлу пока предложен для локального запуска.

```powershell
cargo build --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked -- examples/station.txt
```

Проверить оба варианта выбора. В отчёте различать готовность инструментов, успешную сборку пакета и прохождение [критериев A](milestone-a.md#приёмка). Эти команды не должны создавать или менять golden-файлы. Только проверенные команды перенести в README.
