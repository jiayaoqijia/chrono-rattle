// Copyright 2026 The chrono-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer with this port's. The
// first lines of tests/oracle say how to read it.

use chrono::{
    DateTime, Datelike, Days, FixedOffset, Months, NaiveDate, NaiveDateTime, NaiveTime, ParseError, TimeDelta, Timelike,
    Weekday,
};

// The number at `from`, which may start with `-`, and where the next field starts.
fn number(data: &[u8], from: usize) -> (i128, usize) {
    let mut i = from;
    let negative = data[i] == b'-';
    if negative {
        i += 1;
    }
    let mut value: i128 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as i128;
        i += 1;
    }
    (if negative { -value } else { value }, i + 1)
}

fn digit(c: u8) -> u8 {
    if c >= b'a' { c - b'a' + 10 } else { c - b'0' }
}

fn bytes(data: &[u8], from: usize) -> (Vec<u8>, usize) {
    let mut out = Vec::new();
    let mut i = from;
    if data[i] == b'.' {
        return (out, i + 2);
    }
    while data[i] != b' ' && data[i] != b'\n' {
        out.push(digit(data[i]) * 16 + digit(data[i + 1]));
        i += 2;
    }
    (out, i + 1)
}

fn push_number(out: &mut Vec<u8>, n: i128) {
    if n < 0 {
        out.push(b'-');
    }
    let mut m = if n < 0 { -n } else { n };
    let mut digits = Vec::new();
    loop {
        digits.push(b'0' + (m % 10) as u8);
        m /= 10;
        if m == 0 {
            break;
        }
    }
    let mut i = digits.len();
    while i > 0 {
        i -= 1;
        out.push(digits[i]);
    }
}

fn push_hex(out: &mut Vec<u8>, text: &[u8]) {
    if text.is_empty() {
        out.push(b'.');
    }
    let hexits = b"0123456789abcdef";
    for b in text {
        out.push(hexits[(*b / 16) as usize]);
        out.push(hexits[(*b % 16) as usize]);
    }
}

fn space(out: &mut Vec<u8>) {
    out.push(b' ');
}

fn opt_date(out: &mut Vec<u8>, d: Option<NaiveDate>) {
    match d {
        Some(d) => push_number(out, d.num_days_from_ce() as i128),
        None => out.push(b'-'),
    }
}

fn shown(out: &mut Vec<u8>, text: Result<String, std::fmt::Error>) {
    match text {
        Ok(t) => push_hex(out, t.as_bytes()),
        Err(_) => out.push(b'-'),
    }
}

fn kind(out: &mut Vec<u8>, e: ParseError) {
    let k = match e {
        ParseError::OutOfRange => b'R',
        ParseError::Invalid => b'I',
        ParseError::TooShort => b'S',
        ParseError::TooLong => b'L',
        ParseError::Impossible => b'X',
        ParseError::NotEnough => b'N',
        ParseError::BadFormat => b'B',
    };
    out.push(k);
}

fn numbers(out: &mut Vec<u8>, parts: &[i128]) {
    let mut i = 0;
    while i < parts.len() {
        if i > 0 {
            space(out);
        }
        push_number(out, parts[i]);
        i += 1;
    }
}

fn date_of(n: i128) -> Option<NaiveDate> {
    if n < -2_147_483_648 || n > 2_147_483_647 {
        return None;
    }
    NaiveDate::from_num_days_from_ce_opt(n as i32)
}

fn weekday(n: i128) -> Weekday {
    let mut w = Weekday::Mon;
    let mut i = 0;
    while i < n {
        w = w.succ();
        i += 1;
    }
    w
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = std::fs::read(&args[1]).unwrap();
    let mut at = 0usize;
    let mut cases = 0u64;
    let mut failures = 0u64;
    while at < data.len() {
        let line_start = at;
        let op = data[at];
        let mut i = at + 2;
        let mut nums: Vec<i128> = Vec::new();
        let mut text: Vec<u8> = Vec::new();
        let mut fmt: Vec<u8> = Vec::new();
        if op == b'p' {
            let (t, next) = bytes(&data, i);
            text = t;
            i = next;
        } else if op == b'P' || op == b'Q' || op == b'U' || op == b'V' {
            let (f, next) = bytes(&data, i);
            fmt = f;
            let (t, next) = bytes(&data, next);
            text = t;
            i = next;
        } else if op == b'F' {
            let mut k = 0;
            while k < 4 {
                let (v, next) = number(&data, i);
                nums.push(v);
                i = next;
                k += 1;
            }
            let (f, next) = bytes(&data, i);
            fmt = f;
            i = next;
        } else {
            while data[i] != b':' {
                let (v, next) = number(&data, i);
                nums.push(v);
                i = next;
            }
        }
        i += 2;
        let start = i;
        while data[i] != b'\n' {
            i += 1;
        }
        let expected = &data[start..i];
        at = i + 1;
        let mut out: Vec<u8> = Vec::new();
        if op == b'y' {
            opt_date(&mut out, NaiveDate::from_ymd_opt(nums[0] as i32, nums[1] as u32, nums[2] as u32));
        } else if op == b'o' {
            opt_date(&mut out, NaiveDate::from_yo_opt(nums[0] as i32, nums[1] as u32));
        } else if op == b'w' {
            opt_date(&mut out, NaiveDate::from_isoywd_opt(nums[0] as i32, nums[1] as u32, weekday(nums[2])));
        } else if op == b'n' {
            match date_of(nums[0]) {
                Some(d) => {
                    let iso = d.iso_week();
                    let parts = [
                        d.year() as i128, d.month() as i128, d.day() as i128, d.ordinal() as i128,
                        d.weekday().num_days_from_monday() as i128, iso.year() as i128, iso.week() as i128,
                        d.leap_year() as i128,
                    ];
                    for p in parts {
                        push_number(&mut out, p);
                        space(&mut out);
                    }
                    opt_date(&mut out, d.succ_opt());
                    space(&mut out);
                    opt_date(&mut out, d.pred_opt());
                }
                None => out.push(b'-'),
            }
        } else if op == b'a' || op == b'b' || op == b'm' || op == b'M' || op == b's' {
            let d = date_of(nums[0]).unwrap();
            if op == b'a' {
                opt_date(&mut out, d.checked_add_days(Days::new(nums[1] as u64)));
            } else if op == b'b' {
                opt_date(&mut out, d.checked_sub_days(Days::new(nums[1] as u64)));
            } else if op == b'm' {
                opt_date(&mut out, d.checked_add_months(Months::new(nums[1] as u32)));
            } else if op == b'M' {
                opt_date(&mut out, d.checked_sub_months(Months::new(nums[1] as u32)));
            } else {
                let other = date_of(nums[1]).unwrap();
                push_number(&mut out, d.signed_duration_since(other).num_seconds() as i128);
            }
        } else if op == b'h' {
            match NaiveTime::from_hms_nano_opt(nums[0] as u32, nums[1] as u32, nums[2] as u32, nums[3] as u32) {
                Some(t) => {
                    push_number(&mut out, t.num_seconds_from_midnight() as i128);
                    space(&mut out);
                    push_number(&mut out, t.nanosecond() as i128);
                }
                None => out.push(b'-'),
            }
        } else if op == b't' {
            match DateTime::from_timestamp(nums[0] as i64, nums[1] as u32) {
                Some(t) => {
                    let utc = t.naive_utc();
                    push_number(&mut out, utc.date().num_days_from_ce() as i128);
                    space(&mut out);
                    push_number(&mut out, utc.time().num_seconds_from_midnight() as i128);
                    space(&mut out);
                    push_number(&mut out, utc.time().nanosecond() as i128);
                    space(&mut out);
                    push_number(&mut out, t.timestamp() as i128);
                }
                None => out.push(b'-'),
            }
        } else if op == b'T' || op == b'd' || op == b'f' {
            let t = DateTime::from_timestamp(nums[0] as i64, nums[1] as u32).unwrap();
            if op == b'T' {
                let span = TimeDelta::new(nums[2] as i64, nums[3] as u32).unwrap();
                match t.checked_add_signed(span) {
                    Some(u) => {
                        push_number(&mut out, u.timestamp() as i128);
                        space(&mut out);
                        push_number(&mut out, u.timestamp_subsec_nanos() as i128);
                    }
                    None => out.push(b'-'),
                }
            } else if op == b'd' {
                let u = DateTime::from_timestamp(nums[2] as i64, nums[3] as u32).unwrap();
                let span = t.signed_duration_since(&u);
                push_number(&mut out, span.num_seconds() as i128);
                space(&mut out);
                push_number(&mut out, span.subsec_nanos() as i128);
            } else {
                let at_offset = t.with_timezone(&FixedOffset::east_opt(nums[2] as i32).unwrap());
                push_hex(&mut out, at_offset.to_rfc3339().as_bytes());
            }
        } else if op == b'p' {
            let read = match std::str::from_utf8(&text) {
                Ok(s) => DateTime::parse_from_rfc3339(s),
                Err(_) => Err(ParseError::Invalid),
            };
            match read {
                Ok(m) => {
                    push_number(&mut out, m.timestamp() as i128);
                    space(&mut out);
                    push_number(&mut out, m.timestamp_subsec_nanos() as i128);
                    space(&mut out);
                    push_number(&mut out, m.offset().local_minus_utc() as i128);
                }
                Err(e) => kind(&mut out, e),
            }
        } else if op == b'F' || op == b'G' {
            let day = date_of(nums[0]).unwrap();
            let time = NaiveTime::from_num_seconds_from_midnight_opt(nums[1] as u32, nums[2] as u32).unwrap();
            let both = NaiveDateTime::new(day, time);
            let moment = DateTime::from_naive_utc_and_offset(both, FixedOffset::east_opt(nums[3] as i32).unwrap());
            if op == b'F' {
                let f = std::str::from_utf8(&fmt).unwrap();
                shown(&mut out, day.format(f));
                space(&mut out);
                shown(&mut out, time.format(f));
                space(&mut out);
                shown(&mut out, both.format(f));
                space(&mut out);
                shown(&mut out, moment.format(f));
            } else {
                push_hex(&mut out, day.to_string().as_bytes());
                space(&mut out);
                push_hex(&mut out, time.to_string().as_bytes());
                space(&mut out);
                push_hex(&mut out, both.to_string().as_bytes());
                space(&mut out);
                push_hex(&mut out, moment.to_string().as_bytes());
            }
        } else if op == b'P' || op == b'Q' || op == b'U' || op == b'V' {
            let f = std::str::from_utf8(&fmt).unwrap();
            let t = std::str::from_utf8(&text).unwrap();
            if op == b'P' {
                match NaiveDate::parse_from_str(t, f) {
                    Ok(d) => push_number(&mut out, d.num_days_from_ce() as i128),
                    Err(e) => kind(&mut out, e),
                }
            } else if op == b'Q' {
                match NaiveTime::parse_from_str(t, f) {
                    Ok(v) => numbers(&mut out, &[v.num_seconds_from_midnight() as i128, v.nanosecond() as i128]),
                    Err(e) => kind(&mut out, e),
                }
            } else if op == b'U' {
                match NaiveDateTime::parse_from_str(t, f) {
                    Ok(m) => numbers(&mut out, &[
                        m.date().num_days_from_ce() as i128, m.time().num_seconds_from_midnight() as i128,
                        m.time().nanosecond() as i128,
                    ]),
                    Err(e) => kind(&mut out, e),
                }
            } else {
                match DateTime::parse_from_str(t, f) {
                    Ok(m) => numbers(&mut out, &[
                        m.timestamp() as i128, m.timestamp_subsec_nanos() as i128,
                        m.offset().local_minus_utc() as i128,
                    ]),
                    Err(e) => kind(&mut out, e),
                }
            }
        } else if op == b'A' || op == b'B' {
            let day = date_of(nums[0]).unwrap();
            let time = NaiveTime::from_num_seconds_from_midnight_opt(nums[1] as u32, nums[2] as u32).unwrap();
            let both = NaiveDateTime::new(day, time);
            if op == b'A' {
                let span = TimeDelta::new(nums[3] as i64, nums[4] as u32).unwrap();
                match both.checked_add_signed(span) {
                    Some(u) => numbers(&mut out, &[
                        u.date().num_days_from_ce() as i128, u.time().num_seconds_from_midnight() as i128,
                        u.time().nanosecond() as i128, Datelike::year(&u) as i128, Datelike::month(&u) as i128,
                        Datelike::day(&u) as i128, Datelike::ordinal(&u) as i128, Timelike::hour(&u) as i128,
                        Timelike::minute(&u) as i128, Timelike::second(&u) as i128, Timelike::nanosecond(&u) as i128,
                    ]),
                    None => out.push(b'-'),
                }
            } else {
                let other_day = date_of(nums[3]).unwrap();
                let other_time = NaiveTime::from_num_seconds_from_midnight_opt(nums[4] as u32, nums[5] as u32).unwrap();
                let span = both.signed_duration_since(NaiveDateTime::new(other_day, other_time));
                numbers(&mut out, &[span.num_seconds() as i128, span.subsec_nanos() as i128]);
            }
        } else if op == b'x' {
            match TimeDelta::try_milliseconds(nums[0] as i64) {
                Some(t) => {
                    let parts = [
                        t.num_seconds() as i128, t.subsec_nanos() as i128, t.num_minutes() as i128,
                        t.num_hours() as i128, t.num_days() as i128, t.num_milliseconds() as i128,
                    ];
                    for p in parts {
                        push_number(&mut out, p);
                        space(&mut out);
                    }
                    match t.num_microseconds() {
                        Some(v) => push_number(&mut out, v as i128),
                        None => out.push(b'-'),
                    }
                    space(&mut out);
                    match t.num_nanoseconds() {
                        Some(v) => push_number(&mut out, v as i128),
                        None => out.push(b'-'),
                    }
                }
                None => out.push(b'-'),
            }
        }
        cases += 1;
        if out.as_slice() != expected {
            failures += 1;
            if failures <= 20 {
                println!(
                    "FAIL line {}: {} want {} got {}",
                    cases,
                    String::from_utf8_lossy(&data[line_start..start]),
                    String::from_utf8_lossy(expected),
                    String::from_utf8_lossy(&out)
                );
            }
        }
    }
    println!("{} cases, {} failures", cases, failures);
    if failures > 0 {
        std::process::exit(1);
    }
}
