use std::time::Duration;

use crate::attr::{class, kind};
use crate::datastar::{
    Action, On, OnInterval, PatchElements, PatchMode, PatchSignals, SseEvents, Target, bind,
    class_when, indicator, init, on_interval, show, signals_of, text,
};
use crate::el::{div, form, input, span};
use crate::{SignalEntry, SignalMap, Signals};

#[test]
fn signals_derive_keys_and_map_roundtrip() {
    #[derive(Debug, PartialEq, Signals)]
    struct SearchSignals {
        search_query: String,
        is_loading: bool,
        #[signal(name = "pageNum")]
        page_number: i32,
    }

    assert_eq!(SearchSignals::SEARCH_QUERY.name, "searchQuery");
    assert_eq!(SearchSignals::IS_LOADING.name, "isLoading");
    assert_eq!(SearchSignals::PAGE_NUMBER.name, "pageNum");
    assert_eq!(
        SearchSignals::SEARCH_QUERY.reference().to_string(),
        "$searchQuery"
    );

    let initial = SearchSignals {
        search_query: "rust".into(),
        is_loading: false,
        page_number: 2,
    };

    let map = initial.signal_map().expect("signal map");
    assert_eq!(map.values["searchQuery"], serde_json::json!("rust"));
    assert_eq!(map.values["isLoading"], serde_json::json!(false));
    assert_eq!(map.values["pageNum"], serde_json::json!(2));

    let restored = SearchSignals::from_signal_map(&map).expect("restore");
    assert_eq!(restored, initial);
}

#[test]
fn datastar_attributes_and_target_render_safely() {
    #[derive(Signals)]
    struct SearchSignals {
        search_query: String,
        is_loading: bool,
    }

    const RESULTS: Target = Target("search-results");

    let initial = SearchSignals {
        search_query: String::new(),
        is_loading: false,
    };

    let ui = form(
        (
            signals_of(&initial).expect("signals"),
            On {
                prevent: true,
                ..On::new("submit", Action::Post("/search"))
            },
        ),
        (
            input((
                kind("text"),
                bind(SearchSignals::SEARCH_QUERY),
                indicator(SearchSignals::IS_LOADING),
                On {
                    debounce: Some(Duration::from_millis(200)),
                    ..On::new("input", Action::Post("/search"))
                },
            )),
            span(
                (
                    show(SearchSignals::IS_LOADING),
                    text(SearchSignals::SEARCH_QUERY),
                    class_when("hidden", "!$isLoading"),
                ),
                (),
            ),
            div(
                (RESULTS.id(), class("results"), init(Action::Get("/init"))),
                (),
            ),
        ),
    );

    let html = ui.to_string();
    assert!(
        html.contains(
            r#"data-signals="{&quot;isLoading&quot;:false,&quot;searchQuery&quot;:&quot;&quot;}""#
        ) || html.contains(
            r#"data-signals="{&quot;searchQuery&quot;:&quot;&quot;,&quot;isLoading&quot;:false}""#
        )
    );
    assert!(html.contains(r#"data-on:submit__prevent="@post('/search')""#));
    assert!(html.contains(r#"data-bind="searchQuery""#));
    assert!(html.contains(r#"data-indicator="isLoading""#));
    assert!(html.contains(r#"data-on:input__debounce.200ms="@post('/search')""#));
    assert!(html.contains(r#"data-show="$isLoading""#));
    assert!(html.contains(r#"data-text="$searchQuery""#));
    assert!(html.contains(r#"data-class:hidden="!$isLoading""#));
    assert!(html.contains(r#"id="search-results""#));
    assert!(html.contains(r#"data-init="@get('/init')""#));
    assert_eq!(RESULTS.selector(), "#search-results");
}

#[test]
fn on_interval_formats_modifiers_and_attribute() {
    let interval = OnInterval {
        duration: Duration::from_secs(2),
        leading: true,
        view_transition: true,
    };
    assert_eq!(
        interval.to_string(),
        "data-on-interval__duration.2s.leading__viewtransition"
    );

    let ms = OnInterval::new(Duration::from_millis(500));
    assert_eq!(ms.to_string(), "data-on-interval__duration.500ms");

    let node = span(on_interval(ms, Action::Get("/tick")), "…");
    assert_eq!(
        node.to_string(),
        r#"<span data-on-interval__duration.500ms="@get('/tick')">…</span>"#
    );
}

#[test]
fn patch_elements_and_signals_and_sse_events() {
    #[derive(Signals)]
    struct CounterSignals {
        count: i32,
    }

    const COUNT: Target = Target("count");

    let elements = PatchElements {
        selector: Some(COUNT.selector()),
        mode: PatchMode::Inner,
        ..PatchElements::new(span((), "1 < 2"))
    };
    let signals = PatchSignals {
        only_if_missing: true,
        ..PatchSignals::from_entries(vec![
            SignalEntry::new(CounterSignals::COUNT, 1).expect("entry"),
        ])
    };

    let combined = SseEvents((signals, elements)).to_string();
    assert!(combined.contains("event: datastar-patch-signals\n"));
    assert!(combined.contains("data: onlyIfMissing true\n"));
    assert!(combined.contains("data: signals {\"count\":1}\n\n"));
    assert!(combined.contains("event: datastar-patch-elements\n"));
    assert!(combined.contains("data: selector #count\n"));
    assert!(combined.contains("data: mode inner\n"));
    assert!(combined.contains("data: elements <span>1 &lt; 2</span>\n\n"));
}

#[test]
fn patch_elements_splits_multiline_html() {
    let patch = PatchElements::new(div((), "line 1\nline 2"));
    let sse = patch.to_string();
    assert!(sse.contains("data: elements <div>line 1\n"));
    assert!(sse.contains("data: elements line 2</div>\n"));
    assert!(!sse.contains("data: mode"));
    assert!(!sse.contains("data: selector"));
}

#[test]
fn signal_map_merges_typed_entries() {
    #[derive(Signals)]
    struct UserSignals {
        user_name: String,
        #[signal(name = "pageNum")]
        page_number: i32,
    }

    let map = SignalMap::from_entries(vec![
        UserSignals::USER_NAME.entry("john".into()).expect("name"),
        UserSignals::PAGE_NUMBER.entry(3).expect("page"),
    ]);

    assert_eq!(map.signal(UserSignals::USER_NAME).expect("read"), "john");
    assert_eq!(map.signal(UserSignals::PAGE_NUMBER).expect("read"), 3);
}
