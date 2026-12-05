use std::fmt;

use log_syntax::{Level, Record, Site, Value};
use time_ns::{Span, Time};

static SITE: Site = Site {
    level: Level::Info,
    message: "test",
    names: &[],
    file: file!(),
    line: line!(),
    module: module_path!(),
};

fn record(values: &[Value<'_>]) -> Record {
    let mut r = Record::new(&SITE, Time::EPOCH);
    for &v in values {
        r.put(v);
    }
    r
}

fn decoded(r: &Record) -> String {
    format!("{:?}", r.values().collect::<Vec<_>>())
}

#[test]
fn a_record_is_512_bytes() {
    assert_eq!(size_of::<Record>(), 512);
}

#[test]
fn every_value_round_trips() {
    let r = record(&[
        Value::I64(i64::MIN),
        Value::I64(i64::MAX),
        Value::U64(u64::MAX),
        Value::F32(0.1),
        Value::F64(f64::NAN),
        Value::F64(-0.0),
        Value::F64(f64::NEG_INFINITY),
        Value::Bool(true),
        Value::Char('é'),
        Value::Str(""),
        Value::Str("venue=IEX\n"),
        Value::Time(Time::MIN),
        Value::Time(Time::MAX),
        Value::Span(Span::nanoseconds(-1)),
        Value::None,
        Value::Display(&42),
    ]);
    assert!(!r.is_truncated());
    assert_eq!(
        decoded(&r),
        "[I64(-9223372036854775808), I64(9223372036854775807), U64(18446744073709551615), \
         F32(0.1), F64(NaN), F64(-0.0), F64(-inf), Bool(true), Char('é'), Str(\"\"), \
         Str(\"venue=IEX\\n\"), Time(1677-09-21T00:12:43.145224192Z), \
         Time(2262-04-11T23:47:16.854775807Z), Span(-1), None, Str(\"42\")]"
    );
}

#[test]
fn a_long_string_is_cut_at_a_char_boundary() {
    let long = "é".repeat(300);
    let r = record(&[Value::Str(&long), Value::I64(1)]);
    assert!(r.is_truncated());
    let values: Vec<_> = r.values().collect();
    assert_eq!(values.len(), 1);
    let Value::Str(s) = values[0] else {
        panic!("{values:?}")
    };
    assert_eq!(s, "é".repeat(238));
}

#[test]
fn a_string_that_exactly_fills_is_whole_and_the_next_value_is_dropped() {
    let exact = "x".repeat(Record::CAPACITY - 3);
    let r = record(&[Value::Str(&exact)]);
    assert!(!r.is_truncated());
    let mut r = r;
    r.put(Value::Bool(false));
    assert!(r.is_truncated());
    assert_eq!(r.values().count(), 1);
}

#[test]
fn fixed_values_past_the_end_are_dropped() {
    let mut r = Record::new(&SITE, Time::EPOCH);
    for i in 0..100 {
        r.put(Value::I64(i));
    }
    assert!(r.is_truncated());
    assert_eq!(r.values().count(), Record::CAPACITY / 9);
}

struct Failing;

impl fmt::Display for Failing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("half")?;
        Err(fmt::Error)
    }
}

#[test]
fn a_display_that_fails_keeps_what_it_wrote() {
    let r = record(&[Value::Display(&Failing), Value::U64(7)]);
    assert!(!r.is_truncated());
    assert_eq!(decoded(&r), "[Str(\"half\"), U64(7)]");
}

#[test]
fn a_long_display_is_cut() {
    let r = record(&[Value::Display(&"ab".repeat(400))]);
    assert!(r.is_truncated());
    let Some(Value::Str(s)) = r.values().next() else {
        panic!()
    };
    assert_eq!(s.len(), Record::CAPACITY - 3);
}
