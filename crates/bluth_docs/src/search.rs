use std::time::Duration;

use axum::response::IntoResponse;
use bluth::attr::{class, kind, placeholder};
use bluth::datastar::{
    Action, On, PatchElements, PatchMode, PatchSignals, SseEvent, SseEvents, Target, bind,
    indicator, signals_of,
};
use bluth::el::{button, div, form, h2, input, li, p, section, ul};
use bluth::{Either, Html, Signal, Signals, define_url, each};

define_url!(SearchUrl, "/search");

pub const SEARCH_RESULTS: Target = Target("search-results");

const ITEMS: &[&str] = &[
    "Html",
    "Attrs",
    "Signals",
    "Target",
    "PatchElements",
    "PatchSignals",
    "SseEvents",
    "SseStream",
    "OnInterval",
    "define_url",
];

#[derive(Debug, Default, Signals)]
pub struct SearchSignals {
    pub search_query: String,
    pub is_loading: bool,
}

pub fn search_section() -> impl Html {
    let initial = SearchSignals::default();

    section(
        class("mb-8 p-6 bg-gray-900 rounded-lg"),
        (
            h2(class("text-xl font-semibold text-white mb-3"), "Search"),
            p(
                class("text-gray-400 mb-3"),
                "Bind a Signal, POST it, patch the results. That is the Datastar loop.",
            ),
            form(
                (
                    class("flex gap-2"),
                    signals_of(&initial).expect("serialize initial search signals"),
                    On {
                        prevent: true,
                        ..On::new("submit", Action::Post(SearchUrl))
                    },
                ),
                (
                    input((
                        kind("text"),
                        placeholder("Search the API…"),
                        class("flex-1 rounded bg-gray-800 px-3 py-2 text-white"),
                        bind(SearchSignals::SEARCH_QUERY),
                        indicator(SearchSignals::IS_LOADING),
                        On {
                            debounce: Some(Duration::from_millis(200)),
                            ..On::new("input", Action::Post(SearchUrl))
                        },
                    )),
                    button(
                        (
                            kind("submit"),
                            class("rounded bg-green-700 px-3 py-2 text-white"),
                        ),
                        "Search",
                    ),
                ),
            ),
            div(
                (SEARCH_RESULTS.id(), class("mt-4 text-gray-200")),
                Search::results(""),
            ),
        ),
    )
}

pub struct Search;

impl Search {
    fn results(query: &str) -> impl Html + use<> {
        let needle = query.trim().to_lowercase();
        let hits: Vec<&'static str> = ITEMS
            .iter()
            .copied()
            .filter(|item| needle.is_empty() || item.to_lowercase().contains(&needle))
            .collect();

        if hits.is_empty() {
            Either::Left("No matches")
        } else {
            Either::Right(ul(class("list-disc pl-5"), each(hits, |hit| li((), *hit))))
        }
    }

    pub fn reply(query: &str) -> SseEvents<impl SseEvent + use<>> {
        let signals = PatchSignals::from_entries(vec![
            SearchSignals::IS_LOADING
                .entry(false)
                .expect("serialize loading signal"),
        ]);
        let elements = PatchElements {
            selector: Some(SEARCH_RESULTS.selector()),
            mode: PatchMode::Inner,
            ..PatchElements::new(Self::results(query))
        };
        SseEvents((signals, elements))
    }

    pub async fn post(
        Signal(SearchSignals { search_query, .. }): Signal<SearchSignals>,
    ) -> impl IntoResponse {
        Self::reply(&search_query)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::extract::{FromRequest, Request};
    use axum::http::{Method, header};
    use bluth::Rendered;

    #[test]
    fn empty_query_lists_the_library() {
        let html = Rendered(Search::results("")).to_string();
        assert!(html.contains("<ul"));
        assert!(html.contains("PatchElements"));
        assert!(html.contains("OnInterval"));
    }

    #[test]
    fn unknown_query_renders_fallback() {
        let html = Rendered(Search::results("zzzz")).to_string();
        assert_eq!(html, "No matches");
    }

    #[test]
    fn reply_is_inner_patch_and_signals() {
        let sse = Search::reply("patch").to_string();
        assert!(sse.contains("event: datastar-patch-signals"));
        assert!(sse.contains("event: datastar-patch-elements"));
        assert!(sse.contains("data: selector #search-results\n"));
        assert!(sse.contains("data: mode inner\n"));
        assert!(sse.contains("data: elements <ul"));
        assert!(sse.contains("PatchElements"));
        assert!(!sse.contains("OnInterval"));
    }

    #[tokio::test]
    async fn post_reads_datastar_signals() {
        let request = Request::builder()
            .method(Method::POST)
            .uri(SearchUrl::PATTERN)
            .header(header::CONTENT_TYPE, "application/json")
            .header("Datastar-Request", "true")
            .body(Body::from(r#"{"searchQuery":"signal","isLoading":true}"#))
            .expect("request");

        let Signal(signals) = Signal::<SearchSignals>::from_request(request, &())
            .await
            .expect("signals");
        let sse = Search::reply(&signals.search_query).to_string();
        assert!(sse.contains("data: selector #search-results\n"));
        assert!(sse.contains("data: mode inner\n"));
        assert!(sse.contains("Signals"));
        assert!(sse.contains("PatchSignals"));
        assert!(!sse.contains("OnInterval"));
    }
}
