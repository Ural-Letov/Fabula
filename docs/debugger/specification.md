# Narrative Debugger

Статус: **Confirmed direction** — флагманский live debugger; ниже **Proposed** спецификация.

Для [Milestone A](../production/milestone-a.md) требуется отдельная трасса с `source_span`, ID блока выбора и варианта, значениями обоих операндов, предыдущим и новым значениями переменной и причиной перехода. Остановка по лимиту `advance` сохраняет трассу. Семантические проверки, сравнение отдельных процессов и golden-тесты выполняются раздельно. Число событий не фиксируется как контракт. Интерактивная отладка, snapshot/restore и полноценный Replay API остаются за пределами A.

## Key question
Не только «что произошло?», но «почему выбран этот маршрут?». Разработчик не пишет отдельный отладчик для каждой механики. Runtime и SDK предоставляют наблюдаемое исполнение, изменения и контекст.

| Feature | Behavior | Proposed scope |
|---|---|---|
| Live Inspector | Watch registered values, authorized editing in debug mode | Slice |
| Breakpoints | Pause at a dialogue/choice/event/condition by stable ID or source location | Slice |
| Step/continue | Advance narrative steps, show location and pending choice | Slice |
| Condition explanation | Predicate result and relevant observed inputs | Slice |
| Execution History | Structured record of transitions, state writes, choices | Core/slice |
| Plugin Inspector | Registered plugin state/event inspection | Slice via simple SDK |
| Watchpoints | Pause when selected state/condition changes | Later |
| Time Travel | Restore snapshots/replay within defined deterministic boundaries | Later |
| Route Simulator | Bounded scenario exploration with authored tests | Later |
| Coverage Analyzer | Executed vs unexecuted paths, possible static unreachable nodes | Later |
| Save Inspector | Inspect/validate versions, registered states | Later |

## Illustrative trace (not API)
```text
scene=@station op=choice.selected choice=@departure option=@travel
scene=@station state=trust type=int old=0 new=1
scene=@station state=aboard type=bool old=false new=true
scene=@station condition=trust lhs=int(1) op=> rhs=int(0) result=true
transition=@station->@train reason=predicate_true
```

The excerpt omits sequence numbers and spans for brevity. A requires both. Future extensions may also need a component namespace and access controls. Avoid leaking spoilers or debug state in release builds without developer permission.

## Verification
- Run a branch-changing choice headlessly; verify state mutation and final scene.
- Trigger breakpoint, inspect current state, resume.
- Change a permitted value at breakpoint; trace subsequent predicate/result.
- Register one custom component state; debug UI or CLI sees it without custom handwritten panel.
- Verify error reporting for missing condition/jump targets.
- Record which paths were executed, not a blanket claim that all routes are discoverable.

## Open decisions
Stepping semantics, protocol, evaluation order of conditions, debugging of embedded scripts, state mutation permissions, memory/trace limits, serialization, pause/async effects, replay/rollback, external side effects. Arbitrary plugin code may not be statically analyzable or reversible.
