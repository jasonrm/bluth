use axum::response::IntoResponse;
use bluth::datastar::{
    ActionOptions, ActionRequest, Bind, Event, Ignore, On, PatchElements, PatchMode, PatchSignals,
    RequestCancellation, SignalFilter, SseEvent, SseEvents, Target, ignore, ignore_morph,
    preserve_attr, text,
};
use bluth::{Element, Route, Signal, Signals, View};

use crate::layout::AppLayout;

use super::ExamplePage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/morph-islands")]
pub struct MorphIslandsPageUrl;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(POST "/examples/morph-islands/refresh")]
pub struct MorphRefreshUrl;

pub const ISLAND_SHELL: Target<MorphShell> = Target::new("ex-island-shell");

#[derive(Debug, Clone, PartialEq, Eq, Signals)]
pub struct IslandSignals {
    pub island_rev: u32,
    pub island_tag: String,
    pub island_secret_local: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Signals)]
pub struct IslandRefreshSignals {
    pub island_rev: u32,
    pub island_tag: String,
}

impl Default for IslandSignals {
    fn default() -> Self {
        Self {
            island_rev: 1,
            island_tag: "prod-v1".to_owned(),
            island_secret_local: "excluded-by-filterSignals".to_owned(),
        }
    }
}

#[derive(Element)]
#[el(div, ISLAND_SHELL, class = "space-y-4 rounded border border-gray-800 bg-gray-950/60 p-4")]
pub struct MorphShell {
    #[el(div, class = "flex flex-wrap items-center justify-between gap-2")]
    pub header: MorphHeader,
    #[el(
        details,
        open = true,
        class = "rounded border border-gray-700 bg-gray-900 p-3 text-sm",
        preserve_attr("open")
    )]
    pub drawer: PreservedDrawer,
    #[el(div, class = "grid sm:grid-cols-2 gap-3 text-xs")]
    pub zones: MorphZones,
}

#[derive(Element)]
pub struct MorphHeader {
    #[el(div, class = "min-w-0 flex-1 space-y-0.5")]
    pub info: MorphRevisionInfo,
    #[el(
        button,
        type = "button",
        class = "shrink-0 rounded bg-green-700 hover:bg-green-600 px-3 py-1.5 text-xs text-white",
        On::new(
            Event::Click,
            ActionRequest::new(
                MorphRefreshUrl,
                ActionOptions {
                    filter_signals: SignalFilter {
                        include: Some("^island(Rev|Tag)$"),
                        exclude: Some("Secret"),
                    },
                    request_cancellation: RequestCancellation::Disabled,
                    ..ActionOptions::default()
                },
            )
        )
    )]
    #[default("Morph Outer Container via SSE")]
    pub refresh: &'static str,
}

#[derive(Element)]
pub struct MorphRevisionInfo {
    #[el(p, class = "font-mono tabular-nums text-sm text-green-400")]
    pub revision: String,
    #[el(p, class = "text-xs text-gray-400 truncate")]
    pub tag_echo: String,
}

#[derive(Element)]
pub struct PreservedDrawer {
    #[el(summary, class = "cursor-pointer font-medium text-white")]
    #[default("Preserved <details> (data-preserve-attr=\"open\")")]
    pub summary: &'static str,
    #[el(p, class = "mt-2 text-xs text-gray-300")]
    pub body: String,
}

#[derive(Element)]
pub struct MorphZones {
    #[el(
        div,
        class = "rounded border border-cyan-800/70 bg-gray-900 p-3 space-y-2",
        ignore_morph(true)
    )]
    #[default(ClientIsland::new())]
    pub island: ClientIsland,
    #[el(div, class = "space-y-2")]
    #[default(IgnoreShowcase::new())]
    pub ignored: IgnoreShowcase,
}

#[derive(Element)]
pub struct ClientIsland {
    #[el(p, class = "font-medium text-cyan-300")]
    #[default("data-ignore-morph Client Island")]
    pub title: &'static str,
    #[el(p, class = "text-gray-400")]
    #[default("Type below, then click Morph Outer Container — this DOM subtree stays completely untouched:")]
    pub desc: &'static str,
    #[el(
        input,
        type = "text",
        placeholder = "Uncontrolled local scratchpad…",
        class = "w-full rounded bg-gray-800 px-2.5 py-1 text-white"
    )]
    pub scratchpad: (),
}

#[derive(Element)]
pub struct IgnoreShowcase {
    #[el(
        div,
        class = "rounded border border-gray-700 bg-gray-900 p-2.5 text-gray-300",
        ignore(true)
    )]
    #[default("data-ignore skips Datastar on this element and all descendants (safe for untrusted markup).")]
    pub full_ignore: &'static str,
    #[el(
        div,
        class = "rounded border border-gray-700 bg-gray-900 p-2.5 text-gray-300",
        Ignore { self_only: true, ..Ignore::new() }
    )]
    #[default(SelfIgnoreChild::new())]
    pub self_ignore: SelfIgnoreChild,
}

#[derive(Element)]
pub struct SelfIgnoreChild {
    #[el(p, class = "text-gray-400")]
    #[default("data-ignore__self ignores only this wrapper while children stay reactive:")]
    pub caption: &'static str,
    #[el(p, class = "mt-1 h-5 font-mono text-green-300 truncate", text(IslandSignals::ISLAND_TAG))]
    pub reactive_child: (),
}

#[derive(Element)]
#[el(div, class = "space-y-4")]
pub struct MorphIslandsDemo {
    #[attr(signals)]
    #[default(IslandSignals::default())]
    pub signals: IslandSignals,
    #[el(label, class = "block text-xs space-y-1")]
    #[default(DeferredBindInput::new())]
    pub tag_input: DeferredBindInput,
    #[el]
    pub shell: MorphShell,
}

#[derive(Element)]
pub struct DeferredBindInput {
    #[el(span, class = "text-gray-400")]
    #[default("Release Tag (data-bind:island-tag__event.change — syncs on blur/Enter, sent via filterSignals)")]
    pub label: &'static str,
    #[el(
        input,
        type = "text",
        class = "w-full rounded bg-gray-800 px-3 py-1.5 text-sm text-white font-mono",
        Bind {
            event: Some("change"),
            ..Bind::new(IslandSignals::ISLAND_TAG)
        }
    )]
    pub input: (),
}

const SOURCE: &str = r#"// Protect disclosure state, client islands, and untrusted subtrees across outer morphs:
preserve_attr("open")
ignore_morph(true)
ignore(true)
Ignore { self_only: true, ..Ignore::new() }

// Bind on `change` instead of every keystroke, and filter outgoing request signals:
Bind { event: Some("change"), ..Bind::new(IslandSignals::ISLAND_TAG) }
ActionRequest::new(MorphRefreshUrl, ActionOptions {
    filter_signals: SignalFilter { include: Some("^island(Rev|Tag)$"), exclude: Some("Secret") },
    request_cancellation: RequestCancellation::Disabled,
    ..ActionOptions::default()
})"#;

pub const ATTRIBUTES: &[&str] = &[
    "data-ignore",
    "data-ignore-morph",
    "data-preserve-attr",
    "data-bind",
    "data-signals",
    "data-text",
    "data-on",
];

pub struct MorphIslands;

impl MorphIslands {
    pub fn render_shell(rev: u32, tag: &str) -> MorphShell {
        MorphShell {
            header: MorphHeader::new(MorphRevisionInfo {
                revision: format!("Server Morph Revision #{rev}"),
                tag_echo: format!("Server saw tag `{tag}` (secret signal filtered out)"),
            }),
            drawer: PreservedDrawer::new(format!(
                "Close or open this <details> block, then morph again — server rendered revision #{rev}, but your open/closed state is preserved."
            )),
            zones: MorphZones::new(),
        }
    }

    pub fn page() -> ExamplePage<MorphIslandsDemo> {
        let initial = IslandSignals::default();
        ExamplePage::new(
            "Morph Preservation & Islands",
            "Shows how to integrate uncontrolled widgets, disclosures, and static islands alongside full-container SSE morphs using data-preserve-attr, data-ignore-morph, data-ignore, data-ignore__self, and Bind with __event.change.",
            ATTRIBUTES,
            MorphIslandsDemo::new(Self::render_shell(initial.island_rev, &initial.island_tag)),
            SOURCE,
            Some((
                super::event_lab::EventLabPageUrl.path(),
                "Command Menu & Event Bus",
            )),
            None,
        )
    }

    pub fn refresh_reply(rev: u32, tag: &str) -> SseEvents<impl SseEvent + use<>> {
        let next_rev = rev.wrapping_add(1);
        let shell = Self::render_shell(next_rev, tag);
        let patch = PatchElements {
            mode: PatchMode::Outer,
            ..PatchElements::at(ISLAND_SHELL, shell)
        };
        let rev_signal = PatchSignals::new((IslandSignals::ISLAND_REV, next_rev));
        let default_if_missing = PatchSignals {
            only_if_missing: true,
            ..PatchSignals::new((IslandSignals::ISLAND_TAG, "prod-v1"))
        };
        SseEvents((patch, rev_signal, default_if_missing))
    }

    pub async fn get(view: View<AppLayout>) -> impl IntoResponse {
        view.page("bluth — Morph Preservation & Islands", Self::page())
    }

    pub async fn refresh(
        Signal(IslandRefreshSignals {
            island_rev,
            island_tag,
        }): Signal<IslandRefreshSignals>,
    ) -> impl IntoResponse {
        Self::refresh_reply(island_rev, &island_tag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::extract::FromRequest;
    use bluth::testing::{DatastarPost, SseTranscript};

    #[test]
    fn morph_islands_renders_ignore_preserve_bind_event_and_signal_filter() {
        let html = MorphIslands::page().to_string();
        assert!(html.contains(r#"data-preserve-attr="open""#));
        assert!(html.contains("data-ignore-morph"));
        assert!(html.contains(" data-ignore>"));
        assert!(html.contains("data-ignore__self"));
        assert!(html.contains("data-bind:island-tag__event.change"));
        assert!(html.contains("filterSignals: {include: /^island(Rev|Tag)$/, exclude: /Secret/}"));
    }

    #[test]
    fn refresh_reply_bumps_revision_and_emits_only_if_missing_patch() {
        let transcript: SseTranscript = MorphIslands::refresh_reply(3, "canary-v2")
            .to_string()
            .parse()
            .expect("transcript");
        assert_eq!(transcript.signal(IslandSignals::ISLAND_REV).expect("rev"), 4);
        assert!(transcript.patches()[0].elements.contains("Revision #4"));
        assert!(transcript.patches()[0].elements.contains("canary-v2"));
    }

    #[tokio::test]
    async fn refresh_extracts_filtered_signal_subset() {
        let request = DatastarPost {
            route: MorphRefreshUrl,
            signals: IslandRefreshSignals {
                island_rev: 5,
                island_tag: "staging-v3".to_owned(),
            },
        }
        .request()
        .expect("request");

        let Signal(extracted) = Signal::<IslandRefreshSignals>::from_request(request, &())
            .await
            .expect("filtered signals");
        let transcript: SseTranscript =
            MorphIslands::refresh_reply(extracted.island_rev, &extracted.island_tag)
                .to_string()
                .parse()
                .expect("transcript");
        assert_eq!(transcript.signal(IslandSignals::ISLAND_REV).expect("rev"), 6);
        assert!(transcript.patches()[0].elements.contains("staging-v3"));
    }
}
