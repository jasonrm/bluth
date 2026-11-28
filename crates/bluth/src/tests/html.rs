use crate::attr::{
    async_, charset, class, content, data, disabled, href, id, kind, lang, name, rel, src,
};
use crate::el::{body, div, head, html, input, li, link, meta, p, script, span, title, ul};
use crate::{Document, Either, MapOr, Raw, Rendered, each, formatted};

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
    let node = input((kind("checkbox"), disabled(true), attr_hidden_false()));

    assert_eq!(node.to_string(), r#"<input type="checkbox" disabled>"#);
}

fn attr_hidden_false() -> crate::attr::BoolAttr {
    crate::attr::hidden(false)
}

#[test]
fn combinators_compose_without_wrapper_structs() {
    let names = ["Element", "Signals", "OnInterval"];
    let present: Option<&str> = Some("ada");
    let absent: Option<&str> = None;

    let node = div(
        class("wrap"),
        (
            ul((), each(&names, |item| li((), *item))),
            span(
                (),
                MapOr {
                    value: absent,
                    fallback: "anonymous",
                },
            ),
            present.map(|v| p((), v)),
            Either::<_, &str>::Left(formatted(|f| write!(f, "{:.1}", 2.55))),
            Raw("<!--ok-->"),
        ),
    );

    assert_eq!(
        node.to_string(),
        r#"<div class="wrap"><ul><li>Element</li><li>Signals</li><li>OnInterval</li></ul><span>anonymous</span><p>ada</p>2.5<!--ok--></div>"#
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
                    title((), page_title),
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
fn rendered_adapter_displays_fragments() {
    let fragment = ("hello ", span((), "world"));
    assert_eq!(Rendered(fragment).to_string(), "hello <span>world</span>");
}
