use std::alloc::Global;
use std::fmt;

use crate::attr::{
    async_, charset, class, content, data, disabled, href, id, kind, lang, name, rel, src, title,
};
use crate::el::{body, div, head, html, input, li, link, meta, p, script, span, title as title_el, ul};
use crate::testing::Pretty;
use crate::{AllocatedHtml, Document, Either, MapOr, Raw, Rendered, each, each_iter};

#[test]
fn element_escapes_text_content_and_attributes() {
    let node = div(
        (id("box-1"), data("label", r#"a "b" & <c>"#)),
        span((), "<script>alert('xss')</script> & more"),
    );

    assert_eq!(
        node.to_string(),
        r#"<div id="box-1" data-label="a &quot;b&quot; &amp; &lt;c&gt;"><span>&lt;script&gt;alert('xss')&lt;/script&gt; &amp; more</span></div>"#
    );
}

#[test]
fn void_elements_render_html5_and_bool_attrs() {
    let node = input((kind("checkbox"), disabled(true), crate::attr::hidden(false)));

    assert_eq!(node.to_string(), r#"<input type="checkbox" disabled>"#);
}

#[test]
fn optional_attr_values_omit_none_and_render_some() {
    let present = span(title(Some("tip")), "x");
    let absent = span(title(None::<&str>), "x");

    assert_eq!(present.to_string(), r#"<span title="tip">x</span>"#);
    assert_eq!(absent.to_string(), "<span>x</span>");
}

#[test]
fn combinators_std_from_fn_core_range_and_never_type() {
    let names = ["Element", "Signals", "OnInterval"];
    let present: Option<&str> = Some("ada");
    let absent: Option<&str> = None;
    let range = core::range::Range { start: 1u32, end: 4 };

    let count = 99;

    let rendered = div(
        class("wrap"),
        (
            ul((), each(names, |item| li((), *item))),
            span(
                (),
                MapOr {
                    value: absent,
                    fallback: "anonymous",
                },
            ),
            present.map(|v| p((), v)),
            Either::<_, !>::Left(fmt::from_fn(|f| write!(f, "{:.1}", 2.55))),
            format_args!("|{count}|"),
            each_iter(|| range.into_iter().map(|n| span((), n))),
            Raw("<!--ok-->"),
        ),
    )
    .to_string();

    assert_eq!(
        rendered,
        r#"<div class="wrap"><ul><li>Element</li><li>Signals</li><li>OnInterval</li></ul><span>anonymous</span><p>ada</p>2.5|99|<span>1</span><span>2</span><span>3</span><!--ok--></div>"#
    );
}

#[test]
fn document_renders_dynamic_title_and_html5_head() {
    let page_title = format!("{} — Bluth", "Todos");
    let doc = Document::new(html(
        lang("en"),
        (
            head(
                (),
                (
                    meta(charset("utf-8")),
                    meta((
                        name("viewport"),
                        content("width=device-width,initial-scale=1"),
                    )),
                    title_el((), page_title),
                    link((rel("stylesheet"), id("app-css"), href("/assets/app.css"))),
                    script(
                        (src("/assets/datastar.js"), async_(false), kind("module")),
                        (),
                    ),
                ),
            ),
            body(class("container"), p((), "hello")),
        ),
    ));

    assert_eq!(
        doc.to_string(),
        concat!(
            "<!doctype html>",
            r#"<html lang="en">"#,
            "<head>",
            r#"<meta charset="utf-8">"#,
            r#"<meta name="viewport" content="width=device-width,initial-scale=1">"#,
            "<title>Todos — Bluth</title>",
            r#"<link rel="stylesheet" id="app-css" href="/assets/app.css">"#,
            r#"<script src="/assets/datastar.js" type="module"></script>"#,
            "</head>",
            r#"<body class="container"><p>hello</p></body>"#,
            "</html>",
        )
    );
}

#[test]
fn rendered_pretty_and_allocated_html() {
    let fragment = div(class("card"), (span((), "a"), span((), "b")));
    assert_eq!(
        Rendered(&fragment).string(),
        r#"<div class="card"><span>a</span><span>b</span></div>"#
    );
    assert_eq!(
        Pretty(&fragment).to_string(),
        "<div class=\"card\">\n  <span>\n    a\n  </span>\n  <span>\n    b\n  </span>\n</div>"
    );
    let bytes = AllocatedHtml::new(&fragment, Global)
        .into_bytes()
        .expect("allocated");
    assert_eq!(
        bytes,
        br#"<div class="card"><span>a</span><span>b</span></div>"#
    );
}
