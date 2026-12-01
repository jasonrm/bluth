use crate::assets::Asset;
use crate::catalog::CatalogUrl;
use bluth::attr::{async_, charset, class, content, href, id, kind, lang, name, rel, src};
use bluth::el::{body, head, html, link, meta, script, title};
use bluth::{Document, Element, Html};

#[derive(Element)]
#[element(a)]
pub struct NavLink<H> {
    #[attr(href)]
    pub href: H,
    #[attr(class)]
    pub class: &'static str,
    #[element]
    pub label: &'static str,
}

#[derive(Element)]
#[element(nav)]
#[attr(class = "mb-8 flex gap-4 text-gray-400")]
pub struct SiteNav {
    #[element]
    pub home: NavLink<&'static str>,
    #[element]
    pub catalog: NavLink<CatalogUrl>,
}

pub fn site_nav() -> SiteNav {
    SiteNav {
        home: NavLink {
            href: "/",
            class: "underline hover:text-white",
            label: "Home",
        },
        catalog: NavLink {
            href: CatalogUrl,
            class: "underline hover:text-white",
            label: "Catalog",
        },
    }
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
