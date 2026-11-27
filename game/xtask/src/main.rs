//! Workspace tasks: `cargo xtask <gen|ownership|scaffold|gate|status|mp-audit> [args]`.
//! The tasks themselves are small Python scripts under `tools/`.

use std::path::PathBuf;
use std::process::{exit, Command};

fn main() {
    let mut args = std::env::args().skip(1);
    let task = args.next().unwrap_or_default();
    let script = match task.as_str() {
        "gen" => "gen.py",
        "ownership" => "ownership.py",
        "scaffold" => "scaffold.py",
        "gate" => "gate.py",
        "status" => "status.py",
        "mp-audit" => "mp_audit.py",
        _ => {
            eprintln!("usage: cargo xtask <gen|ownership|scaffold|gate|status|mp-audit> [args]");
            exit(2);
        }
    };
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().expect("workspace root").to_path_buf();
    let status = Command::new("python3").arg(root.join("tools").join(script)).args(args).current_dir(&root).status().expect("failed to run python3");
    exit(status.code().unwrap_or(1));
}
