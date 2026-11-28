use crate::assets::Asset;
use bluth::attr::{async_, charset, class, content, href, id, kind, lang, name, rel, src};
use bluth::el::{a, body, head, html, link, meta, nav, script, title};
use bluth::{Document, Html};

pub fn site_nav() -> impl Html {
    nav(
        class("mb-8 flex gap-4 text-gray-400"),
        (
            a((href("/"), class("underline hover:text-white")), "Home"),
            a(
                (href("/catalog"), class("underline hover:text-white")),
                "Catalog",
            ),
        ),
    )
}

pub fn document<T: Html>(
    page_title: &str,
    page: T,
    datastar: Asset,
    styles: Asset,
) -> Document<impl Html> {
    Document::new(html(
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
                    title((), page_title.to_owned()),
                    link((rel("stylesheet"), id("stylesheet"), href(styles.url))),
                    script((src(datastar.url), async_(false), kind("module")), ()),
                ),
            ),
            body(class("bg-gray-950 text-gray-100 min-h-screen"), page),
        ),
    ))
}
