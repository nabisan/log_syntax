//! ```compile_fail
//! struct Order;
//! struct Quiet;
//! impl log_syntax::Log for Quiet {
//!     fn would_log(&self, _: log_syntax::Level) -> bool { false }
//!     fn now(&self) -> time_ns::Time { time_ns::Time::EPOCH }
//!     fn write(&self, _: log_syntax::Record) {}
//! }
//! log_syntax::info!(Quiet, "fill", order = Order);
//! ```

#![forbid(unsafe_code)]

mod field;
mod macros;
mod record;

use std::sync::Arc;

use time_ns::Time;

pub use field::{Debugged, Displayed, Field, debug, display};
pub use record::{Record, Value, Values};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

impl Level {
    pub const fn as_str(self) -> &'static str {
        match self {
            Level::Debug => "DEBUG",
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        }
    }
}

#[derive(Debug)]
pub struct Site {
    pub level: Level,
    pub message: &'static str,
    pub names: &'static [&'static str],
    pub file: &'static str,
    pub line: u32,
    pub module: &'static str,
}

pub trait Log {
    fn would_log(&self, level: Level) -> bool;
    fn now(&self) -> Time;
    fn write(&self, record: Record);
}

impl<L: Log + ?Sized> Log for &L {
    fn would_log(&self, level: Level) -> bool {
        (**self).would_log(level)
    }

    fn now(&self) -> Time {
        (**self).now()
    }

    fn write(&self, record: Record) {
        (**self).write(record);
    }
}

impl<L: Log + ?Sized> Log for Arc<L> {
    fn would_log(&self, level: Level) -> bool {
        (**self).would_log(level)
    }

    fn now(&self) -> Time {
        (**self).now()
    }

    fn write(&self, record: Record) {
        (**self).write(record);
    }
}

#[doc(hidden)]
#[cold]
#[inline(never)]
pub fn emit<L: Log + ?Sized>(log: &L, site: &'static Site, fill: impl FnOnce(&mut Record)) {
    let mut record = Record::new(site, log.now());
    fill(&mut record);
    log.write(record);
}
