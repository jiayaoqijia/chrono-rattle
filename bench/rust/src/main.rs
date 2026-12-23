// Copyright 2026 The chrono-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

mod traits {
    pub use chrono::Datelike;
    use chrono::NaiveDateTime;

    pub fn shown(t: &NaiveDateTime, f: &str) -> String {
        t.format(f).to_string()
    }
}

fn main() {
    times::all();
}
