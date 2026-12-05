// SPDX-License-Identifier: GPL-3.0-or-later
//! Change order FW-1 (root cause RC-1): the firmware's figures are generated
//! from `hardware/aed-main/system-figures.toml`, and the committed
//! `aed-types/src/figures.rs` must be exactly what the generator writes now.
//! If this fails, the table changed (or someone edited the generated file):
//! run `cargo run -p aed-figgen` in `firmware/` and review what moved.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use std::path::Path;

#[test]
fn the_committed_figures_file_matches_the_system_figures_table() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let table = std::fs::read_to_string(root.join(aed_figgen::TABLE_PATH))
        .expect("hardware/aed-main/system-figures.toml must be readable");
    let committed = std::fs::read_to_string(root.join(aed_figgen::OUTPUT_PATH)).unwrap();
    let generated = aed_figgen::generate(&table).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        committed == generated,
        "aed-types/src/figures.rs is stale: run `cargo run -p aed-figgen` in firmware/"
    );
}

#[test]
fn the_figures_come_from_the_table_issue_this_firmware_was_written_for() {
    // A new issue of the table may change meanings, not only numbers: the
    // firmware notes (REV4_NOTES.md) are written against issue 1.
    assert!((aed_types::figures::meta::issue::NOM - 1.0).abs() < f64::EPSILON);
}
