//! `kv <FILE> <command>`: a command-line front end for the key-value store.

use std::io::{self, Write};
use std::process::ExitCode;

use kv_store::{KvError, Store, execute, parse_command};

fn real_main() -> Result<u8, KvError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((file, words)) = args.split_first() else {
        return Err(KvError::Usage(
            "usage: kv <FILE> set KEY VALUE | get KEY | del KEY | list | compact | stats".into(),
        ));
    };
    let cmd = parse_command(words)?;
    let mut store = Store::open(file)?;
    let stdout = io::stdout();
    let mut out = stdout.lock();
    let code = execute(&mut store, cmd, &mut out)?;
    out.flush()?;
    Ok(code)
}

fn main() -> ExitCode {
    match real_main() {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(2)
        }
    }
}
