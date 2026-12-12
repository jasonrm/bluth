use std::time::Duration;

use crate::attr::{class, kind};
use crate::datastar::{
    Action, ActionOptions, ActionRequest, Bind, Deferred, ErrorText, Event, Ignore, Init,
    InitialSignals, JsonSignals, KeyedTarget, LoadTrigger, On, OnIntersect, OnInterval,
    OnSignalPatch, OnSignalPatchFilter, PatchElements, PatchMode, PatchNamespace, PatchSignals,
    Peek, Redirect, RemoveElements, RequestCancellation, RetryStrategy, Selector, SetAll,
    SignalFilter, SseEvents, Target, ToggleAll, attr as ds_attr, bind, class_when, computed,
    indicator, init, ref_, show, signals, style as ds_style, text,
};
use crate::el::{div, form, input, span};
use crate::testing::SseTranscript;
use crate::{
    Assign, ComputedKey, Empty, Equal, GreaterThan, NotEmpty, RawExpr, Route, SignalEntry,
    SignalJson, SignalMap, Signals,
};

#[derive(Debug, Clone, Copy, Route)]
#[route(POST "/search")]
struct SearchRoute;

#[derive(Debug, Clone, Copy, Route)]
#[route(GET "/init")]
struct InitRoute;

#[derive(Debug, Clone, Copy, Route)]
#[route(GET "/tick")]
struct TickRoute;

#[derive(Debug, Clone, Copy, Route)]
#[route(GET "/stats")]
struct StatsRoute;

#[test]
fn signals_derive_keys_streaming_json_and_map_roundtrip() {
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

    assert_eq!(
        SignalJson(&initial).0.signal_map().expect("map").values["searchQuery"],
        serde_json::json!("rust")
    );
    let streamed = SignalJson(SearchSignals {
        search_query: "rust".into(),
        is_loading: false,
        page_number: 2,
    })
    .to_string();
    assert_eq!(
        streamed,
        r#"{"searchQuery":"rust","isLoading":false,"pageNum":2}"#
    );

    let map = initial.signal_map().expect("signal map");
    let restored = SearchSignals::from_signal_map(&map).expect("restore");
    assert_eq!(restored, initial);
}

#[test]
fn datastar_v1_attributes_expressions_and_targets() {
    #[derive(Default, Signals)]
    struct SearchSignals {
        search_query: String,
        is_loading: bool,
        error: String,
        count: i32,
    }

    const RESULTS: Target = Target::new("search-results");
    const ROW: KeyedTarget<u32> = KeyedTarget::new("row-");

    let ui = form(
        (
            signals(SearchSignals::default()),
            On {
                prevent: true,
                ..On::new(Event::Submit, SearchRoute)
            },
        ),
        (
            input((
                kind("text"),
                bind(SearchSignals::SEARCH_QUERY),
                indicator(SearchSignals::IS_LOADING),
                ref_("searchInput"),
                On {
                    debounce: Some(Duration::from_millis(200)),
                    ..On::new(
                        Event::Input,
                        ActionRequest::new(
                            SearchRoute,
                            ActionOptions {
                                open_when_hidden: true,
                                retry: Some(RetryStrategy::Error),
                                ..ActionOptions::default()
                            },
                        ),
                    )
                },
            )),
            span(
                (
                    show(!SearchSignals::IS_LOADING & NotEmpty(SearchSignals::SEARCH_QUERY)),
                    text(SearchSignals::SEARCH_QUERY),
                    class_when("hidden", !SearchSignals::IS_LOADING),
                    ds_attr("aria-busy", SearchSignals::IS_LOADING),
                    ds_style("opacity", RawExpr("$isLoading ? 0.5 : 1")),
                ),
                (),
            ),
            div(ErrorText(SearchSignals::ERROR), ()),
            div((RESULTS, class("results"), init(InitRoute)), ()),
            div(
                (
                    ROW.at(42),
                    On::new(Event::Click, Assign(SearchSignals::COUNT, 0)),
                ),
                (),
            ),
        ),
    );

    let html = ui.to_string();
    assert!(html.contains(
        r#"data-signals="{&quot;searchQuery&quot;:&quot;&quot;,&quot;isLoading&quot;:false,&quot;error&quot;:&quot;&quot;,&quot;count&quot;:0}""#
    ));
    assert!(html.contains(r#"data-on:submit__prevent="@post('/search')""#));
    assert!(html.contains(r#"data-bind="searchQuery""#));
    assert!(html.contains(r#"data-indicator="isLoading""#));
    assert!(html.contains(r#"data-ref="searchInput""#));
    assert!(html.contains(
        r#"data-on:input__debounce.200ms="@post('/search', {openWhenHidden: true, retry: 'error'})""#
    ));
    assert!(html.contains(r#"data-show="(!$isLoading &amp;&amp; $searchQuery.length &gt; 0)""#));
    assert!(html.contains(r#"data-text="$searchQuery""#));
    assert!(html.contains(r#"data-class:hidden="!$isLoading""#));
    assert!(html.contains(r#"data-attr:aria-busy="$isLoading""#));
    assert!(html.contains(r#"data-style:opacity="$isLoading ? 0.5 : 1""#));
    assert!(html.contains(r#"data-show="$error" data-text="$error""#));
    assert!(html.contains(r#"id="search-results""#));
    assert!(html.contains(r#"data-init="@get('/init')""#));
    assert!(html.contains(r#"id="row-42" data-on:click="$count = 0""#));
    assert_eq!(Equal(SearchSignals::COUNT, 5).to_string(), "$count === 5");
    assert_eq!(
        GreaterThan(SearchSignals::COUNT, 0).to_string(),
        "$count > 0"
    );
    assert_eq!(
        Empty(SearchSignals::SEARCH_QUERY).to_string(),
        "$searchQuery.length === 0"
    );
}

#[test]
fn on_interval_on_intersect_and_deferred_render_attributes() {
    let interval = OnInterval {
        leading: true,
        view_transition: true,
        ..OnInterval::new(Duration::from_secs(2), TickRoute)
    };
    assert_eq!(
        span(interval, "…").to_string(),
        r#"<span data-on-interval__duration.2s.leading__viewtransition="@get('/tick')">…</span>"#
    );

    let intersect = OnIntersect {
        once: true,
        half: true,
        ..OnIntersect::new(StatsRoute)
    };
    assert_eq!(
        div(intersect, ()).to_string(),
        r#"<div data-on-intersect__once__half="@get('/stats')"></div>"#
    );

    const STATS: Target<&'static str> = Target::new("stats");
    let lazy = Deferred {
        trigger: LoadTrigger::Visible,
        ..Deferred::new(STATS, StatsRoute, "Loading…")
    };
    assert_eq!(
        lazy.to_string(),
        r#"<div id="stats" data-on-intersect__once="@get('/stats')">Loading…</div>"#
    );
}

#[test]
fn patch_elements_remove_signals_redirect_and_transcript() {
    #[derive(Signals)]
    struct CounterSignals {
        count: i32,
        label: String,
    }

    const COUNT: Target<&'static str> = Target::new("count");
    const ROW: KeyedTarget<u32> = KeyedTarget::new("row-");

    let elements = PatchElements {
        mode: PatchMode::Inner,
        namespace: Some(PatchNamespace::Svg),
        ..PatchElements::at(COUNT, "1 < 2")
    };
    let remove = RemoveElements::new(ROW.at(9));
    let signals = PatchSignals {
        only_if_missing: true,
        ..PatchSignals::new(((CounterSignals::COUNT, 1), (CounterSignals::LABEL, "ok")))
    };
    let redirect = Redirect(StatsRoute);

    let combined = SseEvents((signals, elements, remove, redirect)).to_string();
    let transcript: SseTranscript = combined.parse().expect("parse transcript");

    assert_eq!(transcript.signal(CounterSignals::COUNT).expect("count"), 1);
    assert_eq!(
        transcript.signal(CounterSignals::LABEL).expect("label"),
        "ok"
    );
    assert!(transcript.signal_patches()[0].only_if_missing);

    let patches = transcript.patches();
    assert_eq!(patches.len(), 3);
    assert_eq!(patches[0].selector.as_deref(), Some("#count"));
    assert_eq!(patches[0].mode, PatchMode::Inner);
    assert_eq!(patches[0].namespace, Some(PatchNamespace::Svg));
    assert_eq!(patches[0].elements, "1 &lt; 2");

    assert_eq!(patches[1].selector.as_deref(), Some("#row-9"));
    assert_eq!(patches[1].mode, PatchMode::Remove);

    assert_eq!(patches[2].selector.as_deref(), Some("body"));
    assert_eq!(patches[2].mode, PatchMode::Append);
    assert!(patches[2].elements.contains(r#"window.location = "/stats";"#));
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
fn signal_map_merges_typed_entries_and_action_display() {
    #[derive(Signals)]
    struct UserSignals {
        user_name: String,
        #[signal(name = "pageNum")]
        page_number: i32,
    }

    let map = SignalMap::from_entries(vec![
        SignalEntry::new(UserSignals::USER_NAME, "john".into()).expect("name"),
        UserSignals::PAGE_NUMBER.entry(3).expect("page"),
    ]);

    assert_eq!(map.signal(UserSignals::USER_NAME).expect("read"), "john");
    assert_eq!(map.signal(UserSignals::PAGE_NUMBER).expect("read"), 3);
    assert_eq!(Action::Get("/x").to_string(), "@get('/x')");
    assert_eq!(Action::Query("/search").to_string(), "@query('/search')");
}

#[test]
fn query_signal_map_decodes_form_plus_spaces_and_absent_optional_signals() {
    #[derive(Debug, PartialEq, Signals)]
    struct QuerySignals {
        hook_name: String,
        error: Option<String>,
    }

    let map = SignalMap::from_query("datastar=%7B%22hookName%22%3A%22Order+Events%2B1%22%7D")
        .expect("query map");
    let decoded = QuerySignals::from_signal_map(&map).expect("decode signals");
    assert_eq!(
        decoded,
        QuerySignals {
            hook_name: "Order Events+1".to_owned(),
            error: None,
        }
    );
}

#[test]
fn datastar_v1_0_5_attributes_actions_modifiers_and_view_transition_selector() {
    #[derive(Default, Signals)]
    struct DemoSignals {
        count: i32,
        is_checked: bool,
    }

    const DOUBLED_COUNT: ComputedKey<i32> = ComputedKey::new("doubledCount");

    let filter = SignalFilter {
        include: Some("^count$"),
        exclude: Some("^_"),
    };

    let node = div(
        (
            InitialSignals {
                only_if_missing: true,
                ..InitialSignals::new(DemoSignals::default())
            },
            computed(DOUBLED_COUNT, RawExpr("$count * 2")),
            JsonSignals {
                filter,
                terse: true,
            },
            OnSignalPatchFilter::new(filter),
            OnSignalPatch {
                debounce: Some(Duration::from_millis(150)),
                debounce_notrailing: true,
                ..OnSignalPatch::new(RawExpr("console.log(patch)"))
            },
            Init {
                delay: Some(Duration::from_millis(250)),
                view_transition: true,
                ..Init::new(Assign(DemoSignals::COUNT, 1))
            },
            Ignore {
                self_only: true,
                ..Ignore::new()
            },
            On {
                throttle: Some(Duration::from_secs(1)),
                throttle_trailing: true,
                ..On::new(Event::DatastarFetch, RawExpr("console.log(evt.detail)"))
            },
            OnIntersect {
                exit: true,
                threshold: Some(25),
                ..OnIntersect::new(SetAll {
                    value: 0,
                    filter: SignalFilter {
                        include: Some("^count$"),
                        exclude: None,
                    },
                })
            },
            On::new(
                Event::Click,
                ToggleAll {
                    filter: SignalFilter {
                        include: Some("^isChecked$"),
                        exclude: None,
                    },
                },
            ),
            Bind {
                prop: Some("checked"),
                event: Some("change"),
                ..Bind::new(DemoSignals::IS_CHECKED)
            },
            text(Peek(DOUBLED_COUNT)),
        ),
        (),
    )
    .to_string();

    assert!(node.contains(r#"data-signals__ifmissing="{&quot;count&quot;:0,&quot;isChecked&quot;:false}""#));
    assert!(node.contains(r#"data-computed:doubled-count="$count * 2""#));
    assert!(node.contains(r#"data-json-signals__terse="{include: /^count$/, exclude: /^_/}""#));
    assert!(node.contains(r#"data-on-signal-patch-filter="{include: /^count$/, exclude: /^_/}""#));
    assert!(node.contains(r#"data-on-signal-patch__debounce.150ms.notrailing="console.log(patch)""#));
    assert!(node.contains(r#"data-init__delay.250ms__viewtransition="$count = 1""#));
    assert!(node.contains("data-ignore__self"));
    assert!(node.contains(r#"data-on:datastar-fetch__throttle.1s.trailing="console.log(evt.detail)""#));
    assert!(node.contains(r#"data-on-intersect__exit__threshold.25="@setAll(0, {include: /^count$/})""#));
    assert!(node.contains(r#"data-on:click="@toggleAll({include: /^isChecked$/})""#));
    assert!(node.contains("data-bind:is-checked__prop.checked__event.change"));
    assert!(node.contains(r#"data-text="@peek(() =&gt; $doubledCount)""#));

    let req = ActionRequest::new(
        SearchRoute,
        ActionOptions {
            filter_signals: filter,
            request_cancellation: RequestCancellation::Cleanup,
            ..ActionOptions::default()
        },
    );
    assert_eq!(
        req.to_string(),
        "@post('/search', {filterSignals: {include: /^count$/, exclude: /^_/}, requestCancellation: 'cleanup'})"
    );

    let patch = PatchElements {
        selector: Some(Selector::id("card")),
        view_transition: true,
        view_transition_selector: Some(Selector::id("shell")),
        ..PatchElements::new(span((), "ok"))
    };
    let transcript: SseTranscript = patch.to_string().parse().expect("parse");
    let parsed = transcript.patches()[0];
    assert!(parsed.view_transition);
    assert_eq!(parsed.view_transition_selector.as_deref(), Some("#shell"));
}

#[test]
fn named_expr_attrs_toggle_classes_when_dynamic_signal_and_deferred() {
    use crate::datastar::{
        AttrExpr, ClassWhen, ClassesWhen, Show, StyleExpr, TextExpr, classes_when, effect,
    };
    use crate::{DynamicSignal, Toggle};

    #[derive(Signals)]
    struct PanelSignals {
        open: bool,
        label: String,
    }

    const PANEL: Target = Target::new("panel");

    let toggle = Toggle(PanelSignals::OPEN);
    assert_eq!(toggle.to_string(), "$open = !$open");

    let show_attr: Show<_> = show(PanelSignals::OPEN);
    let text_attr: TextExpr<_> = text(PanelSignals::LABEL);
    let class_attr: ClassWhen<_> = class_when("active", PanelSignals::OPEN);
    let classes_attr: ClassesWhen<_, _> =
        classes_when("bg-zinc-800 text-zinc-50 border-zinc-500", PanelSignals::OPEN);
    let dyn_attr: AttrExpr<_> = ds_attr("aria-expanded", PanelSignals::OPEN);
    let style_attr: StyleExpr<_> = ds_style("opacity", RawExpr("$open ? 1 : 0"));
    let eff = effect(RawExpr("console.log($open)"));

    let rendered = div(
        (
            show_attr,
            text_attr,
            class_attr,
            classes_attr,
            dyn_attr,
            style_attr,
            eff,
            On::new(Event::Click, toggle),
            Init::new(ActionRequest::persistent(InitRoute)),
        ),
        (),
    )
    .to_string();

    assert!(rendered.contains(r#"data-show="$open""#));
    assert!(rendered.contains(r#"data-text="$label""#));
    assert!(rendered.contains(r#"data-class:active="$open""#));
    assert!(rendered.contains(r#"data-class="{'bg-zinc-800 text-zinc-50 border-zinc-500': $open}""#));
    assert!(rendered.contains(r#"data-attr:aria-expanded="$open""#));
    assert!(rendered.contains(r#"data-style:opacity="$open ? 1 : 0""#));
    assert!(rendered.contains(r#"data-effect="console.log($open)""#));
    assert!(rendered.contains(r#"data-on:click="$open = !$open""#));
    assert!(rendered.contains(r#"data-init="@get('/init', {requestCancellation: 'disabled'})""#));

    let dynamic = PatchSignals::new((
        DynamicSignal::new("prompt", "cyberpunk skyline"),
        DynamicSignal::new(String::from("count"), 3),
    ));
    let transcript: SseTranscript = dynamic.to_string().parse().expect("parse dynamic");
    let map = &transcript.signal_patches()[0].signals;
    assert_eq!(map.str("prompt"), Some("cyberpunk skyline"));
    assert_eq!(map.optional::<i32>("count").expect("count"), Some(3));
    assert_eq!(map.optional::<i32>("missing").expect("missing"), None);

    let slot = Deferred {
        class: "flex flex-col gap-2",
        hidden: true,
        ..Deferred::new(PANEL, ActionRequest::persistent(InitRoute), "Loading")
    };
    assert_eq!(
        slot.to_string(),
        r#"<div id="panel" class="flex flex-col gap-2" hidden data-init="@get('/init', {requestCancellation: 'disabled'})">Loading</div>"#
    );
}

#[test]
fn datastar_nonce_and_sse_comment_render_cleanly() {
    use crate::Element;
    use crate::datastar::{SseComment, nonce};

    #[derive(Element)]
    #[el(html, doctype, lang = "en", nonce(csp_nonce))]
    struct NoncedDoc {
        #[data]
        csp_nonce: &'static str,
        #[el(head)]
        #[el(script, nonce = csp_nonce)]
        inline_script: &'static str,
    }

    let html = NoncedDoc {
        csp_nonce: "r4nd0m",
        inline_script: "",
    }
    .to_string();
    assert_eq!(
        html,
        r#"<!doctype html><html lang="en" data-nonce="r4nd0m"><head><script nonce="r4nd0m"></script></head></html>"#
    );

    assert_eq!(div(nonce(Option::<&str>::None), ()).to_string(), "<div></div>");
    assert_eq!(SseComment("keepalive").to_string(), ": keepalive\n\n");
    assert_eq!(SseComment("line1\nline2").to_string(), ": line1\n: line2\n\n");
}
