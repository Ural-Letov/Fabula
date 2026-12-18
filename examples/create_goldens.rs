//! Initial baseline only. Preview by default, never replace an existing directory.
#[path = "../tests/support/journal.rs"]
mod journal;
#[path = "../tests/support/mod.rs"]
mod support;

use std::{
    env, fs,
    io::{self, Write},
};

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let create = match args.as_slice() {
        [] => false,
        [arg] if arg == "--create" => true,
        _ => return Err(io::Error::other("expected no arguments or --create")),
    };
    let files = support::ROUTES.map(|answer| {
        let (_, trace) = support::station(answer);
        (journal::path(answer), journal::render(&trace))
    });
    if create {
        fs::create_dir(journal::directory())?;
    }
    for (path, text) in files {
        if create {
            fs::File::create_new(&path)?.write_all(text.as_bytes())?;
        }
        println!("{}\n{text}", path.display());
    }
    Ok(())
}
