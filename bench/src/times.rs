// Copyright 2026 The chrono-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `chrono`, with which it compares: see README.md.

use chrono::{DateTime, Days, FixedOffset, Months, NaiveDate, NaiveDateTime, NaiveTime};
#[allow(unused_imports)]
use crate::traits::Datelike;
use crate::traits::shown;
use std::hint::black_box;
use std::time::Instant;

fn report(name: &str, n: u64, start: Instant) {
    let hundredths = start.elapsed().as_nanos() as u64 * 100 / n;
    println!("{:<44} {:>9}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *state >> 33
}

pub(crate) fn all() {
    let n: u64 = 2_000_000;
    let mut state: u64 = 12_345;

    let start = Instant::now();
    let mut sum: i64 = 0;
    for _ in 0..n {
        let y = 1 + (next(&mut state) % 4000) as i32;
        let m = 1 + (next(&mut state) % 12) as u32;
        let d = 1 + (next(&mut state) % 28) as u32;
        let date = NaiveDate::from_ymd_opt(black_box(y), m, d).unwrap();
        sum += (date.year() + date.month() as i32 + date.day() as i32 + date.ordinal() as i32) as i64;
    }
    black_box(sum);
    report("from_ymd_opt and parts", n, start);

    let base = NaiveDate::from_ymd_opt(2000, 1, 1).unwrap();
    let start = Instant::now();
    let mut sum: i64 = 0;
    for _ in 0..n {
        let k = next(&mut state) % 200_000;
        let date = base.checked_add_days(Days::new(black_box(k))).unwrap();
        sum += date.day() as i64;
    }
    black_box(sum);
    report("checked_add_days", n, start);

    let start = Instant::now();
    let mut sum: i64 = 0;
    for _ in 0..n {
        let k = (next(&mut state) % 6000) as u32;
        let date = base.checked_add_months(Months::new(black_box(k))).unwrap();
        sum += date.day() as i64;
    }
    black_box(sum);
    report("checked_add_months", n, start);

    let start = Instant::now();
    let mut sum: i64 = 0;
    for _ in 0..n {
        let k = next(&mut state) % 200_000;
        let date = base.checked_add_days(Days::new(k)).unwrap();
        let week = date.iso_week();
        sum += (week.week() + date.weekday().num_days_from_monday()) as i64;
        sum += date.signed_duration_since(base).num_days();
    }
    black_box(sum);
    report("iso_week, weekday, signed_duration_since", n, start);

    let start = Instant::now();
    let mut sum: i64 = 0;
    for _ in 0..n {
        let s = (next(&mut state) % 4_000_000_000) as i64;
        let t = DateTime::from_timestamp(black_box(s), 0).unwrap();
        sum += t.timestamp() + t.naive_utc().date().day() as i64;
    }
    black_box(sum);
    report("from_timestamp and timestamp", n, start);

    let east = FixedOffset::east_opt(8 * 3600).unwrap();
    let m = n / 4;
    let start = Instant::now();
    let mut sum: u64 = 0;
    for _ in 0..m {
        let s = (next(&mut state) % 4_000_000_000) as i64;
        let ns = (next(&mut state) % 1000) as u32 * 1_000_000;
        let t = DateTime::from_timestamp(s, ns).unwrap().with_timezone(&east);
        sum += t.to_rfc3339().len() as u64;
    }
    black_box(sum);
    report("to_rfc3339", m, start);

    let texts = [
        "2026-12-23T14:05:00+08:00", "1996-12-19T16:39:57-08:00", "1990-12-31T23:59:60Z",
        "1937-01-01T12:00:27.87+00:20", "2001-02-03T04:05:06.007008009+05:30",
    ];
    let start = Instant::now();
    let mut sum: i64 = 0;
    for i in 0..m {
        let t = DateTime::parse_from_rfc3339(black_box(texts[(i % 5) as usize])).unwrap();
        sum += t.timestamp();
    }
    black_box(sum);
    report("parse_from_rfc3339", m, start);

    let start = Instant::now();
    let mut sum: u64 = 0;
    for _ in 0..m {
        let k = next(&mut state) % 200_000;
        let s = (next(&mut state) % 86_400) as u32;
        let date = base.checked_add_days(Days::new(k)).unwrap();
        let both = NaiveDateTime::new(date, NaiveTime::from_num_seconds_from_midnight_opt(s, 0).unwrap());
        sum += shown(&both, black_box("%Y-%m-%d %H:%M:%S")).len() as u64;
    }
    black_box(sum);
    report("format %Y-%m-%d %H:%M:%S", m, start);

    let texts = [
        "2026-12-23 14:05:00", "1996-12-19 16:39:57", "1990-12-31 23:59:59", "1937-01-01 12:00:27",
        "2001-02-03 04:05:06",
    ];
    let start = Instant::now();
    let mut sum: i64 = 0;
    for i in 0..m {
        let t = NaiveDateTime::parse_from_str(black_box(texts[(i % 5) as usize]), "%Y-%m-%d %H:%M:%S").unwrap();
        sum += t.date().day() as i64;
    }
    black_box(sum);
    report("parse_from_str %Y-%m-%d %H:%M:%S", m, start);
}
