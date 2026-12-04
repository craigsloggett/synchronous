mod adr;

use std::env;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

const USAGE: u8 = 2;

fn main() -> ExitCode {
    // A failed write to stderr leaves nowhere to report it but the exit code.
    run(&mut io::stderr()).map_or(ExitCode::FAILURE, ExitCode::from)
}

fn run(stderr: &mut impl Write) -> io::Result<u8> {
    let mut args = env::args().skip(1);

    if let (Some("adr"), None) = (args.next().as_deref(), args.next()) {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/adr");
        return report(adr::check(&dir), stderr);
    }

    writeln!(stderr, "usage: cargo run -p xtask -- adr")?;
    Ok(USAGE)
}

/// Writes the outcome of the ADR check to `out` and returns the exit code.
fn report(outcome: io::Result<Vec<String>>, out: &mut impl Write) -> io::Result<u8> {
    let problems = match outcome {
        Ok(problems) => problems,
        Err(error) => {
            writeln!(out, "can't read docs/adr: {error}")?;
            return Ok(1);
        }
    };

    for problem in &problems {
        writeln!(out, "docs/adr/{problem}")?;
    }
    Ok(u8::from(!problems.is_empty()))
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    type TestResult = Result<(), Box<dyn Error>>;

    fn reported(outcome: io::Result<Vec<String>>) -> Result<(u8, String), Box<dyn Error>> {
        let mut out = Vec::new();
        let code = report(outcome, &mut out)?;
        Ok((code, String::from_utf8(out)?))
    }

    #[test]
    fn succeeds_quietly_without_problems() -> TestResult {
        assert_eq!(reported(Ok(Vec::new()))?, (0, String::new()));
        Ok(())
    }

    #[test]
    fn fails_and_lists_each_problem() -> TestResult {
        let problems = vec![
            "0001-a.md: first".to_owned(),
            "0002-b.md: second".to_owned(),
        ];
        let expected = "docs/adr/0001-a.md: first\ndocs/adr/0002-b.md: second\n";
        assert_eq!(reported(Ok(problems))?, (1, expected.to_owned()));
        Ok(())
    }

    #[test]
    fn fails_when_the_directory_is_unreadable() -> TestResult {
        let (code, out) = reported(Err(io::Error::other("no such directory")))?;
        assert_eq!(code, 1);
        assert_eq!(out, "can't read docs/adr: no such directory\n");
        Ok(())
    }
}
