<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">chrono-rattle</h1>

<p align="center">
  <strong>Dates, times, spans, offsets and timestamps of the proleptic Gregorian calendar, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/chronotope/chrono"><code>chrono</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20chrono%200.4.46-787%2C935%20cases-blue" alt="tested against chrono 0.4.46: 787,935 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/chronotope/chrono"><img src="https://img.shields.io/badge/port%20of-chrono-dea584?logo=rust&amp;logoColor=white" alt="port of: chrono" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **What is proved, what is only tested, and what is missing.** `NaiveDate`, `NaiveTime`, `NaiveDateTime`,
> `TimeDelta`, `FixedOffset`, `Utc`, `DateTime<Utc>` and `DateTime<FixedOffset>`, `Weekday`, timestamps, adding days,
> months and spans, differences, `format` and `parse_from_str` with strftime items, `to_string`, RFC 3339, and the
> traits `Datelike` and `Timelike`.
>
> - **Proved**, for every date of the crate's range: one definition of the calendar, and by it `from_ymd_opt`,
>   `from_yo_opt`, `from_isoywd_opt`, `from_num_days_from_ce_opt` and the parts of a date (year, month, day, ordinal,
>   weekday, ISO week, days from the common era), both ways. `checked_add_days`, `checked_sub_days`, `succ_opt`,
>   `pred_opt`, `checked_add_signed`: the right day, and `None` exactly outside the range. `checked_add_months` and
>   `checked_sub_months`, with the day clamped to the month as the crate does. The difference of two dates. The
>   order of dates. `TimeDelta`'s constructors, sums, differences and `num_` methods, exactly in its range. The
>   constructors of `NaiveTime`, with leap seconds as the crate keeps them, and `overflowing_add_signed`.
>   `NaiveDateTime::checked_add_signed`, `checked_sub_signed` and `signed_duration_since`, by the time's and the
>   date's parts. Timestamps, `from_timestamp_opt` and offsets. `format` of the four types: the text is one
>   definition by items over the proved parts, for every strftime item of the crate but the locale ones, with the
>   padding `-`, `_` and `0`, and an error for an unknown item. `to_string` and `to_rfc3339`: one definition each.
>   `NaiveDate::parse_from_str` reads back what `format` writes with `%Y-%m-%d`, and
>   `NaiveDateTime::parse_from_str` what it writes with `%Y-%m-%d %H:%M:%S`, for every date of the range, signs and
>   five-digit years included, and every whole second but a leap second. `parse_from_rfc3339` reads back the instant and
>   the offset of what `to_rfc3339` writes, for the years 0 to 9999 and whole-minute offsets, leap seconds included.
>   Nothing panics, and every call ends.
> - **Only tested**, against `chrono` 0.4.46 in 787,935 cases, at the ends of the range too: what `parse_from_str`
>   accepts and gives for other formats and texts, and its kinds of error; what `parse_from_rfc3339` does with texts
>   that `to_rfc3339` doesn't write; `naive_local` and the other methods of `DateTime`.
> - **Missing**: `Local`, time zone data, `Utc::now`, RFC 2822, locales and the `%E` and `%O` items, `serde`,
>   `Datelike` and `Timelike` on `DateTime` (its parts come through `naive_local`), `TimeZone`, `NaiveWeek`,
>   `DelayedFormat` and `StrftimeItems` (`format` gives the text at once).
> - **Limits**: `format` gives `Result<String, fmt::Error>`, with the error where the crate's `Display` fails.
>   `naive_local` is an `Option`, which is `None` only where the local time falls a day outside the range, at its two
>   ends; `format`, `to_string` and `to_rfc3339` write that day too. `with_timezone` takes `Utc` or
>   `FixedOffset`. The parsers give their own `ParseError`, with the crate's kinds.

A `NaiveDate` is a day of the proleptic Gregorian calendar from -262143-01-01 to 262142-12-31, packed into one `u32` as
in the crate. A `NaiveTime` is a time of day to the nanosecond, a `TimeDelta` a signed span, and a `DateTime` a moment
in UTC with the offset of its local time.

```rust
use chrono::{DateTime, Days, FixedOffset, Months, NaiveDate};

let d = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
assert!(d.checked_add_months(Months::new(1)) == NaiveDate::from_ymd_opt(2024, 2, 29));
assert!(d.checked_add_days(Days::new(30)) == NaiveDate::from_ymd_opt(2024, 3, 1));

assert!(d.format("%a %e %b %Y").unwrap() == "Wed 31 Jan 2024");
assert!(NaiveDate::parse_from_str("2024-01-31", "%Y-%m-%d") == Ok(d));

let t = DateTime::from_timestamp(1_700_000_000, 0).unwrap();
let here = t.with_timezone(&FixedOffset::east_opt(8 * 3_600).unwrap());
assert!(here.to_rfc3339() == "2023-11-15T06:13:20+08:00");
assert!(DateTime::parse_from_rfc3339("2023-11-15T06:13:20+08:00").unwrap().timestamp() == 1_700_000_000);
```

| Claim | Basis |
|:--|:--|
| Every date's parts are those of its day by one definition of the calendar, and the constructors give that day | **Proved**, for every date of the range |
| Adding days gives the day that many days on, and `None` exactly outside the range | **Proved** |
| Adding months gives the same day of the month that many months on, or the month's last, and `None` exactly outside the range | **Proved** |
| A `TimeDelta` sum is exact, and `None` exactly when it doesn't fit | **Proved** |
| `format` writes each strftime item by one definition over the proved parts of the date, the time and the offset | **Proved** |
| `parse_from_str` reads back the date and time that `format` writes with `%Y-%m-%d` and `%Y-%m-%d %H:%M:%S` | **Proved**, for every date of the range |
| `parse_from_rfc3339` reads back the instant and offset that `to_rfc3339` writes, years 0 to 9999, whole minutes | **Proved** |
| `parse_from_str` of other formats and texts gives the crate's values and errors | **Tested** |
| It gives the same answers as the Rust crate, in 787,935 cases | **Tested** |
| The calls take 1.1 to 2.7 times as long as in the Rust crate | **Measured**, on one loaded machine |

## Features

- **One calendar**, defined once, and every conversion proved by it.
- **The crate's packed date**: year, day of the year and flags in one `u32`, so that the parts are a few shifts.
- **Leap seconds as the crate keeps them**: a nanosecond of 10^9 or more in the second 59.
- **Whole contracts**: a constructor's contract says when it is `Some` and which day it gives, as one definition.
- **Formatting by one definition**: every strftime item's text is defined once, over the proved parts.
- **The Rust crate's names**, so a program needs few changes.
- **No `unsafe`** and no axioms.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/chrono-rattle.git
cd chrono-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/cases.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt

# The benchmark, here and with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "chrono_rattle")
local_path_override(module_name = "chrono_rattle", path = "../chrono-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@chrono_rattle//chrono",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on the
definitions in [`chrono/specs`](chrono/specs). A proof sees a date as its day number, counted from the first day of
the year -262399, whose 400-year cycles line up with those of the common era. This is the core:

```
is_leap place = (place % 4 ≡ 0 && place % 100 ≢ 0) || place % 400 ≡ 0     -- place = year + 262400
days_in_years n = 365 * n + n / 4 - n / 100 + n / 400                       -- days before the year place n + 1
day_number place month day = days_in_years (place - 1) + before_month (is_leap place) month + day - 1

ymd year month day =                                                        -- what from_ymd_opt gives
    cond (year in the range && 1 ≤ month ≤ 12 && 1 ≤ day ≤ month_length (is_leap (place year)) month)
      (Some (day_number (place year) month day)) None
shift days k = cond (first_day ≤ days + k < all_days) (Some (days + k)) None  -- adding k days
weekday_of days = days % 7                                                  -- Monday is 0
```

```mermaid
flowchart LR
    src["<b>chrono/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>chrono/specs</b><br/>the calendar, spans, offsets"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>chrono/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `from_ymd_opt`, `from_yo_opt` | `ymd year month day` and `yo year ordinal`: the day of the fields, `None` just when there is none in the range |
| `from_isoywd_opt` | The day of the ISO week and weekday, by the week whose Thursday is in the year, `None` just when there is none |
| `from_num_days_from_ce_opt`, `from_epoch_days` | The day that many days from 0001-01-01 or 1970-01-01, if it is in the range |
| `year`, `month`, `day`, `ordinal`, `iso_week`, `weekday` and their `0` forms | The parts of the day, each unique by the calendar |
| `num_days_from_ce`, `to_epoch_days` | The day number from those days |
| `checked_add_days`, `checked_sub_days`, `succ_opt`, `pred_opt` | `shift date k`: the day `k` days on, `None` exactly outside the range |
| `checked_add_months`, `checked_sub_months` | `AddsMonths`: the same day so many months on, or the last of a shorter month, `None` exactly outside the range |
| `signed_duration_since`, `checked_add_signed` on dates | The difference of the day numbers in nanoseconds; the day so many whole days on, rounded toward 0 |
| `==`, `<` on dates | The order of the day numbers |
| `TimeDelta::new`, `try_weeks` … `try_milliseconds`, `microseconds`, `nanoseconds` | The span exactly when it is at most `i64::MAX` milliseconds either way |
| `checked_add`, `checked_sub`, `abs`, `negate`, `num_*`, `subsec_nanos` | Exact, rounded toward 0, and `None` exactly when it doesn't fit |
| `NaiveTime::from_hms*_opt`, `from_num_seconds_from_midnight_opt` | The time just when the fields make one, a leap second only in the second 59 |
| `overflowing_add_signed` | The time and the seconds of the whole days passed, out of a leap second as the crate counts |
| `NaiveDateTime::timestamp`, `from_timestamp_opt`, `checked_add_offset` | The seconds since 1970-01-01; the moment of a timestamp; the local time at an offset |
| `FixedOffset::east_opt`, `west_opt` | The offset just when it is fewer than 86,400 seconds either way |
| `NaiveDateTime::checked_add_signed`, `checked_sub_signed` | The time moved as `overflowing_add_signed` moves it, and the date shifted by the days that passed, `None` exactly when that date is outside the range |
| `NaiveDateTime::signed_duration_since` | `since`: the difference of the dates and of the times, a leap second counted as the crate counts it |
| `format` of `NaiveDate`, `NaiveTime`, `NaiveDateTime`, `DateTime` | `formatted`: the format's bytes with each item replaced by its text from the parts, and an error for an unknown item or one that needs what the type lacks |
| `to_string` of the four, `to_rfc3339` | `date_text`, `time_text`, their join, and `rfc3339` of the local parts |
| `NaiveDate::parse_from_str`, `NaiveDateTime::parse_from_str` | With `%Y-%m-%d`, and `%Y-%m-%d %H:%M:%S`, the date and time of each text that `format` writes |
| `parse_from_rfc3339` | The instant and the offset of each text that `to_rfc3339` writes for the years 0 to 9999 at a whole-minute offset |
| `Datelike`, `Timelike` | Each method has the contract of the type's own method |

`week_later` and `shift_is` in [`chrono/specs/Lemmas.antt`](chrono/specs/Lemmas.antt) say that a date a week later
is the same day of the week, and that a shifted date's day number is the sum; `writes_every_date`, that `format` with
`%Y-%m-%d` is never an error. [`example`](example) uses them: its function `next_week` adds seven days, and its
contract says that the result falls on the same day of the week; its function `read_back` writes a date with
`format` and reads it with `parse_from_str`, and its contract says that it always gives the same date.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`chrono/src`](chrono/src), and the definitions above.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 3,238 | 1,170 | 2,459 |

The calendar and its laws come from [time-rattle](https://github.com/jiayaoqijia/time-rattle), with the range widened
to the crate's. Most of the new proofs are about the packed word: that its flags are those of the year, that the day of
the year, the leap bit and the weekday bits read from it are right, that the packed words of two dates are in the
order of their days, and that a move inside the year can change the word in place. The ISO week needed the ends of
each year, and the months a division of an integer that may be negative. The items of `format` needed each writer of
digits to append exactly the definition's bytes, and the round trips the other way: that a date's text has its digits
where the parser looks for them, that the parser's fields then make that date and no other, and that the local time
and offset of RFC 3339 give back the instant.

## Design

**The packed date.** A `NaiveDate` is one `u32`: the year above bit 13, the day of the year in bits 4 to 12, and four
bits of flags, as in the crate. The flags hold whether the year is common and, in three bits, where the weekdays fall,
so `weekday` adds the day of the year to them and takes the remainder by 7.

```mermaid
flowchart LR
    w["yof: u32"] --> y["year + 262144<br/>bits 13 to 31"]
    w --> o["day of the year<br/>bits 4 to 12"]
    w --> f["flags<br/>bits 0 to 3"]
    f --> l["bit 3: common year"]
    f --> k["bits 0 to 2: weekday of the year's start"]
    classDef node fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class w,y,o,f,l,k node
```

**Adding days** stays in the word when the day stays in the year, and otherwise goes through the day number and the
calendar's conversion back, by the method of Neri and Schneider. **Adding months** counts months from the start of the
calendar, divides by 12, and clamps the day.

**A time of day** is the seconds since midnight and the nanoseconds after them, which reach 2·10^9 in a leap second.
**A span** is seconds and nanoseconds from 0 to 10^9. **A moment** keeps its UTC date and time and its offset.

**Strftime items** are defined once, in [`chrono/specs/Formats.antt`](chrono/specs/Formats.antt): `item` takes the
bytes after a `%`, and gives the item's text from the parts of the date, the time and the offset, or none. `format`
walks the format, and each writer is proved to append the definition's text. `parse_from_str` reads the items into
fields as the crate's parser does, and makes the value from them if they are enough and agree.

**RFC 3339** is written and read as the crate does: the year with four digits, or a sign and more outside 0 to 9999,
the second 60 for a leap second, three, six or nine digits of the fraction, and the offset rounded to whole minutes.

## API

| Part | Available |
|:--|:--|
| `NaiveDate` | `format`, `to_string`, `parse_from_str`, `from_ymd_opt`, `from_yo_opt`, `from_isoywd_opt`, `from_num_days_from_ce_opt`, `from_epoch_days`, `year`, `month`, `month0`, `day`, `day0`, `ordinal`, `ordinal0`, `leap_year`, `weekday`, `iso_week`, `num_days_from_ce`, `to_epoch_days`, `succ_opt`, `pred_opt`, `checked_add_days`, `checked_sub_days`, `checked_add_months`, `checked_sub_months`, `checked_add_signed`, `checked_sub_signed`, `signed_duration_since`, `and_time`, `and_hms_opt`, `and_hms_nano_opt`, `MIN`, `MAX`, `==`, `<` |
| `NaiveTime` | `format`, `to_string`, `parse_from_str`, `from_hms_opt`, `from_hms_milli_opt`, `from_hms_micro_opt`, `from_hms_nano_opt`, `from_num_seconds_from_midnight_opt`, `hour`, `minute`, `second`, `nanosecond`, `num_seconds_from_midnight`, `overflowing_add_signed`, `==`, `<` |
| `NaiveDateTime` | `format`, `to_string`, `parse_from_str`, `new`, `date`, `time`, `timestamp`, `from_timestamp_opt`, `checked_add_signed`, `checked_sub_signed`, `signed_duration_since`, `checked_add_offset`, `and_utc` |
| `TimeDelta` | `new`, `try_weeks`, `try_days`, `try_hours`, `try_minutes`, `try_seconds`, `try_milliseconds`, `microseconds`, `nanoseconds`, `num_weeks` … `num_nanoseconds`, `subsec_nanos`, `checked_add`, `checked_sub`, `abs`, `negate`, `zero`, `is_zero`, `MIN`, `MAX` |
| `FixedOffset`, `Utc` | `east_opt`, `west_opt`, `local_minus_utc`, `utc_minus_local` |
| `DateTime<Tz>` | `from_timestamp` (UTC), `from_naive_utc_and_offset`, `naive_utc`, `naive_local`, `offset`, `timestamp`, `timestamp_subsec_nanos`, `with_timezone`, `fixed_offset`, `to_utc`, `checked_add_signed`, `signed_duration_since`, `format`, `to_string`, `parse_from_str`, `to_rfc3339`, `parse_from_rfc3339` |
| `Datelike`, `Timelike` | On `NaiveDate`, `NaiveTime` and `NaiveDateTime`: `year`, `month`, `month0`, `day`, `day0`, `ordinal`, `ordinal0`, `weekday`, `iso_week`, `hour`, `minute`, `second`, `nanosecond`, `num_seconds_from_midnight` |
| `Weekday`, `IsoWeek`, `Days`, `Months` | As in the crate |

### What is missing

- `Local`, time zones with data, and `Utc::now`.
- RFC 2822, locales and the items `%E…` and `%O…`, `DelayedFormat`, `StrftimeItems` and `parse_and_remainder`.
- `Datelike` and `Timelike` on `DateTime`, whose parts come through `naive_local`, and the trait `TimeZone`.
- `NaiveWeek`, `checked_mul` and `checked_div` of spans, `Duration` of the standard library, and `serde`.

## Use it with an AI model

[`skills/chrono-rattle`](skills/chrono-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/chrono-rattle
/plugin install chrono-rattle@chrono-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/chrono-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Schedule a payment on the same day of each month, the last day where the month is shorter, and prove that it never
> falls outside the month.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`chrono/src`](chrono/src) | The code, with its contracts |
| [`chrono/specs`](chrono/specs) | The definitions, and lemmas about them |
| [`chrono/proofs`](chrono/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 787,935 cases, and compares each with what the Rust crate 0.4.46 gave. They are 30,000
rounds of random calls: fields of dates, years at both ends of the range among them; the parts, the next and previous
day, days and months added and taken away, and differences of day numbers, many near the first and last days; times
of day with leap seconds; timestamps near both ends; spans added to moments, and differences of moments across leap
seconds; `to_rfc3339` at offsets of every size, also those that aren't whole minutes and those that move the local
time past the range; `parse_from_rfc3339` of texts that the crate wrote and then had bytes changed, taken out or
added, with the kind of each error; `format` of all four types with random formats of every item, padding, literal
text and wrong items; `to_string`; `parse_from_str` of the four types, on the texts of random formats, of the common
formats and of edited ones; and spans added to dates and times, with the parts read through `Datelike` and
`Timelike`.

<details>
<summary><b>Twenty-three planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- in `from_ymd_opt`:
  - it always gives `None`
  - it refuses the last day of each month
- in `iso_week`: the first week of the next year is week 2
- in `checked_add_months`: it clamps the day one too early
- in `weekday`: it is a day off
- in `checked_add_days`: it allows a day past the last one
- in `TimeDelta::checked_add`: it loses the carry of the nanoseconds
- in `from_hms_nano_opt`: it puts the leap second at the second 58
- in `checked_add_offset`: it moves the wrong way
- in `timestamp`: a day is 86,401 seconds
- in `format`:
  - a two-digit field is ten too high
  - `%Y` has four digits from the year 100
- in `to_string`: the hour is the seconds divided by 3,601
- in `to_rfc3339`: the offset is rounded a second early
- in `parse_from_str`:
  - each digit is read one too high
  - `%Y-%m-%d` reads the month as the day
- in `parse_from_rfc3339`:
  - an hour of the offset is 3,660 seconds
  - the second digit of a field is read one low
  - one digit of the fraction is worth ten times as much
- in `NaiveDateTime::checked_add_signed`: the date is a day short
- in `NaiveDateTime::signed_duration_since`: a leap second is counted twice
- in `Datelike::month` of a `NaiveDateTime`: it counts from 0
- in `Timelike::hour` of a `NaiveDateTime`: it gives the minute

Each was refused because a contract or an invariant was no longer proved, and the build stopped. For the
bug in the clamp, the proof stopped where a tactic found no proof, and not over a value. The sources without the bugs
build again.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `chrono` 0.4.46, compiled by rustc 1.97 with LTO. Two million calls each,
one hundred thousand dates around the year 2000 and timestamps of 1970 to 2096, half a million for the texts.

| Call | This crate | Rust |
|:--|--:|--:|
| `from_ymd_opt`, then `year`, `month`, `day` and `ordinal` | 32.4 ns | **11.8 ns** |
| `checked_add_days` and `day` | 42.7 ns | **21.1 ns** |
| `checked_add_months` and `day` | 25.4 ns | **14.0 ns** |
| `checked_add_days`, `iso_week`, `weekday` and `signed_duration_since` | 55.6 ns | **34.9 ns** |
| `from_timestamp`, `timestamp` and the day | 37.6 ns | **25.2 ns** |
| `with_timezone` and `to_rfc3339` | 246 ns | **102 ns** |
| `parse_from_rfc3339` | 104 ns | **51.4 ns** |
| `format` with `%Y-%m-%d %H:%M:%S` | 542 ns | **424 ns** |
| `parse_from_str` with `%Y-%m-%d %H:%M:%S` | 358 ns | **330 ns** |

These are one run each, on a shared cloud machine (Intel Xeon at 2.2 GHz) that others were using at the time, so small
differences mean little; on a quieter run the port wrote and read RFC 3339 about as fast as the crate. The crate reads
the parts of a date from tables, where this port computes them. `bazel run //bench` and `cargo run --release` in
`bench/rust` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `chrono` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //chrono:chrono.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/chrono-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

chrono-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The interface follows [`chrono`](https://github.com/chronotope/chrono) by Kang Seonghoon and its contributors, which
is under the MIT or the Apache 2.0 [license](licenses/chrono/LICENSE.txt). It has no part in this port. The calendar
comes from [time-rattle](https://github.com/jiayaoqijia/time-rattle). [THIRD_PARTY.md](THIRD_PARTY.md) says what comes
from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
