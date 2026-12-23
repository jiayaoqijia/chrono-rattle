# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `chrono`

Copyright 2014–2026, Kang Seonghoon and contributors, under the MIT or the Apache 2.0 license, at your choice:
see [its licence](licenses/chrono/LICENSE.txt).

| Files | Follow |
|:--|:--|
| `chrono/src/*.rt` | `src/naive/date/mod.rs`, `src/naive/internals.rs`, `src/naive/time/mod.rs`, `src/naive/datetime/mod.rs`, `src/time_delta.rs`, `src/offset/fixed.rs`, `src/datetime/mod.rs`, `src/format/parse.rs`, `src/format/parsed.rs`, `src/format/scan.rs`, `src/format/strftime.rs`, `src/format/formatting.rs` and `src/traits.rs` of version 0.4.46: the names, the strftime items and their padding, how the parser fills its fields and makes a value from them, a date packed into one word of year, ordinal and flags, the leap seconds, the order of the checks when reading RFC 3339, and what `to_rfc3339` writes. The code is written anew |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## time-rattle

[time-rattle](https://github.com/jiayaoqijia/time-rattle), at commit 9f34148, under the GNU General Public License,
version 3.

| Files | Taken from |
|:--|:--|
| `chrono/src/calendar.rt`, `chrono/specs/Calendar.antt`, `chrono/specs/Laws/Calendar.antt`, `chrono/specs/Laws/Years.antt`, `chrono/proofs/Calendar.antt` | `time/src/calendar.rt` and its specification and proofs: the definition of the proleptic Gregorian calendar, the days before a date, and the conversion of a day number to a date, with the bounds widened to chrono's years |
| `chrono/src/format.rt`, `chrono/src/parse.rt` | `time/src/format.rt` and `time/src/parse.rt`: the helpers that write and read digits |

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
