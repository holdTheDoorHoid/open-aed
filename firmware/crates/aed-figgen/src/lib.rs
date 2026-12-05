// SPDX-License-Identifier: GPL-3.0-or-later
//! Turns `hardware/aed-main/system-figures.toml` into
//! `firmware/crates/aed-types/src/figures.rs` (change order FW-1, root cause
//! RC-1 of `docs/HARDWARE_DESIGN.md` §RC).
//!
//! **Why this exists.** Revision 0.3's firmware passed 578 tests against a
//! simulated device whose charger and leak were typed in by hand and never
//! matched the drawn circuit. From revision 0.4 every as-drawn system figure
//! lives in ONE table, and the firmware's constants and its simulated device
//! are generated from it. A test in `aed-sim` re-runs this generator in
//! memory and fails if the committed `figures.rs` differs.
//!
//! Host only, standard library only, no dependencies (D-08, D-24). It reads
//! only the restricted subset of TOML that the table's rule 3 allows:
//! `[section]` / `[section.sub]` headers, `#` comments, and one
//! `key = { name = value, ... }` inline table per line with numbers and
//! double-quoted strings. Anything else is an error, never a guess.
//!
//! Each entry becomes a module with `MIN`, `NOM` and `MAX` (`f64`, only those
//! the entry gives), `UNIT`, `SOURCE` and `STATUS` (`&str`), and a doc
//! comment carrying the source and status.

use std::fmt::Write as _;

/// The path of the table, relative to the firmware workspace root.
pub const TABLE_PATH: &str = "../hardware/aed-main/system-figures.toml";
/// The path of the generated file, relative to the firmware workspace root.
pub const OUTPUT_PATH: &str = "crates/aed-types/src/figures.rs";

/// The statuses rule 1 of the table allows.
pub const STATUSES: [&str; 7] = [
    "calc",
    "sim",
    "est",
    "datasheet",
    "decision",
    "requirement",
    "unverified",
];

/// One `key = { ... }` line.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// The key.
    pub name: String,
    /// Low corner, if given.
    pub min: Option<f64>,
    /// Nominal, if given.
    pub nom: Option<f64>,
    /// High corner, if given.
    pub max: Option<f64>,
    /// Unit text.
    pub unit: String,
    /// Where the figure comes from.
    pub source: String,
    /// One of [`STATUSES`].
    pub status: String,
    /// Line number in the table (1-based).
    pub line: usize,
}

/// A `[section]` or `[section.sub]` and its entries.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    /// The dotted path, split.
    pub path: Vec<String>,
    /// Its entries in file order.
    pub entries: Vec<Entry>,
}

/// A problem in the table, with its line number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FigError {
    /// Line number (1-based), 0 if not tied to a line.
    pub line: usize,
    /// What is wrong.
    pub message: String,
}

impl core::fmt::Display for FigError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "system-figures.toml line {}: {}",
            self.line, self.message
        )
    }
}

fn err<T>(line: usize, message: impl Into<String>) -> Result<T, FigError> {
    Err(FigError {
        line,
        message: message.into(),
    })
}

const KEYWORDS: [&str; 52] = [
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final", "macro",
    "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen",
];

/// A key or section part must be a lower-case Rust identifier that is not a keyword.
fn check_ident(s: &str, line: usize) -> Result<(), FigError> {
    let mut chars = s.chars();
    let first_ok = chars.next().is_some_and(|c| c.is_ascii_lowercase());
    let rest_ok = s
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !first_ok || !rest_ok || KEYWORDS.contains(&s) {
        return err(
            line,
            format!(
                "`{s}` is not a usable name (lower-case letters, digits, _; not a Rust keyword)"
            ),
        );
    }
    Ok(())
}

/// Strip a `#` comment that is outside any string.
fn strip_comment(line: &str) -> &str {
    let mut in_str = false;
    let mut escaped = false;
    for (i, c) in line.char_indices() {
        if in_str {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
        } else if c == '"' {
            in_str = true;
        } else if c == '#' {
            return line.get(..i).unwrap_or(line);
        }
    }
    line
}

/// A value inside an inline table.
#[derive(Debug, Clone, PartialEq)]
enum Value {
    Num(f64),
    Str(String),
}

/// Split the inside of `{ ... }` at commas outside strings and parse each `k = v`.
fn parse_inline(body: &str, line: usize) -> Result<Vec<(String, Value)>, FigError> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut in_str = false;
    let mut escaped = false;
    for c in body.chars() {
        if in_str {
            cur.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
        } else if c == '"' {
            in_str = true;
            cur.push(c);
        } else if c == ',' {
            parts.push(core::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    if in_str {
        return err(line, "unterminated string");
    }
    if !cur.trim().is_empty() {
        parts.push(cur);
    }
    let mut out = Vec::new();
    for p in parts {
        let Some((k, v)) = p.split_once('=') else {
            return err(
                line,
                format!("expected `name = value`, found `{}`", p.trim()),
            );
        };
        let k = k.trim();
        check_ident(k, line)?;
        if out.iter().any(|(seen, _): &(String, Value)| seen == k) {
            return err(line, format!("`{k}` given twice"));
        }
        let v = v.trim();
        let value = if let Some(s) = v.strip_prefix('"') {
            let Some(s) = s.strip_suffix('"') else {
                return err(line, format!("string for `{k}` does not end with a quote"));
            };
            Value::Str(unescape(s, line)?)
        } else {
            let n: f64 = v
                .parse()
                .or_else(|_| err(line, format!("`{k}`: `{v}` is not a number")))?;
            if !n.is_finite() {
                return err(line, format!("`{k}` is not finite"));
            }
            Value::Num(n)
        };
        out.push((k.to_string(), value));
    }
    Ok(out)
}

fn unescape(s: &str, line: usize) -> Result<String, FigError> {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                other => {
                    return err(
                        line,
                        format!("unsupported escape `\\{}`", other.unwrap_or(' ')),
                    )
                }
            }
        } else if c == '"' {
            return err(line, "unescaped quote inside a string");
        } else {
            out.push(c);
        }
    }
    Ok(out)
}

/// Parse the table. Every rule of its header that can be checked mechanically is checked.
///
/// # Errors
/// The first problem found, with its line number.
pub fn parse(text: &str) -> Result<Vec<Section>, FigError> {
    let mut sections: Vec<Section> = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let l = strip_comment(raw).trim();
        if l.is_empty() {
            continue;
        }
        if let Some(h) = l.strip_prefix('[') {
            let Some(h) = h.strip_suffix(']') else {
                return err(line, "section header without `]`");
            };
            if h.starts_with('[') {
                return err(line, "arrays of tables are not allowed (rule 3)");
            }
            let path: Vec<String> = h.split('.').map(|p| p.trim().to_string()).collect();
            for p in &path {
                check_ident(p, line)?;
            }
            if sections.iter().any(|s| s.path == path) {
                return err(line, format!("section [{h}] appears twice"));
            }
            sections.push(Section {
                path,
                entries: Vec::new(),
            });
            continue;
        }
        let Some((key, rest)) = l.split_once('=') else {
            return err(line, "expected `[section]` or `key = { ... }`");
        };
        let key = key.trim();
        check_ident(key, line)?;
        let rest = rest.trim();
        let Some(body) = rest.strip_prefix('{').and_then(|r| r.strip_suffix('}')) else {
            return err(
                line,
                format!("`{key}`: value must be one inline table `{{ ... }}` on one line (rule 3)"),
            );
        };
        let fields = parse_inline(body, line)?;
        let mut e = Entry {
            name: key.to_string(),
            min: None,
            nom: None,
            max: None,
            unit: String::new(),
            source: String::new(),
            status: String::new(),
            line,
        };
        for (k, v) in fields {
            match (k.as_str(), v) {
                ("min", Value::Num(n)) => e.min = Some(n),
                ("nom", Value::Num(n)) => e.nom = Some(n),
                ("max", Value::Num(n)) => e.max = Some(n),
                ("unit", Value::Str(s)) => e.unit = s,
                ("source", Value::Str(s)) => e.source = s,
                ("status", Value::Str(s)) => e.status = s,
                (k, _) => return err(line, format!("`{key}`: unknown field or wrong type `{k}`")),
            }
        }
        if e.min.is_none() && e.nom.is_none() && e.max.is_none() {
            return err(line, format!("`{key}` has none of min / nom / max"));
        }
        if e.unit.is_empty() || e.source.is_empty() {
            return err(line, format!("`{key}` needs `unit` and `source` (rule 1)"));
        }
        if !STATUSES.contains(&e.status.as_str()) {
            return err(
                line,
                format!(
                    "`{key}`: status `{}` is not one of {STATUSES:?} (rule 1)",
                    e.status
                ),
            );
        }
        let ordered = |a: Option<f64>, b: Option<f64>| match (a, b) {
            (Some(a), Some(b)) => a <= b,
            _ => true,
        };
        if !(ordered(e.min, e.nom) && ordered(e.nom, e.max) && ordered(e.min, e.max)) {
            return err(line, format!("`{key}`: min <= nom <= max does not hold"));
        }
        let Some(section) = sections.last_mut() else {
            return err(line, "entry before any [section]");
        };
        if section.entries.iter().any(|x| x.name == e.name) {
            return err(line, format!("`{key}` appears twice in its section"));
        }
        section.entries.push(e);
    }
    // An entry may not share a name with a sub-section of its own section.
    for s in &sections {
        for e in &s.entries {
            let mut p = s.path.clone();
            p.push(e.name.clone());
            if sections.iter().any(|o| o.path == p) {
                return err(
                    e.line,
                    format!("`{}` is both an entry and a section", e.name),
                );
            }
        }
    }
    Ok(sections)
}

/// `{:?}` of an `f64` always has a decimal point or exponent, so it is a valid `f64` literal.
fn lit(x: f64) -> String {
    format!("{x:?}")
}

fn doc_text(s: &str) -> String {
    // Keep each doc line a single line.
    s.replace(['\r', '\n'], " ")
}

/// Write the whole generated file.
///
/// # Errors
/// Any problem [`parse`] finds.
pub fn generate(text: &str) -> Result<String, FigError> {
    let sections = parse(text)?;
    let mut out = String::new();
    out.push_str(
        "// SPDX-License-Identifier: GPL-3.0-or-later\n\
         // @generated by `cargo run -p aed-figgen` from hardware/aed-main/system-figures.toml.\n\
         // DO NOT EDIT BY HAND: change the table, then re-run the generator. A test in aed-sim\n\
         // (`tests/figures.rs`) fails if this file and the table disagree.\n\
         //\n\
         // NOT FOR CONSTRUCTION — unreviewed design. Every figure is calculated, simulated, estimated,\n\
         // a decision or a requirement for a circuit that has not been built; none is measured.\n\
         //! The as-drawn system figures of aed-main (change order FW-1, root cause RC-1).\n\
         //!\n\
         //! One module per `[section]`, one module per entry, with `MIN` / `NOM` / `MAX` as `f64` in the\n\
         //! entry's unit (only those the table gives), plus `UNIT`, `SOURCE` and `STATUS`. `MIN` and `MAX`\n\
         //! are the worst-case corners (rule 2 of the table). The firmware's configuration defaults, the\n\
         //! interlock timing bands and the simulated device take their hardware numbers from here.\n\
         #![allow(clippy::excessive_precision, clippy::approx_constant)]\n",
    );
    // Emit as a tree: sort sections so that a parent's modules open once.
    let mut paths: Vec<Vec<String>> = Vec::new();
    for s in &sections {
        for depth in 1..=s.path.len() {
            let p: Vec<String> = s.path.iter().take(depth).cloned().collect();
            if !paths.contains(&p) {
                paths.push(p);
            }
        }
    }
    emit_level(&mut out, &sections, &paths, &[], 0);
    Ok(out)
}

fn indent(depth: usize) -> String {
    "    ".repeat(depth)
}

fn emit_level(
    out: &mut String,
    sections: &[Section],
    paths: &[Vec<String>],
    prefix: &[String],
    depth: usize,
) {
    let ind = indent(depth);
    // rustfmt wants no blank line right after an opening brace.
    let mut first = depth > 0;
    let mut gap = |out: &mut String| {
        if !first {
            out.push('\n');
        }
        first = false;
    };
    if let Some(s) = sections.iter().find(|s| s.path == prefix) {
        for e in &s.entries {
            gap(out);
            emit_entry(out, e, depth);
        }
    }
    for p in paths
        .iter()
        .filter(|p| p.len() == prefix.len() + 1 && p.starts_with(prefix))
    {
        let name = p.last().map_or("", String::as_str);
        gap(out);
        let _ = writeln!(out, "{ind}/// `[{}]`", p.join("."));
        let _ = writeln!(out, "{ind}pub mod {name} {{");
        emit_level(out, sections, paths, p, depth + 1);
        let _ = writeln!(out, "{ind}}}");
    }
}

fn emit_entry(out: &mut String, e: &Entry, depth: usize) {
    let ind = indent(depth);
    let i2 = indent(depth + 1);
    let band = [("min", e.min), ("nom", e.nom), ("max", e.max)]
        .iter()
        .filter_map(|(n, v)| v.map(|v| format!("{n} {}", lit(v))))
        .collect::<Vec<_>>()
        .join(", ");
    let _ = writeln!(
        out,
        "{ind}/// `{}`: {band} {} [{}].",
        e.name, e.unit, e.status
    );
    let _ = writeln!(out, "{ind}///");
    let _ = writeln!(out, "{ind}/// Source: {}", doc_text(&e.source));
    let _ = writeln!(out, "{ind}pub mod {} {{", e.name);
    for (c, label, v) in [
        ("MIN", "Low corner", e.min),
        ("NOM", "Nominal", e.nom),
        ("MAX", "High corner", e.max),
    ] {
        if let Some(v) = v {
            let _ = writeln!(out, "{i2}/// {label}, {}.", e.unit);
            let _ = writeln!(out, "{i2}pub const {c}: f64 = {};", lit(v));
        }
    }
    let _ = writeln!(out, "{i2}/// Unit.");
    str_const(out, &i2, "UNIT", &e.unit);
    let _ = writeln!(out, "{i2}/// Where the figure comes from.");
    str_const(out, &i2, "SOURCE", &e.source);
    let _ = writeln!(
        out,
        "{i2}/// calc, sim, est, datasheet, decision, requirement or unverified."
    );
    str_const(out, &i2, "STATUS", &e.status);
    let _ = writeln!(out, "{ind}}}");
}

/// A `&str` constant laid out as rustfmt lays it out (break after `=` past 100 columns), so
/// that the generated file passes `cargo fmt --check` without running rustfmt.
fn str_const(out: &mut String, ind: &str, name: &str, value: &str) {
    let one = format!("{ind}pub const {name}: &str = {value:?};");
    if one.chars().count() <= 100 {
        let _ = writeln!(out, "{one}");
    } else {
        let _ = writeln!(out, "{ind}pub const {name}: &str =\n{ind}    {value:?};");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::indexing_slicing)]
    use super::*;

    #[test]
    fn parses_the_subset_and_rejects_everything_else() {
        let ok = "# c\n[a]\nx = { min = 1.0, nom = 2, max = 3.5, unit = \"V\", source = \"s, with comma # not a comment\", status = \"calc\" } # tail\n[a.b]\ny = { nom = -1, unit = \"ms\", source = \"t\", status = \"sim\" }\n";
        let s = parse(ok).unwrap();
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].entries[0].source, "s, with comma # not a comment");
        assert_eq!(s[1].entries[0].nom, Some(-1.0));
        let g = generate(ok).unwrap();
        assert!(g.contains("pub mod a {"));
        assert!(g.contains("pub mod b {"));
        assert!(g.contains("pub const NOM: f64 = 2.0;"));
        for bad in [
            "x = { nom = 1, unit = \"V\", source = \"s\", status = \"calc\" }\n",
            "[a]\nx = { nom = 1, unit = \"V\", source = \"s\", status = \"guess\" }\n",
            "[a]\nx = { min = 2, max = 1, unit = \"V\", source = \"s\", status = \"calc\" }\n",
            "[a]\nx = { unit = \"V\", source = \"s\", status = \"calc\" }\n",
            "[a]\nx = [1, 2]\n",
            "[[a]]\n",
            "[a]\ntype = { nom = 1, unit = \"V\", source = \"s\", status = \"calc\" }\n",
            "[a]\nx = { nom = 1, nom = 2, unit = \"V\", source = \"s\", status = \"calc\" }\n",
            "[a]\nx = { nom = abc, unit = \"V\", source = \"s\", status = \"calc\" }\n",
            "[a]\nb = { nom = 1, unit = \"V\", source = \"s\", status = \"calc\" }\n[a.b]\n",
        ] {
            assert!(parse(bad).is_err(), "accepted: {bad}");
        }
    }
}
