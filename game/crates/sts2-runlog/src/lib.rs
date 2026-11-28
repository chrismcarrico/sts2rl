//! Run logs for the STS2 simulator: a record of everything that happened in a run, built for
//! looking at runs one decision and one fight action at a time.
//!
//! [`driver::play`] plays a run with a [`policy::Policy`]; a [`recorder::Recorder`] turns it into
//! a [`schema::RunDoc`]; a [`writer::BatchWriter`] stores a batch of runs under one directory.
//! The `sts2-runlog` binary is the command-line front end. The format is described in
//! `README.md` next to this crate's `Cargo.toml`.

pub mod augments;
pub mod codes;
pub mod driver;
pub mod names;
pub mod policy;
pub mod recorder;
pub mod schema;
pub mod snapshot;
pub mod writer;

pub use driver::{play, Options, RunSpec};
pub use policy::Policy;
pub use recorder::Recorder;
pub use schema::*;
pub use writer::BatchWriter;
