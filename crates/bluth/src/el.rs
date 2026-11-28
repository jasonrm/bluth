#[cfg(feature = "axum")]
use axum::http::{StatusCode, header};
#[cfg(feature = "axum")]
use axum::response::{IntoResponse, Response};
use std::fmt::{self, Display};

use crate::html::{Attrs, Html, Raw};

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
    pub fn new(html: T) -> Self {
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
}

impl<T: Html> Display for Document<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_html(f)
    }
}

#[cfg(feature = "axum")]
impl<T: Html> IntoResponse for Document<T> {
    fn into_response(self) -> Response {
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
            self.to_string(),
        )
            .into_response()
    }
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
    svg => "svg",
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
