#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => { $crate::__log!(Debug, $($arg)*) };
}

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => { $crate::__log!(Info, $($arg)*) };
}

#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => { $crate::__log!(Warn, $($arg)*) };
}

#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => { $crate::__log!(Error, $($arg)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __log {
    ($level:ident, $log:expr, $message:literal $(, $name:ident $(= $value:expr)?)* $(,)?) => {{
        static SITE: $crate::Site = $crate::Site {
            level: $crate::Level::$level,
            message: $message,
            names: &[$(::core::stringify!($name)),*],
            file: ::core::file!(),
            line: ::core::line!(),
            module: ::core::module_path!(),
        };
        let log = &$log;
        if $crate::Log::would_log(log, $crate::Level::$level) {
            $crate::emit(log, &SITE, |record| {
                $(record.put($crate::Field::value($crate::__value!($name $(= $value)?)));)*
            });
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __value {
    ($name:ident) => {
        &$name
    };
    ($name:ident = $value:expr) => {
        &$value
    };
}
