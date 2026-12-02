#[cfg(feature = "axum")]
use axum::http::{StatusCode, header};
#[cfg(feature = "axum")]
use axum::response::{IntoResponse, Response};
use std::fmt::{self, Display};

use crate::html::{Attrs, Html, Raw};
#[cfg(feature = "axum")]
use crate::html::Rendered;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct El<A, C> {
    pub tag: &'static str,
    pub attrs: A,
    pub children: C,
}

impl<A: Attrs, C: Html> Html for El<A, C> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{}", self.tag)?;
        self.attrs.write_attrs(f)?;
        write!(f, ">")?;
        self.children.write_html(f)?;
        write!(f, "</{}>", self.tag)
    }

    fn size_hint(&self) -> usize {
        self.tag.len() * 2 + 5 + self.children.size_hint()
    }
}

impl<A: Attrs, C: Html> Display for El<A, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_html(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoidEl<A> {
    pub tag: &'static str,
    pub attrs: A,
}

impl<A: Attrs> Html for VoidEl<A> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{}", self.tag)?;
        self.attrs.write_attrs(f)?;
        write!(f, ">")
    }

    fn size_hint(&self) -> usize {
        self.tag.len() + 2
    }
}

impl<A: Attrs> Display for VoidEl<A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_html(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Document<T> {
    pub doctype: &'static str,
    pub html: T,
}

impl<T: Html> Document<T> {
    pub const fn new(html: T) -> Self {
        Self {
            doctype: "<!doctype html>",
            html,
        }
    }
}

impl<T: Html> Html for Document<T> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Raw(self.doctype).write_html(f)?;
        self.html.write_html(f)
    }

    fn size_hint(&self) -> usize {
        self.doctype.len() + self.html.size_hint()
    }
}

impl<T: Html> Display for Document<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_html(f)
    }
}

#[cfg(feature = "axum")]
impl<T: Html> IntoResponse for Document<T> {
    fn into_response(self) -> Response {
        html_response(&self)
    }
}

#[cfg(feature = "axum")]
#[doc(hidden)]
pub fn html_response<T: Html>(html: &T) -> Response {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        Rendered(html).string(),
    )
        .into_response()
}

pub fn el<A: Attrs, C: Html>(tag: &'static str, attrs: A, children: C) -> El<A, C> {
    El {
        tag,
        attrs,
        children,
    }
}

pub fn void_el<A: Attrs>(tag: &'static str, attrs: A) -> VoidEl<A> {
    VoidEl { tag, attrs }
}

macro_rules! define_elements {
    ($($fn_name:ident => $tag:literal),+ $(,)?) => {
        $(
            pub fn $fn_name<A: Attrs, C: Html>(attrs: A, children: C) -> El<A, C> {
                El {
                    tag: $tag,
                    attrs,
                    children,
                }
            }
        )+
    };
}

macro_rules! define_void_elements {
    ($($fn_name:ident => $tag:literal),+ $(,)?) => {
        $(
            pub fn $fn_name<A: Attrs>(attrs: A) -> VoidEl<A> {
                VoidEl { tag: $tag, attrs }
            }
        )+
    };
}

define_elements!(
    html => "html",
    head => "head",
    body => "body",
    title => "title",
    script => "script",
    style => "style",
    noscript => "noscript",
    main => "main",
    header => "header",
    footer => "footer",
    nav => "nav",
    section => "section",
    article => "article",
    aside => "aside",
    div => "div",
    span => "span",
    p => "p",
    h1 => "h1",
    h2 => "h2",
    h3 => "h3",
    h4 => "h4",
    h5 => "h5",
    h6 => "h6",
    ul => "ul",
    ol => "ol",
    li => "li",
    dl => "dl",
    dt => "dt",
    dd => "dd",
    a => "a",
    button => "button",
    form => "form",
    fieldset => "fieldset",
    legend => "legend",
    label => "label",
    select => "select",
    optgroup => "optgroup",
    option => "option",
    textarea => "textarea",
    output => "output",
    progress => "progress",
    meter => "meter",
    table => "table",
    caption => "caption",
    colgroup => "colgroup",
    thead => "thead",
    tbody => "tbody",
    tfoot => "tfoot",
    tr => "tr",
    th => "th",
    td => "td",
    pre => "pre",
    code => "code",
    blockquote => "blockquote",
    figure => "figure",
    figcaption => "figcaption",
    strong => "strong",
    em => "em",
    b => "b",
    i => "i",
    u => "u",
    s => "s",
    small => "small",
    mark => "mark",
    sub => "sub",
    sup => "sup",
    time => "time",
    abbr => "abbr",
    cite => "cite",
    kbd => "kbd",
    samp => "samp",
    var => "var",
    dialog => "dialog",
    details => "details",
    summary => "summary",
    menu => "menu",
    template => "template",
    slot => "slot",
    iframe => "iframe",
    video => "video",
    audio => "audio",
    picture => "picture",
    canvas => "canvas",
    // SVG elements
    svg => "svg",
    g => "g",
    path => "path",
    circle => "circle",
    rect => "rect",
    line => "line",
    polyline => "polyline",
    polygon => "polygon",
    ellipse => "ellipse",
    defs => "defs",
    use_ => "use",
    text => "text",
    tspan => "tspan",
    clip_path => "clipPath",
    mask => "mask",
    linear_gradient => "linearGradient",
    radial_gradient => "radialGradient",
    stop => "stop",
    symbol => "symbol",
);

define_void_elements!(
    area => "area",
    base => "base",
    br => "br",
    col => "col",
    embed => "embed",
    hr => "hr",
    img => "img",
    input => "input",
    link => "link",
    meta => "meta",
    source => "source",
    track => "track",
    wbr => "wbr",
);
