# Bluth Framework Guide

Bluth renders HTML as plain Rust values implementing `Html`, paired with typed routes, Datastar signals, targets, actions, and lazy SSE responses.

## Core Structure

Prefer `#[derive(Element)]` structs and enums for components, with `bluth::el::*` and `bluth::attr::*` as low-level building blocks and escape hatches:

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
- `!` — never type (diverging branches coerce cleanly inside tuples and `Either`)
- Tuples `(a, b, c)` — zero-allocation fragments or multiple attributes (up to 16 elements)
- `Option<T>` — omitted when `None` (works for `Html`, `Attrs`, `AttrValue`, `ClassTokens`, `SignalPatch`, `SseEvent`)
- `Either<L, R>` — conditional branches returning different `Html`, `Attrs`, `AttrValue`, or `SseEvent` types
- `each(items, |item| ...)` — zero-allocation rendering over any `&I: IntoIterator` (slices, arrays, `Vec`, `BTreeMap`, `HashSet`, `core::range::Range`)
- `each_iter(|| ...)` — lazy rendering over filtered/mapped iterators without collecting
- `MapOr { value, fallback }` — fallback rendering for `Option<T>`
- `std::fmt::from_fn(|f| write!(f, ...))` and `format_args!(...)` — lazy, HTML-escaped formatting without heap allocation
- `Text(display_value)` — render any `Display` value with HTML escaping
- `Raw(display_value)` — explicit escape hatch for trusted HTML
- `Rendered(html)`, `Pretty(html)`, `AllocatedHtml::new(html, alloc)` — decorator objects for rendering

## Routes (`#[derive(Route)]`)

```rust
use bluth::Route;

#[derive(Clone, Copy, Route)]
#[route(POST "/search")]
pub struct SearchUrl;

#[derive(Clone, Route)]
#[route(GET "/users/{user_id}/posts/{post_id}")]
pub struct UserPostUrl {
    pub user_id: u64,
    pub post_id: u64,
    #[query]
    pub tab: Option<String>,
}
```

Method-typed routes bind directly into Axum via `Router::new().merge(Endpoint::<SearchUrl>::router(handler))` and automatically select `@get` / `@post` / `@put` / `@patch` / `@delete` inside `On`, `OnInterval`, `OnIntersect`, `init`, and `Deferred`.

## Signals & Typed Expressions (`#[derive(Signals)]`)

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

- Embed initial signals infallibly with `#[attr(signals)]` on a struct field or `ds::signals(SearchSignals::default())`.
- Patch signals zero-alloc with tuples: `PatchSignals::new((SearchSignals::IS_LOADING, false))` or `PatchSignals::new(((SearchSignals::IS_LOADING, false), (SearchSignals::SEARCH_QUERY, "")))`.
- Build refactor-safe Datastar expressions with `!SearchSignals::IS_LOADING`, `NotEmpty(SearchSignals::SEARCH_QUERY)`, `Equal(SearchSignals::PAGE_NUMBER, 1)`, `Assign(SearchSignals::PAGE_NUMBER, 1)`, or `RawExpr("...")`.

## Datastar v1.0.5 Attributes, Actions, Targets & Streaming

- All 21 core Datastar attributes: `InitialSignals` (`__ifmissing`), `Bind` (`__prop`/`__event`/`__case`), `JsonSignals` (`__terse` + `SignalFilter`), `On` (`Event`, `debounce`/`throttle`/`delay`/`once`/`prevent`/`stop`/`outside`/`window`/`document`/`capture`/`passive`/`datastar-fetch`), `OnInterval`, `OnIntersect` (`once`/`exit`/`half`/`full`/`threshold`), `OnSignalPatch`, `OnSignalPatchFilter`, `Init` (`delay`/`view_transition`), `Ignore` (`self_only`), `ErrorText`, `Deferred` (`LoadTrigger::{Init, Visible}`), `ds::attr`, `ds::style`, `ds::ref_`, `ds::show`, `ds::text`, `ds::class_when`, `ds::computed`, `ds::effect`, `ds::indicator`, `ds::ignore_morph`, `ds::preserve_attr`.
- Core actions & options: `Peek`, `SetAll`, `ToggleAll`, `Action::{Get, Post, Put, Patch, Query, Delete}`, `ActionRequest` + `ActionOptions` (`filter_signals`, `request_cancellation`, `retry`, `open_when_hidden`).
- `Target<C>` and `KeyedTarget<K, C>` implement `Attrs` directly (`id="..."`) and produce zero-allocation `Selector`s for `PatchElements::at(target, el)` (including `view_transition_selector`) and `RemoveElements::new(target)`.
- Lazy SSE responses: `SseEvents`, `SseStream`, `AsyncSse::new(async |sink| ...)`, `WatchSse::new(rx, |state| ...)`, and `BroadcastSse::new(rx, |event| ...)`.
- Full-page vs. partial navigation: implement `Layout` on your layout struct, extract `view: View<AppLayout>`, and return `view.page("Title", body)`.
