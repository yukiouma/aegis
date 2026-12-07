//! The crate's module surface.
//!
//! `agent-runner` is a utility crate, not a business lib crate, so it
//! has no `tests/public_api.rs` yet — that arrives with the types
//! themselves. What this test pins is the shape the rest of the
//! feature is written against: the five modules exist, each carries
//! its documented stub, and each is reachable from the crate root.

use std::path::{Path, PathBuf};

/// The five modules are public.
///
/// The imports below are the assertion: a module that is not declared
/// `pub mod` in the crate root cannot be named from outside the crate,
/// so this file only compiles when all five are public. Rustc cannot
/// see a module import as a use — a module has no members to bring
/// into scope — so the import is allowed to look unused.
#[allow(unused_imports)]
use agent_runner::{events as _, history as _, model as _, runner as _, tools as _};

/// Every module's stub carries the doc comment that describes what it
/// will hold.
///
/// A stub that is emptied, or that loses its doc comment, fails here
/// rather than failing a reader later.
#[test]
fn every_module_carries_a_documented_stub() {
    for name in ["events", "history", "model", "runner", "tools"] {
        let path = module_source(name);
        let source = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{} must be readable: {error}", path.display()));
        assert!(
            source.lines().any(|line| line.starts_with("//!")),
            "the {name} module must carry a doc comment describing what it will hold"
        );
    }
}

/// The source file of a module, whether it is a `src/<name>.rs` file
/// or a `src/<name>/mod.rs` directory module.
fn module_source(name: &str) -> PathBuf {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let file = src.join(format!("{name}.rs"));
    if file.exists() {
        return file;
    }
    src.join(name).join("mod.rs")
}
