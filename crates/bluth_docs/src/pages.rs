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
    fn home_page_renders_nav_ticker_search_and_quick_start() {
        let html = home_page().to_string();
        assert!(
            html.contains(r#"<a class="underline hover:text-white" href="/catalog">Catalog</a>"#)
        );
        assert!(html.contains(r#"data-init="@get('/ticker')"><span id="ticker-text"></span>"#));
        assert!(html.contains(r#"data-bind="searchQuery""#));
        assert!(html.contains("Quick Start"));
    }
}
