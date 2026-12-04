//! Runs the `xtask` binary to check its exit codes.

use std::io;
use std::process::Command;

fn exit_code(args: &[&str]) -> io::Result<Option<i32>> {
    let status = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .status()?;
    Ok(status.code())
}

#[test]
fn rejects_missing_unknown_and_extra_arguments() -> io::Result<()> {
    for args in [&[][..], &["unknown"], &["adr", "extra"]] {
        assert_eq!(exit_code(args)?, Some(2), "{args:?}");
    }
    Ok(())
}

#[test]
fn accepts_the_adrs_in_this_repository() -> io::Result<()> {
    assert_eq!(exit_code(&["adr"])?, Some(0));
    Ok(())
}
