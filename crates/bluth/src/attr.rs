use std::fmt::{self, Display};

use crate::html::{Attrs, EscapedAttr};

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
);
