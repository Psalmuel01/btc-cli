//! Small helpers that keep terminal output consistent across commands.
//!
//! Info commands print a titled panel of aligned label/value rows.
//! Single-value commands (`balance`, `new-address`) print just the value,
//! so their output stays easy to pipe into other tools. The `colored`
//! crate disables styling automatically when stdout is not a terminal.

use colored::Colorize;

const RULE_WIDTH: usize = 44;

/// Start a titled panel.
pub fn header(title: &str) {
    println!();
    println!("  {}", title.cyan().bold());
    println!("  {}", "─".repeat(RULE_WIDTH).dimmed());
}

/// One aligned label/value row inside a panel.
pub fn row(label: &str, value: impl std::fmt::Display) {
    println!("  {:<24} {}", label.dimmed(), value.to_string().bold());
}

/// Close a panel.
pub fn footer() {
    println!();
}

/// A single highlighted value on its own line.
pub fn value(value: impl std::fmt::Display) {
    println!("{}", value.to_string().green().bold());
}
