use std::borrow::Cow;
use std::fmt::{self, Display, NumBuffer};

use crate::html::{Attrs, Either, EscapedAttr};

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be used as an HTML attribute value",
    label = "`{Self}` does not implement `bluth::attr::AttrValue`",
    note = "strings, numbers, `Option<T>`, routes, `fmt::from_fn`, and `format_args!` implement `AttrValue`; boolean HTML attributes require `bool`"
)]
pub trait AttrValue {
    fn write_attr(&self, name: &dyn Display, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}

#[diagnostic::on_unimplemented(
    message = "boolean HTML attribute requires `bool`, found `{Self}`",
    label = "`{Self}` does not implement `bluth::attr::BoolAttrValue`",
    note = "pass a `bool` (e.g. `disabled = true` or a `bool` field)"
)]
pub trait BoolAttrValue {
    fn write_bool_attr(&self, name: &'static str, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}

impl BoolAttrValue for bool {
    fn write_bool_attr(&self, name: &'static str, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if *self {
            write!(f, " {name}")?;
        }
        Ok(())
    }
}

#[diagnostic::do_not_recommend]
impl BoolAttrValue for &bool {
    fn write_bool_attr(&self, name: &'static str, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).write_bool_attr(name, f)
    }
}

impl BoolAttrValue for ! {
    fn write_bool_attr(&self, _name: &'static str, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {}
    }
}

impl AttrValue for ! {
    fn write_attr(&self, _name: &dyn Display, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {}
    }
}

macro_rules! impl_attr_value_display {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl AttrValue for $ty {
                fn write_attr(&self, name: &dyn Display, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    write!(f, " {name}=\"{}\"", EscapedAttr(self))
                }
            }
        )+
    };
}

impl_attr_value_display!(str, String, Cow<'_, str>, char, f32, f64, fmt::Arguments<'_>);

macro_rules! impl_attr_value_int {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl AttrValue for $ty {
                fn write_attr(&self, name: &dyn Display, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    let mut buf = NumBuffer::new();
                    write!(f, " {name}=\"{}\"", self.format_into(&mut buf))
                }
            }
        )+
    };
}

impl_attr_value_int!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

impl<F> AttrValue for fmt::FromFn<F>
where
    F: Fn(&mut fmt::Formatter<'_>) -> fmt::Result,
{
    fn write_attr(&self, name: &dyn Display, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " {name}=\"{}\"", EscapedAttr(self))
    }
}

#[diagnostic::do_not_recommend]
impl<T: AttrValue + ?Sized> AttrValue for &T {
    fn write_attr(&self, name: &dyn Display, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).write_attr(name, f)
    }
}

#[diagnostic::do_not_recommend]
impl<T: AttrValue + ?Sized> AttrValue for Box<T> {
    fn write_attr(&self, name: &dyn Display, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).write_attr(name, f)
    }
}

#[diagnostic::do_not_recommend]
impl<T: AttrValue> AttrValue for Option<T> {
    fn write_attr(&self, name: &dyn Display, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(value) = self {
            value.write_attr(name, f)?;
        }
        Ok(())
    }
}

impl<L: AttrValue, R: AttrValue> AttrValue for Either<L, R> {
    fn write_attr(&self, name: &dyn Display, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Either::Left(left) => left.write_attr(name, f),
            Either::Right(right) => right.write_attr(name, f),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attr<V> {
    pub name: &'static str,
    pub value: V,
}

impl<V: AttrValue> Attrs for Attr<V> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.value.write_attr(&self.name, f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynAttr<K, V> {
    pub name: K,
    pub value: V,
}

impl<K: Display, V: AttrValue> Attrs for DynAttr<K, V> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.value.write_attr(&self.name, f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoolAttr<B = bool> {
    pub name: &'static str,
    pub enabled: B,
}

impl<B: BoolAttrValue> Attrs for BoolAttr<B> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.enabled.write_bool_attr(self.name, f)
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

pub fn custom<V: AttrValue>(name: &'static str, value: V) -> Attr<V> {
    Attr { name, value }
}

pub fn dynamic<K: Display, V: AttrValue>(name: K, value: V) -> DynAttr<K, V> {
    DynAttr { name, value }
}

pub fn flag<B: BoolAttrValue>(name: &'static str, enabled: B) -> BoolAttr<B> {
    BoolAttr { name, enabled }
}

pub fn data<V: AttrValue>(name: &'static str, value: V) -> DynAttr<PrefixedName, V> {
    DynAttr {
        name: PrefixedName {
            prefix: "data-",
            name,
        },
        value,
    }
}

pub fn aria<V: AttrValue>(name: &'static str, value: V) -> DynAttr<PrefixedName, V> {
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
            pub fn $fn_name<V: AttrValue>(value: V) -> Attr<V> {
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
            pub fn $fn_name<B: BoolAttrValue>(enabled: B) -> BoolAttr<B> {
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
    draggable => "draggable",
    autocorrect => "autocorrect",
    autocapitalize => "autocapitalize",
    enterkeyhint => "enterkeyhint",
    contenteditable => "contenteditable",
    translate => "translate",
    nonce => "nonce",
    // SVG attributes
    view_box => "viewBox",
    xmlns => "xmlns",
    d => "d",
    fill => "fill",
    stroke => "stroke",
    stroke_width => "stroke-width",
    stroke_linecap => "stroke-linecap",
    stroke_linejoin => "stroke-linejoin",
    cx => "cx",
    cy => "cy",
    r => "r",
    rx => "rx",
    ry => "ry",
    x => "x",
    y => "y",
    x1 => "x1",
    y1 => "y1",
    x2 => "x2",
    y2 => "y2",
    points => "points",
    transform => "transform",
    opacity => "opacity",
    preserve_aspect_ratio => "preserveAspectRatio",
    offset => "offset",
    stop_color => "stop-color",
    stop_opacity => "stop-opacity",
    clip_path => "clip-path",
    mask => "mask",
    fill_rule => "fill-rule",
    clip_rule => "clip-rule",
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

pub struct ClassList<'a, 'b> {
    f: &'a mut fmt::Formatter<'b>,
    leading: &'static str,
    escape: bool,
    wrote: bool,
}

impl ClassList<'_, '_> {
    pub fn push(&mut self, token: &str) -> fmt::Result {
        let token = token.trim();
        if !token.is_empty() {
            let prefix = if self.wrote { " " } else { self.leading };
            self.wrote = true;
            if self.escape {
                write!(self.f, "{prefix}{}", EscapedAttr(token))?;
            } else {
                write!(self.f, "{prefix}{token}")?;
            }
        }
        Ok(())
    }
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be used as CSS class tokens",
    label = "`{Self}` does not implement `bluth::ClassTokens`",
    note = "add `#[derive(bluth::ClassTokens)]` to your type, or pass `&str`, `String`, `Option<T>`, slices/arrays, or tuples of class tokens"
)]
pub trait ClassTokens {
    fn write_class_tokens(&self, list: &mut ClassList<'_, '_>) -> fmt::Result;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Classes<T>(pub T);

pub fn classes<T: ClassTokens>(tokens: T) -> Classes<T> {
    Classes(tokens)
}

impl<T: ClassTokens> Attrs for Classes<T> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut list = ClassList {
            f,
            leading: " class=\"",
            escape: true,
            wrote: false,
        };
        self.0.write_class_tokens(&mut list)?;
        if list.wrote {
            list.f.write_str("\"")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassNames<T>(pub T);

impl<T: ClassTokens> Display for ClassNames<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut list = ClassList {
            f,
            leading: "",
            escape: false,
            wrote: false,
        };
        self.0.write_class_tokens(&mut list)
    }
}

impl<T: ClassTokens> AttrValue for ClassNames<T> {
    fn write_attr(&self, name: &dyn Display, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " {name}=\"{}\"", EscapedAttr(self))
    }
}

impl<T: ClassTokens> ClassTokens for ClassNames<T> {
    fn write_class_tokens(&self, list: &mut ClassList<'_, '_>) -> fmt::Result {
        self.0.write_class_tokens(list)
    }
}

impl ClassTokens for ! {
    fn write_class_tokens(&self, _list: &mut ClassList<'_, '_>) -> fmt::Result {
        match *self {}
    }
}

impl ClassTokens for () {
    fn write_class_tokens(&self, _list: &mut ClassList<'_, '_>) -> fmt::Result {
        Ok(())
    }
}

macro_rules! impl_class_str {
    ($($ty:ty),+) => {
        $(
            impl ClassTokens for $ty {
                fn write_class_tokens(&self, list: &mut ClassList<'_, '_>) -> fmt::Result {
                    list.push(self)
                }
            }
        )+
    };
}
impl_class_str!(str, String, Cow<'_, str>);

#[diagnostic::do_not_recommend]
impl<T: ClassTokens + ?Sized> ClassTokens for &T {
    fn write_class_tokens(&self, list: &mut ClassList<'_, '_>) -> fmt::Result {
        (**self).write_class_tokens(list)
    }
}

#[diagnostic::do_not_recommend]
impl<T: ClassTokens + ?Sized> ClassTokens for Box<T> {
    fn write_class_tokens(&self, list: &mut ClassList<'_, '_>) -> fmt::Result {
        (**self).write_class_tokens(list)
    }
}

#[diagnostic::do_not_recommend]
impl<T: ClassTokens> ClassTokens for Option<T> {
    fn write_class_tokens(&self, list: &mut ClassList<'_, '_>) -> fmt::Result {
        if let Some(tokens) = self {
            tokens.write_class_tokens(list)?;
        }
        Ok(())
    }
}

impl<L: ClassTokens, R: ClassTokens> ClassTokens for Either<L, R> {
    fn write_class_tokens(&self, list: &mut ClassList<'_, '_>) -> fmt::Result {
        match self {
            Either::Left(l) => l.write_class_tokens(list),
            Either::Right(r) => r.write_class_tokens(list),
        }
    }
}

#[diagnostic::do_not_recommend]
impl<T: ClassTokens> ClassTokens for [T] {
    fn write_class_tokens(&self, list: &mut ClassList<'_, '_>) -> fmt::Result {
        for tokens in self {
            tokens.write_class_tokens(list)?;
        }
        Ok(())
    }
}

#[diagnostic::do_not_recommend]
impl<T: ClassTokens, const N: usize> ClassTokens for [T; N] {
    fn write_class_tokens(&self, list: &mut ClassList<'_, '_>) -> fmt::Result {
        self.as_slice().write_class_tokens(list)
    }
}

#[diagnostic::do_not_recommend]
impl<T: ClassTokens> ClassTokens for Vec<T> {
    fn write_class_tokens(&self, list: &mut ClassList<'_, '_>) -> fmt::Result {
        self.as_slice().write_class_tokens(list)
    }
}

macro_rules! impl_class_tuples {
    ($name:ident) => {
        #[diagnostic::do_not_recommend]
        #[allow(non_snake_case)]
        impl<$name: ClassTokens> ClassTokens for ($name,) {
            fn write_class_tokens(&self, list: &mut ClassList<'_, '_>) -> fmt::Result {
                self.0.write_class_tokens(list)
            }
        }
    };
    ($first:ident, $($rest:ident),+) => {
        impl_class_tuples!($($rest),+);
        #[diagnostic::do_not_recommend]
        #[allow(non_snake_case)]
        impl<$first: ClassTokens, $($rest: ClassTokens),+> ClassTokens for ($first, $($rest),+) {
            fn write_class_tokens(&self, list: &mut ClassList<'_, '_>) -> fmt::Result {
                let ($first, $($rest),+) = self;
                $first.write_class_tokens(list)?;
                $($rest.write_class_tokens(list)?;)+
                Ok(())
            }
        }
    };
}
impl_class_tuples!(
    T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13, T14, T15
);
