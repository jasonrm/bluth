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
        heading: "Datastar Attributes",
        table: ApiTable {
            head: ApiTableHead {
                col1: "Attribute",
                col2: "Bluth API",
                col3: "Modifiers",
            },
            rows: vec![
                row("data-signals", "#[attr(signals)], InitialSignals, ds::signals, ds::signal_map", "only_if_missing (__ifmissing)"),
                row("data-bind", "Bind, ds::bind(key)", "prop, event, case (auto kebab-case when keyed)"),
                row("data-computed", "Computed, ds::computed(ComputedKey, expr)", "read-only ComputedKey<T> (auto kebab-case)"),
                row("data-text", "TextExpr, ds::text(expr)", "SignalExpr -> textContent"),
                row("data-show", "Show, ds::show(expr)", "SignalExpr -> display"),
                row("data-class", "ClassWhen, ClassesWhen, ds::class_when, ds::classes_when", "single class or multi-class object syntax"),
                row("data-attr", "AttrExpr, ds::attr(name, expr)", "HTML/ARIA attr"),
                row("data-style", "StyleExpr, ds::style(prop, expr)", "inline CSS property"),
                row("data-ref", "ds::ref_(name)", "$name DOM ref"),
                row("data-indicator", "ds::indicator(key)", "must sit on action element (evt.detail.el === el)"),
                row("data-init", "Init, ds::init(action)", "delay, view_transition"),
                row("data-on", "On::new(Event, action)", "prevent, stop, once, outside, window, document, capture, passive, case, delay, debounce (.leading/.notrailing), throttle (.noleading/.trailing), view_transition; Event::DatastarFetch, Event::Custom"),
                row("data-on-interval", "OnInterval::new(duration, action)", "leading, view_transition"),
                row("data-on-intersect", "OnIntersect::new(action)", "once, exit, half, full, threshold, delay, debounce, throttle, view_transition"),
                row("data-on-signal-patch", "OnSignalPatch::new(action)", "delay, debounce, throttle (`patch` payload)"),
                row("data-on-signal-patch-filter", "OnSignalPatchFilter::new(SignalFilter)", "include / exclude regex"),
                row("data-effect", "ds::effect(expr)", "reactive side effect"),
                row("data-json-signals", "JsonSignals", "terse, SignalFilter include / exclude"),
                row("data-ignore", "Ignore, ds::ignore(bool)", "self_only (__self)"),
                row("data-ignore-morph", "ds::ignore_morph(bool)", "skip subtree on morph"),
                row("data-preserve-attr", "ds::preserve_attr(names)", "space-separated attrs (e.g. `open`)"),
            ],
        },
    }
}

pub fn actions_and_expressions_section() -> ApiTableSection {
    ApiTableSection {
        id: "actions",
        heading: "Actions & Signal Expressions",
        table: ApiTable {
            head: ApiTableHead {
                col1: "Category",
                col2: "Bluth API",
                col3: "Output / Options",
            },
            rows: vec![
                row("Backend actions", "#[derive(Route)], Action::{Get, Post, Put, Patch, Query, Delete}", "@get / @post / @put / @patch / @query / @delete"),
                row("Action options", "ActionRequest::new(route, ActionOptions { .. }), ActionRequest::persistent(route)", "content_type, filter_signals, open_when_hidden, request_cancellation (Auto/Cleanup/Disabled), retry (Auto/Error/Always/Never), retry_interval, retry_max_count"),
                row("Frontend actions", "Peek(expr), SetAll { value, filter }, ToggleAll { filter }", "@peek(() => ...), @setAll(...), @toggleAll(...)"),
                row("Signal expressions", "SignalKey, ComputedKey, !key, Not, And (&), Or (|), Equal, NotEqual, GreaterThan, LessThan, Empty, NotEmpty, Assign, Toggle, RawExpr", "SignalExpr"),
                row("Validation", "ErrorText(SignalKey<String>)", "data-show=\"$k\" data-text=\"$k\" (clear with \"\", not null)"),
            ],
        },
    }
}

pub fn sse_and_streaming_section() -> ApiTableSection {
    ApiTableSection {
        id: "sse",
        heading: "SSE Events, Targets & Streaming",
        table: ApiTable {
            head: ApiTableHead {
                col1: "Primitive",
                col2: "Bluth API",
                col3: "Options",
            },
            rows: vec![
                row("Element patching", "PatchElements::new(el), PatchElements::at(target, el)", "PatchMode::{Outer, Inner, Replace, Prepend, Append, Before, After, Remove}, PatchNamespace::{Svg, MathML}, view_transition, view_transition_selector"),
                row("Element removal", "RemoveElements::new(selector)", "mode remove, view_transition, view_transition_selector"),
                row("Signal patching", "PatchSignals::new((Key, val)), DynamicSignal::new(name, val)", "tuples, DynamicSignal, SignalJson, SignalMap; only_if_missing"),
                row("Redirect", "Redirect(route)", "navigation script"),
                row("Typed targets", "Target<C>, KeyedTarget<K, C>, Deferred", "id=\"...\" / #id; LoadTrigger::{Init, Visible}, class, hidden"),
                row("Batch & streaming", "SseEvents((a, b)), SseStream, AsyncSse, WatchSse, BroadcastSse", "tuples, Stream, mpsc/watch/broadcast"),
            ],
        },
    }
}

pub fn core_and_testing_section() -> ApiTableSection {
    ApiTableSection {
        id: "core",
        heading: "Bluth Core, Axum & Testing",
        table: ApiTable {
            head: ApiTableHead {
                col1: "Area",
                col2: "Bluth API",
                col3: "Details",
            },
            rows: vec![
                row("Markup & macros", "#[derive(Element)], Html, Attrs, el::*, attr::*, Document", "HTML5/SVG contracts, #[default(...)], #[data], when(...) compound classes, #[class(true = ..., false = ...)], Raw(...)"),
                row("Variant styles", "#[derive(ClassTokens)], ClassTokens, Classes, ClassNames", "CVA-style variant enums & composable style structs, compound when(...), per-field defaults"),
                row("Combinators", "(), !, tuples, Option<T>, Either<L, R>, each, each_iter, MapOr, fmt::from_fn, Text", "zero-allocation Html"),
                row("Decorators", "Rendered(html), Pretty(html), AllocatedHtml::new(html, alloc)", "formatting & custom allocator"),
                row("Routing & Axum", "#[derive(Route)], Endpoint::<R>::router, RouteParams<R>, Signal<S>, SignalMap", "path & #[query] params, JSON/query signals"),
                row("Layouts & views", "Layout, BareLayout, View<L>, Page<L, B>, RequestKind::{Document, Datastar}", "Document GET vs Datastar SSE"),
                row("Testing", "bluth::testing::{SseTranscript, SseBody, Pretty, DatastarGet, DatastarGetSignals, DatastarPost}", "SSE parsing, live stream reading & test requests"),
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
