# Bluth Framework Guide

Bluth renders HTML as plain Rust values implementing `Html`, paired with typed Datastar signals, targets, actions, and SSE responses.

## Core Structure

HTML tags are functions in `bluth::el` taking `(attrs, children)` (or `(attrs)` for HTML5 void elements like `input`, `meta`, `link`, `img`). Attributes live in `bluth::attr` and Datastar helpers live in `bluth::datastar` (aliased as `bluth::ds`).

```rust
use bluth::attr::{class, id};
use bluth::el::{div, span};

let card = div(
    (id("greeting"), class("container")),
    span((), "Hello <world>"), // automatically escaped to &lt;world&gt;
);
```

## Composition Combinators

- `()` — empty attributes or empty children
- Tuples `(a, b, c)` — zero-allocation fragments or multiple attributes (up to 16 elements)
- `Option<T>` — omitted when `None`
- `Either<L, R>` — conditional branches returning different `Html` or `Attrs` types
- `each(items, |item| ...)` — zero-allocation rendering over any `AsRef<[T]>` (slice, array, or `Vec<T>`)
- `MapOr { value, fallback }` — fallback rendering for `Option<T>`
- `formatted(|f| write!(f, ...))` — lazy, HTML-escaped formatting without heap allocation
- `Text(display_value)` — render any `Display` value with HTML escaping
- `Raw(display_value)` — explicit escape hatch for trusted HTML

## Signals (Reactive State)

Define reactive state as a struct with `#[derive(Signals)]`:

```rust
use bluth::Signals;

#[derive(Default, Signals)]
pub struct SearchSignals {
    pub search_query: String,
    pub is_loading: bool,
    #[signal(name = "pageNum")]
    pub page_number: i32,
}
```

Each field generates a scoped `SignalKey<T>` constant (`SearchSignals::SEARCH_QUERY`, `SearchSignals::IS_LOADING`, `SearchSignals::PAGE_NUMBER`) and implements `Signals` for JSON serialization and Axum extraction (`Signal<SearchSignals>`).

## Datastar Attributes & Targets

Use `Target` to keep DOM `id`s and SSE selectors in sync, and `Action` / `On` / `OnInterval` for typed events:

```rust
use std::time::Duration;
use bluth::attr::{class, kind, placeholder};
use bluth::datastar::{Action, On, Target, bind, indicator, signals_of};
use bluth::el::{button, div, form, input};
use bluth::define_url;

define_url!(SearchUrl, "/search");
const SEARCH_RESULTS: Target = Target("search-results");

let initial = SearchSignals::default();

let view = form(
    (
        signals_of(&initial)?,
        On {
            prevent: true,
            ..On::new("submit", Action::Post(SearchUrl))
        },
    ),
    (
        input((
            kind("text"),
            placeholder("Search…"),
            bind(SearchSignals::SEARCH_QUERY),
            indicator(SearchSignals::IS_LOADING),
            On {
                debounce: Some(Duration::from_millis(200)),
                ..On::new("input", Action::Post(SearchUrl))
            },
        )),
        button(kind("submit"), "Search"),
        div((SEARCH_RESULTS.id(), class("results")), ()),
    ),
);
```

## SSE Responses & Streaming

- Single patch: `PatchElements` or `PatchSignals`
- Combined events: `SseEvents((patch_signals, patch_elements))`
- Streaming over time: `SseStream::new(stream)` (sets `text/event-stream` and `no-cache`)

```rust
use axum::response::IntoResponse;
use bluth::datastar::{PatchElements, PatchMode, PatchSignals, SseEvents};
use bluth::Signal;

pub async fn search(Signal(signals): Signal<SearchSignals>) -> impl IntoResponse {
    let clear_loading = PatchSignals::from_entries(vec![
        SearchSignals::IS_LOADING.entry(false).expect("serialize"),
    ]);
    let update = PatchElements {
        selector: Some(SEARCH_RESULTS.selector()),
        mode: PatchMode::Inner,
        ..PatchElements::new(signals.search_query)
    };
    SseEvents((clear_loading, update))
}
```
