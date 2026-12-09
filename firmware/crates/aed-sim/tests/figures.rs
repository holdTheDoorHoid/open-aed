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
fn the_figures_issue_is_the_tables_own_issue_and_not_older_than_issue_5() {
    // Tied to the table's own `[meta] issue` line (integrator request), so a
    // new issue needs only `cargo run -p aed-figgen`; the staleness test above
    // still fails if figures.rs was not regenerated. Issue 5 is the oldest
    // this firmware's notes and limits are written against (since revision
    // 0.5 batch 2; batch 1 had issue 4, pass 4 issue 2).
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let table = std::fs::read_to_string(root.join(aed_figgen::TABLE_PATH)).unwrap();
    let sections = aed_figgen::parse(&table).unwrap();
    let issue = sections
        .iter()
        .find(|s| s.path == ["meta"])
        .and_then(|s| s.entries.iter().find(|e| e.name == "issue"))
        .and_then(|e| e.nom)
        .expect("[meta] issue");
    assert!((aed_types::figures::meta::issue::NOM - issue).abs() < f64::EPSILON);
    // Rev 0.5 batch 2: this firmware is written against issue 5 (the
    // `[timing.powerup]` waits of FW5-3, the four-element series resistor
    // of FW5-11, the drawn leg lockout); issue 4 brought the actuation
    // latencies, the supervisor's own limits and the figures it used to type.
    assert!(
        issue >= 5.0,
        "figures issue {issue} is older than this firmware (issue 5)"
    );
}
