use crate::assets::Asset;
use crate::layout::{document, site_nav};
use crate::search::search_section;
use crate::ticker::{TICKER_TEXT, TickerUrl};
use axum::response::IntoResponse;
use bluth::Html;
use bluth::attr::class;
use bluth::datastar::{Action, init};
use bluth::el::{code, div, h1, h2, header, main, p, pre, section, span};

const QUICK_START: &str = r#"use bluth::datastar::{PatchElements, PatchMode, Target};
use bluth::el::span;

const TICKER_TEXT: Target = Target("ticker-text");

let patch = PatchElements {
    selector: Some(TICKER_TEXT.selector()),
    mode: PatchMode::Inner,
    ..PatchElements::new(span((), "Hello World from Bluth"))
};"#;

pub fn home_page() -> impl Html {
    main(
        class("max-w-3xl mx-auto px-6 py-12"),
        (
            site_nav(),
            header(
                class("mb-8"),
                (
                    h1(class("text-4xl font-bold text-white"), "bluth"),
                    p(
                        class("mt-2 text-lg text-gray-400"),
                        "Typed HTML for Rust — plain values, not templates",
                    ),
                ),
            ),
            section(
                class("mb-8 p-6 bg-gray-900 rounded-lg"),
                (
                    h2(class("text-xl font-semibold text-white mb-3"), "SSE Demo"),
                    div(
                        (
                            class("text-2xl font-mono text-green-400"),
                            init(Action::Get(TickerUrl)),
                        ),
                        span(TICKER_TEXT.id(), ()),
                    ),
                ),
            ),
            search_section(),
            section(
                class("mb-8"),
                p(
                    class("text-gray-300 leading-relaxed"),
                    "Bluth is typed HTML, not a template engine. Markup is ordinary Rust values implementing Html, automatically escaped, and paired with typed Datastar signals and SSE patches.",
                ),
            ),
            section(
                class("mb-8"),
                (
                    h2(
                        class("text-2xl font-semibold text-white mb-4"),
                        "Quick Start",
                    ),
                    pre(
                        class("bg-gray-900 rounded-lg p-4 overflow-x-auto"),
                        code(class("text-sm text-green-400"), QUICK_START),
                    ),
                ),
            ),
        ),
    )
}

pub struct Home;

impl Home {
    pub async fn get() -> impl IntoResponse {
        document("bluth", home_page(), Asset::datastar(), Asset::styles())
    }
}
