use bluth::Element;

#[derive(Element)]
#[el(tr, class = "border-t border-gray-800")]
pub struct ApiRow {
    #[el(td, class = "py-2 pr-3 font-mono text-xs text-green-300 align-top whitespace-nowrap")]
    pub item: &'static str,
    #[el(td, class = "py-2 pr-3 font-mono text-xs text-cyan-300 align-top")]
    pub bluth_api: &'static str,
    #[el(td, class = "py-2 text-xs text-gray-300 align-top")]
    pub notes: &'static str,
}

#[derive(Element)]
#[el(section, class = "mb-10 space-y-3")]
pub struct ApiTableSection {
    #[attr(id)]
    pub id: &'static str,
    #[el(h2, class = "text-2xl font-semibold text-white")]
    pub heading: &'static str,
    #[el(p, class = "text-sm text-gray-400")]
    pub intro: &'static str,
    #[el(div, class = "overflow-x-auto rounded-lg border border-gray-800 bg-gray-900 px-4 py-1")]
    #[el(table, class = "w-full text-left")]
    pub table: ApiTable,
}

#[derive(Element)]
pub struct ApiTable {
    #[el(thead, class = "text-xs uppercase tracking-wide text-gray-500")]
    #[el(tr)]
    pub head: ApiTableHead,
    #[el(tbody)]
    pub rows: Vec<ApiRow>,
}

#[derive(Element)]
pub struct ApiTableHead {
    #[el(th, class = "py-2 pr-3")]
    pub col1: &'static str,
    #[el(th, class = "py-2 pr-3")]
    pub col2: &'static str,
    #[el(th, class = "py-2")]
    pub col3: &'static str,
}

fn row(item: &'static str, bluth_api: &'static str, notes: &'static str) -> ApiRow {
    ApiRow {
        item,
        bluth_api,
        notes,
    }
}

pub fn datastar_attributes_section() -> ApiTableSection {
    ApiTableSection {
        id: "attributes",
        heading: "Datastar Attributes (All 21 Core)",
        intro: "Every open-source Datastar core attribute mapped to its typed Bluth API. Attribute-name keys auto-convert camelCase to kebab-case for HTML5 compliance. (Commercial Datastar Pro plugins are outside the open-source bundle.)",
        table: ApiTable {
            head: ApiTableHead {
                col1: "Attribute",
                col2: "Bluth API",
                col3: "Modifiers & Notes",
            },
            rows: vec![
                row("data-signals", "#[attr(signals)], InitialSignals, ds::signals, ds::signal_map", "only_if_missing (__ifmissing); streaming JSON without intermediate String"),
                row("data-bind", "Bind, ds::bind(key)", "prop (__prop), event (__event), case (__case); auto kebab-case when keyed"),
                row("data-computed", "Computed, ds::computed(ComputedKey, expr)", "Typed read-only ComputedKey<T>; auto kebab-case attribute name"),
                row("data-text", "ds::text(expr)", "Sets element textContent from any SignalExpr"),
                row("data-show", "ds::show(expr)", "Toggles display based on SignalExpr truthiness"),
                row("data-class", "ds::class_when(name, expr)", "Conditionally toggles a single CSS class (avoid `/` in HTML attr names)"),
                row("data-attr", "ds::attr(name, expr)", "Binds an HTML/ARIA attribute; use String(...) for ARIA \"true\"/\"false\""),
                row("data-style", "ds::style(prop, expr)", "Binds an inline CSS property dynamically"),
                row("data-ref", "ds::ref_(name)", "Exposes DOM element reference as $name"),
                row("data-indicator", "ds::indicator(key)", "Must sit on the exact element triggering the backend action (evt.detail.el === el)"),
                row("data-init", "Init, ds::init(action)", "delay (__delay), view_transition (__viewtransition)"),
                row("data-on", "On::new(Event, action)", "prevent, stop, once, outside, window, document, capture, passive, case, delay, debounce (.leading/.notrailing), throttle (.noleading/.trailing), view_transition; Event::DatastarFetch & Event::Custom"),
                row("data-on-interval", "OnInterval::new(duration, action)", "leading (.leading), view_transition (__viewtransition)"),
                row("data-on-intersect", "OnIntersect::new(action)", "once, exit, half, full, threshold, delay, debounce, throttle, view_transition"),
                row("data-on-signal-patch", "OnSignalPatch::new(action)", "delay, debounce, throttle; exposes `patch` payload"),
                row("data-on-signal-patch-filter", "OnSignalPatchFilter::new(SignalFilter)", "Regex include / exclude filter for data-on-signal-patch"),
                row("data-effect", "ds::effect(expr)", "Runs reactive side effects whenever referenced signals change"),
                row("data-json-signals", "JsonSignals", "terse (__terse) and SignalFilter include / exclude"),
                row("data-ignore", "Ignore, ds::ignore(bool)", "self_only (__self) skips element while keeping children reactive"),
                row("data-ignore-morph", "ds::ignore_morph(bool)", "Preserves an entire DOM subtree untouched across outer morphs"),
                row("data-preserve-attr", "ds::preserve_attr(names)", "Preserves space-separated client attributes (e.g. `open`) across morphs"),
            ],
        },
    }
}

pub fn actions_and_expressions_section() -> ApiTableSection {
    ApiTableSection {
        id: "actions",
        heading: "Actions, Options & Typed Signal Expressions",
        intro: "Method-typed routes select @get/@post/@put/@patch/@delete automatically; SignalExpr combinators keep client expressions refactor-safe.",
        table: ApiTable {
            head: ApiTableHead {
                col1: "Category",
                col2: "Bluth API",
                col3: "Behavior",
            },
            rows: vec![
                row("Backend actions", "#[derive(Route)], Action::{Get, Post, Put, Patch, Query, Delete}", "Generates @get/@post/@put/@patch/@query/@delete('/...')"),
                row("Action options", "ActionRequest::new(route, ActionOptions { .. })", "content_type, filter_signals, open_when_hidden, request_cancellation (Auto/Cleanup/Disabled), retry (Auto/Error/Always/Never), retry_interval, retry_max_count"),
                row("Frontend actions", "Peek(expr), SetAll { value, filter }, ToggleAll { filter }", "Generates @peek(() => ...), @setAll(...), @toggleAll(...)"),
                row("Signal expressions", "SignalKey, ComputedKey, !key, Not, And (&), Or (|), Equal, NotEqual, GreaterThan, LessThan, Empty, NotEmpty, Assign, RawExpr", "Composable zero-allocation SignalExpr types"),
                row("Validation helper", "ErrorText(SignalKey<String>)", "Emits data-show=\"$k\" data-text=\"$k\"; clear with \"\" (never null, which deletes signals in RFC 7396)"),
            ],
        },
    }
}

pub fn sse_and_streaming_section() -> ApiTableSection {
    ApiTableSection {
        id: "sse",
        heading: "SSE Events, Targets & Streaming",
        intro: "Lazy SSE values implement SseEvent and Axum IntoResponse; async producers spawn tasks only at the IntoResponse terminal.",
        table: ApiTable {
            head: ApiTableHead {
                col1: "Primitive",
                col2: "Bluth API",
                col3: "Notes",
            },
            rows: vec![
                row("Element patching", "PatchElements::new(el), PatchElements::at(target, el)", "PatchMode::{Outer, Inner, Replace, Prepend, Append, Before, After, Remove}, PatchNamespace::{Svg, MathML}, view_transition, view_transition_selector"),
                row("Element removal", "RemoveElements::new(selector)", "Emits mode remove with optional view_transition & view_transition_selector"),
                row("Signal patching", "PatchSignals::new((Key, val))", "Zero-alloc tuples, SignalJson, or SignalMap; supports only_if_missing"),
                row("Redirect", "Redirect(route)", "Appends self-removing navigation script via SSE"),
                row("Typed targets", "Target<C>, KeyedTarget<K, C>, Deferred", "Render id=\"...\" via Attrs and #id selectors; Deferred supports LoadTrigger::{Init, Visible}"),
                row("Batch & streaming", "SseEvents((a, b)), SseStream, AsyncSse, WatchSse, BroadcastSse", "Multi-event tuples, futures Stream, tokio mpsc/watch/broadcast with DropGuard cancellation"),
            ],
        },
    }
}

pub fn core_and_testing_section() -> ApiTableSection {
    ApiTableSection {
        id: "core",
        heading: "Bluth Core, Axum Integration & Testing",
        intro: "Plain Rust structs/enums, Axum extractors, document/partial view switching, and in-process SSE/HTML testing utilities.",
        table: ApiTable {
            head: ApiTableHead {
                col1: "Area",
                col2: "Bluth API",
                col3: "Notes",
            },
            rows: vec![
                row("Markup & macros", "#[derive(Element)], Html, Attrs, el::*, attr::*, Document", "Per-tag HTML5/SVG contracts, stackable wrappers, #[default(...)], #[data], ClassTokens, auto-escaping + Raw(...)"),
                row("Combinators", "(), !, tuples, Option<T>, Either<L, R>, each, each_iter, MapOr, fmt::from_fn, Text", "Zero-allocation rendering straight to fmt::Formatter"),
                row("Decorators", "Rendered(html), Pretty(html), AllocatedHtml::new(html, alloc)", "Formatting, pretty-printing, and custom allocator rendering without fattening Html"),
                row("Routing & Axum", "#[derive(Route)], Endpoint::<R>::router, RouteParams<R>, Signal<S>, SignalMap", "Type-safe path & #[query] params (+ space decoding) and Datastar JSON/query signal extraction"),
                row("Layouts & views", "Layout, BareLayout, View<L>, Page<L, B>, RequestKind::{Document, Datastar}", "Full <!doctype html> on document GET; <title> replace + target morph on Datastar-Request: true"),
                row("Testing", "bluth::testing::{SseTranscript, Pretty, DatastarGet, DatastarGetSignals, DatastarPost}", "Parse SSE responses, assert typed signal/element patches, and build Datastar test requests"),
            ],
        },
    }
}

#[derive(Element)]
pub struct ReferenceTables {
    #[el]
    pub attributes: ApiTableSection,
    #[el]
    pub actions: ApiTableSection,
    #[el]
    pub sse: ApiTableSection,
    #[el]
    pub core: ApiTableSection,
}

impl ReferenceTables {
    pub fn build() -> Self {
        Self {
            attributes: datastar_attributes_section(),
            actions: actions_and_expressions_section(),
            sse: sse_and_streaming_section(),
            core: core_and_testing_section(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_reference_tables_cover_all_core_areas() {
        let html = ReferenceTables::build().to_string();
        assert!(html.contains(r#"id="attributes""#));
        assert!(html.contains("data-preserve-attr"));
        assert!(html.contains("ComputedKey"));
        assert!(html.contains("ErrorText(SignalKey&lt;String&gt;)"));
        assert!(html.contains("BroadcastSse"));
        assert!(html.contains("PatchNamespace::{Svg, MathML}"));
        assert!(html.contains("AllocatedHtml::new"));
        assert!(html.contains("SseTranscript"));
    }
}
