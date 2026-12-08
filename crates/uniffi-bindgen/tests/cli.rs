//! Runs the `uniffi-bindgen` binary to check that it's `UniFFI`'s generator.

use std::io;
use std::process::Command;

#[test]
fn offers_the_generate_command() -> io::Result<()> {
    let output = Command::new(env!("CARGO_BIN_EXE_uniffi-bindgen"))
        .arg("--help")
        .output()?;
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("generate"));
    Ok(())
}
