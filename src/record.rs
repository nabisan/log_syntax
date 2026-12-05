use std::fmt::{self, Write as _};

use time_ns::{Span, Time};

use crate::Site;

#[derive(Clone, Copy)]
pub enum Value<'a> {
    I64(i64),
    U64(u64),
    F32(f32),
    F64(f64),
    Bool(bool),
    Char(char),
    Str(&'a str),
    Time(Time),
    Span(Span),
    None,
    Display(&'a dyn fmt::Display),
}

impl fmt::Debug for Value<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::I64(v) => write!(f, "I64({v})"),
            Value::U64(v) => write!(f, "U64({v})"),
            Value::F32(v) => write!(f, "F32({v:?})"),
            Value::F64(v) => write!(f, "F64({v:?})"),
            Value::Bool(v) => write!(f, "Bool({v})"),
            Value::Char(v) => write!(f, "Char({v:?})"),
            Value::Str(v) => write!(f, "Str({v:?})"),
            Value::Time(v) => write!(f, "Time({v})"),
            Value::Span(v) => write!(f, "Span({})", v.ns()),
            Value::None => f.write_str("None"),
            Value::Display(v) => write!(f, "Display({v})"),
        }
    }
}

const NONE: u8 = 0;
const I64: u8 = 1;
const U64: u8 = 2;
const F32: u8 = 3;
const F64: u8 = 4;
const BOOL: u8 = 5;
const CHAR: u8 = 6;
const STR: u8 = 7;
const TIME: u8 = 8;
const SPAN: u8 = 9;

pub struct Record {
    site: &'static Site,
    time: Time,
    len: usize,
    truncated: bool,
    bytes: [u8; Record::CAPACITY],
}

impl Record {
    pub const CAPACITY: usize = 480;

    pub fn new(site: &'static Site, time: Time) -> Record {
        Record {
            site,
            time,
            len: 0,
            truncated: false,
            bytes: [0; Record::CAPACITY],
        }
    }

    pub fn site(&self) -> &'static Site {
        self.site
    }

    pub fn time(&self) -> Time {
        self.time
    }

    pub fn is_truncated(&self) -> bool {
        self.truncated
    }

    pub fn values(&self) -> Values<'_> {
        Values {
            bytes: &self.bytes[..self.len],
        }
    }

    pub fn put(&mut self, value: Value<'_>) {
        match value {
            Value::None => self.fixed(NONE, &[]),
            Value::I64(v) => self.fixed(I64, &v.to_le_bytes()),
            Value::U64(v) => self.fixed(U64, &v.to_le_bytes()),
            Value::F32(v) => self.fixed(F32, &v.to_le_bytes()),
            Value::F64(v) => self.fixed(F64, &v.to_le_bytes()),
            Value::Bool(v) => self.fixed(BOOL, &[u8::from(v)]),
            Value::Char(v) => self.fixed(CHAR, &u32::from(v).to_le_bytes()),
            Value::Time(v) => self.fixed(TIME, &v.unix_ns().to_le_bytes()),
            Value::Span(v) => self.fixed(SPAN, &v.ns().to_le_bytes()),
            Value::Str(v) => self.text(|w| w.write_str(v)),
            Value::Display(v) => self.text(|w| write!(w, "{v}")),
        }
    }

    fn fixed(&mut self, tag: u8, payload: &[u8]) {
        let end = self.len + 1 + payload.len();
        if self.truncated || end > Record::CAPACITY {
            self.truncated = true;
            return;
        }
        self.bytes[self.len] = tag;
        self.bytes[self.len + 1..end].copy_from_slice(payload);
        self.len = end;
    }

    fn text(&mut self, write: impl FnOnce(&mut Cursor<'_>) -> fmt::Result) {
        let start = self.len + 3;
        if self.truncated || start > Record::CAPACITY {
            self.truncated = true;
            return;
        }
        let mut cursor = Cursor {
            bytes: &mut self.bytes[start..],
            len: 0,
            full: false,
        };
        let _ = write(&mut cursor);
        let (len, full) = (cursor.len, cursor.full);
        let header = u16::try_from(len).expect("a string fits in a record");
        self.bytes[self.len] = STR;
        self.bytes[self.len + 1..start].copy_from_slice(&header.to_le_bytes());
        self.len = start + len;
        self.truncated = full;
    }
}

impl fmt::Debug for Record {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Record")
            .field("site", &self.site.message)
            .field("time", &format_args!("{}", self.time))
            .field(
                "values",
                &format_args!("{:?}", self.values().collect::<Vec<_>>()),
            )
            .field("truncated", &self.truncated)
            .finish_non_exhaustive()
    }
}

struct Cursor<'a> {
    bytes: &'a mut [u8],
    len: usize,
    full: bool,
}

impl fmt::Write for Cursor<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let room = self.bytes.len() - self.len;
        let n = if s.len() <= room {
            s.len()
        } else {
            s.floor_char_boundary(room)
        };
        self.bytes[self.len..self.len + n].copy_from_slice(&s.as_bytes()[..n]);
        self.len += n;
        if n < s.len() {
            self.full = true;
            return Err(fmt::Error);
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct Values<'a> {
    bytes: &'a [u8],
}

impl<'a> Iterator for Values<'a> {
    type Item = Value<'a>;

    fn next(&mut self) -> Option<Value<'a>> {
        let (&tag, rest) = self.bytes.split_first()?;
        self.bytes = rest;
        Some(match tag {
            NONE => Value::None,
            I64 => Value::I64(i64::from_le_bytes(self.take())),
            U64 => Value::U64(u64::from_le_bytes(self.take())),
            F32 => Value::F32(f32::from_le_bytes(self.take())),
            F64 => Value::F64(f64::from_le_bytes(self.take())),
            BOOL => Value::Bool(self.take::<1>()[0] != 0),
            CHAR => Value::Char(
                char::from_u32(u32::from_le_bytes(self.take())).expect("record holds a char"),
            ),
            TIME => Value::Time(Time::from_unix_ns(i64::from_le_bytes(self.take()))),
            SPAN => Value::Span(Span::nanoseconds(i64::from_le_bytes(self.take()))),
            STR => {
                let len = usize::from(u16::from_le_bytes(self.take()));
                let (text, rest) = self.bytes.split_at(len);
                self.bytes = rest;
                Value::Str(std::str::from_utf8(text).expect("record holds UTF-8"))
            }
            _ => unreachable!("record tag {tag}"),
        })
    }
}

impl Values<'_> {
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let (head, rest) = self
            .bytes
            .split_first_chunk::<N>()
            .expect("record is complete");
        self.bytes = rest;
        *head
    }
}
