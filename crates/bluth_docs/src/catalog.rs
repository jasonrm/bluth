use std::fmt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::response::IntoResponse;
use bluth::attr::{class, data, disabled, id, kind};
use bluth::datastar::{OnInterval, PatchElements, PatchMode, Target};
use bluth::el::{div, h1, input, label, li, p, span, ul};
use bluth::{Either, Element, Html, MapOr, Raw, Route, View, each};

use crate::layout::{AppLayout, SiteNav};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/catalog")]
pub struct CatalogUrl;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/catalog/tick")]
pub struct CatalogTickUrl;

#[derive(Debug, Clone, PartialEq, Eq, Route)]
#[route(GET "/catalog/item/{item_id}")]
pub struct ItemUrl {
    pub item_id: u32,
    #[query]
    pub tab: Option<String>,
}

const CATALOG_TICK: Target = Target::new("catalog-tick");

#[derive(Element)]
#[el(pre)]
pub struct CodeBlock {
    #[attr(class)]
    pub class: &'static str,
    #[el(code, class = "text-sm text-green-400")]
    pub source: &'static str,
}

#[derive(Element)]
#[el(article, class = "mb-8 p-6 bg-gray-900 rounded-lg")]
pub struct CatalogRow<T> {
    #[el(h2, class = "text-xl font-semibold text-white mb-3")]
    pub title: &'static str,
    #[el(div, class = "mb-3 text-gray-200")]
    pub live: T,
    #[el]
    pub source: CodeBlock,
}

fn catalog_row<T: Html>(title: &'static str, live: T, source: &'static str) -> CatalogRow<T> {
    CatalogRow {
        title,
        live,
        source: CodeBlock {
            class: "bg-gray-950 rounded p-3 overflow-x-auto",
            source,
        },
    }
}

fn catalog_page() -> impl Html {
    let url = ItemUrl::new(7, Some("details".to_owned()));
    let names = ["Html", "Signals", "OnInterval"];
    let point = (1.25_f64, 2.5_f64);

    (
        SiteNav::new(),
        h1(class("text-4xl font-bold text-white mb-2"), "Catalog"),
        p(
            class("text-gray-400 mb-8"),
            "Each row is a real Html value. No template files, no macro DSL, auto-escaped by default.",
        ),
        catalog_row(
            "Auto-escaping & Raw",
            (
                div(
                    (id(format!("user-{}", 42)), data("config", "{ok: true}")),
                    "<script>escaped</script>",
                ),
                Raw("<!-- trusted comment -->"),
            ),
            r#"div((id(format!("user-{}", 42)), data("config", "{ok: true}")), "<script>escaped</script>")"#,
        ),
        catalog_row(
            "std::fmt::from_fn",
            span(
                (),
                fmt::from_fn(move |f| write!(f, "{} @ {:.1}", point.0, point.1)),
            ),
            r#"span((), fmt::from_fn(move |f| write!(f, "{} @ {:.1}", point.0, point.1)))"#,
        ),
        catalog_row(
            "MapOr",
            span(
                (),
                MapOr {
                    value: None::<&str>,
                    fallback: "anonymous",
                },
            ),
            r#"MapOr { value: None::<&str>, fallback: "anonymous" }"#,
        ),
        catalog_row(
            "each",
            ul(class("list-disc pl-5"), each(names, |name| li((), *name))),
            r#"ul(class("list-disc pl-5"), each(names, |name| li((), *name)))"#,
        ),
        catalog_row(
            "HTML5 void & bool attrs",
            label(
                class("flex gap-2 items-center"),
                (input((kind("checkbox"), disabled(true))), "disabled"),
            ),
            r#"input((kind("checkbox"), disabled(true)))"#,
        ),
        catalog_row(
            "Either with never type (!)",
            Either::<_, !>::Left(span(class("text-amber-400"), "careful")),
            r#"Either::<_, !>::Left(span(class("text-amber-400"), "careful"))"#,
        ),
        catalog_row(
            "Tuple fragments",
            ("hello ", "world"),
            r#"("hello ", "world")"#,
        ),
        catalog_row(
            "OnInterval & Target",
            span(
                (
                    CATALOG_TICK,
                    OnInterval {
                        leading: true,
                        ..OnInterval::new(Duration::from_secs(2), CatalogTickUrl)
                    },
                ),
                "…",
            ),
            r#"OnInterval { leading: true, ..OnInterval::new(Duration::from_secs(2), CatalogTickUrl) }"#,
        ),
        catalog_row(
            "#[derive(Route)]",
            p(
                (),
                fmt::from_fn(move |f| {
                    write!(f, "{} → {} (id {})", ItemUrl::PATTERN, url, url.item_id)
                }),
            ),
            r#"#[derive(Route)] #[route(GET "/catalog/item/{item_id}")] struct ItemUrl { item_id: u32, #[query] tab: Option<String> }"#,
        ),
    )
}

pub struct Catalog;

impl Catalog {
    pub async fn get(view: View<AppLayout>) -> impl IntoResponse {
        view.page("bluth — catalog", catalog_page())
    }

    fn tick_patch() -> PatchElements<String> {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0);
        PatchElements {
            selector: Some(CATALOG_TICK.selector()),
            mode: PatchMode::Inner,
            ..PatchElements::new(format!("tick {secs}"))
        }
    }

    pub async fn tick() -> impl IntoResponse {
        Self::tick_patch()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bluth::Rendered;
    use bluth::testing::SseTranscript;

    #[test]
    fn catalog_renders_escaped_and_html5_void_elements() {
        let html = Rendered(catalog_page()).string();
        assert!(html.contains(r#"id="user-42" data-config="{ok: true}""#));
        assert!(html.contains("&lt;script&gt;escaped&lt;/script&gt;"));
        assert!(html.contains("<span>1.25 @ 2.5</span>"));
        assert!(html.contains("<span>anonymous</span>"));
        assert!(html.contains(r#"<input type="checkbox" disabled>"#));
        assert!(html.contains(
            r#"<span id="catalog-tick" data-on-interval__duration.2s.leading="@get('/catalog/tick')">…</span>"#
        ));
        assert!(html.contains("/catalog/item/{item_id} → /catalog/item/7?tab=details (id 7)"));
    }

    #[test]
    fn tick_is_inner_patch() {
        let transcript: SseTranscript = Catalog::tick_patch()
            .to_string()
            .parse()
            .expect("transcript");
        let patch = transcript.patches()[0];
        assert_eq!(patch.selector.as_deref(), Some("#catalog-tick"));
        assert_eq!(patch.mode, PatchMode::Inner);
        assert!(patch.elements.starts_with("tick "));
    }
}
