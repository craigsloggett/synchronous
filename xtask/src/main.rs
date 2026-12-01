use std::io::{self, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let _ = writeln!(io::stderr(), "usage: cargo run -p xtask -- <command>");
    ExitCode::from(2)
}
