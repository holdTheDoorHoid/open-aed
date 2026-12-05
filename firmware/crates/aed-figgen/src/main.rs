// SPDX-License-Identifier: GPL-3.0-or-later
//! `cargo run -p aed-figgen` (from `firmware/`): regenerate
//! `crates/aed-types/src/figures.rs` from `../hardware/aed-main/system-figures.toml`.
//! With `--check` it only reports whether the committed file is current.

use std::process::ExitCode;

fn main() -> ExitCode {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let table = root.join(aed_figgen::TABLE_PATH);
    let output = root.join(aed_figgen::OUTPUT_PATH);
    let check = std::env::args().any(|a| a == "--check");
    let text = match std::fs::read_to_string(&table) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("cannot read {}: {e}", table.display());
            return ExitCode::FAILURE;
        }
    };
    let generated = match aed_figgen::generate(&text) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let current = std::fs::read_to_string(&output).unwrap_or_default();
    if check {
        if current == generated {
            println!("{} is current", output.display());
            return ExitCode::SUCCESS;
        }
        eprintln!(
            "{} is out of date: run `cargo run -p aed-figgen`",
            output.display()
        );
        return ExitCode::FAILURE;
    }
    if let Err(e) = std::fs::write(&output, generated) {
        eprintln!("cannot write {}: {e}", output.display());
        return ExitCode::FAILURE;
    }
    println!("wrote {}", output.display());
    ExitCode::SUCCESS
}
