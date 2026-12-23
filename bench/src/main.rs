// Copyright 2026 The chrono-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

// The Rust crate needs its trait in scope; here the methods are the types' own.
mod traits {
    use chrono::NaiveDateTime;

    pub struct Datelike;

    pub fn shown(t: &NaiveDateTime, f: &str) -> String {
        t.format(f).unwrap()
    }
}

fn main() {
    times::all();
}
