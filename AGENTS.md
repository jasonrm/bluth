# AGENTS.md

Bluth is typed HTML, not a template engine. Markup is plain Rust struct and enum components (`#[derive(Element)]`) built on typed `Html`/`Attrs` values (`El`, `VoidEl`, `el::*`, `attr::*`), automatically escaped and rendered directly to `fmt::Formatter`. There are no template files, no JSX/HTML proc-macro DSL, and no string-interpolation DSL or runtime fill-in against a context map.

That is the opposite of Tera, Handlebars, Askama, and similar crates, where a separate document is written in another syntax and later interpolated. Do not add those. Do not call this crate a template engine.

Struct/enum components (`#[derive(Element)]`), typed `Html`/`Attrs` values, and `#[derive(Signals)]` are the product. Public fields are the composition API: components are ordinary structs/enums with explicit field roles (`#[element]`, `#[element(tag)]`, `#[attr]`, `#[attr(name)]`, `#[data]`), while `el::*`/`attr::*` remain the building blocks and escape hatch — never fluent builders or bags of setters. Adding getters to hide those fields is worse than leaving them public.

Keep new APIs in that shape: compose components as values with compile-time HTML5/void/bool/class/Datastar contracts, return typed Datastar/SSE patches (`PatchElements`, `PatchSignals`, `SseEvents`, `SseStream`) and typed signals (`SignalKey`, `Signals`, `Signal<T>`).

## Construction

Write the value. Do not fluent-chain methods that take `mut self` (or `&self`) and return `Self` to nibble on optional fields. That includes `with_*` helpers. Struct update (`Type { field: x, ..base }`) is the way to override defaults.

`new` only assigns fields. It may fill Datastar/HTML defaults that the wire format would omit anyway. It does no I/O, parse, or other work. Prefer a struct literal when every field is meaningful and there are no defaults.

Patches, events, and intervals are plain values, not builders:

```rust
// Default outer morph of these elements.
PatchElements::new(el)

// Addressed inner patch.
PatchElements {
    selector: Some(TICKER_TEXT.selector()),
    mode: PatchMode::Inner,
    ..PatchElements::new(el)
}

// Signals.
PatchSignals {
    only_if_missing: true,
    ..PatchSignals::from_entries(vec![entry])
}

// Event handler attribute with modifiers.
On {
    prevent: true,
    ..On::new("submit", Action::Post(SearchUrl))
}

// Interval attribute.
OnInterval {
    duration: Duration::from_secs(1),
    leading: true,
    view_transition: true,
}
```

Store Datastar defaults as values, not `Option` flags that mean "use the default": `mode` is `PatchMode` (default `Outer`), `view_transition` / `only_if_missing` / `leading` / `prevent` are `bool` (default `false`). `selector`, `namespace`, `debounce`, and `throttle` stay `Option` because absence is real. `Display` omits default/absent fields from the wire format.

`Document::new(html)` fills `<!doctype html>`. A struct literal can still set a different doctype. Prefer `#[derive(Element)]` structs/enums for components (enforcing HTML5 tags, void elements, boolean `bool` attrs, merged `class` tokens, typed `bluth::datastar::*` attrs, and explicit field roles) and `el::*` / `attr::*` for low-level building blocks or escape hatches.

Axum extractors stay destructurable tuple structs (`Signal(SearchSignals { search_query, .. })`). That public field is the point.

`define_url!` stays a value type with public fields, `PATTERN`, `Display`, and `path()`. Do not turn it into a builder.

## Rust

Name types after entities, not roles or `-er` (`FileContent` not `FileReader`). Name each impl `{Qualifier}{FullTrait}` (`DatabasePostRepository` for `PostRepository`), never abbreviating the trait. Name the protocol concept (`PatchElements`, `OnInterval`), not a vendor wrapper (`DatastarClient`). Queries are nouns (`title()`), effects are verbs returning `()` or `Result<()>` (`save()`). Locals are one word matching the type, else extract.

A concrete struct is a thing in the domain (an element, a patch, a signal, a request), not an orchestrator. I/O lives on a skinny resource that holds a handle; parse and deserialize outside it. Prefer concrete types over extra generics. Wrap a collection when the collection has behavior (`Library` not `Vec<Book>`); a `Vec` or tuple of child elements is fine.

Never mutate via `&mut self`. Fields are written at construction. `DerefMut` on a wrapper is mutation — construct a new value instead. `Cell` / `RefCell` only for caches or foreign mutable resources. Return lazy objects (`Html`, `Display`, `Iterator`, `Future`) and run work at a terminal (`to_string`, `collect`, `await`).

No `get_` / `set_`. Public fields replace both. Pass whole objects. `Option` is allowed where absence is real (missing selector, optional attribute, missing signal in a request). Convert `Option` at the HTTP / serde boundary when the domain value is required. Every public method except `fn new(...) -> Self` takes `&self` or `self`. Domain literals live on the type that uses them, not a loose `pub const` module.

Compose in `main` or a factory. No DI containers, setter injection, or `static` / `lazy_static` / `once_cell` globals. Inject collaborators as fields. Do not add a static logger.

Do not add Tera-style context bags, a second markup language in a file, or runtime interpolators. Extra behavior belongs on a type (`Html` / `Display` of a wrapper), not a new guest syntax.

No ORM / ActiveRecord / DAO. Ban Singleton, Facade, Mediator, Visitor. No mixin traits. Never `Any` / `TypeId` downcast or branch on a trait object's concrete type.

Fail immediately on broken invariants. One error type per crate. Never catch only to log; `?` until the outermost conversion. Attach `map_err` / `with_context` per origin; keep `?` scopes small. Do not put statements after `return` / `panic!` / `continue` / `break` inside `else` — un-indent them. One exit per method.

Ship fakes (trait impls) in the production crate when the crate owns the trait. Each test owns its literals and objects; no shared fixtures or helper builders. No logging in unit tests. Exercise the public API (`Html`, `Display`, extractors, struct fields, signal traits). Do not reach into private items or use unsafe / reflection.
