use crate::{
    Diagnostic, DiagnosticKind, SourceSpan, Story, Value,
    story::{Op, Scene, State},
    syntax::{Located, Operator},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StopReason {
    InstructionLimitExceeded,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Ready,
    WaitingForChoice,
    Ended,
    Stopped(StopReason),
}

#[derive(Debug, Eq, PartialEq)]
pub struct Advance {
    pub status: Status,
    pub output: Option<PlayerOutput>,
}

#[derive(Debug, Eq, PartialEq)]
pub enum PlayerOutput {
    Dialogue {
        id: String,
        speaker: String,
        text: String,
    },
    Choice {
        id: String,
        options: Vec<ChoiceOption>,
    },
}

#[derive(Debug, Eq, PartialEq)]
pub struct ChoiceOption {
    pub id: String,
    pub label: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransitionReason {
    Direct,
    ConditionTrue,
    ConditionFalse,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraceEntry {
    pub seq: usize,
    pub scene_id: String,
    pub source_span: SourceSpan,
    pub event: Event,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Event {
    SceneEntered,
    DialogueEmitted {
        id: String,
    },
    ChoicePresented {
        id: String,
        options: Vec<String>,
    },
    ChoiceSelected {
        id: String,
        option_id: String,
    },
    StateWritten {
        name: String,
        old: Value,
        new: Value,
    },
    ConditionEvaluated {
        name: String,
        lhs: Value,
        operator: Operator,
        rhs: Value,
        result: bool,
    },
    Transition {
        target: String,
        reason: TransitionReason,
    },
    StoryEnded,
}

pub struct Runtime<'a> {
    story: &'a Story,
    scene: &'a Scene,
    state: State,
    trace: Vec<TraceEntry>,
    status: Status,
    // The grammar only allows one level of inline blocks. A selected option
    // drains before the remainder of the scene. A jump discards both slices.
    remaining: &'a [Located<Op>],
    nested: &'a [Located<Op>],
    reason: TransitionReason,
}

/// Start a fresh run of a strictly validated story.
pub fn start(story: &Story) -> Runtime<'_> {
    let scene = &story.scenes()[0];
    let mut runtime = Runtime {
        story,
        scene,
        state: story.initial_state().clone(),
        trace: Vec::new(),
        status: Status::Ready,
        remaining: &scene.body,
        nested: &[],
        reason: TransitionReason::Direct,
    };
    runtime.record(&scene.header, Event::SceneEntered);
    runtime
}

impl Runtime<'_> {
    pub fn state(&self) -> &State {
        &self.state
    }
    pub fn scene_id(&self) -> &str {
        &self.scene.id
    }
    pub fn status(&self) -> Status {
        self.status
    }
    pub fn trace(&self) -> &[TraceEntry] {
        &self.trace
    }

    fn record(&mut self, span: &SourceSpan, event: Event) {
        self.trace.push(TraceEntry {
            seq: self.trace.len() + 1,
            scene_id: self.scene.id.clone(),
            source_span: span.clone(),
            event,
        });
    }

    fn input_error(&self, message: impl Into<String>) -> Diagnostic {
        let span = &self
            .trace
            .last()
            .expect("start records scene entry")
            .source_span;
        self.story
            .source
            .error(DiagnosticKind::Input, span.clone(), message)
    }

    /// Accept an ID from the current choice. No story instructions run here.
    pub fn choose(&mut self, option_id: &str) -> Result<(), Diagnostic> {
        if self.status != Status::WaitingForChoice {
            return Err(self.input_error("no choice is pending"));
        }
        let Op::Choice { id, options } = &self.remaining[0].value else {
            unreachable!("only a scene-level choice can suspend for input")
        };
        let Some(option) = options.iter().find(|item| item.id == option_id) else {
            return Err(self.input_error(format!("unknown option '{option_id}' for '{id}'")));
        };
        self.record(
            &option.span,
            Event::ChoiceSelected {
                id: id.clone(),
                option_id: option.id.clone(),
            },
        );
        self.remaining = &self.remaining[1..];
        self.nested = &option.body;
        self.status = Status::Ready;
        Ok(())
    }

    /// Execute at most the specified number of instructions until output or termination.
    /// Calling this while waiting, stopped or ended never repeats the output.
    pub fn advance(&mut self, limit: usize) -> Advance {
        if self.status == Status::Ready {
            for _ in 0..limit {
                let output = self.execute();
                if output.is_some() || self.status != Status::Ready {
                    return Advance {
                        status: self.status,
                        output,
                    };
                }
            }
            self.status = Status::Stopped(StopReason::InstructionLimitExceeded);
        }
        Advance {
            status: self.status,
            output: None,
        }
    }

    fn execute(&mut self) -> Option<PlayerOutput> {
        let instruction = if let Some((head, rest)) = self.nested.split_first() {
            self.nested = rest;
            head
        } else {
            let (head, rest) = self
                .remaining
                .split_first()
                .expect("every scene has an explicit exit");
            // Keep the choice at the cursor until choose succeeds.
            if !matches!(head.value, Op::Choice { .. }) {
                self.remaining = rest;
            }
            head
        };
        let span = &instruction.span;
        match &instruction.value {
            Op::Say { id, speaker, text } => {
                self.record(span, Event::DialogueEmitted { id: id.clone() });
                return Some(PlayerOutput::Dialogue {
                    id: id.clone(),
                    speaker: speaker.clone(),
                    text: text.clone(),
                });
            }
            Op::Choice { id, options } => {
                self.record(
                    span,
                    Event::ChoicePresented {
                        id: id.clone(),
                        options: options.iter().map(|o| o.id.clone()).collect(),
                    },
                );
                self.status = Status::WaitingForChoice;
                return Some(PlayerOutput::Choice {
                    id: id.clone(),
                    options: options
                        .iter()
                        .map(|o| ChoiceOption {
                            id: o.id.clone(),
                            label: o.label.clone(),
                        })
                        .collect(),
                });
            }
            Op::Set { name, value } => {
                let slot = self
                    .state
                    .get_mut(name)
                    .expect("only declared variables can be written");
                let old = std::mem::replace(slot, *value);
                self.record(
                    span,
                    Event::StateWritten {
                        name: name.clone(),
                        old,
                        new: *value,
                    },
                );
            }
            Op::Branch {
                name,
                operator,
                rhs,
                yes,
                no,
            } => {
                let lhs = self.state[name];
                let result = match (operator, lhs, *rhs) {
                    (Operator::Equal, a, b) => a == b,
                    (Operator::Greater, Value::Int(a), Value::Int(b)) => a > b,
                    _ => unreachable!("comparison types were validated"),
                };
                self.record(
                    span,
                    Event::ConditionEvaluated {
                        name: name.clone(),
                        lhs,
                        operator: *operator,
                        rhs: *rhs,
                        result,
                    },
                );
                (self.nested, self.reason) = if result {
                    (yes.as_slice(), TransitionReason::ConditionTrue)
                } else {
                    (no.as_slice(), TransitionReason::ConditionFalse)
                };
            }
            Op::Jump { scene_index } => {
                let target = &self.story.scenes()[*scene_index];
                self.record(
                    span,
                    Event::Transition {
                        target: target.id.clone(),
                        reason: self.reason,
                    },
                );
                self.scene = target;
                self.remaining = &target.body;
                self.nested = &[];
                self.reason = TransitionReason::Direct;
                self.record(&target.header, Event::SceneEntered);
            }
            Op::End => {
                self.record(span, Event::StoryEnded);
                self.status = Status::Ended;
            }
        }
        None
    }
}
