extern crate self as bluth;

#[doc = include_str!("class_tokens.md")]
pub use bluth_macros::ClassTokens;
#[doc = include_str!("element.md")]
pub use bluth_macros::Element;
pub use bluth_macros::Route;
pub use bluth_macros::Signals;

pub mod attr;
pub mod datastar;
pub mod el;
pub mod error;
pub mod html;
pub mod route;
pub mod signal;
pub mod testing;

#[cfg(feature = "axum")]
pub mod request;

pub use attr::{AttrValue, BoolAttrValue, ClassList, ClassNames, ClassTokens, Classes, classes};
pub use datastar as ds;
pub use el::{Document, El, VoidEl};
pub use error::Error;
pub use html::{AllocatedHtml, Attrs, Each, Either, Html, LazyEach, MapOr, Raw, Rendered, Text, each, each_iter};
pub use route::{FromRouteParts, HttpMethod, MethodRoute, Route};
pub use signal::{
    And, Assign, ComputedKey, DynamicSignal, Empty, Equal, GreaterThan, LessThan, Not, NotEmpty,
    NotEqual, RawExpr, SignalEntry, SignalExpr, SignalJson, SignalJsonRef, SignalKey, SignalMap,
    SignalPatch, SignalRef, SignalValue, Signals, Toggle,
};

#[cfg(feature = "axum")]
pub use request::{BareLayout, Layout, Page, RequestKind, Signal, View};
#[cfg(feature = "axum")]
pub use route::{Endpoint, RouteParams};

#[cfg(feature = "axum")]
#[macro_export]
#[doc(hidden)]
macro_rules! __impl_document_response {
    (
        impl_generics = [ $($impl_generics:tt)* ],
        name = $name:ident,
        ty_generics = [ $($ty_generics:tt)* ],
        where_clause = [ $($where_clause:tt)* ],
    ) => {
        impl $($impl_generics)* $crate::__private::axum::response::IntoResponse for $name $($ty_generics)* $($where_clause)* {
            fn into_response(self) -> $crate::__private::axum::response::Response {
                $crate::el::html_response(&self)
            }
        }
    };
}

#[cfg(not(feature = "axum"))]
#[macro_export]
#[doc(hidden)]
macro_rules! __impl_document_response {
    ($($tt:tt)*) => {};
}

#[doc(hidden)]
pub mod __private {
    use std::fmt;

    #[cfg(feature = "axum")]
    pub use axum;
    pub use serde;
    pub use serde_json;

    use crate::attr::{ClassList, ClassTokens};
    use crate::html::{Attrs, Html};

    pub struct InlineHtml<F>(pub F);

    #[diagnostic::do_not_recommend]
    impl<F: Fn(&mut fmt::Formatter<'_>) -> fmt::Result> Html for InlineHtml<F> {
        fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            (self.0)(f)
        }
    }

    pub struct InlineAttrs<F>(pub F);

    #[diagnostic::do_not_recommend]
    impl<F: Fn(&mut fmt::Formatter<'_>) -> fmt::Result> Attrs for InlineAttrs<F> {
        fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            (self.0)(f)
        }
    }

    pub struct InlineClassTokens<F>(pub F);

    #[diagnostic::do_not_recommend]
    impl<F: Fn(&mut ClassList<'_, '_>) -> fmt::Result> ClassTokens for InlineClassTokens<F> {
        fn write_class_tokens(&self, list: &mut ClassList<'_, '_>) -> fmt::Result {
            (self.0)(list)
        }
    }

    pub const fn assert_unit(_: &()) {}
}

#[cfg(test)]
mod tests;
