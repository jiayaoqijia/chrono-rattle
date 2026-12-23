---
name: chrono-rattle
description: "Use chrono-rattle, proved dates and times for Rattle after the Rust crate `chrono`. Use when Rattle code (.rt files) needs calendar dates, times of day, spans, UTC or fixed offsets, Unix timestamps, strftime `format` and `parse_from_str`, or RFC 3339 text, when porting Rust code that uses `chrono`, or when a proof has to say which day a date is or what adding days or months gives."
license: GPL-3.0-only
---

# chrono-rattle

Dates of the proleptic Gregorian calendar from -262143 to 262142, times of day to the nanosecond with leap seconds as
`chrono` keeps them, spans, UTC and fixed offsets, timestamps, `format` and `parse_from_str` with strftime items, and RFC 3339. The
calendar, the arithmetic and every formatter are proved, so your own proofs can build on them. The parsers are proved
to read back what `format` writes with `%Y-%m-%d` and `%Y-%m-%d %H:%M:%S`, and what `to_rfc3339` writes; what they do
with other texts is tested against the crate.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `chrono-rattle`. If there is none, clone `https://github.com/jiayaoqijia/chrono-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "chrono_rattle")
   local_path_override(module_name = "chrono_rattle", path = "../chrono-rattle")
   ```

3. Add `"@chrono_rattle//chrono"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use chrono::{DateTime, Days, FixedOffset, Months, NaiveDate, TimeDelta};

let d = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
let e = d.checked_add_months(Months::new(1)).unwrap();     // 2024-02-29: the day is clamped to the month
let f = d.checked_add_days(Days::new(30)).unwrap();        // 2024-03-01
let w = f.iso_week();                                      // w.year(), w.week()
let t = DateTime::from_timestamp(1_700_000_000, 0).unwrap();
let here = t.with_timezone(&FixedOffset::east_opt(8 * 3_600).unwrap());
let text = here.to_rfc3339();                              // "2023-11-15T06:13:20+08:00"
let back = DateTime::parse_from_rfc3339(&text).unwrap();
let later = t.checked_add_signed(TimeDelta::try_hours(5).unwrap());
let shown = d.format("%a %e %b %Y").unwrap();             // "Wed 31 Jan 2024"; an unknown item is an Err
let read = NaiveDate::parse_from_str("2024-01-31", "%Y-%m-%d").unwrap();
```

- **The names are the crate's**. `Datelike` and `Timelike` are traits on `NaiveDate`, `NaiveTime` and
  `NaiveDateTime`, and the same methods are the types' own. A `DateTime`'s local parts come through `naive_local()`, which is an `Option`: only at the two ends of the range can the local time fall
  outside it.
- **`with_timezone` takes `&Utc` or `&FixedOffset`**; there is no `Local` and no time zone data.
- **Leap seconds** are as in the crate: a nanosecond of 10^9 or more in the second 59.
- **`format` gives `Result<String, fmt::Error>`** at once, with the error where the crate's `Display` fails: an
  unknown item, or one that needs a part the type lacks, such as `%H` of a date. There are no locales, `%E` or `%O`.
- **Errors of the parsers** are a `ParseError`: `OutOfRange`, `Invalid`, `Impossible`, `NotEnough`, `TooShort`,
  `TooLong` or `BadFormat`, as the crate sorts them.

## Prove with it

`Rattle.chrono.specs` has the definitions. A proof sees a `NaiveDate` as its day number, a natural number counted from
the first day of the year -262399, a `TimeDelta` as its nanoseconds, an integer, and a `NaiveTime` by its fields `secs`
and `frac`.

| Word | Meaning |
|:--|:--|
| `day_number place month day` | The day number of a date, the year given as `place year` |
| `ymd year month day`, `yo year ordinal` | The day of those fields, as an `Option` |
| `shift date k` | The day `k` days later, if it is in the range |
| `YearOf`, `MonthOf`, `DayOf`, `OrdinalOf`, `IsoWeekOf` | The parts of a day number |
| `AddsMonths date months result` | What `checked_add_months` gives |
| `weekday_of date` | The day of the week, from Monday as 0 |
| `stamp days secs` | The Unix timestamp of a day and a second of it |
| `in_delta n`, `tdiv n k` | A span if a `TimeDelta` holds it; a quotient rounded toward 0 |
| `formatted format date time zone` | The text of a format from the parts, or `None` for an error |
| `Shows days format time zone text` | `text` is `formatted` of the parts of the day `days` |

| After | The fact is |
|:--|:--|
| `NaiveDate::from_ymd_opt(y, m, d)` | `.ensures.value : result ≡ ymd y m d` |
| `d.checked_add_days(Days::new(k))` | `.ensures.value : result ≡ shift d (pos k)`, with `Days::new`'s `.ensures.value : result.field-0 ≡ k` |
| `d.checked_add_months(m)` | `.ensures.value : AddsMonths d (pos m.field-0) result` |
| `d.weekday()` | `.ensures.value : from_monday result ≡ weekday_of d` |
| `a.signed_duration_since(b)` on dates | `result ≡ (pos a -ℤ pos b) *ℤ pos 86400000000000` |
| `x.checked_add(&y)` on spans | `result ≡ in_delta (x +ℤ y)` |
| `a < b`, `a == b` on dates | the order of the day numbers |
| `d.format(f)` | `.ensures.value : Shows d f.now None None (ok_of result)` |
| `NaiveDate::parse_from_str(s, f)` | `.ensures.round_trip n : f.now ≡ ymd_format → Shows n ymd_format None None (Some s.now) → result ≡ Ok n` |

`week_later` and `shift_is`, in `Rattle.chrono.specs.Lemmas`, say that a date a week later has the same day of the
week, and that the day number of a shifted date is the sum. `writes_every_date` says that `format` with `%Y-%m-%d`
always gives a text, so with the round trip of `parse_from_str` the date read back is `Some` of the date written. Copy the proofs of
[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt): `next_week` uses the first, and `read_back` puts
`format`, `parse_from_str` and `writes_every_date` together, to prove `result ≡ Some date`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
