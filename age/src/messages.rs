/// age-localized version of the write! macro.
#[doc(hidden)]
#[macro_export]
macro_rules! wfl {
    ($f:ident, $message_id:tt) => {
        write!($f, "{}", $crate::fl!($message_id))
    };

    ($f:ident, $message_id:tt, $($args:tt)+) => {
        write!($f, "{}", $crate::fl!($message_id, $($args)+))
    };
}

/// age-localized version of the writeln! macro.
#[doc(hidden)]
#[macro_export]
macro_rules! wlnfl {
    ($f:ident, $message_id:tt) => {
        writeln!($f, "{}", $crate::fl!($message_id))
    };

    ($f:ident, $message_id:tt, $($args:tt)+) => {
        writeln!($f, "{}", $crate::fl!($message_id, $($args)+))
    };
}
