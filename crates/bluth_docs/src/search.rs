use std::time::Duration;

use axum::response::IntoResponse;
use bluth::datastar::{
    Event, On, PatchElements, PatchMode, PatchSignals, SseEvent, SseEvents, Target, bind, indicator,
};
use bluth::{Element, Route, Signal, Signals};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(POST "/search")]
pub struct SearchUrl;

pub const SEARCH_RESULTS: Target<SearchResults> = Target::new("search-results");

const ITEMS: &[&str] = &[
    "Html",
    "Attrs",
    "Signals",
    "Target",
    "Route",
    "PatchElements",
    "PatchSignals",
    "RemoveElements",
    "SseEvents",
    "AsyncSse",
    "OnInterval",
    "Deferred",
    "View",
];

#[derive(Debug, Default, Signals)]
pub struct SearchSignals {
    pub search_query: String,
    pub is_loading: bool,
}

#[derive(Element)]
#[el(
    input,
    type = "text",
    placeholder = "Search the API…",
    class = "flex-1 rounded bg-gray-800 px-3 py-2 text-white",
    bind(SearchSignals::SEARCH_QUERY),
    indicator(SearchSignals::IS_LOADING),
    On {
        debounce: Some(Duration::from_millis(200)),
        ..On::new(Event::Input, SearchUrl)
    },
)]
pub struct SearchInput;

#[derive(Element)]
#[el(
    form,
    class = "flex gap-2",
    indicator(SearchSignals::IS_LOADING),
    On { prevent: true, ..On::new(Event::Submit, SearchUrl) }
)]
pub struct SearchForm {
    #[attr(signals)]
    #[default(SearchSignals::default())]
    pub signals: SearchSignals,
    #[el]
    #[default(SearchInput)]
    pub input: SearchInput,
    #[el(button, type = "submit", class = "rounded bg-green-700 px-3 py-2 text-white")]
    #[default("Search")]
    pub submit: &'static str,
}

#[derive(Element)]
#[el(li)]
pub struct SearchHit(pub &'static str);

#[derive(Element)]
pub enum SearchResults {
    Empty(&'static str),
    #[el(ul, class = "list-disc pl-5")]
    Matches(Vec<SearchHit>),
}

#[derive(Element)]
#[el(section, class = "mb-8 p-6 bg-gray-900 rounded-lg")]
pub struct SearchSection {
    #[el(h2, class = "text-xl font-semibold text-white mb-3")]
    #[default("Search")]
    pub heading: &'static str,
    #[el(p, class = "text-gray-400 mb-3")]
    #[default("Bind a Signal, POST it, patch the results. That is the Datastar loop.")]
    pub description: &'static str,
    #[el]
    #[default(SearchForm::new())]
    pub form: SearchForm,
    #[el(div, SEARCH_RESULTS, class = "mt-4 text-gray-200")]
    pub results: SearchResults,
}

pub struct Search;

impl Search {
    pub fn results(query: &str) -> SearchResults {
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
        let signals = PatchSignals::new((SearchSignals::IS_LOADING, false));
        let elements = PatchElements {
            mode: PatchMode::Inner,
            ..PatchElements::at(SEARCH_RESULTS, Self::results(query))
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
    use axum::extract::FromRequest;
    use bluth::testing::{DatastarPost, SseTranscript};

    #[test]
    fn empty_query_lists_the_library() {
        let html = Search::results("").to_string();
        assert!(html.contains("<ul"));
        assert!(html.contains("PatchElements"));
        assert!(html.contains("AsyncSse"));
    }

    #[test]
    fn unknown_query_renders_fallback() {
        assert_eq!(Search::results("zzzz").to_string(), "No matches");
    }

    #[test]
    fn reply_is_inner_patch_and_signals() {
        let sse = Search::reply("patch").to_string();
        let transcript: SseTranscript = sse.parse().expect("parse sse");
        assert!(!transcript.signal(SearchSignals::IS_LOADING).expect("flag"));
        let patch = transcript.patches()[0];
        assert_eq!(patch.selector.as_deref(), Some("#search-results"));
        assert_eq!(patch.mode, PatchMode::Inner);
        assert!(patch.elements.contains("PatchElements"));
        assert!(!patch.elements.contains("OnInterval"));
    }

    #[tokio::test]
    async fn post_reads_datastar_signals() {
        let request = DatastarPost {
            route: SearchUrl,
            signals: SearchSignals {
                search_query: "signal".into(),
                is_loading: true,
            },
        }
        .request()
        .expect("request");

        let Signal(signals) = Signal::<SearchSignals>::from_request(request, &())
            .await
            .expect("signals");
        let transcript: SseTranscript = Search::reply(&signals.search_query)
            .to_string()
            .parse()
            .expect("transcript");
        let patch = transcript.patches()[0];
        assert_eq!(patch.selector.as_deref(), Some("#search-results"));
        assert_eq!(patch.mode, PatchMode::Inner);
        assert!(patch.elements.contains("Signals"));
        assert!(patch.elements.contains("PatchSignals"));
        assert!(!patch.elements.contains("OnInterval"));
    }
}
