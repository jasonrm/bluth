pub mod activity_feed;
pub mod build_pipeline;
pub mod bulk_flags;
pub mod event_lab;
pub mod inline_card;
pub mod inventory_table;
pub mod lazy_tabs;
pub mod morph_islands;
pub mod signal_audit;
pub mod signup_check;
pub mod svg_gauge;

use axum::Router;
use axum::response::IntoResponse;
use bluth::{Element, Endpoint, Route, View};

use crate::layout::{AppLayout, CodeBlock, SiteNav};

use activity_feed::{ActivityBatchUrl, ActivityFeed, ActivityFeedPageUrl};
use build_pipeline::{BuildPipeline, BuildPipelinePageUrl, BuildPipelineRunUrl};
use bulk_flags::{BulkFlags, BulkFlagsDisableUrl, BulkFlagsEnableUrl, BulkFlagsPageUrl};
use event_lab::{EventLab, EventLabPageUrl, EventLabPingUrl};
use inline_card::{
    InlineCard, InlineCardEditUrl, InlineCardPageUrl, InlineCardSaveUrl, InlineCardViewUrl,
};
use inventory_table::{
    InventoryTable, InventoryTablePageUrl, RackResetUrl, RackRowCancelUrl, RackRowDeleteUrl,
    RackRowEditUrl, RackRowSaveUrl,
};
use lazy_tabs::{CrateTabPanelUrl, LazyTabs, LazyTabsPageUrl, ReleaseNotesUrl};
use morph_islands::{MorphIslands, MorphIslandsPageUrl, MorphRefreshUrl};
use signal_audit::{SignalAudit, SignalAuditPageUrl};
use signup_check::{SignupCheck, SignupCheckPageUrl, SignupSubmitUrl, SignupValidateUrl};
use svg_gauge::{SvgGauge, SvgGaugePageUrl, SvgGaugeSampleUrl};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples")]
pub struct ExamplesUrl;

pub const ALL_CORE_ATTRIBUTES: &[&str] = &[
    "data-attr",
    "data-bind",
    "data-class",
    "data-computed",
    "data-effect",
    "data-ignore",
    "data-ignore-morph",
    "data-indicator",
    "data-init",
    "data-json-signals",
    "data-on",
    "data-on-intersect",
    "data-on-interval",
    "data-on-signal-patch",
    "data-on-signal-patch-filter",
    "data-preserve-attr",
    "data-ref",
    "data-show",
    "data-signals",
    "data-style",
    "data-text",
];

#[derive(Element)]
#[el(
    span,
    class = "inline-block rounded bg-gray-800 border border-gray-700 px-2 py-0.5 font-mono text-xs text-green-300"
)]
pub struct AttributePill(pub &'static str);

#[derive(Element)]
#[el(a, class = "text-sm text-gray-400 hover:text-white underline")]
pub struct PagerLink {
    #[attr(href)]
    pub href: String,
    #[el]
    pub label: String,
}

#[derive(Element)]
#[el(nav, class = "mt-8 pt-6 border-t border-gray-800 flex items-center justify-between gap-4")]
pub struct ExamplePager {
    #[el(div)]
    pub prev: Option<PagerLink>,
    #[el(div)]
    pub next: Option<PagerLink>,
}

#[derive(Element)]
#[el(div, class = "max-w-4xl mx-auto")]
pub struct ExamplePage<T> {
    #[el]
    pub nav: SiteNav,
    #[el(p, class = "mb-3 text-sm")]
    #[el(a, href = ExamplesUrl, class = "text-gray-400 hover:text-white underline")]
    pub back: &'static str,
    #[el(h1, class = "text-3xl font-bold text-white mb-2")]
    pub title: &'static str,
    #[el(p, class = "text-gray-400 mb-4 leading-relaxed")]
    pub description: &'static str,
    #[el(div, class = "mb-6 flex flex-wrap gap-1.5")]
    pub attributes: Vec<AttributePill>,
    #[el(section, class = "mb-6 p-6 bg-gray-900 rounded-lg border border-gray-800")]
    pub demo: T,
    #[el(section, class = "space-y-2")]
    pub source_section: ExampleSourceSection,
    #[el]
    pub pager: ExamplePager,
}

#[derive(Element)]
pub struct ExampleSourceSection {
    #[el(h2, class = "text-sm font-semibold uppercase tracking-wide text-gray-400")]
    #[default("Bluth Snippet")]
    pub heading: &'static str,
    #[el]
    pub code: CodeBlock,
}

impl<T> ExamplePage<T> {
    pub fn new(
        title: &'static str,
        description: &'static str,
        attributes: &[&'static str],
        demo: T,
        source: &'static str,
        prev: Option<(String, &'static str)>,
        next: Option<(String, &'static str)>,
    ) -> Self {
        Self {
            nav: SiteNav::new(),
            back: "← All Examples",
            title,
            description,
            attributes: attributes.iter().copied().map(AttributePill).collect(),
            demo,
            source_section: ExampleSourceSection::new(CodeBlock {
                class: "bg-gray-900 border border-gray-800 rounded-lg p-4 overflow-x-auto text-sm",
                source,
            }),
            pager: ExamplePager {
                prev: prev.map(|(href, label)| PagerLink {
                    href,
                    label: format!("← {label}"),
                }),
                next: next.map(|(href, label)| PagerLink {
                    href,
                    label: format!("{label} →"),
                }),
            },
        }
    }
}

#[derive(Element)]
#[el(article, class = "p-5 bg-gray-900 rounded-lg border border-gray-800 hover:border-gray-700 transition-colors space-y-3")]
pub struct ExampleDirectoryCard {
    #[el(div, class = "flex items-start justify-between gap-2")]
    pub header: ExampleCardHeader,
    #[el(p, class = "text-sm text-gray-400 leading-relaxed")]
    pub summary: &'static str,
    #[el(div, class = "flex flex-wrap gap-1.5 pt-1")]
    pub badges: Vec<AttributePill>,
}

#[derive(Element)]
pub struct ExampleCardHeader {
    #[el(h2, class = "text-lg font-semibold text-white")]
    pub link: ExampleCardLink,
    #[el(span, class = "text-xs text-gray-500 shrink-0")]
    pub pattern: &'static str,
}

#[derive(Element)]
#[el(a, class = "hover:text-green-400 underline")]
pub struct ExampleCardLink {
    #[attr(href)]
    pub href: String,
    #[el]
    pub title: &'static str,
}

#[derive(Element)]
#[el(div, class = "max-w-6xl mx-auto")]
pub struct ExamplesIndexPage {
    #[el]
    #[default(SiteNav::new())]
    pub nav: SiteNav,
    #[el(h1, class = "text-4xl font-bold text-white mb-2")]
    #[default("Datastar Examples")]
    pub heading: &'static str,
    #[el(p, class = "text-gray-400 mb-6 leading-relaxed max-w-3xl")]
    #[default("Interactive hypermedia patterns inspired by data-star.dev/examples, reimagined in idiomatic Bluth with typed structs, signals, routes, and SSE streams — covering all 21 core Datastar v1.0.5 attributes.")]
    pub intro: &'static str,
    #[el(section, class = "mb-8 p-4 bg-gray-900/70 rounded-lg border border-gray-800 space-y-2")]
    pub coverage: CoverageSummary,
    #[el(div, class = "grid sm:grid-cols-2 lg:grid-cols-3 gap-4")]
    pub cards: Vec<ExampleDirectoryCard>,
}

#[derive(Element)]
pub struct CoverageSummary {
    #[el(h2, class = "text-xs font-semibold uppercase tracking-wide text-gray-400")]
    #[default("21 / 21 Core Datastar Attributes Covered")]
    pub heading: &'static str,
    #[el(div, class = "flex flex-wrap gap-1.5")]
    pub pills: Vec<AttributePill>,
}

fn directory_card(
    href: String,
    title: &'static str,
    pattern: &'static str,
    summary: &'static str,
    attributes: &[&'static str],
) -> ExampleDirectoryCard {
    ExampleDirectoryCard {
        header: ExampleCardHeader {
            link: ExampleCardLink { href, title },
            pattern,
        },
        summary,
        badges: attributes.iter().copied().map(AttributePill).collect(),
    }
}

pub struct Examples;

impl Examples {
    pub fn index_page() -> ExamplesIndexPage {
        let cards = vec![
            directory_card(
                InlineCardPageUrl.path(),
                "Inline Webhook Editor",
                "Click to Edit",
                "Switch a webhook config card between read and inline edit modes using @put, View Transitions, and data-ref.",
                inline_card::ATTRIBUTES,
            ),
            directory_card(
                BulkFlagsPageUrl.path(),
                "Feature Flag Console",
                "Bulk Update",
                "Select rows with @setAll and @toggleAll, track counts via data-computed, and bulk-apply state via @patch.",
                bulk_flags::ATTRIBUTES,
            ),
            directory_card(
                InventoryTablePageUrl.path(),
                "Editable Rack Inventory",
                "Edit & Delete Row",
                "In-place row editing and SSE row removal using KeyedTarget, RemoveElements, and Escape key cancellation.",
                inventory_table::ATTRIBUTES,
            ),
            directory_card(
                SignupCheckPageUrl.path(),
                "Live Handle & Password Signup",
                "Inline Validation",
                "Debounced server handle/email validation with ErrorText paired with a computed passphrase strength bar.",
                signup_check::ATTRIBUTES,
            ),
            directory_card(
                ActivityFeedPageUrl.path(),
                "Deployment Activity Feed",
                "Infinite Scroll",
                "Combine data-on-intersect auto-loading and Click-to-Load pagination with Append and Replace SSE patches.",
                activity_feed::ATTRIBUTES,
            ),
            directory_card(
                LazyTabsPageUrl.path(),
                "Crate Inspector Tabs",
                "Lazy Tabs & Load",
                "Deferred tab panels via data-init, delayed init readiness, and a below-the-fold release notes card.",
                lazy_tabs::ATTRIBUTES,
            ),
            directory_card(
                BuildPipelinePageUrl.path(),
                "Streaming Cargo Pipeline",
                "Progress & Title",
                "Stream progressive build stages, an animated progress bar, and live <title> updates over one AsyncSse.",
                build_pipeline::ATTRIBUTES,
            ),
            directory_card(
                SvgGaugePageUrl.path(),
                "Cluster Telemetry & SVG Morphing",
                "SVG & Animations",
                "Morph an inline <svg> gauge and topology shape in PatchNamespace::Svg with optional data-on-interval polling.",
                svg_gauge::ATTRIBUTES,
            ),
            directory_card(
                SignalAuditPageUrl.path(),
                "Plan Configurator & Signal Audit",
                "On Signal Patch",
                "Filtered signal-patch logging, reactive data-effect summaries, terse data-json-signals, and @peek snapshots.",
                signal_audit::ATTRIBUTES,
            ),
            directory_card(
                EventLabPageUrl.path(),
                "Command Menu & Event Bus",
                "Bubbling & Custom",
                "Popover dismissal via __outside and __window, __stop isolation, __once, __throttle, CustomEvent, and datastar-fetch.",
                event_lab::ATTRIBUTES,
            ),
            directory_card(
                MorphIslandsPageUrl.path(),
                "Morph Preservation & Islands",
                "DOM Protection",
                "Preserve <details> state and uncontrolled islands across full morphs with data-preserve-attr, data-ignore-morph, and data-ignore.",
                morph_islands::ATTRIBUTES,
            ),
        ];

        ExamplesIndexPage::new(
            CoverageSummary::new(ALL_CORE_ATTRIBUTES.iter().copied().map(AttributePill).collect()),
            cards,
        )
    }

    pub async fn index(view: View<AppLayout>) -> impl IntoResponse {
        view.page("bluth — Datastar Examples", Self::index_page())
    }

    pub fn router() -> Router {
        Router::new()
            .merge(Endpoint::<ExamplesUrl>::router(Self::index))
            .merge(Endpoint::<InlineCardPageUrl>::router(InlineCard::get))
            .merge(Endpoint::<InlineCardEditUrl>::router(InlineCard::edit))
            .merge(Endpoint::<InlineCardViewUrl>::router(InlineCard::view))
            .merge(Endpoint::<InlineCardSaveUrl>::router(InlineCard::save))
            .merge(Endpoint::<BulkFlagsPageUrl>::router(BulkFlags::get))
            .merge(Endpoint::<BulkFlagsEnableUrl>::router(BulkFlags::enable))
            .merge(Endpoint::<BulkFlagsDisableUrl>::router(BulkFlags::disable))
            .merge(Endpoint::<InventoryTablePageUrl>::router(InventoryTable::get))
            .merge(Endpoint::<RackRowEditUrl>::router(InventoryTable::edit))
            .merge(Endpoint::<RackRowSaveUrl>::router(InventoryTable::save))
            .merge(Endpoint::<RackRowCancelUrl>::router(InventoryTable::cancel))
            .merge(Endpoint::<RackRowDeleteUrl>::router(InventoryTable::delete))
            .merge(Endpoint::<RackResetUrl>::router(InventoryTable::reset))
            .merge(Endpoint::<SignupCheckPageUrl>::router(SignupCheck::get))
            .merge(Endpoint::<SignupValidateUrl>::router(SignupCheck::validate))
            .merge(Endpoint::<SignupSubmitUrl>::router(SignupCheck::submit))
            .merge(Endpoint::<ActivityFeedPageUrl>::router(ActivityFeed::get))
            .merge(Endpoint::<ActivityBatchUrl>::router(ActivityFeed::load_batch))
            .merge(Endpoint::<LazyTabsPageUrl>::router(LazyTabs::get))
            .merge(Endpoint::<CrateTabPanelUrl>::router(LazyTabs::get_tab))
            .merge(Endpoint::<ReleaseNotesUrl>::router(LazyTabs::get_release_notes))
            .merge(Endpoint::<BuildPipelinePageUrl>::router(BuildPipeline::get))
            .merge(Endpoint::<BuildPipelineRunUrl>::router(BuildPipeline::run))
            .merge(Endpoint::<SvgGaugePageUrl>::router(SvgGauge::get))
            .merge(Endpoint::<SvgGaugeSampleUrl>::router(SvgGauge::sample))
            .merge(Endpoint::<SignalAuditPageUrl>::router(SignalAudit::get))
            .merge(Endpoint::<EventLabPageUrl>::router(EventLab::get))
            .merge(Endpoint::<EventLabPingUrl>::router(EventLab::ping))
            .merge(Endpoint::<MorphIslandsPageUrl>::router(MorphIslands::get))
            .merge(Endpoint::<MorphRefreshUrl>::router(MorphIslands::refresh))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_index_lists_all_eleven_examples() {
        let html = Examples::index_page().to_string();
        assert!(html.contains("/examples/inline-card"));
        assert!(html.contains("/examples/bulk-flags"));
        assert!(html.contains("/examples/inventory-table"));
        assert!(html.contains("/examples/signup-check"));
        assert!(html.contains("/examples/activity-feed"));
        assert!(html.contains("/examples/lazy-tabs"));
        assert!(html.contains("/examples/build-pipeline"));
        assert!(html.contains("/examples/svg-gauge"));
        assert!(html.contains("/examples/signal-audit"));
        assert!(html.contains("/examples/event-lab"));
        assert!(html.contains("/examples/morph-islands"));
    }

    #[test]
    fn examples_cover_all_twenty_one_core_datastar_attributes() {
        let rendered = [
            InlineCard::page().to_string(),
            InlineCard::edit_card(inline_card::WebhookSignals::default()).to_string(),
            BulkFlags::page().to_string(),
            InventoryTable::page().to_string(),
            SignupCheck::page().to_string(),
            ActivityFeed::page().to_string(),
            LazyTabs::page().to_string(),
            BuildPipeline::page().to_string(),
            SvgGauge::page().to_string(),
            SignalAudit::page().to_string(),
            EventLab::page().to_string(),
            MorphIslands::page().to_string(),
        ]
        .join("\n");

        let expected_patterns = [
            ("data-attr", "data-attr:"),
            ("data-bind", "data-bind"),
            ("data-class", "data-class:"),
            ("data-computed", "data-computed:"),
            ("data-effect", "data-effect="),
            ("data-ignore", " data-ignore>"),
            ("data-ignore-morph", "data-ignore-morph"),
            ("data-indicator", "data-indicator="),
            ("data-init", "data-init"),
            ("data-json-signals", "data-json-signals"),
            ("data-on", "data-on:"),
            ("data-on-intersect", "data-on-intersect"),
            ("data-on-interval", "data-on-interval"),
            ("data-on-signal-patch", "data-on-signal-patch"),
            ("data-on-signal-patch-filter", "data-on-signal-patch-filter="),
            ("data-preserve-attr", "data-preserve-attr="),
            ("data-ref", "data-ref="),
            ("data-show", "data-show="),
            ("data-signals", "data-signals"),
            ("data-style", "data-style:"),
            ("data-text", "data-text="),
        ];

        assert_eq!(expected_patterns.len(), ALL_CORE_ATTRIBUTES.len());
        for (name, pattern) in expected_patterns {
            assert!(
                rendered.contains(pattern),
                "expected attribute `{name}` (pattern `{pattern}`) to be rendered in examples"
            );
        }
    }
}
