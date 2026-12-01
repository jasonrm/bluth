use std::time::Duration;

use axum::response::IntoResponse;
use bluth::attr::Attr;
use bluth::datastar::{
    Action, On, PatchElements, PatchMode, PatchSignals, SseEvent, SseEvents, Target, bind,
    indicator, signals_of,
};
use bluth::{Element, Signal, SignalMap, Signals, define_url};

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

#[derive(Element)]
#[element(input)]
#[attr(
    type = "text",
    placeholder = "Search the API…",
    class = "flex-1 rounded bg-gray-800 px-3 py-2 text-white",
    bind(SearchSignals::SEARCH_QUERY),
    indicator(SearchSignals::IS_LOADING),
    On {
        debounce: Some(Duration::from_millis(200)),
        ..On::new("input", Action::Post(SearchUrl))
    },
)]
pub struct SearchInput;

#[derive(Element)]
#[element(form)]
#[attr(class = "flex gap-2")]
pub struct SearchForm {
    #[attr]
    pub signals: Attr<SignalMap>,
    #[attr]
    pub on_submit: On<Action<SearchUrl>>,
    #[element]
    pub input: SearchInput,
    #[element(button)]
    #[attr(type = "submit", class = "rounded bg-green-700 px-3 py-2 text-white")]
    pub submit: &'static str,
}

#[derive(Element)]
#[element(li)]
pub struct SearchHit(#[element] pub &'static str);

#[derive(Element)]
pub enum SearchResults {
    Empty(#[element] &'static str),
    #[element(ul)]
    #[attr(class = "list-disc pl-5")]
    Matches(#[element] Vec<SearchHit>),
}

#[derive(Element)]
#[element(section)]
#[attr(class = "mb-8 p-6 bg-gray-900 rounded-lg")]
pub struct SearchSection {
    #[element(h2)]
    #[attr(class = "text-xl font-semibold text-white mb-3")]
    pub heading: &'static str,
    #[element(p)]
    #[attr(class = "text-gray-400 mb-3")]
    pub description: &'static str,
    #[element]
    pub form: SearchForm,
    #[element(div)]
    #[attr(SEARCH_RESULTS.id(), class = "mt-4 text-gray-200")]
    pub results: SearchResults,
}

pub fn search_section() -> SearchSection {
    let initial = SearchSignals::default();
    SearchSection {
        heading: "Search",
        description: "Bind a Signal, POST it, patch the results. That is the Datastar loop.",
        form: SearchForm {
            signals: signals_of(&initial).expect("serialize initial search signals"),
            on_submit: On {
                prevent: true,
                ..On::new("submit", Action::Post(SearchUrl))
            },
            input: SearchInput,
            submit: "Search",
        },
        results: Search::results(""),
    }
}

pub struct Search;

impl Search {
    fn results(query: &str) -> SearchResults {
        let needle = query.trim().to_lowercase();
        let hits: Vec<SearchHit> = ITEMS
            .iter()
            .copied()
            .filter(|item| needle.is_empty() || item.to_lowercase().contains(&needle))
            .map(SearchHit)
            .collect();

        if hits.is_empty() {
            SearchResults::Empty("No matches")
        } else {
            SearchResults::Matches(hits)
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
