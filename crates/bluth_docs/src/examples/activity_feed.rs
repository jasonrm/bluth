use axum::response::IntoResponse;
use bluth::datastar::{
    Event, On, OnIntersect, PatchElements, PatchMode, PatchSignals, SseEvent, SseEvents, Target,
    attr as ds_attr, bind, indicator, show,
};
use bluth::{Element, RawExpr, Route, RouteParams, Signals, View};

use crate::layout::AppLayout;

use super::ExamplePage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/activity-feed")]
pub struct ActivityFeedPageUrl;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/activity-feed/batch/{page}")]
pub struct ActivityBatchUrl {
    pub page: u32,
}

pub const FEED_LIST: Target<ActivityEntries> = Target::new("ex-feed-list");
pub const FEED_FOOTER: Target<ActivityFooter> = Target::new("ex-feed-footer");

const PAGE_SIZE: u32 = 5;
const TOTAL_ENTRIES: u32 = 20;

const ACTIONS: [&str; 5] = [
    "deployed bluth_docs@0.5.0 to us-west-2",
    "rotated edge TLS certificate",
    "compacted SSE event buffer",
    "verified cargo-deny advisories",
    "published release artifact digest",
];

const ACTORS: [&str; 4] = ["ci-bot", "aria", "devon", "kestrel"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Signals)]
pub struct FeedSignals {
    pub feed_auto: bool,
    pub feed_loading: bool,
}

impl Default for FeedSignals {
    fn default() -> Self {
        Self {
            feed_auto: true,
            feed_loading: false,
        }
    }
}

#[derive(Element)]
#[el(li, class = "flex items-center justify-between gap-3 rounded bg-gray-800/70 px-3 py-2 text-sm")]
pub struct ActivityEntry {
    #[el(span, class = "font-mono text-xs text-green-400 shrink-0")]
    pub seq: String,
    #[el(span, class = "text-gray-200 flex-1")]
    pub message: String,
    #[el(span, class = "text-xs text-gray-400 shrink-0")]
    pub actor: &'static str,
}

#[derive(Element)]
pub struct ActivityEntries {
    #[el]
    pub items: Vec<ActivityEntry>,
}

#[derive(Element)]
#[el(div, FEED_FOOTER, class = "pt-3 space-y-2 text-center")]
pub enum ActivityFooter {
    More(ActivityLoader),
    #[el(p, class = "text-xs text-gray-500")]
    End(&'static str),
}

#[derive(Element)]
#[el(div, class = "space-y-2")]
pub struct ActivityLoader {
    #[data]
    pub next_page: u32,
    #[el(div, class = "min-h-9 flex items-center")]
    pub sentinel: ActivitySentinel,
    #[el(
        button,
        type = "button",
        class = "h-8 rounded bg-gray-800 hover:bg-gray-700 px-3 text-xs text-white",
        indicator(FeedSignals::FEED_LOADING),
        ds_attr("aria-disabled", RawExpr("String($feedLoading)")),
        On::new(Event::Click, ActivityBatchUrl::new(*next_page))
    )]
    pub load_more: String,
}

#[derive(Element)]
#[el(
    div,
    class = "w-full rounded border border-dashed border-gray-700 py-2 text-xs text-gray-400",
    show(FeedSignals::FEED_AUTO),
    OnIntersect {
        once: true,
        threshold: Some(50),
        ..OnIntersect::new(RawExpr(format!(
            "$feedAuto && @get('{}')",
            ActivityBatchUrl::new(*next_page)
        )))
    }
)]
pub struct ActivitySentinel {
    #[data]
    pub next_page: u32,
    #[el]
    pub text: String,
}

#[derive(Element)]
#[el(div, class = "space-y-4")]
pub struct ActivityFeedDemo {
    #[attr(signals)]
    #[default(FeedSignals::default())]
    pub signals: FeedSignals,
    #[el(div, class = "flex items-center justify-between min-h-6 text-xs text-gray-400")]
    #[default(FeedControls::new())]
    pub controls: FeedControls,
    #[el(div, class = "h-48 overflow-y-auto rounded border border-gray-800 bg-gray-950/60 p-3")]
    pub viewport: FeedViewport,
}

#[derive(Element)]
pub struct FeedControls {
    #[el(label, class = "flex items-center gap-2 text-gray-300")]
    #[default(AutoScrollToggle::new())]
    pub toggle: AutoScrollToggle,
    #[el(span, class = "text-amber-300", show(FeedSignals::FEED_LOADING))]
    #[default("Fetching batch…")]
    pub loading: &'static str,
}

#[derive(Element)]
pub struct AutoScrollToggle {
    #[el(input, type = "checkbox", bind(FeedSignals::FEED_AUTO))]
    pub checkbox: (),
    #[el]
    #[default("Auto-load sentinel via data-on-intersect")]
    pub label: &'static str,
}

#[derive(Element)]
pub struct FeedViewport {
    #[el(ul, FEED_LIST, class = "space-y-2")]
    pub list: ActivityEntries,
    #[el]
    pub footer: ActivityFooter,
}

const SOURCE: &str = r#"// Sentinel triggers once when scrolled 50% into view (Infinite Scroll):
OnIntersect {
    once: true,
    threshold: Some(50),
    ..OnIntersect::new(RawExpr(format!("$feedAuto && @get('{}')", ActivityBatchUrl::new(next_page))))
}

// Server appends new rows and replaces the sentinel footer in one SSE reply:
SseEvents((
    PatchElements { mode: PatchMode::Append, ..PatchElements::at(FEED_LIST, entries) },
    PatchElements { mode: PatchMode::Replace, ..PatchElements::at(FEED_FOOTER, footer) },
))"#;

pub const ATTRIBUTES: &[&str] = &[
    "data-signals",
    "data-bind",
    "data-on-intersect",
    "data-show",
    "data-indicator",
    "data-attr",
    "data-on",
];

pub struct ActivityFeed;

impl ActivityFeed {
    pub fn batch(page: u32) -> (ActivityEntries, ActivityFooter) {
        let start = page.saturating_mul(PAGE_SIZE);
        let end = (start + PAGE_SIZE).min(TOTAL_ENTRIES);
        let items = (start..end)
            .map(|idx| {
                let id = idx + 1;
                ActivityEntry {
                    seq: format!("#{id:03}"),
                    message: ACTIONS[(idx as usize) % ACTIONS.len()].to_owned(),
                    actor: ACTORS[(idx as usize) % ACTORS.len()],
                }
            })
            .collect();
        let footer = if end < TOTAL_ENTRIES {
            let next_page = page + 1;
            ActivityFooter::More(ActivityLoader {
                next_page,
                sentinel: ActivitySentinel {
                    next_page,
                    text: format!(
                        "Scroll sentinel — loads batch {} automatically",
                        next_page + 1
                    ),
                },
                load_more: format!("Load Batch {} ({end}/{TOTAL_ENTRIES})", next_page + 1),
            })
        } else {
            ActivityFooter::End("All 20 deployment events loaded.")
        };
        (ActivityEntries { items }, footer)
    }

    pub fn page() -> ExamplePage<ActivityFeedDemo> {
        let (list, footer) = Self::batch(0);
        ExamplePage::new(
            "Deployment Activity Feed",
            "Combines Infinite Scroll and Click-to-Load inside a scrollable audit stream. Appends rows with PatchMode::Append and swaps the footer sentinel using PatchMode::Replace.",
            ATTRIBUTES,
            ActivityFeedDemo::new(FeedViewport { list, footer }),
            SOURCE,
            Some((
                super::signup_check::SignupCheckPageUrl.path(),
                "Live Handle & Password Signup",
            )),
            Some((super::lazy_tabs::LazyTabsPageUrl.path(), "Crate Inspector Tabs")),
        )
    }

    pub fn batch_reply(page: u32) -> SseEvents<impl SseEvent + use<>> {
        let (entries, footer) = Self::batch(page);
        let append = PatchElements {
            mode: PatchMode::Append,
            ..PatchElements::at(FEED_LIST, entries)
        };
        let replace_footer = PatchElements {
            mode: PatchMode::Replace,
            ..PatchElements::at(FEED_FOOTER, footer)
        };
        let clear_loading = PatchSignals::new((FeedSignals::FEED_LOADING, false));
        SseEvents((append, replace_footer, clear_loading))
    }

    pub async fn get(view: View<AppLayout>) -> impl IntoResponse {
        view.page("bluth — Deployment Activity Feed", Self::page())
    }

    pub async fn load_batch(
        RouteParams(ActivityBatchUrl { page }): RouteParams<ActivityBatchUrl>,
    ) -> impl IntoResponse {
        Self::batch_reply(page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bluth::testing::SseTranscript;

    #[test]
    fn activity_feed_renders_intersect_sentinel_and_click_to_load_button() {
        let html = ActivityFeed::page().to_string();
        assert!(html.contains("data-on-intersect__once__threshold.50="));
        assert!(html.contains(r#"@get('/examples/activity-feed/batch/1')"#));
        assert!(html.contains(r#"data-attr:aria-disabled="String($feedLoading)""#));
        assert!(html.contains("#001"));
        assert!(html.contains("#005"));
    }

    #[test]
    fn batch_reply_appends_entries_and_replaces_footer() {
        let transcript: SseTranscript = ActivityFeed::batch_reply(3)
            .to_string()
            .parse()
            .expect("transcript");
        let patches = transcript.patches();
        assert_eq!(patches.len(), 2);
        assert_eq!(patches[0].selector.as_deref(), Some("#ex-feed-list"));
        assert_eq!(patches[0].mode, PatchMode::Append);
        assert!(patches[0].elements.contains("#020"));
        assert_eq!(patches[1].selector.as_deref(), Some("#ex-feed-footer"));
        assert_eq!(patches[1].mode, PatchMode::Replace);
        assert!(patches[1].elements.contains("All 20 deployment events loaded."));
    }
}
