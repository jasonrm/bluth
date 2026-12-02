use axum::response::IntoResponse;
use bluth::datastar::Deferred;
use bluth::{Element, Route, View};

use crate::layout::{AppLayout, CodeBlock, SiteNav};
use crate::search::{Search, SearchSection};
use crate::ticker::{FlipboardFrame, TICKER_TEXT, TickerUrl};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/")]
pub struct HomeUrl;

const QUICK_START: &str = r#"use bluth::datastar::{PatchElements, PatchMode, Target};
use bluth::el::span;

const TICKER_TEXT: Target = Target::new("ticker-text");

let patch = PatchElements {
    selector: Some(TICKER_TEXT.selector()),
    mode: PatchMode::Inner,
    ..PatchElements::new(span((), "Hello World from Bluth"))
};"#;

#[derive(Element)]
#[el(header, class = "mb-8")]
pub struct HomeHeader {
    #[el(h1, class = "text-4xl font-bold text-white")]
    #[default("bluth")]
    pub title: &'static str,
    #[el(p, class = "mt-2 text-lg text-gray-400")]
    #[default("Typed HTML for Rust — plain values, not templates")]
    pub tagline: &'static str,
}

#[derive(Element)]
#[el(section, class = "mb-8 p-6 bg-gray-900 rounded-lg")]
pub struct TickerSection {
    #[el(h2, class = "text-xl font-semibold text-white mb-3")]
    #[default("SSE Demo")]
    pub heading: &'static str,
    #[el(div, class = "text-2xl font-mono text-green-400 min-h-10")]
    #[default(Deferred::new(TICKER_TEXT, TickerUrl, ()))]
    pub slot: Deferred<FlipboardFrame, TickerUrl, ()>,
}

#[derive(Element)]
#[el(section, class = "mb-8")]
pub struct QuickStartSection {
    #[el(h2, class = "text-2xl font-semibold text-white mb-4")]
    #[default("Quick Start")]
    pub heading: &'static str,
    #[el]
    pub code: CodeBlock,
}

#[derive(Element)]
#[el(div, class = "max-w-3xl mx-auto")]
pub struct HomePage {
    #[el]
    #[default(SiteNav::new())]
    pub nav: SiteNav,
    #[el]
    #[default(HomeHeader::new())]
    pub header: HomeHeader,
    #[el]
    #[default(TickerSection::new())]
    pub ticker: TickerSection,
    #[el]
    pub search: SearchSection,
    #[el(section, class = "mb-8")]
    #[el(p, class = "text-gray-300 leading-relaxed")]
    #[default("Bluth is typed HTML, not a template engine. Markup is ordinary Rust values implementing Html, automatically escaped, and paired with typed Datastar signals and SSE patches.")]
    pub summary: &'static str,
    #[el]
    pub quick_start: QuickStartSection,
}

pub fn home_page() -> HomePage {
    HomePage::new(
        SearchSection::new(Search::results("")),
        QuickStartSection::new(CodeBlock {
            class: "bg-gray-900 rounded-lg p-4 overflow-x-auto text-sm",
            source: QUICK_START,
        }),
    )
}

pub struct Home;

impl Home {
    pub async fn get(view: View<AppLayout>) -> impl IntoResponse {
        view.page("bluth", home_page())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_page_renders_all_sections_and_deferred_ticker() {
        let html = home_page().to_string();
        assert!(html.contains(r#"<nav class="mb-8 flex gap-4 text-gray-400">"#));
        assert!(html.contains(r#"<a href="/" class="underline hover:text-white">Home</a>"#));
        assert!(html.contains(r#"<a href="/elements" class="underline hover:text-white">Elements</a>"#));
        assert!(html.contains(r#"<a href="/examples" class="underline hover:text-white">Examples</a>"#));
        assert!(html.contains(r#"<h1 class="text-4xl font-bold text-white">bluth</h1>"#));
        assert!(html.contains(r#"<div id="ticker-text" data-init="@get('/ticker')"></div>"#));
        assert!(html.contains(
            r#"data-on:submit__prevent="@post('/search')" data-signals="{&quot;searchQuery&quot;:&quot;&quot;,&quot;isLoading&quot;:false}""#
        ));
        assert!(html.contains(r#"<div id="search-results" class="mt-4 text-gray-200">"#));
        assert!(html.contains("Bluth is typed HTML, not a template engine."));
        assert!(html.contains(r#"Target::new("ticker-text")"#));
    }
}
