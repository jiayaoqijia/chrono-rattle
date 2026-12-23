// Copyright 2026 The chrono-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `chrono` 0.4.46.
//!
//! A case is a line `OP ARGS : RESULTS`, numbers in base 10 that may start with `-`. A date is written as its
//! `num_days_from_ce`, and `-` alone stands for `None` or an error. The operations:
//!
//! - `y Y M D` from_ymd_opt; `o Y O` from_yo_opt; `w Y W D` from_isoywd_opt with the weekday D from Monday
//! - `n N`: of the date N, year, month, day, ordinal, weekday from Monday, ISO year and week, leap year (0 or 1),
//!   succ and pred
//! - `a N K` checked_add_days(K), `b N K` checked_sub_days(K), `m N K` checked_add_months(K), `M N K`
//!   checked_sub_months(K), `s N1 N2` signed_duration_since in seconds
//! - `h H M S NS` from_hms_nano_opt: seconds from midnight and nanosecond
//! - `t S NS` DateTime::from_timestamp: the date, the seconds from midnight, the nanosecond and timestamp
//! - `T S NS DS DN` that moment checked_add_signed(TimeDelta::new(DS, DN)): timestamp and nanosecond
//! - `d S1 N1 S2 N2` signed_duration_since of two moments: num_seconds and subsec_nanos
//! - `f S NS E` to_rfc3339 of the moment at the offset E, as hexadecimal bytes
//! - `p HEX` parse_from_rfc3339 of the bytes: timestamp, nanosecond and offset, or the kind of error
//! - `x MS` TimeDelta::try_milliseconds(MS): num_seconds, subsec_nanos, num_minutes, num_hours, num_days,
//!   num_milliseconds, num_microseconds, num_nanoseconds (each `-` for None)
//! - `F N S NS E FMT` format with the bytes FMT of the date N, the time S NS, both, and the moment of both in UTC at
//!   the offset E: four fields of hexadecimal bytes, each `-` for an error
//! - `G N S NS E` to_string of the same four
//! - `P FMT TEXT` NaiveDate::parse_from_str: the date; `Q` NaiveTime: seconds and nanosecond; `U` NaiveDateTime:
//!   date, seconds and nanosecond; `V` DateTime<FixedOffset>: timestamp, nanosecond and offset; or the kind of error
//! - `A N S NS DS DN` NaiveDateTime checked_add_signed(TimeDelta::new(DS, DN)): date, seconds, nanosecond, then year,
//!   month, day, ordinal, hour, minute, second and nanosecond through `Datelike` and `Timelike`
//! - `B N1 S1 NS1 N2 S2 NS2` NaiveDateTime signed_duration_since: num_seconds and subsec_nanos

use chrono::{
    DateTime, Datelike, Days, FixedOffset, Months, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, Timelike,
};
use chrono::format::ParseErrorKind;
use std::fmt::Write as _;
use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }

    fn between(&mut self, low: i64, high: i64) -> i64 {
        low + self.below((high - low + 1) as u64) as i64
    }
}

const FIRST: i64 = -95_746_129;
const LAST: i64 = 95_745_399;
const FIRST_SECS: i64 = (93_502 - 96_558_794) * 86_400;
const LAST_SECS: i64 = (191_585_031 - 96_558_794) * 86_400 - 1;

fn day_number(r: &mut Random) -> i64 {
    match r.below(6) {
        0 => r.between(FIRST - 400, FIRST + 800),
        1 => r.between(LAST - 800, LAST + 400),
        2 => r.between(-1_000_000, 1_000_000),
        3 => r.between(700_000, 750_000),
        _ => r.between(FIRST - 10, LAST + 10),
    }
}

fn year(r: &mut Random) -> i64 {
    match r.below(5) {
        0 => r.between(-262_150, -262_130),
        1 => r.between(262_130, 262_150),
        2 => r.between(-2_000, 3_000),
        _ => r.between(-262_200, 262_200),
    }
}

fn opt_date(d: Option<NaiveDate>) -> String {
    match d {
        Some(d) => d.num_days_from_ce().to_string(),
        None => "-".to_string(),
    }
}

fn date_of(n: i64) -> Option<NaiveDate> {
    if n < i32::MIN as i64 || n > i32::MAX as i64 {
        return None;
    }
    NaiveDate::from_num_days_from_ce_opt(n as i32)
}

fn stamp(r: &mut Random) -> (i64, u32) {
    let s = match r.below(5) {
        0 => r.between(FIRST_SECS - 100_000, FIRST_SECS + 200_000),
        1 => r.between(LAST_SECS - 200_000, LAST_SECS + 100_000),
        2 => r.between(-4_000_000_000, 4_000_000_000),
        _ => r.between(FIRST_SECS, LAST_SECS),
    };
    let s = if r.below(8) == 0 { s - s.rem_euclid(60) + 59 } else { s };
    let ns = match r.below(6) {
        0 => 0,
        1 => (r.below(1000) * 1_000_000) as u32,
        2 => (r.below(1_000_000) * 1_000) as u32,
        3 => 1_000_000_000 + r.below(1_000_000_000) as u32,
        _ => r.below(1_000_000_000) as u32,
    };
    (s, ns)
}

fn offset(r: &mut Random) -> i32 {
    match r.below(4) {
        0 => 0,
        1 => (r.between(-24 * 60 + 1, 24 * 60 - 1) * 60) as i32,
        2 => r.between(-86_399, 86_399) as i32,
        _ => (r.between(-14 * 4, 14 * 4) * 900) as i32,
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::new();
    for b in bytes {
        write!(s, "{b:02x}").unwrap();
    }
    if s.is_empty() {
        s.push('.');
    }
    s
}

fn kind(k: ParseErrorKind) -> &'static str {
    match k {
        ParseErrorKind::OutOfRange => "R",
        ParseErrorKind::Invalid => "I",
        ParseErrorKind::TooShort => "S",
        ParseErrorKind::TooLong => "L",
        ParseErrorKind::Impossible => "X",
        ParseErrorKind::NotEnough => "N",
        ParseErrorKind::BadFormat => "B",
        _ => "?",
    }
}

fn text(r: &mut Random) -> Vec<u8> {
    let (s, ns) = stamp(r);
    let base = match DateTime::from_timestamp(s.rem_euclid(253_402_300_800), ns) {
        Some(t) => t,
        None => DateTime::from_timestamp(0, 0).unwrap(),
    };
    let e = offset(r) / 60 * 60;
    let mut bytes = base.with_timezone(&FixedOffset::east_opt(e).unwrap()).to_rfc3339().into_bytes();
    let edits = r.below(4);
    for _ in 0..edits {
        if bytes.is_empty() {
            break;
        }
        let at = r.below(bytes.len() as u64) as usize;
        let pick: &[u8] = b"0123456789:-+TtZz .xE";
        match r.below(5) {
            0 => bytes[at] = pick[r.below(pick.len() as u64) as usize],
            1 => {
                bytes.remove(at);
            }
            2 => bytes.insert(at, pick[r.below(pick.len() as u64) as usize]),
            3 => bytes.truncate(at),
            _ => bytes.splice(at..at, "\u{2212}".bytes()).for_each(drop),
        }
    }
    bytes
}

const ITEMS: &[&str] = &[
    "%Y", "%C", "%y", "%m", "%b", "%B", "%h", "%d", "%e", "%a", "%A", "%u", "%w", "%j", "%U", "%W", "%G", "%g",
    "%V", "%q", "%H", "%k", "%I", "%l", "%M", "%S", "%f", "%.f", "%.3f", "%.6f", "%.9f", "%3f", "%6f", "%9f", "%p",
    "%P", "%z", "%:z", "%::z", "%:::z", "%#z", "%Z", "%s", "%F", "%T", "%D", "%R", "%r", "%x", "%X", "%c", "%v",
    "%+", "%n", "%t", "%%",
];
const PADDED: &[&str] = &["Y", "C", "y", "m", "d", "e", "j", "U", "W", "G", "g", "V", "H", "k", "I", "l", "M", "S"];
const LITERALS: &[&str] = &["-", ":", " ", "T", "/", ".", ",", "x", "  ", "Z"];
const ODD: &[&str] = &["%Q", "%", "%E", "%5", "%-", "%.", "%:", "%.4f", "%#", "%-f", "%J", "%L"];
const COMMON: &[&str] = &[
    "%Y-%m-%d", "%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M:%S%.f%:z", "%d/%m/%Y %H:%M", "%s", "%+", "%a, %d %b %Y %T %z",
    "%Y%m%d%H%M%S", "%c", "%G-W%V-%u", "%Y-%j", "%H:%M:%S%.3f", "%I:%M %p", "%F %T %Z", "%e %B %Y", "%s%.9f",
];

fn format_string(r: &mut Random) -> String {
    if r.below(3) == 0 {
        return COMMON[r.below(COMMON.len() as u64) as usize].to_string();
    }
    let mut f = String::new();
    for _ in 0..r.between(1, 6) {
        match r.below(12) {
            0..=6 => f.push_str(ITEMS[r.below(ITEMS.len() as u64) as usize]),
            7 | 8 => {
                f.push('%');
                f.push(['-', '_', '0'][r.below(3) as usize]);
                f.push_str(PADDED[r.below(PADDED.len() as u64) as usize]);
            }
            9 | 10 => f.push_str(LITERALS[r.below(LITERALS.len() as u64) as usize]),
            _ => f.push_str(ODD[r.below(ODD.len() as u64) as usize]),
        }
    }
    f
}

fn naive_time(r: &mut Random) -> (u32, u32) {
    let s = r.below(86_400) as u32;
    match r.below(6) {
        0 => (s - s % 60 + 59, 1_000_000_000 + r.below(1_000_000_000) as u32),
        1 => (s, 0),
        2 => (s, (r.below(1000) * 1_000_000) as u32),
        _ => (s, r.below(1_000_000_000) as u32),
    }
}

fn shown<T: std::fmt::Display>(x: T) -> String {
    let mut s = String::new();
    match write!(s, "{x}") {
        Ok(()) => hex(s.as_bytes()),
        Err(_) => "-".to_string(),
    }
}

fn written_bytes(h: &str) -> Vec<u8> {
    if h == "." {
        return Vec::new();
    }
    (0..h.len() / 2).map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap()).collect()
}

fn edited(r: &mut Random, mut bytes: Vec<u8>) -> Vec<u8> {
    if r.below(2) == 0 {
        return bytes;
    }
    for _ in 0..r.between(1, 3) {
        if bytes.is_empty() {
            break;
        }
        let at = r.below(bytes.len() as u64) as usize;
        let pick: &[u8] = b"0123456789:-+TZ .,/aApP";
        match r.below(4) {
            0 => bytes[at] = pick[r.below(pick.len() as u64) as usize],
            1 => {
                bytes.remove(at);
            }
            2 => bytes.insert(at, pick[r.below(pick.len() as u64) as usize]),
            _ => bytes.truncate(at),
        }
    }
    bytes
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).map(String::as_str).unwrap_or("tests/vectors/cases.txt");
    let count: usize = args.get(2).map(|s| s.parse().unwrap()).unwrap_or(30_000);
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut r = Random { state: 20_261_223 };
    let mut lines = 0usize;
    let mut emit = |out: &mut std::io::BufWriter<std::fs::File>, line: String| {
        out.write_all(line.as_bytes()).unwrap();
        out.write_all(b"\n").unwrap();
        lines += 1;
    };
    for _ in 0..count {
        // Dates by their fields
        let (y, m, d) = (year(&mut r), r.between(0, 13), r.between(0, 32));
        emit(&mut out, format!("y {y} {m} {d} : {}", opt_date(NaiveDate::from_ymd_opt(y as i32, m as u32, d as u32))));
        let o = r.between(0, 367);
        emit(&mut out, format!("o {y} {o} : {}", opt_date(NaiveDate::from_yo_opt(y as i32, o as u32))));
        let (w, wd) = (r.between(0, 54), r.below(7));
        let weekday = chrono::Weekday::try_from(wd as u8).unwrap();
        emit(&mut out, format!("w {y} {w} {wd} : {}", opt_date(NaiveDate::from_isoywd_opt(y as i32, w as u32, weekday))));

        // A date's parts
        let n = day_number(&mut r);
        match date_of(n) {
            Some(day) => {
                let iso = day.iso_week();
                emit(&mut out, format!(
                    "n {n} : {} {} {} {} {} {} {} {} {} {}",
                    day.year(), day.month(), day.day(), day.ordinal(), day.weekday().num_days_from_monday(),
                    iso.year(), iso.week(), day.leap_year() as u8, opt_date(day.succ_opt()), opt_date(day.pred_opt())
                ));
                let k = match r.below(3) {
                    0 => r.below(40),
                    1 => r.below(200_000_000),
                    _ => r.below(u64::MAX),
                };
                emit(&mut out, format!("a {n} {k} : {}", opt_date(day.checked_add_days(Days::new(k)))));
                emit(&mut out, format!("b {n} {k} : {}", opt_date(day.checked_sub_days(Days::new(k)))));
                let k = match r.below(3) {
                    0 => r.below(40),
                    1 => r.below(7_000_000),
                    _ => r.below(1 << 32),
                } as u32;
                emit(&mut out, format!("m {n} {k} : {}", opt_date(day.checked_add_months(Months::new(k)))));
                emit(&mut out, format!("M {n} {k} : {}", opt_date(day.checked_sub_months(Months::new(k)))));
                if let Some(other) = date_of(day_number(&mut r)) {
                    let span = day.signed_duration_since(other).num_seconds();
                    emit(&mut out, format!("s {n} {} : {span}", other.num_days_from_ce()));
                }
            }
            None => emit(&mut out, format!("n {n} : -")),
        }

        // Times of day
        let (h, mi, s) = (r.between(0, 25), r.between(0, 61), r.between(0, 61));
        let ns = if r.below(3) == 0 { r.below(2_100_000_000) } else { r.below(1_000_000_000) } as u32;
        let s = if r.below(4) == 0 { 59 } else { s };
        emit(&mut out, match NaiveTime::from_hms_nano_opt(h as u32, mi as u32, s as u32, ns) {
            Some(t) => format!("h {h} {mi} {s} {ns} : {} {}", t.num_seconds_from_midnight(), t.nanosecond()),
            None => format!("h {h} {mi} {s} {ns} : -"),
        });

        // Moments
        let (s, ns) = stamp(&mut r);
        let moment = DateTime::from_timestamp(s, ns);
        emit(&mut out, match moment {
            Some(t) => format!(
                "t {s} {ns} : {} {} {} {}",
                t.date_naive().num_days_from_ce(), t.num_seconds_from_midnight(), t.nanosecond(), t.timestamp()
            ),
            None => format!("t {s} {ns} : -"),
        });
        if let Some(t) = moment {
            let ds = match r.below(4) {
                0 => r.between(-100, 100),
                1 => r.between(-200_000, 200_000),
                2 => r.between(-20_000_000_000_000, 20_000_000_000_000),
                _ => r.between(-9_223_372_036_854_775, 9_223_372_036_854_775),
            };
            let dn = r.below(1_000_000_000) as u32;
            if let Some(span) = TimeDelta::new(ds, dn) {
                emit(&mut out, match t.checked_add_signed(span) {
                    Some(u) => format!("T {s} {ns} {ds} {dn} : {} {}", u.timestamp(), u.timestamp_subsec_nanos()),
                    None => format!("T {s} {ns} {ds} {dn} : -"),
                });
            }
            let (s2, ns2) = if r.below(2) == 0 { (s + r.between(-3, 3), r.below(2_000_000_000) as u32) } else { stamp(&mut r) };
            if let Some(u) = DateTime::from_timestamp(s2, ns2) {
                let span = t.signed_duration_since(u);
                emit(&mut out, format!("d {s} {ns} {s2} {ns2} : {} {}", span.num_seconds(), span.subsec_nanos()));
            }
            let e = offset(&mut r);
            let at = t.with_timezone(&FixedOffset::east_opt(e).unwrap());
            emit(&mut out, format!("f {s} {ns} {e} : {}", hex(at.to_rfc3339().as_bytes())));
        }

        // Reading RFC 3339
        let bytes = text(&mut r);
        let answer = match std::str::from_utf8(&bytes) {
            Ok(t) => match DateTime::parse_from_rfc3339(t) {
                Ok(m) => format!("{} {} {}", m.timestamp(), m.timestamp_subsec_nanos(), m.offset().local_minus_utc()),
                Err(e) => kind(e.kind()).to_string(),
            },
            Err(_) => continue,
        };
        emit(&mut out, format!("p {} : {answer}", hex(&bytes)));


        // Formatting and reading by strftime items
        if let Some(day) = date_of(day_number(&mut r)) {
            let n = day.num_days_from_ce();
            let (ts, tn) = naive_time(&mut r);
            let time = NaiveTime::from_num_seconds_from_midnight_opt(ts, tn).unwrap();
            let both = NaiveDateTime::new(day, time);
            let e = offset(&mut r);
            let moment: DateTime<FixedOffset> = DateTime::from_naive_utc_and_offset(both, FixedOffset::east_opt(e).unwrap());
            let f = format_string(&mut r);
            emit(&mut out, format!(
                "F {n} {ts} {tn} {e} {} : {} {} {} {}",
                hex(f.as_bytes()), shown(day.format(&f)), shown(time.format(&f)), shown(both.format(&f)),
                shown(moment.format(&f))
            ));
            emit(&mut out, format!(
                "G {n} {ts} {tn} {e} : {} {} {} {}",
                hex(day.to_string().as_bytes()), hex(time.to_string().as_bytes()), hex(both.to_string().as_bytes()),
                hex(moment.to_string().as_bytes())
            ));
            let f = format_string(&mut r);
            let written = match r.below(4) {
                0 => shown(day.format(&f)),
                1 => shown(time.format(&f)),
                2 => shown(both.format(&f)),
                _ => shown(moment.format(&f)),
            };
            let text = if written == "-" { f.clone().into_bytes() } else { written_bytes(&written) };
            let text = edited(&mut r, text);
            if let Ok(t) = std::str::from_utf8(&text) {
                let ft = hex(f.as_bytes());
                let tt = hex(&text);
                emit(&mut out, format!("P {ft} {tt} : {}", match NaiveDate::parse_from_str(t, &f) {
                    Ok(d) => d.num_days_from_ce().to_string(),
                    Err(e) => kind(e.kind()).to_string(),
                }));
                emit(&mut out, format!("Q {ft} {tt} : {}", match NaiveTime::parse_from_str(t, &f) {
                    Ok(t) => format!("{} {}", t.num_seconds_from_midnight(), t.nanosecond()),
                    Err(e) => kind(e.kind()).to_string(),
                }));
                emit(&mut out, format!("U {ft} {tt} : {}", match NaiveDateTime::parse_from_str(t, &f) {
                    Ok(m) => format!(
                        "{} {} {}", m.date().num_days_from_ce(), m.time().num_seconds_from_midnight(), m.nanosecond()
                    ),
                    Err(e) => kind(e.kind()).to_string(),
                }));
                emit(&mut out, format!("V {ft} {tt} : {}", match DateTime::parse_from_str(t, &f) {
                    Ok(m) => format!("{} {} {}", m.timestamp(), m.timestamp_subsec_nanos(), m.offset().local_minus_utc()),
                    Err(e) => kind(e.kind()).to_string(),
                }));
            }

            // What `format` writes for the formats that fix the value, read back
            for (op, f, written) in [
                ("P", "%Y-%m-%d", day.format("%Y-%m-%d").to_string()),
                ("Q", "%H:%M:%S%.f", time.format("%H:%M:%S%.f").to_string()),
                ("U", "%Y-%m-%d %H:%M:%S", both.format("%Y-%m-%d %H:%M:%S").to_string()),
                ("U", "%Y-%m-%dT%H:%M:%S%.9f", both.format("%Y-%m-%dT%H:%M:%S%.9f").to_string()),
                ("V", "%+", moment.format("%+").to_string()),
                ("V", "%s%.f %z", moment.format("%s%.f %z").to_string()),
            ] {
                let answer = match op {
                    "P" => NaiveDate::parse_from_str(&written, f).map(|d| d.num_days_from_ce().to_string()),
                    "Q" => NaiveTime::parse_from_str(&written, f)
                        .map(|t| format!("{} {}", t.num_seconds_from_midnight(), t.nanosecond())),
                    "U" => NaiveDateTime::parse_from_str(&written, f).map(|m| {
                        format!("{} {} {}", m.date().num_days_from_ce(), m.time().num_seconds_from_midnight(), m.nanosecond())
                    }),
                    _ => DateTime::parse_from_str(&written, f).map(|m| {
                        format!("{} {} {}", m.timestamp(), m.timestamp_subsec_nanos(), m.offset().local_minus_utc())
                    }),
                };
                let answer = match answer {
                    Ok(a) => a,
                    Err(e) => kind(e.kind()).to_string(),
                };
                emit(&mut out, format!("{op} {} {} : {answer}", hex(f.as_bytes()), hex(written.as_bytes())));
            }

            // A date and time moved by a span, and the span between two
            let ds = match r.below(4) {
                0 => r.between(-100, 100),
                1 => r.between(-200_000, 200_000),
                2 => r.between(-20_000_000_000_000, 20_000_000_000_000),
                _ => r.between(-9_223_372_036_854_775, 9_223_372_036_854_775),
            };
            let dn = r.below(1_000_000_000) as u32;
            if let Some(span) = TimeDelta::new(ds, dn) {
                emit(&mut out, match both.checked_add_signed(span) {
                    Some(u) => format!(
                        "A {n} {ts} {tn} {ds} {dn} : {} {} {} {} {} {} {} {} {} {} {}",
                        u.date().num_days_from_ce(), u.time().num_seconds_from_midnight(), u.nanosecond(),
                        u.year(), u.month(), u.day(), u.ordinal(), u.hour(), u.minute(), u.second(), u.nanosecond()
                    ),
                    None => format!("A {n} {ts} {tn} {ds} {dn} : -"),
                });
            }
            if let Some(other_day) = date_of(day_number(&mut r)) {
                let (os, on) = if r.below(2) == 0 { (ts, r.below(2_000_000_000) as u32) } else { naive_time(&mut r) };
                if let Some(other_time) = NaiveTime::from_num_seconds_from_midnight_opt(os, on) {
                    let other = NaiveDateTime::new(other_day, other_time);
                    let span = both.signed_duration_since(other);
                    emit(&mut out, format!(
                        "B {n} {ts} {tn} {} {os} {on} : {} {}",
                        other_day.num_days_from_ce(), span.num_seconds(), span.subsec_nanos()
                    ));
                }
            }
        }

        // Spans
        let ms = match r.below(3) {
            0 => r.between(-100_000, 100_000),
            1 => r.between(-10_000_000_000_000, 10_000_000_000_000),
            _ => r.next() as i64,
        };
        emit(&mut out, match TimeDelta::try_milliseconds(ms) {
            Some(t) => format!(
                "x {ms} : {} {} {} {} {} {} {} {}",
                t.num_seconds(), t.subsec_nanos(), t.num_minutes(), t.num_hours(), t.num_days(), t.num_milliseconds(),
                t.num_microseconds().map_or("-".to_string(), |v| v.to_string()),
                t.num_nanoseconds().map_or("-".to_string(), |v| v.to_string())
            ),
            None => format!("x {ms} : -"),
        });
    }
    out.flush().unwrap();
    drop(out);
    eprintln!("wrote {lines} cases to {path}");
}
