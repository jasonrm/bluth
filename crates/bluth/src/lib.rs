extern crate self as bluth;

#[doc = include_str!("element.md")]
pub use bluth_macros::Element;
pub use bluth_macros::Signals;

pub mod attr;
pub mod datastar;
pub mod el;
pub mod error;
pub mod html;
pub mod signal;

#[cfg(feature = "axum")]
pub mod request;

pub use attr::{ClassTokens, Classes, classes};
pub use datastar as ds;
pub use el::{Document, El, VoidEl};
pub use error::Error;
pub use html::{Attrs, Each, Either, Formatted, Html, MapOr, Raw, Rendered, Text, each, formatted};
pub use signal::{SignalEntry, SignalKey, SignalMap, SignalRef, Signals};

#[cfg(feature = "axum")]
pub use request::Signal;

#[doc(hidden)]
pub mod __private {
    use std::fmt;

    use crate::attr::{ClassTokens, ClassWriter};
    use crate::html::{Attrs, Html};

    pub struct InlineHtml<F>(pub F);

    impl<F: Fn(&mut fmt::Formatter<'_>) -> fmt::Result> Html for InlineHtml<F> {
        fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            (self.0)(f)
        }
    }

    pub struct InlineAttrs<F>(pub F);

    impl<F: Fn(&mut fmt::Formatter<'_>) -> fmt::Result> Attrs for InlineAttrs<F> {
        fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            (self.0)(f)
        }
    }

    pub struct InlineClassTokens<F>(pub F);

    impl<F: Fn(&mut ClassWriter<'_, '_>) -> fmt::Result> ClassTokens for InlineClassTokens<F> {
        fn write_class_tokens(&self, w: &mut ClassWriter<'_, '_>) -> fmt::Result {
            (self.0)(w)
        }
    }

    pub const fn assert_unit(_: &()) {}
}

#[doc(hidden)]
pub fn encode_path_segment(segment: &str) -> std::borrow::Cow<'_, str> {
    urlencoding::encode(segment)
}

#[macro_export]
macro_rules! define_url {
    ($name:ident, $prefix:literal $(,)?) => {
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
        pub struct $name;

        impl $name {
            pub const PATTERN: &'static str = $prefix;

            pub fn path(&self) -> String {
                String::from($prefix)
            }
        }

        impl ::core::fmt::Display for $name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str($prefix)
            }
        }
    };
    ($name:ident, $prefix:literal, $($param:ident: $ty:ty),+ $(,)?) => {
        #[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
        pub struct $name {
            $(pub $param: $ty),+
        }

        impl $name {
            pub const PATTERN: &'static str = concat!($prefix, $("/{", stringify!($param), "}"),+);

            pub fn new($($param: $ty),+) -> Self {
                Self { $($param),+ }
            }

            pub fn path(&self) -> String {
                self.to_string()
            }
        }

        impl ::core::fmt::Display for $name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str($prefix)?;
                $(
                    f.write_str("/")?;
                    let raw = self.$param.to_string();
                    f.write_str(&$crate::encode_path_segment(&raw))?;
                )+
                Ok(())
            }
        }
    };
}

#[cfg(test)]
mod tests;
