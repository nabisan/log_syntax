use std::cell::Cell;
use std::sync::{Arc, Mutex};

use log_syntax::{Level, Log, Record, debug, display, error, info, warn};
use time_ns::{Span, Time};

struct Capture {
    level: Level,
    records: Mutex<Vec<Record>>,
}

impl Capture {
    fn new(level: Level) -> Capture {
        Capture {
            level,
            records: Mutex::new(Vec::new()),
        }
    }

    fn take(&self) -> Vec<Record> {
        std::mem::take(&mut *self.records.lock().unwrap())
    }
}

impl Log for Capture {
    fn would_log(&self, level: Level) -> bool {
        level >= self.level
    }

    fn now(&self) -> Time {
        Time::from_unix_ns(1_000)
    }

    fn write(&self, record: Record) {
        self.records.lock().unwrap().push(record);
    }
}

fn line(r: &Record) -> String {
    let site = r.site();
    let fields: Vec<String> = site
        .names
        .iter()
        .zip(r.values())
        .map(|(name, value)| format!("{name}={value:?}"))
        .collect();
    format!(
        "{} {} {}",
        site.level.as_str(),
        site.message,
        fields.join(" ")
    )
}

fn bump(calls: &Cell<u32>) -> u32 {
    calls.set(calls.get() + 1);
    calls.get()
}

#[test]
fn a_disabled_call_evaluates_nothing() {
    let log = Capture::new(Level::Info);
    let calls = Cell::new(0);
    debug!(log, "skipped", n = bump(&calls));
    assert_eq!(calls.get(), 0);
    assert!(log.take().is_empty());
    info!(log, "kept", n = bump(&calls));
    assert_eq!(calls.get(), 1);
    assert_eq!(log.take().len(), 1);
}

#[test]
fn fields_keep_their_names_and_order() {
    let log = Capture::new(Level::Debug);
    let qty = 5_u32;
    let venue = String::from("IEX");
    info!(
        log,
        "fill",
        qty,
        px = 101.25,
        venue,
        side = 'B',
        late = Span::microseconds(3),
    );
    let records = log.take();
    assert_eq!(
        line(&records[0]),
        "INFO fill qty=U64(5) px=F64(101.25) venue=Str(\"IEX\") side=Char('B') late=Span(3000)"
    );
    assert_eq!(records[0].time(), Time::from_unix_ns(1_000));
}

#[test]
fn every_level_and_no_fields() {
    let log = Capture::new(Level::Debug);
    debug!(log, "");
    info!(log, "b");
    warn!(log, "c");
    error!(log, "d",);
    let levels: Vec<_> = log.take().iter().map(|r| r.site().level).collect();
    assert_eq!(
        levels,
        [Level::Debug, Level::Info, Level::Warn, Level::Error]
    );
}

#[test]
fn the_site_points_at_the_call() {
    let log = Capture::new(Level::Debug);
    let here = line!() + 1;
    warn!(log, "here");
    let records = log.take();
    let site = records[0].site();
    assert_eq!(
        (site.file, site.line, site.module),
        ("tests/macros.rs", here, "macros")
    );
}

#[test]
fn the_same_call_site_shares_one_site() {
    let log = Capture::new(Level::Debug);
    for i in 0..2 {
        info!(log, "loop", i);
    }
    let records = log.take();
    assert!(std::ptr::eq(records[0].site(), records[1].site()));
}

#[test]
fn optional_repeated_and_formatted_fields() {
    let log = Capture::new(Level::Debug);
    let missing: Option<i64> = None;
    let ids = [3_u8, 4];
    info!(
        log,
        "mixed",
        missing,
        id = ids[0],
        id = ids[1],
        addr = display(std::net::Ipv4Addr::LOCALHOST),
        pair = log_syntax::debug((1, "a")),
    );
    assert_eq!(
        line(&log.take()[0]),
        "INFO mixed missing=None id=U64(3) id=U64(4) addr=Str(\"127.0.0.1\") pair=Str(\"(1, \\\"a\\\")\")"
    );
}

#[test]
fn works_through_references_and_arc() {
    let log = Arc::new(Capture::new(Level::Debug));
    let by_ref = &log;
    info!(log, "arc");
    info!(by_ref, "ref");
    info!(*log, "deref");
    assert_eq!(log.take().len(), 3);
}
