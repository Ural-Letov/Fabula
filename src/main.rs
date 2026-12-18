use fabula::{ChoiceOption, PlayerOutput, Status, StopReason, compile, start};
use std::{
    env,
    error::Error,
    fs,
    io::{self, BufRead, Write},
    process::ExitCode,
};

const USAGE: &str = "Usage: fabula <story> [--limit N]";
const DEFAULT_LIMIT: usize = 10_000;

fn main() -> ExitCode {
    match play() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn play() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let path = args.next().ok_or(USAGE)?;
    let limit = match args.next() {
        None => DEFAULT_LIMIT,
        Some(flag) if flag == "--limit" => args
            .next()
            .and_then(|n| n.to_str()?.parse().ok())
            .ok_or(USAGE)?,
        _ => return Err(USAGE.into()),
    };
    if args.next().is_some() {
        return Err(USAGE.into());
    }
    let name = path.to_string_lossy();
    let text = fs::read_to_string(&path).map_err(|error| format!("{name}: {error}"))?;
    let story = compile(&name, &text)?;
    let mut run = start(&story);
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    loop {
        let step = run.advance(limit);
        match step.status {
            Status::Ended => return Ok(()),
            Status::Stopped(StopReason::InstructionLimitExceeded) => {
                return Err(format!(
                    "{name}: instruction limit ({limit}) exceeded in {}",
                    run.scene_id()
                )
                .into());
            }
            Status::Ready | Status::WaitingForChoice => {}
        }
        match step.output {
            Some(PlayerOutput::Dialogue { speaker, text, .. }) => {
                writeln!(output, "{speaker}: {text}")?
            }
            Some(PlayerOutput::Choice { options, .. }) => {
                let id = read_choice(&options, &mut input, &mut output)?;
                run.choose(id)?;
            }
            None => return Err("runtime returned no player output".into()),
        }
    }
}

fn read_choice<'a>(
    options: &'a [ChoiceOption],
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> io::Result<&'a str> {
    for (i, option) in options.iter().enumerate() {
        writeln!(output, "{}. {}", i + 1, option.label)?;
    }
    output.flush()?;
    let mut answer = String::new();
    loop {
        answer.clear();
        if input.read_line(&mut answer)? == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "input ended while waiting for a choice",
            ));
        }
        if let Ok(n) = answer.trim().parse::<usize>()
            && let Some(index) = n.checked_sub(1)
            && let Some(selected) = options.get(index)
        {
            return Ok(&selected.id);
        }
        eprintln!("Enter a number from 1 to {}.", options.len());
    }
}
