use crate::assets::Asset;
use crate::layout::{document, site_nav};
use axum::response::IntoResponse;
use bluth::attr::{class, data, disabled, id, kind};
use bluth::datastar::{Action, OnInterval, PatchElements, PatchMode, Target, on_interval};
use bluth::el::{div, h1, input, label, li, main, p, span, ul};
use bluth::{Either, Element, Html, MapOr, Raw, define_url, each, formatted};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

define_url!(CatalogUrl, "/catalog");
define_url!(CatalogTickUrl, "/catalog/tick");
define_url!(ItemUrl, "/catalog/item", item_id: u32);

const CATALOG_TICK: Target = Target("catalog-tick");

#[derive(Element)]
#[element(pre)]
pub struct CodeBlock {
    #[attr(class)]
    pub class: &'static str,
    #[element(code)]
    #[attr(class = "text-sm text-green-400")]
    pub source: &'static str,
}

#[derive(Element)]
#[element(article)]
#[attr(class = "mb-8 p-6 bg-gray-900 rounded-lg")]
pub struct CatalogRow<T> {
    #[element(h2)]
    #[attr(class = "text-xl font-semibold text-white mb-3")]
    pub title: &'static str,
    #[element(div)]
    #[attr(class = "mb-3 text-gray-200")]
    pub live: T,
    #[element]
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
    let url = ItemUrl::new(7);
    let names = ["Html", "Signals", "OnInterval"];
    let point = (1.25_f64, 2.5_f64);

    main(
        class("max-w-3xl mx-auto px-6 py-12"),
        (
            site_nav(),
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
                "formatted",
                span(
                    (),
                    formatted(move |f| write!(f, "{} @ {:.1}", point.0, point.1)),
                ),
                r#"span((), formatted(move |f| write!(f, "{} @ {:.1}", point.0, point.1)))"#,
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
                "Either branches",
                Either::<_, &str>::Left(span(class("text-amber-400"), "careful")),
                r#"Either::Left(span(class("text-amber-400"), "careful"))"#,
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
                        CATALOG_TICK.id(),
                        on_interval(
                            OnInterval {
                                duration: Duration::from_secs(2),
                                leading: true,
                                view_transition: false,
                            },
                            Action::Get(CatalogTickUrl),
                        ),
                    ),
                    "…",
                ),
                r#"on_interval(OnInterval { duration: Duration::from_secs(2), leading: true, view_transition: false }, Action::Get(CatalogTickUrl))"#,
            ),
            catalog_row(
                "define_url!",
                p(
                    (),
                    formatted(move |f| {
                        write!(f, "{} → {} (id {})", ItemUrl::PATTERN, url, url.item_id)
                    }),
                ),
                r#"define_url!(ItemUrl, "/catalog/item", item_id: u32); Action::Get(url)"#,
            ),
        ),
    )
}

pub struct Catalog;

impl Catalog {
    pub async fn get() -> impl IntoResponse {
        document(
            "bluth — catalog",
            catalog_page(),
            Asset::datastar(),
            Asset::styles(),
        )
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

    #[test]
    fn catalog_renders_escaped_and_html5_void_elements() {
        let html = Rendered(catalog_page()).to_string();
        assert!(html.contains(r#"id="user-42" data-config="{ok: true}""#));
        assert!(html.contains("&lt;script&gt;escaped&lt;/script&gt;"));
        assert!(html.contains("<span>1.25 @ 2.5</span>"));
        assert!(html.contains("<span>anonymous</span>"));
        assert!(html.contains(r#"<input type="checkbox" disabled>"#));
        assert!(html.contains("data-on-interval__duration.2s.leading=\"@get('/catalog/tick')\""));
        assert!(html.contains("/catalog/item/{item_id} → /catalog/item/7 (id 7)"));
    }

    #[test]
    fn tick_is_inner_patch() {
        let sse = Catalog::tick_patch().to_string();
        assert!(sse.contains("event: datastar-patch-elements"));
        assert!(sse.contains("data: selector #catalog-tick\n"));
        assert!(sse.contains("data: mode inner\n"));
        assert!(sse.contains("data: elements tick "));
    }

    #[test]
    fn catalog_page_matches_exact_html() {
        let expected = concat!(
            r#"<main class="max-w-3xl mx-auto px-6 py-12">"#,
            r#"<nav class="mb-8 flex gap-4 text-gray-400">"#,
            r#"<a href="/" class="underline hover:text-white">Home</a>"#,
            r#"<a href="/catalog" class="underline hover:text-white">Catalog</a>"#,
            r#"</nav>"#,
            r#"<h1 class="text-4xl font-bold text-white mb-2">Catalog</h1>"#,
            r#"<p class="text-gray-400 mb-8">Each row is a real Html value. No template files, no macro DSL, auto-escaped by default.</p>"#,
            r#"<article class="mb-8 p-6 bg-gray-900 rounded-lg"><h2 class="text-xl font-semibold text-white mb-3">Auto-escaping &amp; Raw</h2><div class="mb-3 text-gray-200"><div id="user-42" data-config="{ok: true}">&lt;script&gt;escaped&lt;/script&gt;</div><!-- trusted comment --></div><pre class="bg-gray-950 rounded p-3 overflow-x-auto"><code class="text-sm text-green-400">div((id(format!("user-{}", 42)), data("config", "{ok: true}")), "&lt;script&gt;escaped&lt;/script&gt;")</code></pre></article>"#,
            r#"<article class="mb-8 p-6 bg-gray-900 rounded-lg"><h2 class="text-xl font-semibold text-white mb-3">formatted</h2><div class="mb-3 text-gray-200"><span>1.25 @ 2.5</span></div><pre class="bg-gray-950 rounded p-3 overflow-x-auto"><code class="text-sm text-green-400">span((), formatted(move |f| write!(f, "{} @ {:.1}", point.0, point.1)))</code></pre></article>"#,
            r#"<article class="mb-8 p-6 bg-gray-900 rounded-lg"><h2 class="text-xl font-semibold text-white mb-3">MapOr</h2><div class="mb-3 text-gray-200"><span>anonymous</span></div><pre class="bg-gray-950 rounded p-3 overflow-x-auto"><code class="text-sm text-green-400">MapOr { value: None::&lt;&amp;str&gt;, fallback: "anonymous" }</code></pre></article>"#,
            r#"<article class="mb-8 p-6 bg-gray-900 rounded-lg"><h2 class="text-xl font-semibold text-white mb-3">each</h2><div class="mb-3 text-gray-200"><ul class="list-disc pl-5"><li>Html</li><li>Signals</li><li>OnInterval</li></ul></div><pre class="bg-gray-950 rounded p-3 overflow-x-auto"><code class="text-sm text-green-400">ul(class("list-disc pl-5"), each(names, |name| li((), *name)))</code></pre></article>"#,
            r#"<article class="mb-8 p-6 bg-gray-900 rounded-lg"><h2 class="text-xl font-semibold text-white mb-3">HTML5 void &amp; bool attrs</h2><div class="mb-3 text-gray-200"><label class="flex gap-2 items-center"><input type="checkbox" disabled>disabled</label></div><pre class="bg-gray-950 rounded p-3 overflow-x-auto"><code class="text-sm text-green-400">input((kind("checkbox"), disabled(true)))</code></pre></article>"#,
            r#"<article class="mb-8 p-6 bg-gray-900 rounded-lg"><h2 class="text-xl font-semibold text-white mb-3">Either branches</h2><div class="mb-3 text-gray-200"><span class="text-amber-400">careful</span></div><pre class="bg-gray-950 rounded p-3 overflow-x-auto"><code class="text-sm text-green-400">Either::Left(span(class("text-amber-400"), "careful"))</code></pre></article>"#,
            r#"<article class="mb-8 p-6 bg-gray-900 rounded-lg"><h2 class="text-xl font-semibold text-white mb-3">Tuple fragments</h2><div class="mb-3 text-gray-200">hello world</div><pre class="bg-gray-950 rounded p-3 overflow-x-auto"><code class="text-sm text-green-400">("hello ", "world")</code></pre></article>"#,
            r#"<article class="mb-8 p-6 bg-gray-900 rounded-lg"><h2 class="text-xl font-semibold text-white mb-3">OnInterval &amp; Target</h2><div class="mb-3 text-gray-200"><span id="catalog-tick" data-on-interval__duration.2s.leading="@get('/catalog/tick')">…</span></div><pre class="bg-gray-950 rounded p-3 overflow-x-auto"><code class="text-sm text-green-400">on_interval(OnInterval { duration: Duration::from_secs(2), leading: true, view_transition: false }, Action::Get(CatalogTickUrl))</code></pre></article>"#,
            r#"<article class="mb-8 p-6 bg-gray-900 rounded-lg"><h2 class="text-xl font-semibold text-white mb-3">define_url!</h2><div class="mb-3 text-gray-200"><p>/catalog/item/{item_id} → /catalog/item/7 (id 7)</p></div><pre class="bg-gray-950 rounded p-3 overflow-x-auto"><code class="text-sm text-green-400">define_url!(ItemUrl, "/catalog/item", item_id: u32); Action::Get(url)</code></pre></article>"#,
            r#"</main>"#,
        );
        assert_eq!(Rendered(catalog_page()).to_string(), expected);
    }
}
