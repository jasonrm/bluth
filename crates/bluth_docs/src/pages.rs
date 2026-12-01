use crate::assets::Asset;
use crate::catalog::CodeBlock;
use crate::layout::{SiteNav, document, site_nav};
use crate::search::{SearchSection, search_section};
use crate::ticker::{TICKER_TEXT, TickerUrl};
use axum::response::IntoResponse;
use bluth::Element;
use bluth::datastar::{Action, init};

const QUICK_START: &str = r#"use bluth::datastar::{PatchElements, PatchMode, Target};
use bluth::el::span;

const TICKER_TEXT: Target = Target("ticker-text");

let patch = PatchElements {
    selector: Some(TICKER_TEXT.selector()),
    mode: PatchMode::Inner,
    ..PatchElements::new(span((), "Hello World from Bluth"))
};"#;

#[derive(Element)]
#[element(span)]
#[attr(TICKER_TEXT.id())]
pub struct TickerSlot;

#[derive(Element)]
#[element(header)]
#[attr(class = "mb-8")]
pub struct HomeHeader {
    #[element(h1)]
    #[attr(class = "text-4xl font-bold text-white")]
    pub title: &'static str,
    #[element(p)]
    #[attr(class = "mt-2 text-lg text-gray-400")]
    pub tagline: &'static str,
}

#[derive(Element)]
#[element(section)]
#[attr(class = "mb-8 p-6 bg-gray-900 rounded-lg")]
pub struct TickerSection {
    #[element(h2)]
    #[attr(class = "text-xl font-semibold text-white mb-3")]
    pub heading: &'static str,
    #[element(div)]
    #[attr(
        class = "text-2xl font-mono text-green-400",
        init(Action::Get(TickerUrl))
    )]
    pub slot: TickerSlot,
}

#[derive(Element)]
#[element(section)]
#[attr(class = "mb-8")]
pub struct QuickStartSection {
    #[element(h2)]
    #[attr(class = "text-2xl font-semibold text-white mb-4")]
    pub heading: &'static str,
    #[element]
    pub code: CodeBlock,
}

#[derive(Element)]
#[element(section)]
#[attr(class = "mb-8")]
pub struct SummarySection {
    #[element(p)]
    #[attr(class = "text-gray-300 leading-relaxed")]
    pub text: &'static str,
}

#[derive(Element)]
#[element(main)]
#[attr(class = "max-w-3xl mx-auto px-6 py-12")]
pub struct HomePage {
    #[element]
    pub nav: SiteNav,
    #[element]
    pub header: HomeHeader,
    #[element]
    pub ticker: TickerSection,
    #[element]
    pub search: SearchSection,
    #[element]
    pub summary: SummarySection,
    #[element]
    pub quick_start: QuickStartSection,
}

pub fn home_page() -> HomePage {
    HomePage {
        nav: site_nav(),
        header: HomeHeader {
            title: "bluth",
            tagline: "Typed HTML for Rust — plain values, not templates",
        },
        ticker: TickerSection {
            heading: "SSE Demo",
            slot: TickerSlot,
        },
        search: search_section(),
        summary: SummarySection {
            text: "Bluth is typed HTML, not a template engine. Markup is ordinary Rust values implementing Html, automatically escaped, and paired with typed Datastar signals and SSE patches.",
        },
        quick_start: QuickStartSection {
            heading: "Quick Start",
            code: CodeBlock {
                class: "bg-gray-900 rounded-lg p-4 overflow-x-auto",
                source: QUICK_START,
            },
        },
    }
}

pub struct Home;

impl Home {
    pub async fn get() -> impl IntoResponse {
        document("bluth", home_page(), Asset::datastar(), Asset::styles())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_page_matches_exact_html() {
        let expected = concat!(
            r#"<main class="max-w-3xl mx-auto px-6 py-12">"#,
            r#"<nav class="mb-8 flex gap-4 text-gray-400">"#,
            r#"<a href="/" class="underline hover:text-white">Home</a>"#,
            r#"<a href="/catalog" class="underline hover:text-white">Catalog</a>"#,
            r#"</nav>"#,
            r#"<header class="mb-8">"#,
            r#"<h1 class="text-4xl font-bold text-white">bluth</h1>"#,
            r#"<p class="mt-2 text-lg text-gray-400">Typed HTML for Rust — plain values, not templates</p>"#,
            r#"</header>"#,
            r#"<section class="mb-8 p-6 bg-gray-900 rounded-lg">"#,
            r#"<h2 class="text-xl font-semibold text-white mb-3">SSE Demo</h2>"#,
            r#"<div class="text-2xl font-mono text-green-400" data-init="@get('/ticker')">"#,
            r#"<span id="ticker-text"></span>"#,
            r#"</div>"#,
            r#"</section>"#,
            r#"<section class="mb-8 p-6 bg-gray-900 rounded-lg">"#,
            r#"<h2 class="text-xl font-semibold text-white mb-3">Search</h2>"#,
            r#"<p class="text-gray-400 mb-3">Bind a Signal, POST it, patch the results. That is the Datastar loop.</p>"#,
            r#"<form class="flex gap-2" data-signals="{&quot;isLoading&quot;:false,&quot;searchQuery&quot;:&quot;&quot;}" data-on:submit__prevent="@post('/search')">"#,
            r#"<input type="text" placeholder="Search the API…" class="flex-1 rounded bg-gray-800 px-3 py-2 text-white" data-bind="searchQuery" data-indicator="isLoading" data-on:input__debounce.200ms="@post('/search')">"#,
            r#"<button type="submit" class="rounded bg-green-700 px-3 py-2 text-white">Search</button>"#,
            r#"</form>"#,
            r#"<div id="search-results" class="mt-4 text-gray-200">"#,
            r#"<ul class="list-disc pl-5"><li>Html</li><li>Attrs</li><li>Signals</li><li>Target</li><li>PatchElements</li><li>PatchSignals</li><li>SseEvents</li><li>SseStream</li><li>OnInterval</li><li>define_url</li></ul>"#,
            r#"</div>"#,
            r#"</section>"#,
            r#"<section class="mb-8"><p class="text-gray-300 leading-relaxed">Bluth is typed HTML, not a template engine. Markup is ordinary Rust values implementing Html, automatically escaped, and paired with typed Datastar signals and SSE patches.</p></section>"#,
            r#"<section class="mb-8"><h2 class="text-2xl font-semibold text-white mb-4">Quick Start</h2>"#,
            r#"<pre class="bg-gray-900 rounded-lg p-4 overflow-x-auto"><code class="text-sm text-green-400">"#,
            "use bluth::datastar::{PatchElements, PatchMode, Target};\n",
            "use bluth::el::span;\n\n",
            "const TICKER_TEXT: Target = Target(\"ticker-text\");\n\n",
            "let patch = PatchElements {\n",
            "    selector: Some(TICKER_TEXT.selector()),\n",
            "    mode: PatchMode::Inner,\n",
            "    ..PatchElements::new(span((), \"Hello World from Bluth\"))\n",
            "};",
            r#"</code></pre></section></main>"#,
        );
        assert_eq!(home_page().to_string(), expected);
    }
}
