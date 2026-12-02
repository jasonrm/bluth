# AGENTS.md

Bluth is typed HTML, not a template engine. Markup is plain Rust struct and enum components (`#[derive(Element)]`) built on typed `Html`/`Attrs` values (`El`, `VoidEl`, `el::*`, `attr::*`), automatically escaped and rendered directly to `fmt::Formatter`. There are no template files, no JSX/HTML proc-macro DSL, and no string-interpolation DSL or runtime fill-in against a context map.

That is the opposite of Tera, Handlebars, Askama, and similar crates, where a separate document is written in another syntax and later interpolated. Do not add those. Do not call this crate a template engine.

Struct/enum components (`#[derive(Element)]`), typed `Html`/`Attrs` values, `#[derive(Signals)]`, and `#[derive(Route)]` are the product. Public fields are the composition API: components are ordinary structs/enums with explicit field roles on named fields (`#[el]`, `#[el(tag, ...)]`, `#[attr]`, `#[attr(name)]`, `#[attr(signals)]`, `#[data]`), bare tuple fields/variants defaulting to child elements, and `#[default(expr)]` for code-free `new(...)` synthesis — while `el::*`/`attr::*` remain the low-level building blocks and escape hatch. Never add fluent builders or bags of setters. Adding getters to hide public fields is worse than leaving them public.

Keep new APIs in that shape: compose components as values with compile-time per-tag HTML5/SVG, void, boolean, literal, class, and Datastar contracts; return typed Datastar/SSE values (`PatchElements`, `RemoveElements`, `PatchSignals`, `Redirect`, `SseEvents`, `SseStream`, `AsyncSse`, `WatchSse`, `BroadcastSse`), typed signals (`SignalKey`, `Signals`, `Signal<T>`, `SignalExpr`), typed routes (`Route`, `MethodRoute`, `Endpoint`, `RouteParams`), and typed views (`Layout`, `View`, `Page`, `RequestKind`).

## Construction

Write the value. Do not fluent-chain methods that take `mut self` (or `&self`) and return `Self` to nibble on optional fields. That includes `with_*` helpers. Struct update (`Type { field: x, ..base }`) is the way to override defaults.

Constructors (`new`) are strictly code-free: they only assign fields. They may fill Datastar/HTML defaults that the wire format would omit anyway, and `#[derive(Element)]` may synthesize a code-free `new(<required>)` for structs with `()` or `#[default(...)]` fields. Constructors never do I/O, parse, allocate eagerly, or spawn tasks (`tokio::spawn` belongs at the `IntoResponse` terminal, never in `new`). Prefer a struct literal when every field is meaningful and there are no defaults.

Patches, events, intervals, and streams are plain lazy values, not builders or static factory bags:

```rust
// Default outer morph of these elements.
PatchElements::new(el)

// Target-typed inner patch (zero-allocation selector).
PatchElements {
    mode: PatchMode::Inner,
    ..PatchElements::at(SEARCH_RESULTS, Search::results(query))
}

// Element removal (honest object — no dummy `elements: ()`).
RemoveElements::new(TODO_ITEM.at(todo_id))

// Zero-allocation signal patches via `(SignalKey<T>, value)` tuples.
PatchSignals {
    only_if_missing: true,
    ..PatchSignals::new((SearchSignals::IS_LOADING, false))
}

// Event handler attribute with typed Event enum and modifiers.
On {
    prevent: true,
    ..On::new(Event::Submit, SearchUrl)
}

// Interval attribute (unified with On — holds action and implements Attrs).
OnInterval {
    leading: true,
    view_transition: true,
    ..OnInterval::new(Duration::from_secs(1), TickUrl)
}

// Lazy async SSE producer (spawns only at IntoResponse terminal).
AsyncSse::new(async |sink| {
    sink.send(PatchSignals::new((TickSignals::ACTIVE, true))).await?;
    Ok(())
})
```

Store Datastar defaults as values, not `Option` flags that mean "use the default": `mode` is `PatchMode` (default `Outer`), `trigger` is `LoadTrigger` (default `Init`), `view_transition` / `only_if_missing` / `leading` / `prevent` are `bool` (default `false`). `selector`, `namespace`, `debounce`, and `throttle` stay `Option` because absence is real. Avoid boolean blindness: prefer honest enums (`RequestKind::{Document, Datastar}`, `Event::Click`, `LoadTrigger::{Init, Visible}`) over raw `bool` or stringly-typed flags. `Display` omits default/absent fields from the wire format.

Prefer `#[el(html, doctype, ...)]` or `Document::new(html)` for HTML5 documents. Prefer `#[derive(Element)]` structs/enums for components (enforcing per-tag HTML5/SVG attributes, literal checks, void elements, boolean `bool` attrs, merged `class` tokens, typed `bluth::datastar::*` attrs, and explicit named-field roles) and `el::*` / `attr::*` for low-level building blocks or escape hatches.

Axum extractors stay destructurable structs (`Signal(SearchSignals { search_query, .. })`, `RouteParams(UserUrl { user_id, .. })`, `View { layout, kind }`). Those public fields are the point.

`#[derive(Route)]` stays a value type with public fields, `PATTERN`, optional `METHOD`, `Display`, `AttrValue`, and `FromRouteParts`, bound into Axum via `Endpoint::<R>::router(handler)` (never a `RouterExt` mixin trait).

## Elegant Objects & Rust

Follow Yegor Bugayenko's *Elegant Objects* principles alongside idiomatic Rust (`1.100.1+`):

- **Entities, never `-er` roles or verbs:** Name every type after a real domain entity (`ClassList` not `ClassWriter`, `SignalJson` not `SignalWriter`, `SseSink` not `SseSender`, `Deferred` not `Defer`, `SseTranscript` not `SseParser`, `FileContent` not `FileReader`). Name each impl `{Qualifier}{FullTrait}` (`BareLayout` for `Layout`, `DatabasePostRepository` for `PostRepository`), never abbreviating the trait. Name protocol concepts (`PatchElements`, `RemoveElements`, `OnInterval`), not vendor wrappers (`DatastarClient`).
- **Small single-responsibility objects over static factory bags:** Do not pile static factory methods (`spawn`, `watch`, `broadcast`, `click`, `submit`, `outer`, `inner`, `parse`) onto one class. Split distinct behaviors into small, composable, immutable structs (`SseStream`, `AsyncSse`, `WatchSse`, `BroadcastSse`; `PatchElements`, `RemoveElements`; `Equal`, `Empty`, `Assign`, `Not`).
- **Razor-thin traits + decorator objects:** Keep traits to 1–3 core methods (`Html` has only `write_html` and `size_hint`). Add formatting, allocation, and inspection behaviors via decorator structs (`Rendered`, `Pretty`, `AllocatedHtml`, `SignalJson`) instead of fattening traits with `to_*` helpers.
- **Queries are nouns, effects are verbs:** A method that returns a value (including a lazy response like `view.page(title, body)`) is a noun (`title()`, `path()`, `page(...)`, `patches()`). A method that performs a side effect is a verb returning `()` or `Result<()>` (`send(...).await`, `save()`). Never use mutator-sounding verbs (`set`, `with_*`) to construct values — use plain structs or tuples like `(SignalKey, value)`. Locals are one word matching the type, else extract.
- **Immutability & laziness:** Never mutate via `&mut self` on public domain objects. Fields are written at construction. `DerefMut` on a wrapper is mutation — construct a new value instead. `Cell` / `RefCell` only for caches or foreign mutable resources. Return lazy objects (`Html`, `Display`, `Iterator`, `Future`, `AsyncSse`, `Page`) and run work at a terminal (`to_string`, `collect`, `into_response`, `await`).
- **No `get_` / `set_`, no globals, no DI:** Public fields replace getters and setters. Pass whole objects. `Option` is allowed only where absence is real (missing selector, optional attribute, missing query param, missing signal in a request). Convert `Option` at the HTTP / serde boundary when the domain value is required. Domain literals live on the type that uses them, not a loose `pub const` module. Compose in `main` or a factory; no DI containers, setter injection, `static` / `lazy_static` / `once_cell` globals, or static loggers. Inject collaborators as fields.
- **No templates, no ORM, no pattern bloat:** Do not add Tera-style context bags, a second markup language in a file, or runtime interpolators. Extra behavior belongs on a type (`Html` / `Display` of a wrapper), not a new guest syntax. No ORM / ActiveRecord / DAO. Ban Singleton, Facade, Mediator, Visitor. No mixin / `*Ext` traits. Never `Any` / `TypeId` downcast or branch on a trait object's concrete type.
- **Fail fast, clean errors:** Fail immediately on broken invariants. One error type per crate. Never catch only to log; `?` until the outermost conversion. Attach `map_err` / `with_context` per origin; keep `?` scopes small. Do not put statements after `return` / `panic!` / `continue` / `break` inside `else` — un-indent them. One exit per method.
- **Modern Rust (`1.100.1+`) hygiene:** Use `!` for uninhabited/infallible types, `#[diagnostic::on_unimplemented]` on public traits, `#[diagnostic::do_not_recommend]` on tuple/blanket/internal impls, `std::fmt::from_fn` / `format_args!` for lazy formatting, `DropGuard` for cancellation cleanup, and `[lints.cargo] unused_dependencies = "warn"`.
- **Testing & fakes:** Ship fakes (trait impls) in the production crate when the crate owns the trait (e.g. `BareLayout` for `Layout`). Each test owns its literals and objects; no shared fixtures or helper builders. No logging in unit tests. Exercise the public API (`Html`, `Display`, extractors, struct fields, signal traits, `bluth::testing`). Do not reach into private items or use unsafe / reflection.
