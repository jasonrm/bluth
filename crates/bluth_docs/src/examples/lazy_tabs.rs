use std::time::Duration;

use axum::response::IntoResponse;
use bluth::datastar::{
    Deferred, Event, Init, LoadTrigger, On, PatchElements, PatchMode, PatchSignals, SseEvent,
    SseEvents, Target, attr as ds_attr, class_when, indicator, show, text,
};
use bluth::{Assign, Element, Equal, Route, RouteParams, Signals, View};

use crate::layout::AppLayout;

use super::ExamplePage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/lazy-tabs")]
pub struct LazyTabsPageUrl;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/lazy-tabs/panel/{tab}")]
pub struct CrateTabPanelUrl {
    pub tab: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/lazy-tabs/release-notes")]
pub struct ReleaseNotesUrl;

pub const TAB_PANEL: Target<CrateTabPanel> = Target::new("ex-crate-tab-panel");
pub const RELEASE_NOTES: Target<ReleaseNotesCard> = Target::new("ex-release-notes");

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Signals)]
pub struct CrateTabsSignals {
    pub crate_tab: u8,
    pub crate_loading: bool,
    pub crate_booted: bool,
}

#[derive(Element)]
#[el(div, class = "space-y-4")]
pub struct CrateTabPanel {
    #[el(h3, class = "text-base font-semibold text-white")]
    pub heading: &'static str,
    #[el(p, class = "text-sm text-gray-300 leading-relaxed")]
    pub body: &'static str,
    #[el(ul, class = "list-disc pl-5 text-xs text-gray-400 space-y-1")]
    pub bullets: Vec<TabBullet>,
}

#[derive(Element)]
#[el(li)]
pub struct TabBullet(pub &'static str);

#[derive(Element)]
#[el(div, class = "space-y-1 text-sm")]
pub struct ReleaseNotesCard {
    #[el(p, class = "font-semibold text-emerald-300")]
    pub title: &'static str,
    #[el(p, class = "text-gray-300 text-xs")]
    pub summary: &'static str,
}

#[derive(Element)]
#[el(
    div,
    class = "space-y-4",
    Init {
        delay: Some(Duration::from_millis(150)),
        ..Init::new(Assign(CrateTabsSignals::CRATE_BOOTED, true))
    }
)]
pub struct CrateInspector {
    #[attr(signals)]
    #[default(CrateTabsSignals::default())]
    pub signals: CrateTabsSignals,
    #[el(div, class = "flex flex-wrap items-center justify-between gap-2 min-h-9")]
    #[default(CrateTabBar::new())]
    pub bar: CrateTabBar,
    #[el(div, class = "rounded border border-gray-800 bg-gray-950/60 p-4 min-h-56")]
    #[default(Deferred::new(
        TAB_PANEL,
        CrateTabPanelUrl::new(0),
        "Loading Overview panel via data-init…",
    ))]
    pub panel: Deferred<CrateTabPanel, CrateTabPanelUrl, &'static str>,
    #[el(div, class = "rounded border border-gray-800 bg-gray-950/60 p-4 min-h-20 flex items-center text-xs text-cyan-300")]
    #[default(Deferred {
        trigger: LoadTrigger::Visible,
        ..Deferred::new(
            RELEASE_NOTES,
            ReleaseNotesUrl,
            "Scroll down to lazy-load release notes via data-on-intersect__once…",
        )
    })]
    pub release_notes: Deferred<ReleaseNotesCard, ReleaseNotesUrl, &'static str>,
}

#[derive(Element)]
pub struct CrateTabBar {
    #[el(div, role = "tablist", class = "flex flex-wrap gap-2")]
    #[default(TabButtons::new())]
    pub tabs: TabButtons,
    #[el(div, class = "flex items-center justify-end gap-2 min-w-44 h-6 text-xs")]
    #[default(TabStatus::new())]
    pub status: TabStatus,
}

#[derive(Element)]
pub struct TabStatus {
    #[el(span, class = "text-amber-300", show(CrateTabsSignals::CRATE_LOADING))]
    #[default("Loading tab…")]
    pub loading: &'static str,
    #[el(
        span,
        class = "text-gray-500",
        show(CrateTabsSignals::CRATE_BOOTED),
        text(bluth::RawExpr("'active tab #' + ($crateTab + 1)"))
    )]
    pub ready: (),
}

#[derive(Element)]
#[el(
    button,
    type = "button",
    role = "tab",
    class = "rounded px-3 py-1.5 text-xs font-medium border border-gray-700 transition-colors"
)]
pub struct TabButton {
    #[attr]
    pub active_bg: bluth::attr::DynAttr<
        bluth::attr::PrefixedName,
        bluth::signal::ExprDisplay<Equal<u8, u8>>,
    >,
    #[attr]
    pub active_text: bluth::attr::DynAttr<
        bluth::attr::PrefixedName,
        bluth::signal::ExprDisplay<Equal<u8, u8>>,
    >,
    #[attr]
    pub aria_selected: bluth::attr::DynAttr<
        bluth::attr::PrefixedName,
        bluth::signal::ExprDisplay<bluth::RawExpr<String>>,
    >,
    #[attr]
    pub busy: bluth::attr::Attr<&'static str>,
    #[attr]
    pub click: On<CrateTabPanelUrl>,
    #[el]
    pub label: &'static str,
}

impl TabButton {
    fn tab(index: u8, label: &'static str) -> Self {
        Self {
            active_bg: class_when("bg-green-700", Equal(CrateTabsSignals::CRATE_TAB, index)),
            active_text: class_when("text-white", Equal(CrateTabsSignals::CRATE_TAB, index)),
            aria_selected: ds_attr("aria-selected", bluth::RawExpr(format!("String($crateTab === {index})"))),
            busy: indicator(CrateTabsSignals::CRATE_LOADING),
            click: On::new(Event::Click, CrateTabPanelUrl::new(index)),
            label,
        }
    }
}

#[derive(Element)]
pub struct TabButtons {
    #[el]
    #[default(TabButton::tab(0, "Overview"))]
    pub overview: TabButton,
    #[el]
    #[default(TabButton::tab(1, "Dependencies"))]
    pub deps: TabButton,
    #[el]
    #[default(TabButton::tab(2, "Benchmarks"))]
    pub bench: TabButton,
    #[el]
    #[default(TabButton::tab(3, "Changelog"))]
    pub changelog: TabButton,
}

const SOURCE: &str = r#"// Eager panel load on mount (data-init) + viewport lazy card (data-on-intersect__once):
Deferred::new(TAB_PANEL, CrateTabPanelUrl::new(0), "Loading Overview…")
Deferred { trigger: LoadTrigger::Visible, ..Deferred::new(RELEASE_NOTES, ReleaseNotesUrl, "Scroll…") }

// Delayed data-init sets ready state after mount:
Init { delay: Some(Duration::from_millis(150)), ..Init::new(Assign(CrateTabsSignals::CRATE_BOOTED, true)) }

// Typed equality expressions drive active tab styling and aria-selected:
class_when("bg-green-700", Equal(CrateTabsSignals::CRATE_TAB, index))
ds::attr("aria-selected", Equal(CrateTabsSignals::CRATE_TAB, index))"#;

pub const ATTRIBUTES: &[&str] = &[
    "data-init",
    "data-on-intersect",
    "data-signals",
    "data-on",
    "data-class",
    "data-attr",
    "data-indicator",
    "data-show",
    "data-text",
];

pub struct LazyTabs;

impl LazyTabs {
    pub fn panel(tab: u8) -> CrateTabPanel {
        match tab {
            1 => CrateTabPanel {
                heading: "Dependencies",
                body: "Zero template runtime. Core crate depends only on serde, serde_json, urlencoding, and optional Axum/Tokio for SSE responses.",
                bullets: vec![
                    TabBullet("bluth_macros — compile-time HTML5/SVG/Datastar validation"),
                    TabBullet("serde + serde_json — streaming signal serialization"),
                    TabBullet("axum (optional) — Signal, View, Endpoint, AsyncSse"),
                ],
            },
            2 => CrateTabPanel {
                heading: "Benchmarks",
                body: "Because Html writes straight to fmt::Formatter without intermediate AST nodes, rendering stays allocation-free until the final response buffer.",
                bullets: vec![
                    TabBullet("Tuple fragments & each(...) allocate zero heap bytes"),
                    TabBullet("PatchSignals tuples stream JSON directly into the SSE frame"),
                    TabBullet("KeyedTarget<K, C> formats #prefix-id without intermediate Strings"),
                ],
            },
            3 => CrateTabPanel {
                heading: "Changelog",
                body: "Recent milestones across the Bluth workspace.",
                bullets: vec![
                    TabBullet("v0.5.0 — Full Datastar v1.0.5 attribute & ActionOptions coverage"),
                    TabBullet("v0.4.0 — #[derive(Element)] per-tag HTML5/SVG contract checks"),
                    TabBullet("v0.3.0 — Typed #[derive(Signals)] and #[derive(Route)] extractors"),
                ],
            },
            _ => CrateTabPanel {
                heading: "Overview",
                body: "Bluth represents markup as ordinary Rust structs and enums implementing Html. Combine them with Datastar attributes for hypermedia apps without templates.",
                bullets: vec![
                    TabBullet("Auto-escaped by default with explicit Raw(...) escape hatch"),
                    TabBullet("Method-typed routes choose @get/@post/@put/@patch/@delete automatically"),
                    TabBullet("Full-page Document and Datastar SSE morphs share one View<Layout>"),
                ],
            },
        }
    }

    pub fn release_notes() -> ReleaseNotesCard {
        ReleaseNotesCard {
            title: "v0.5.0 Release Notes (loaded on scroll)",
            summary: "Deferred { trigger: LoadTrigger::Visible, .. } emits data-on-intersect__once so below-the-fold cards fetch only when visible.",
        }
    }

    pub fn page() -> ExamplePage<CrateInspector> {
        ExamplePage::new(
            "Crate Inspector Tabs",
            "Combines Lazy Tabs and Lazy Load with Deferred slots. The initial tab loads on mount via data-init, switching tabs fetches only the active panel, and release notes wait for viewport intersection.",
            ATTRIBUTES,
            CrateInspector::new(),
            SOURCE,
            Some((
                super::activity_feed::ActivityFeedPageUrl.path(),
                "Deployment Activity Feed",
            )),
            Some((
                super::build_pipeline::BuildPipelinePageUrl.path(),
                "Streaming Cargo Pipeline",
            )),
        )
    }

    pub fn tab_reply(tab: u8) -> SseEvents<impl SseEvent + use<>> {
        let clamped = tab.min(3);
        let patch = PatchElements {
            mode: PatchMode::Inner,
            view_transition: true,
            ..PatchElements::at(TAB_PANEL, Self::panel(clamped))
        };
        let signals = PatchSignals::new((
            (CrateTabsSignals::CRATE_TAB, clamped),
            (CrateTabsSignals::CRATE_LOADING, false),
        ));
        SseEvents((patch, signals))
    }

    pub fn release_notes_reply() -> PatchElements<ReleaseNotesCard, Target<ReleaseNotesCard>> {
        PatchElements {
            mode: PatchMode::Inner,
            ..PatchElements::at(RELEASE_NOTES, Self::release_notes())
        }
    }

    pub async fn get(view: View<AppLayout>) -> impl IntoResponse {
        view.page("bluth — Crate Inspector Tabs", Self::page())
    }

    pub async fn get_tab(
        RouteParams(CrateTabPanelUrl { tab }): RouteParams<CrateTabPanelUrl>,
    ) -> impl IntoResponse {
        Self::tab_reply(tab)
    }

    pub async fn get_release_notes() -> impl IntoResponse {
        Self::release_notes_reply()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bluth::testing::SseTranscript;

    #[test]
    fn lazy_tabs_page_renders_init_delay_deferred_and_aria_selected() {
        let html = LazyTabs::page().to_string();
        assert!(html.contains(r#"data-init__delay.150ms="$crateBooted = true""#));
        assert!(html.contains(r#"id="ex-crate-tab-panel" data-init="@get('/examples/lazy-tabs/panel/0')""#));
        assert!(html.contains(r#"id="ex-release-notes" data-on-intersect__once="@get('/examples/lazy-tabs/release-notes')""#));
        assert!(html.contains(r#"data-attr:aria-selected="String($crateTab === 0)""#));
        assert!(html.contains(r#"data-class:bg-green-700="$crateTab === 2""#));
    }

    #[test]
    fn tab_reply_updates_panel_and_active_tab_signal() {
        let transcript: SseTranscript = LazyTabs::tab_reply(2)
            .to_string()
            .parse()
            .expect("transcript");
        assert_eq!(transcript.signal(CrateTabsSignals::CRATE_TAB).expect("tab"), 2);
        let patch = transcript.patches()[0];
        assert_eq!(patch.selector.as_deref(), Some("#ex-crate-tab-panel"));
        assert_eq!(patch.mode, PatchMode::Inner);
        assert!(patch.view_transition);
        assert!(patch.elements.contains("Benchmarks"));
    }
}
