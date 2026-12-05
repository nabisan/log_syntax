use std::fmt;

use time_ns::{Span, Time};

use crate::Value;

pub trait Field {
    fn value(&self) -> Value<'_>;
}

macro_rules! fields {
    ($variant:ident($wide:ty): $($t:ty),*) => {
        $(impl Field for $t {
            fn value(&self) -> Value<'_> {
                Value::$variant(<$wide>::from(*self))
            }
        })*
    };
}

fields!(I64(i64): i8, i16, i32, i64);
fields!(U64(u64): u8, u16, u32, u64);
fields!(F32(f32): f32);
fields!(F64(f64): f64);
fields!(Bool(bool): bool);
fields!(Char(char): char);
fields!(Time(Time): Time);
fields!(Span(Span): Span);

impl Field for isize {
    fn value(&self) -> Value<'_> {
        Value::I64(*self as i64)
    }
}

impl Field for usize {
    fn value(&self) -> Value<'_> {
        Value::U64(*self as u64)
    }
}

impl Field for str {
    fn value(&self) -> Value<'_> {
        Value::Str(self)
    }
}

impl Field for String {
    fn value(&self) -> Value<'_> {
        Value::Str(self)
    }
}

impl<T: Field> Field for Option<T> {
    fn value(&self) -> Value<'_> {
        match self {
            Some(v) => v.value(),
            None => Value::None,
        }
    }
}

impl<T: Field + ?Sized> Field for &T {
    fn value(&self) -> Value<'_> {
        (**self).value()
    }
}

#[derive(Debug)]
pub struct Displayed<T>(T);

#[derive(Debug)]
pub struct Debugged<T>(T);

pub fn display<T: fmt::Display>(value: T) -> Displayed<T> {
    Displayed(value)
}

pub fn debug<T: fmt::Debug>(value: T) -> Debugged<T> {
    Debugged(value)
}

impl<T: fmt::Display> Field for Displayed<T> {
    fn value(&self) -> Value<'_> {
        Value::Display(&self.0)
    }
}

impl<T: fmt::Debug> fmt::Display for Debugged<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl<T: fmt::Debug> Field for Debugged<T> {
    fn value(&self) -> Value<'_> {
        Value::Display(self)
    }
}
