# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**One calendar.** [`chrono/specs/Calendar.antt`](chrono/specs/Calendar.antt) defines the proleptic Gregorian calendar
once: a year is a leap year by the rules of 4, 100 and 400, the months have their lengths, and the day number of a date
is the number of days before it, counted from the first day of the year -262399. A proof sees a `NaiveDate` as its day
number.

**Every conversion is exact by it**, for every date of the crate's range, from -262143-01-01 to 262142-12-31:
`from_ymd_opt`, `from_yo_opt`, `from_isoywd_opt`, `from_num_days_from_ce_opt` and `from_epoch_days` give the day of
their fields, and `None` just when there is none in the range. `year`, `month`, `day`, `ordinal`, `weekday`,
`iso_week`, `num_days_from_ce` and `to_epoch_days` give the parts of the day, and a part is unique, so the two ways are
inverse.

**The packed date is right.** A `NaiveDate` is one `u32` of year, day of the year and flags, as in the crate. Its
invariant says that the flags are those of the year, and the proofs show that each part read from the word is the part
of its day.

**Arithmetic.** `checked_add_days`, `checked_sub_days`, `succ_opt`, `pred_opt`, `checked_add_signed` and
`checked_sub_signed` give the day that many days on, and `None` exactly when it is out of the range.
`checked_add_months` and `checked_sub_months` give the same day that many months on, the last of the month if that
month is shorter, and `None` exactly when it is out of the range. `signed_duration_since` of two dates is the
difference of their day numbers. Dates compare by their day numbers.

**Spans.** A `TimeDelta` is its nanoseconds, of at most `i64::MAX` milliseconds either way. `new`, the `try_`
constructors, `checked_add` and `checked_sub` give the span exactly when it fits and `None` when not; `num_` methods
round toward 0, and `num_microseconds` and `num_nanoseconds` give `None` exactly when an `i64` can't hold them.

**Times of day.** The constructors give the time just when the fields make one, with a nanosecond of 10^9 or more only
in the second 59: a leap second, as the crate keeps it. `overflowing_add_signed` gives the time and the whole days as
the crate counts them, leap seconds included.

**Moments.** `timestamp` is the seconds since 1970-01-01 in UTC, `from_timestamp_opt` the moment of a timestamp, and
`checked_add_offset` the local time at an offset.

**Dates and times with spans.** `NaiveDateTime::checked_add_signed` and `checked_sub_signed` move the time as
`overflowing_add_signed` does and shift the date by the days that passed, with `None` exactly when that date is out of
the range. `signed_duration_since` is the difference by the definition `since` in
[`chrono/specs/Spans.antt`](chrono/specs/Spans.antt).

**Text.** [`chrono/specs/Formats.antt`](chrono/specs/Formats.antt) defines the text of each strftime item from the
parts of a date, a time and an offset, with the padding `-`, `_` and `0`, and `formatted` as the format with each item
replaced. `format` of `NaiveDate`, `NaiveTime`, `NaiveDateTime` and `DateTime` gives that text, or an error just where
the definition has none. `to_string` and `to_rfc3339` give their own definitions. Read back:

- `NaiveDate::parse_from_str` with `%Y-%m-%d` gives the date of each text that `format` writes with it, and
  `NaiveDateTime::parse_from_str` with `%Y-%m-%d %H:%M:%S` the date and the second, for every date of the range and
  every second of the day but a leap second.
- `parse_from_rfc3339` gives the instant and the offset of each text that `to_rfc3339` writes, for local years 0 to
  9999 and offsets of whole minutes, leap seconds included.

**`Datelike` and `Timelike`.** Each method of the traits has the contract of the type's own method.

**They never panic, and always end.** That includes every formatter and parser.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. No crate here has `unsafe` code, calls foreign code, sets `proved = False`,
lists modules as `unproved` or adds an axiom.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does `parse_from_str` accept and give what the crate does for other formats and texts, with the same errors? | The tests, on random formats of every item, and on texts that `format` wrote and then had bytes changed |
| Do `NaiveTime::parse_from_str` and `DateTime::parse_from_str` read what the crate reads? | Only that they end without a panic is proved. The tests |
| Does `parse_from_rfc3339` treat other texts, and offsets with seconds, as the crate does? | The tests, at offsets of every size and on edited texts |
| Is the definition of each item the crate's? | The tests compare `format` with the crate's on random formats of every item and padding |
| Do `naive_local` and the forwarding methods of `DateTime` give the crate's answers? | The tests |
| Are the answers those of `chrono`? | The tests compare 787,935 of them, at the ends of the range too |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions**, in [`chrono/specs`](chrono/specs), and the contracts in [`chrono/src`](chrono/src). A proof
  shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct.
  The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
