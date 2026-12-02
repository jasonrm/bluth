use std::time::Duration;

use axum::response::IntoResponse;
use bluth::datastar::{
    ActionOptions, ActionRequest, AsyncSse, Event, KeyedTarget, On, PatchElements, PatchMode,
    PatchSignals, RetryStrategy, Selector, SseSink, attr as ds_attr, indicator, show,
    style as ds_style, text,
};
use bluth::{Element, RawExpr, Route, Signals, View};

use crate::layout::AppLayout;

use super::ExamplePage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/build-pipeline")]
pub struct BuildPipelinePageUrl;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(POST "/examples/build-pipeline/run")]
pub struct BuildPipelineRunUrl;

pub const STAGE_CARD: KeyedTarget<usize, PipelineStage> = KeyedTarget::new("ex-stage-");

const STAGES: [(&str, &str, u8); 4] = [
    ("Fetch", "Resolved 14 workspace crates from lockfile", 25),
    ("Compile", "Built bluth_macros, bluth, and bluth_docs", 55),
    ("Test", "All unit and compile-fail doctests passed", 85),
    ("Bundle", "Generated encre-css stylesheet & release binary", 100),
];

#[derive(Debug, Clone, PartialEq, Eq, Signals)]
pub struct PipelineSignals {
    pub build_pct: u8,
    pub build_status: String,
    pub build_running: bool,
}

impl Default for PipelineSignals {
    fn default() -> Self {
        Self {
            build_pct: 0,
            build_status: "Idle — click Run Release Build to stream SSE stages.".to_owned(),
            build_running: false,
        }
    }
}

#[derive(Element)]
#[el(div, STAGE_CARD.at(*index), class = "min-h-24 flex flex-col justify-between rounded border p-3 text-sm transition-colors")]
pub struct PipelineStage {
    #[data]
    pub index: usize,
    #[attr(class)]
    pub tone: &'static str,
    #[el(div, class = "flex items-center justify-between")]
    pub header: StageHeader,
    #[el(p, class = "mt-1 text-xs text-gray-400")]
    pub detail: &'static str,
}

#[derive(Element)]
pub struct StageHeader {
    #[el(span, class = "font-medium text-white")]
    pub name: &'static str,
    #[el(span, class = "w-16 text-right font-mono text-xs")]
    pub state: &'static str,
}

#[derive(Element)]
#[el(div, class = "space-y-4")]
pub struct PipelineDemo {
    #[attr(signals)]
    #[default(PipelineSignals::default())]
    pub signals: PipelineSignals,
    #[el(div, class = "flex items-center gap-3 h-9")]
    #[default(PipelineControls::new())]
    pub controls: PipelineControls,
    #[el(div, class = "space-y-1.5")]
    #[default(PipelineProgress::new())]
    pub progress: PipelineProgress,
    #[el(div, class = "grid sm:grid-cols-2 gap-3")]
    pub stages: Vec<PipelineStage>,
}

#[derive(Element)]
pub struct PipelineControls {
    #[el(
        button,
        type = "button",
        class = "shrink-0 h-9 rounded bg-green-700 hover:bg-green-600 disabled:opacity-40 px-3 text-sm text-white",
        indicator(PipelineSignals::BUILD_RUNNING),
        ds_attr("disabled", PipelineSignals::BUILD_RUNNING),
        On::new(
            Event::Click,
            ActionRequest::new(
                BuildPipelineRunUrl,
                ActionOptions {
                    open_when_hidden: true,
                    retry: Some(RetryStrategy::Never),
                    ..ActionOptions::default()
                },
            )
        )
    )]
    #[default("Run Release Build")]
    pub run: &'static str,
    #[el(span, class = "text-xs text-amber-300 truncate", show(PipelineSignals::BUILD_RUNNING))]
    #[default("Streaming SSE frames & tab title…")]
    pub streaming: &'static str,
}

#[derive(Element)]
pub struct PipelineProgress {
    #[el(div, class = "flex items-center justify-between gap-2 h-5 text-xs")]
    #[default(ProgressLabels::new())]
    pub labels: ProgressLabels,
    #[el(div, class = "h-3 w-full rounded bg-gray-800 overflow-hidden")]
    #[default(ProgressFill::new())]
    pub bar: ProgressFill,
}

#[derive(Element)]
pub struct ProgressFill {
    #[el(
        div,
        class = "h-full bg-green-500 transition-all duration-300",
        ds_style("width", RawExpr("$buildPct + '%'"))
    )]
    pub fill: (),
}

#[derive(Element)]
pub struct ProgressLabels {
    #[el(span, class = "text-gray-300 truncate", text(PipelineSignals::BUILD_STATUS))]
    pub status: (),
    #[el(span, class = "shrink-0 font-mono text-green-400 tabular-nums", text(RawExpr("$buildPct + '%' ")))]
    pub percent: (),
}

const SOURCE: &str = r#"// Stream progressive stage cards, signal percentage, and <title> over one AsyncSse:
AsyncSse::new(async move |sink: SseSink| {
    sink.send(PatchElements { selector: Some(Selector::css("title")), mode: PatchMode::Inner, ..PatchElements::new("25% — Fetch") }).await?;
    sink.send(PatchElements::at(STAGE_CARD.at(idx), done_stage)).await?;
    sink.send(PatchSignals::new((PipelineSignals::BUILD_PCT, pct))).await?;
    Ok(())
})

// Keep SSE stream open when tab is backgrounded and disable auto-retry:
ActionRequest::new(BuildPipelineRunUrl, ActionOptions { open_when_hidden: true, retry: Some(RetryStrategy::Never), ..ActionOptions::default() })"#;

pub const ATTRIBUTES: &[&str] = &[
    "data-signals",
    "data-style",
    "data-text",
    "data-show",
    "data-attr",
    "data-indicator",
    "data-on",
];

pub struct BuildPipeline;

impl BuildPipeline {
    fn pending_stage(index: usize) -> PipelineStage {
        PipelineStage {
            index,
            tone: "border-gray-800 bg-gray-950/60 text-gray-400",
            header: StageHeader {
                name: STAGES[index].0,
                state: "pending",
            },
            detail: "Waiting for previous stage…",
        }
    }

    fn running_stage(index: usize) -> PipelineStage {
        PipelineStage {
            index,
            tone: "border-amber-600/70 bg-amber-950/30 text-amber-300",
            header: StageHeader {
                name: STAGES[index].0,
                state: "running…",
            },
            detail: "Executing step on worker…",
        }
    }

    fn done_stage(index: usize) -> PipelineStage {
        PipelineStage {
            index,
            tone: "border-green-700/70 bg-green-950/30 text-green-300",
            header: StageHeader {
                name: STAGES[index].0,
                state: "done",
            },
            detail: STAGES[index].1,
        }
    }

    pub fn initial_stages() -> Vec<PipelineStage> {
        (0..STAGES.len()).map(Self::pending_stage).collect()
    }

    pub fn page() -> ExamplePage<PipelineDemo> {
        ExamplePage::new(
            "Streaming Cargo Pipeline",
            "Combines Progress Bar, Progressive Load, and Title Update over a single AsyncSse stream. Patches stage cards, progress bar signals, and the page <title> as each build phase completes.",
            ATTRIBUTES,
            PipelineDemo::new(Self::initial_stages()),
            SOURCE,
            Some((super::lazy_tabs::LazyTabsPageUrl.path(), "Crate Inspector Tabs")),
            Some((
                super::svg_gauge::SvgGaugePageUrl.path(),
                "Cluster Telemetry & SVG Morphing",
            )),
        )
    }

    pub fn stream(step_delay: Duration) -> impl IntoResponse {
        AsyncSse::new(async move |sink: SseSink| {
            for index in 0..STAGES.len() {
                sink.send(PatchElements::at(
                    STAGE_CARD.at(index),
                    Self::pending_stage(index),
                ))
                .await?;
            }
            sink.send(PatchSignals::new((
                (PipelineSignals::BUILD_PCT, 0_u8),
                (PipelineSignals::BUILD_STATUS, "Starting build pipeline…"),
            )))
            .await?;

            for (index, &(name, _, pct)) in STAGES.iter().enumerate() {
                sink.send((
                    PatchElements::at(STAGE_CARD.at(index), Self::running_stage(index)),
                    PatchElements {
                        selector: Some(Selector::css("title")),
                        mode: PatchMode::Replace,
                        ..PatchElements::new(bluth::el::title((), format!("bluth — {name}…")))
                    },
                    PatchSignals::new((
                        PipelineSignals::BUILD_STATUS,
                        format!("Running stage {}/{}: {name}", index + 1, STAGES.len()),
                    )),
                ))
                .await?;

                if !step_delay.is_zero() {
                    tokio::time::sleep(step_delay).await;
                }

                sink.send((
                    PatchElements::at(STAGE_CARD.at(index), Self::done_stage(index)),
                    PatchElements {
                        selector: Some(Selector::css("title")),
                        mode: PatchMode::Replace,
                        ..PatchElements::new(bluth::el::title(
                            (),
                            format!("bluth — {pct}% ({name} done)"),
                        ))
                    },
                    PatchSignals::new((PipelineSignals::BUILD_PCT, pct)),
                ))
                .await?;
            }

            sink.send((
                PatchElements {
                    selector: Some(Selector::css("title")),
                    mode: PatchMode::Replace,
                    ..PatchElements::new(bluth::el::title(
                        (),
                        "bluth — Streaming Cargo Pipeline",
                    ))
                },
                PatchSignals::new((
                    (PipelineSignals::BUILD_STATUS, "Release build succeeded (100%)."),
                    (PipelineSignals::BUILD_RUNNING, false),
                )),
            ))
            .await?;
            Ok(())
        })
    }

    pub async fn get(view: View<AppLayout>) -> impl IntoResponse {
        view.page("bluth — Streaming Cargo Pipeline", Self::page())
    }

    pub async fn run() -> impl IntoResponse {
        Self::stream(Duration::from_millis(450))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;
    use bluth::testing::SseTranscript;

    #[test]
    fn pipeline_page_renders_action_options_and_progress_style() {
        let html = BuildPipeline::page().to_string();
        assert!(html.contains("openWhenHidden: true, retry: 'never'"));
        assert!(html.contains(r#"data-style:width="$buildPct + '%'""#));
        assert!(html.contains(r#"id="ex-stage-0""#));
        assert!(html.contains(r#"id="ex-stage-3""#));
    }

    #[tokio::test]
    async fn pipeline_stream_patches_all_stages_title_and_progress() {
        let response = BuildPipeline::stream(Duration::ZERO).into_response();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let raw = String::from_utf8(bytes.to_vec()).expect("utf8");
        let transcript: SseTranscript = raw.parse().expect("transcript");
        assert_eq!(transcript.signal(PipelineSignals::BUILD_PCT).expect("pct"), 100);
        assert!(!transcript.signal(PipelineSignals::BUILD_RUNNING).expect("done"));
        let patches = transcript.patches();
        assert!(patches.iter().any(|p| p.selector.as_deref() == Some("title")));
        assert!(patches.iter().any(|p| p.selector.as_deref() == Some("#ex-stage-3") && p.elements.contains("done")));
    }
}
