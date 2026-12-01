use std::borrow::Cow;
use std::fmt::{self, Display};

use crate::html::{Attrs, Either, EscapedAttr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attr<V> {
    pub name: &'static str,
    pub value: V,
}

impl<V: Display> Attrs for Attr<V> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " {}=\"{}\"", self.name, EscapedAttr(&self.value))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynAttr<K, V> {
    pub name: K,
    pub value: V,
}

impl<K: Display, V: Display> Attrs for DynAttr<K, V> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " {}=\"{}\"", self.name, EscapedAttr(&self.value))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoolAttr {
    pub name: &'static str,
    pub enabled: bool,
}

impl Attrs for BoolAttr {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.enabled {
            write!(f, " {}", self.name)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrefixedName {
    pub prefix: &'static str,
    pub name: &'static str,
}

impl Display for PrefixedName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.prefix, self.name)
    }
}

pub fn custom<V: Display>(name: &'static str, value: V) -> Attr<V> {
    Attr { name, value }
}

pub fn dynamic<K: Display, V: Display>(name: K, value: V) -> DynAttr<K, V> {
    DynAttr { name, value }
}

pub fn flag(name: &'static str, enabled: bool) -> BoolAttr {
    BoolAttr { name, enabled }
}

pub fn data<V: Display>(name: &'static str, value: V) -> DynAttr<PrefixedName, V> {
    DynAttr {
        name: PrefixedName {
            prefix: "data-",
            name,
        },
        value,
    }
}

pub fn aria<V: Display>(name: &'static str, value: V) -> DynAttr<PrefixedName, V> {
    DynAttr {
        name: PrefixedName {
            prefix: "aria-",
            name,
        },
        value,
    }
}

macro_rules! define_value_attrs {
    ($($fn_name:ident => $attr_name:literal),+ $(,)?) => {
        $(
            pub fn $fn_name<V: Display>(value: V) -> Attr<V> {
                Attr {
                    name: $attr_name,
                    value,
                }
            }
        )+
    };
}

macro_rules! define_bool_attrs {
    ($($fn_name:ident => $attr_name:literal),+ $(,)?) => {
        $(
            pub fn $fn_name(enabled: bool) -> BoolAttr {
                BoolAttr {
                    name: $attr_name,
                    enabled,
                }
            }
        )+
    };
}

define_value_attrs!(
    id => "id",
    class => "class",
    href => "href",
    src => "src",
    name => "name",
    value => "value",
    placeholder => "placeholder",
    rel => "rel",
    charset => "charset",
    content => "content",
    lang => "lang",
    datetime => "datetime",
    action => "action",
    method => "method",
    target => "target",
    alt => "alt",
    title => "title",
    role => "role",
    style => "style",
    property => "property",
    http_equiv => "http-equiv",
    kind => "type",
    for_ => "for",
    tabindex => "tabindex",
    width => "width",
    height => "height",
    rows => "rows",
    cols => "cols",
    min => "min",
    max => "max",
    step => "step",
    pattern => "pattern",
    autocomplete => "autocomplete",
    inputmode => "inputmode",
    enctype => "enctype",
    integrity => "integrity",
    crossorigin => "crossorigin",
    loading => "loading",
    accept => "accept",
    accept_charset => "accept-charset",
    as_ => "as",
    colspan => "colspan",
    rowspan => "rowspan",
    dir => "dir",
    download => "download",
    form => "form",
    maxlength => "maxlength",
    minlength => "minlength",
    media => "media",
    popover => "popover",
    popovertarget => "popovertarget",
    referrerpolicy => "referrerpolicy",
    scope => "scope",
    size => "size",
    sizes => "sizes",
    slot => "slot",
    spellcheck => "spellcheck",
    srcset => "srcset",
    start => "start",
    wrap => "wrap",
);

define_bool_attrs!(
    disabled => "disabled",
    checked => "checked",
    selected => "selected",
    required => "required",
    readonly => "readonly",
    multiple => "multiple",
    hidden => "hidden",
    open => "open",
    autofocus => "autofocus",
    async_ => "async",
    defer => "defer",
    novalidate => "novalidate",
    allowfullscreen => "allowfullscreen",
    autoplay => "autoplay",
    controls => "controls",
    default => "default",
    formnovalidate => "formnovalidate",
    inert => "inert",
    ismap => "ismap",
    loop_ => "loop",
    muted => "muted",
    nomodule => "nomodule",
    playsinline => "playsinline",
    reversed => "reversed",
);

pub struct ClassWriter<'a, 'b> {
    f: &'a mut fmt::Formatter<'b>,
    wrote: bool,
}

impl ClassWriter<'_, '_> {
    pub fn write_token(&mut self, token: &str) -> fmt::Result {
        let token = token.trim();
        if !token.is_empty() {
            let prefix = if self.wrote { " " } else { " class=\"" };
            self.wrote = true;
            write!(self.f, "{prefix}{}", EscapedAttr(token))?;
        }
        Ok(())
    }
}

pub trait ClassTokens {
    fn write_class_tokens(&self, w: &mut ClassWriter<'_, '_>) -> fmt::Result;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Classes<T>(pub T);

pub fn classes<T: ClassTokens>(tokens: T) -> Classes<T> {
    Classes(tokens)
}

impl<T: ClassTokens> Attrs for Classes<T> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut w = ClassWriter { f, wrote: false };
        self.0.write_class_tokens(&mut w)?;
        if w.wrote {
            w.f.write_str("\"")?;
        }
        Ok(())
    }
}

impl ClassTokens for () {
    fn write_class_tokens(&self, _w: &mut ClassWriter<'_, '_>) -> fmt::Result {
        Ok(())
    }
}

macro_rules! impl_class_str {
    ($($ty:ty),+) => {
        $(
            impl ClassTokens for $ty {
                fn write_class_tokens(&self, w: &mut ClassWriter<'_, '_>) -> fmt::Result {
                    w.write_token(self)
                }
            }
        )+
    };
}
impl_class_str!(str, String, Cow<'_, str>);

impl<T: ClassTokens + ?Sized> ClassTokens for &T {
    fn write_class_tokens(&self, w: &mut ClassWriter<'_, '_>) -> fmt::Result {
        (**self).write_class_tokens(w)
    }
}

impl<T: ClassTokens + ?Sized> ClassTokens for Box<T> {
    fn write_class_tokens(&self, w: &mut ClassWriter<'_, '_>) -> fmt::Result {
        (**self).write_class_tokens(w)
    }
}

impl<T: ClassTokens> ClassTokens for Option<T> {
    fn write_class_tokens(&self, w: &mut ClassWriter<'_, '_>) -> fmt::Result {
        if let Some(tokens) = self {
            tokens.write_class_tokens(w)?;
        }
        Ok(())
    }
}

impl<L: ClassTokens, R: ClassTokens> ClassTokens for Either<L, R> {
    fn write_class_tokens(&self, w: &mut ClassWriter<'_, '_>) -> fmt::Result {
        match self {
            Either::Left(l) => l.write_class_tokens(w),
            Either::Right(r) => r.write_class_tokens(w),
        }
    }
}

impl<T: ClassTokens> ClassTokens for [T] {
    fn write_class_tokens(&self, w: &mut ClassWriter<'_, '_>) -> fmt::Result {
        for tokens in self {
            tokens.write_class_tokens(w)?;
        }
        Ok(())
    }
}

impl<T: ClassTokens, const N: usize> ClassTokens for [T; N] {
    fn write_class_tokens(&self, w: &mut ClassWriter<'_, '_>) -> fmt::Result {
        self.as_slice().write_class_tokens(w)
    }
}

impl<T: ClassTokens> ClassTokens for Vec<T> {
    fn write_class_tokens(&self, w: &mut ClassWriter<'_, '_>) -> fmt::Result {
        self.as_slice().write_class_tokens(w)
    }
}

macro_rules! impl_class_tuples {
    ($name:ident) => {
        #[allow(non_snake_case)]
        impl<$name: ClassTokens> ClassTokens for ($name,) {
            fn write_class_tokens(&self, w: &mut ClassWriter<'_, '_>) -> fmt::Result {
                self.0.write_class_tokens(w)
            }
        }
    };
    ($first:ident, $($rest:ident),+) => {
        impl_class_tuples!($($rest),+);
        #[allow(non_snake_case)]
        impl<$first: ClassTokens, $($rest: ClassTokens),+> ClassTokens for ($first, $($rest),+) {
            fn write_class_tokens(&self, w: &mut ClassWriter<'_, '_>) -> fmt::Result {
                let ($first, $($rest),+) = self;
                $first.write_class_tokens(w)?;
                $($rest.write_class_tokens(w)?;)+
                Ok(())
            }
        }
    };
}
impl_class_tuples!(
    T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13, T14, T15
);
