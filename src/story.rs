//! Validate an entire project before exposing an executable story.
use std::collections::BTreeMap;

use crate::{
    Diagnostic,
    DiagnosticKind::Validation,
    SourceSpan,
    diagnostic::Source,
    syntax::{self, Instruction, Located, Operator, Type, Word},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value {
    Int(i64),
    Bool(bool),
}

impl Value {
    pub fn ty(self) -> Type {
        match self {
            Self::Int(_) => Type::Int,
            Self::Bool(_) => Type::Bool,
        }
    }
}

pub type State = BTreeMap<String, Value>;
pub type Block = Vec<Located<Op>>;

#[derive(Debug)]
pub struct Story {
    pub(crate) source: Source,
    scenes: Vec<Scene>,
    initial: State,
}

impl Story {
    pub fn scenes(&self) -> &[Scene] {
        &self.scenes
    }
    pub fn initial_state(&self) -> &State {
        &self.initial
    }
    pub fn source_text(&self) -> &str {
        &self.source.text
    }
}

#[derive(Debug)]
pub struct Scene {
    pub id: String,
    pub header: SourceSpan,
    pub body: Block,
}

#[derive(Debug)]
pub struct Alternative {
    pub id: String,
    pub label: String,
    pub span: SourceSpan,
    pub body: Block,
}

#[derive(Debug)]
pub enum Op {
    Say {
        id: String,
        speaker: String,
        text: String,
    },
    Choice {
        id: String,
        options: Vec<Alternative>,
    },
    Set {
        name: String,
        value: Value,
    },
    Branch {
        name: String,
        operator: Operator,
        rhs: Value,
        yes: Block,
        no: Block,
    },
    Jump {
        scene_index: usize,
    },
    End,
}

/// Check declarations, stable IDs and all paths, including unreachable code.
pub fn compile(source_id: &str, text: &str) -> Result<Story, Diagnostic> {
    let source = Source {
        id: source_id.into(),
        text: text.into(),
    };
    let script = syntax::parse_source(&source)?;
    let mut initial = State::new();
    let mut declarations = BTreeMap::new();
    for declaration in script.declarations {
        let d = declaration.value;
        register(&source, &mut declarations, &d.name)?;
        let value = literal(&source, &d.initial, d.ty)?;
        initial.insert(d.name.value, value);
    }

    // Resolve forward jumps against scene declarations only. Use a separate
    // registry for uniqueness so even cross-kind collisions point at both sites.
    let mut targets = BTreeMap::new();
    for (index, scene) in script.scenes.iter().enumerate() {
        if let Some(id) = &scene.value.id {
            targets.insert(id.value.clone(), index);
        }
    }
    let mut validator = Validator {
        source: &source,
        variables: &initial,
        ids: BTreeMap::new(),
        targets,
    };
    let mut scenes = Vec::new();
    for scene in script.scenes {
        let id = validator.id(scene.value.id, "scene", &scene.span)?;
        let header = source.span(scene.span.start, id.span.end);
        scenes.push(Scene {
            id: id.value,
            header,
            body: validator.block(scene.value.body)?,
        });
    }
    Ok(Story {
        source,
        scenes,
        initial,
    })
}

fn register(
    source: &Source,
    registry: &mut BTreeMap<String, SourceSpan>,
    word: &Word,
) -> Result<(), Diagnostic> {
    if let Some(first) = registry.get(&word.value) {
        let (line, col) = source.position(first.start);
        return Err(source.error(
            Validation,
            word.span.clone(),
            format!("duplicate '{}', first declared at {line}:{col}", word.value),
        ));
    }
    registry.insert(word.value.clone(), word.span.clone());
    Ok(())
}

fn literal(source: &Source, word: &Word, expected: Type) -> Result<Value, Diagnostic> {
    let value = match word.value.as_str() {
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        n => Value::Int(n.parse().map_err(|_| {
            source.error(
                Validation,
                word.span.clone(),
                "integer literal outside i64 range",
            )
        })?),
    };
    if value.ty() != expected {
        return Err(source.error(
            Validation,
            word.span.clone(),
            format!("expected {expected:?}, found {:?}", value.ty()),
        ));
    }
    Ok(value)
}

struct Validator<'a> {
    source: &'a Source,
    variables: &'a State,
    ids: BTreeMap<String, SourceSpan>,
    targets: BTreeMap<String, usize>,
}

impl Validator<'_> {
    fn id(
        &mut self,
        word: Option<Word>,
        keyword: &str,
        span: &SourceSpan,
    ) -> Result<Word, Diagnostic> {
        let at = span.start + keyword.len();
        let id = word.ok_or_else(|| {
            self.source.error(
                Validation,
                self.source.span(at, at),
                format!("missing stable ID after '{keyword}'"),
            )
        })?;
        register(self.source, &mut self.ids, &id)?;
        Ok(id)
    }

    fn variable_type(&self, name: &Word) -> Result<Type, Diagnostic> {
        self.variables
            .get(&name.value)
            .map(|v| v.ty())
            .ok_or_else(|| {
                self.source.error(
                    Validation,
                    name.span.clone(),
                    format!("undeclared variable '{}'", name.value),
                )
            })
    }

    fn block(&mut self, body: syntax::Block) -> Result<Block, Diagnostic> {
        let mut ops = Vec::new();
        for Located { span, value } in body {
            let op = match value {
                Instruction::Say { id, speaker, text } => Op::Say {
                    id: self.id(id, "say", &span)?.value,
                    speaker,
                    text,
                },
                Instruction::Choice { id, options } => {
                    let id = self.id(id, "choice", &span)?.value;
                    let mut alternatives = Vec::new();
                    for option in options {
                        let item = option.value;
                        alternatives.push(Alternative {
                            id: self.id(item.id, "option", &option.span)?.value,
                            label: item.label,
                            span: option.span,
                            body: self.block(item.body)?,
                        });
                    }
                    Op::Choice {
                        id,
                        options: alternatives,
                    }
                }
                Instruction::Set { name, literal: raw } => {
                    let value = literal(self.source, &raw, self.variable_type(&name)?)?;
                    Op::Set {
                        name: name.value,
                        value,
                    }
                }
                Instruction::Branch {
                    name,
                    operator,
                    literal: raw,
                    yes,
                    no,
                } => {
                    let ty = self.variable_type(&name)?;
                    if operator.value == Operator::Greater && ty != Type::Int {
                        return Err(self.source.error(
                            Validation,
                            operator.span,
                            "'>' requires two integers",
                        ));
                    }
                    Op::Branch {
                        name: name.value,
                        operator: operator.value,
                        rhs: literal(self.source, &raw, ty)?,
                        yes: self.block(yes)?,
                        no: self.block(no)?,
                    }
                }
                Instruction::Jump(target) => {
                    let scene_index =
                        self.targets.get(&target.value).copied().ok_or_else(|| {
                            self.source.error(
                                Validation,
                                target.span,
                                format!("'{}' is not a declared scene", target.value),
                            )
                        })?;
                    Op::Jump { scene_index }
                }
                Instruction::End => Op::End,
            };
            ops.push(Located { span, value: op });
        }
        Ok(ops)
    }
}
