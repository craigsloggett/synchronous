//! The engine's interface to the platform shells. `UniFFI` generates each
//! shell's bindings from the items this crate exports.

use std::sync::Arc;

uniffi::setup_scaffolding!();

/// The handle a shell holds to the engine.
#[derive(uniffi::Object)]
pub struct Engine;

#[uniffi::export]
impl Engine {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self)
    }

    /// The version of the engine library the shell is linked against.
    #[must_use]
    pub fn version(&self) -> String {
        env!("CARGO_PKG_VERSION").to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_the_crate_version() {
        assert_eq!(Engine::new().version(), env!("CARGO_PKG_VERSION"));
    }
}
