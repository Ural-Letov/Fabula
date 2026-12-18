//! Syntax preserves absent IDs and literal spellings for strict validation.
mod lexer;

use crate::{Diagnostic, DiagnosticKind::Syntax, SourceSpan, diagnostic::Source};
use lexer::Token;
use std::collections::VecDeque;

#[derive(Debug)]
pub struct Located<T> {
    pub span: SourceSpan,
    pub value: T,
}

pub type Word = Located<String>;

#[derive(Debug)]
pub struct Script {
    pub declarations: Vec<Located<Declaration>>,
    pub scenes: Vec<Located<Scene>>,
}

#[derive(Debug)]
pub struct Declaration {
    pub name: Word,
    pub ty: Type,
    pub initial: Word,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Type {
    Int,
    Bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operator {
    Equal,
    Greater,
}

#[derive(Debug)]
pub struct Scene {
    pub id: Option<Word>,
    pub body: Block,
}

pub type Block = Vec<Located<Instruction>>;

#[derive(Debug)]
pub enum Instruction {
    Say {
        id: Option<Word>,
        speaker: String,
        text: String,
    },
    Set {
        name: Word,
        literal: Word,
    },
    Choice {
        id: Option<Word>,
        options: Vec<Located<Alternative>>,
    },
    Branch {
        name: Word,
        operator: Located<Operator>,
        literal: Word,
        yes: Block,
        no: Block,
    },
    Jump(Word),
    End,
}

#[derive(Debug)]
pub struct Alternative {
    pub id: Option<Word>,
    pub label: String,
    pub body: Block,
}

pub fn parse(source_id: &str, text: &str) -> Result<Script, Diagnostic> {
    let source = Source {
        id: source_id.into(),
        text: text.into(),
    };
    parse_source(&source)
}

pub(crate) fn parse_source(source: &Source) -> Result<Script, Diagnostic> {
    let mut parser = Parser {
        source,
        tokens: lexer::tokenize(source)?,
        last_end: 0,
    };
    let mut declarations = Vec::new();
    while parser.at("var") {
        declarations.push(parser.declaration()?);
    }
    let mut scenes = vec![parser.scene()?];
    while !parser.at("") {
        scenes.push(parser.scene()?);
    }
    Ok(Script {
        declarations,
        scenes,
    })
}

// The lexer appends an EOF token. Only consume a token after recognizing it.
struct Parser<'a> {
    source: &'a Source,
    tokens: VecDeque<Token<'a>>,
    last_end: usize,
}

impl Parser<'_> {
    fn at(&self, raw: &str) -> bool {
        self.tokens[0].raw == raw
    }

    fn error(&self, message: impl Into<String>) -> Diagnostic {
        let t = &self.tokens[0];
        self.source
            .error(Syntax, self.source.span(t.start, t.end()), message)
    }

    fn take(&mut self) -> Token<'_> {
        let token = self.tokens.pop_front().expect("EOF is never consumed");
        self.last_end = token.end();
        token
    }

    fn expect(&mut self, raw: &str) -> Result<(), Diagnostic> {
        if !self.at(raw) {
            return Err(self.error(format!("expected '{raw}'")));
        }
        self.take();
        Ok(())
    }

    fn located<T>(&self, start: usize, value: T) -> Located<T> {
        Located {
            span: self.source.span(start, self.last_end),
            value,
        }
    }

    fn word(&mut self) -> Word {
        let start = self.tokens[0].start;
        let raw = self.take().raw.to_owned();
        self.located(start, raw)
    }

    fn id(&mut self) -> Option<Word> {
        self.tokens[0].raw.starts_with('@').then(|| self.word())
    }

    fn name(&mut self) -> Result<Word, Diagnostic> {
        let raw = self.tokens[0].raw;
        if !raw.starts_with(|c: char| c.is_ascii_alphabetic())
            || matches!(
                raw,
                "scene"
                    | "var"
                    | "int"
                    | "bool"
                    | "true"
                    | "false"
                    | "say"
                    | "set"
                    | "choice"
                    | "option"
                    | "if"
                    | "else"
                    | "goto"
                    | "end"
            )
        {
            return Err(self.error("expected a non-keyword name"));
        }
        Ok(self.word())
    }

    fn string(&mut self) -> Result<String, Diagnostic> {
        if self.tokens[0].decoded.is_none() {
            return Err(self.error("expected a quoted string"));
        }
        Ok(self.take().decoded.unwrap())
    }

    fn literal(&mut self) -> Result<Word, Diagnostic> {
        let raw = self.tokens[0].raw;
        if matches!(raw, "true" | "false")
            || raw.starts_with(|c: char| c.is_ascii_digit() || c == '-')
        {
            return Ok(self.word());
        }
        Err(self.error("expected an int or bool literal"))
    }

    fn declaration(&mut self) -> Result<Located<Declaration>, Diagnostic> {
        let start = self.take().start;
        let name = self.name()?;
        self.expect(":")?;
        let ty = match self.tokens[0].raw {
            "int" => Type::Int,
            "bool" => Type::Bool,
            _ => return Err(self.error("expected 'int' or 'bool'")),
        };
        self.take();
        self.expect("=")?;
        let initial = self.literal()?;
        Ok(self.located(start, Declaration { name, ty, initial }))
    }

    fn scene(&mut self) -> Result<Located<Scene>, Diagnostic> {
        let start = self.tokens[0].start;
        self.expect("scene")?;
        let id = self.id();
        self.expect("{")?;
        let mut body = Vec::new();
        loop {
            let at = self.tokens[0].start;
            let instruction = match self.tokens[0].raw {
                "say" => {
                    self.take();
                    Instruction::Say {
                        id: self.id(),
                        speaker: self.name()?.value,
                        text: self.string()?,
                    }
                }
                "set" => self.assignment()?,
                "choice" => self.choice()?,
                "if" => self.branch()?,
                "goto" | "end" => self.exit()?,
                _ => return Err(self.error("expected a statement or scene exit (if, goto, end)")),
            };
            let terminal = matches!(
                instruction,
                Instruction::Branch { .. } | Instruction::Jump(_) | Instruction::End
            );
            body.push(self.located(at, instruction));
            if terminal {
                break;
            }
        }
        self.expect("}")?;
        Ok(self.located(start, Scene { id, body }))
    }

    fn assignment(&mut self) -> Result<Instruction, Diagnostic> {
        self.expect("set")?;
        let name = self.name()?;
        self.expect("=")?;
        Ok(Instruction::Set {
            name,
            literal: self.literal()?,
        })
    }

    fn exit(&mut self) -> Result<Instruction, Diagnostic> {
        if self.at("end") {
            self.take();
            Ok(Instruction::End)
        } else {
            self.expect("goto")?;
            Ok(Instruction::Jump(self.id().ok_or_else(|| {
                self.error("expected a scene ID after 'goto'")
            })?))
        }
    }

    fn choice(&mut self) -> Result<Instruction, Diagnostic> {
        self.expect("choice")?;
        let id = self.id();
        self.expect("{")?;
        let mut options = Vec::new();
        while self.at("option") {
            let start = self.take().start;
            let option = Alternative {
                id: self.id(),
                label: self.string()?,
                body: self.block(false)?,
            };
            options.push(self.located(start, option));
        }
        if options.len() < 2 {
            return Err(self.error("a choice needs at least two options"));
        }
        self.expect("}")?;
        Ok(Instruction::Choice { id, options })
    }

    fn branch(&mut self) -> Result<Instruction, Diagnostic> {
        self.expect("if")?;
        let name = self.name()?;
        let op = match self.tokens[0].raw {
            ">" => Operator::Greater,
            "==" => Operator::Equal,
            _ => return Err(self.error("expected '>' or '=='")),
        };
        let start = self.take().start;
        let operator = self.located(start, op);
        let literal = self.literal()?;
        let yes = self.block(true)?;
        self.expect("else")?;
        let no = self.block(true)?;
        Ok(Instruction::Branch {
            name,
            operator,
            literal,
            yes,
            no,
        })
    }

    // Option bodies may fall through. Both arms of a branch must exit.
    fn block(&mut self, require_exit: bool) -> Result<Block, Diagnostic> {
        self.expect("{")?;
        let mut body = Vec::new();
        while self.at("set") {
            let at = self.tokens[0].start;
            let set = self.assignment()?;
            body.push(self.located(at, set));
        }
        if !self.at("}") || require_exit {
            let at = self.tokens[0].start;
            let exit = self.exit()?;
            body.push(self.located(at, exit));
        }
        self.expect("}")?;
        Ok(body)
    }
}
