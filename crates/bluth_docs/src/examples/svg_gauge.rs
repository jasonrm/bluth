use std::time::Duration;

use axum::response::IntoResponse;
use bluth::attr::custom;
use bluth::datastar::{
    Event, On, OnInterval, PatchElements, PatchMode, PatchNamespace, PatchSignals, Selector,
    SseEvent, SseEvents, Target, bind, class_when, show, style as ds_style, text,
};
use bluth::{Element, RawExpr, Route, Signal, Signals, View};

use crate::layout::AppLayout;

use super::ExamplePage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/svg-gauge")]
pub struct SvgGaugePageUrl;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/svg-gauge/sample")]
pub struct SvgGaugeSampleUrl;

pub const GAUGE_SVG: Target<TelemetrySvg> = Target::new("ex-telemetry-svg");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Signals)]
pub struct GaugeSignals {
    pub gauge_step: u32,
    pub gauge_load: u32,
    pub gauge_live: bool,
    pub gauge_shape: u8,
}

impl Default for GaugeSignals {
    fn default() -> Self {
        Self {
            gauge_step: 1,
            gauge_load: 38,
            gauge_live: false,
            gauge_shape: 0,
        }
    }
}

#[derive(Element)]
pub enum MorphShape {
    #[el(circle, cx = "190", cy = "60", r = "28", fill = "#22c55e", opacity = "0.85")]
    Circle,
    #[el(rect, x = "162", y = "32", width = "56", height = "56", rx = "10", fill = "#38bdf8", opacity = "0.85")]
    RoundedBox,
    #[el(polygon, points = "190,26 222,86 158,86", fill = "#f59e0b", opacity = "0.85")]
    Triangle,
}

#[derive(Element)]
#[el(svg, GAUGE_SVG, viewBox = "0 0 260 120", class = "w-full max-w-md h-36")]
pub struct TelemetrySvg {
    #[el(circle, cx = "70", cy = "60", r = "42", fill = "none", stroke = "#1f2937", stroke-width = "10")]
    pub track: (),
    #[el]
    pub ring: GaugeArc,
    #[el]
    pub label: GaugePercentText,
    #[el]
    pub shape: MorphShape,
}

#[derive(Element)]
#[el(
    circle,
    cx = "70",
    cy = "60",
    r = "42",
    fill = "none",
    stroke-width = "10",
    stroke-linecap = "round",
    transform = "rotate(-90 70 60)"
)]
pub struct GaugeArc {
    #[attr(stroke)]
    pub stroke: &'static str,
    #[attr]
    pub dasharray: bluth::attr::Attr<&'static str>,
    #[attr]
    pub dashoffset: bluth::attr::Attr<String>,
}

#[derive(Element)]
#[el(text, x = "70", y = "66", fill = "#f9fafb", class = "text-lg font-mono font-bold")]
pub struct GaugePercentText {
    #[attr]
    pub anchor: bluth::attr::Attr<&'static str>,
    #[el]
    pub text: String,
}

#[derive(Element)]
#[el(
    div,
    class = "space-y-4",
    OnInterval {
        leading: false,
        view_transition: true,
        ..OnInterval::new(
            Duration::from_secs(2),
            RawExpr("$gaugeLive && @get('/examples/svg-gauge/sample')")
        )
    }
)]
pub struct TelemetryPlayground {
    #[attr(signals)]
    #[default(GaugeSignals::default())]
    pub signals: GaugeSignals,
    #[el(div, class = "flex flex-wrap gap-3 items-center")]
    #[default(TelemetryControls::new())]
    pub controls: TelemetryControls,
    #[el(
        div,
        class = "rounded border border-gray-800 bg-gray-950/70 p-4 flex flex-col items-center gap-3 transition-shadow",
        class_when("ring-2", GaugeSignals::GAUGE_LIVE),
        ds_style(
            "border-color",
            RawExpr("$gaugeLoad >= 80 ? '#ef4444' : $gaugeLoad >= 55 ? '#f59e0b' : '#22c55e'")
        )
    )]
    pub stage: TelemetryStage,
}

#[derive(Element)]
pub struct TelemetryStage {
    #[el]
    pub svg: TelemetrySvg,
    #[el(div, class = "w-full flex items-center justify-between gap-2 min-h-5 text-xs text-gray-400")]
    #[default(TelemetryCaption::new())]
    pub caption: TelemetryCaption,
}

#[derive(Element)]
pub struct TelemetryCaption {
    #[el(
        span,
        class = "font-mono tabular-nums",
        text(RawExpr("'Sample #' + $gaugeStep + ' — CPU ' + $gaugeLoad + '%' "))
    )]
    pub metric: (),
    #[el(span, class = "text-green-400 truncate", show(GaugeSignals::GAUGE_LIVE))]
    #[default("Live polling every 2s")]
    pub live_badge: &'static str,
}

#[derive(Element)]
pub struct TelemetryControls {
    #[el(
        button,
        type = "button",
        class = "rounded bg-green-700 hover:bg-green-600 px-3 py-1.5 text-sm text-white",
        On {
            view_transition: true,
            ..On::new(Event::Click, SvgGaugeSampleUrl)
        }
    )]
    #[default("Morph SVG Sample")]
    pub sample: &'static str,
    #[el(label, class = "flex items-center gap-2 text-xs text-gray-300")]
    #[default(LivePollToggle::new())]
    pub live: LivePollToggle,
}

#[derive(Element)]
pub struct LivePollToggle {
    #[el(input, type = "checkbox", bind(GaugeSignals::GAUGE_LIVE))]
    pub checkbox: (),
    #[el]
    #[default("Auto-poll every 2s")]
    pub label: &'static str,
}

const SOURCE: &str = r#"// Morph an inline <svg> element directly in the SVG namespace with scoped View Transitions:
PatchElements {
    namespace: Some(PatchNamespace::Svg),
    view_transition: true,
    view_transition_selector: Some(Selector::id(GAUGE_SVG.name)),
    ..PatchElements::at(GAUGE_SVG, SvgGauge::render_svg(load, shape))
}

// Optional live polling via data-on-interval__duration.2s__viewtransition:
OnInterval {
    view_transition: true,
    ..OnInterval::new(Duration::from_secs(2), RawExpr("$gaugeLive && @get('/examples/svg-gauge/sample')"))
}"#;

pub const ATTRIBUTES: &[&str] = &[
    "data-signals",
    "data-bind",
    "data-on-interval",
    "data-on",
    "data-class",
    "data-style",
    "data-show",
    "data-text",
];

pub struct SvgGauge;

impl SvgGauge {
    pub fn render_svg(load: u32, shape_idx: u8) -> TelemetrySvg {
        let clamped = load.min(100);
        let circumference = 263.89_f64;
        let offset = circumference * (1.0 - f64::from(clamped) / 100.0);
        let stroke = if clamped >= 80 {
            "#ef4444"
        } else if clamped >= 55 {
            "#f59e0b"
        } else {
            "#22c55e"
        };
        let shape = match shape_idx % 3 {
            0 => MorphShape::Circle,
            1 => MorphShape::RoundedBox,
            _ => MorphShape::Triangle,
        };
        TelemetrySvg {
            track: (),
            ring: GaugeArc {
                stroke,
                dasharray: custom("stroke-dasharray", "263.89"),
                dashoffset: custom("stroke-dashoffset", format!("{offset:.1}")),
            },
            label: GaugePercentText {
                anchor: custom("text-anchor", "middle"),
                text: format!("{clamped}%"),
            },
            shape,
        }
    }

    pub fn page() -> ExamplePage<TelemetryPlayground> {
        let initial = GaugeSignals::default();
        ExamplePage::new(
            "Cluster Telemetry & SVG Morphing",
            "Combines SVG Morphing, View Transitions, and periodic polling. Patches an inline <svg> radial gauge and topology shape in PatchNamespace::Svg while data-on-interval streams updates when enabled.",
            ATTRIBUTES,
            TelemetryPlayground::new(TelemetryStage::new(Self::render_svg(
                initial.gauge_load,
                initial.gauge_shape,
            ))),
            SOURCE,
            Some((
                super::build_pipeline::BuildPipelinePageUrl.path(),
                "Streaming Cargo Pipeline",
            )),
            Some((
                super::signal_audit::SignalAuditPageUrl.path(),
                "Plan Configurator & Signal Audit",
            )),
        )
    }

    pub fn sample_reply(signals: GaugeSignals) -> SseEvents<impl SseEvent + use<>> {
        let next_step = signals.gauge_step.wrapping_add(1);
        let samples = [24_u32, 47, 68, 86, 53, 31, 92, 41];
        let next_load = samples[(next_step as usize) % samples.len()];
        let next_shape = ((signals.gauge_shape as u32 + 1) % 3) as u8;

        let svg = Self::render_svg(next_load, next_shape);
        let patch = PatchElements {
            mode: PatchMode::Outer,
            namespace: Some(PatchNamespace::Svg),
            view_transition: true,
            view_transition_selector: Some(Selector::id(GAUGE_SVG.name)),
            ..PatchElements::at(GAUGE_SVG, svg)
        };
        let next_signals = PatchSignals::new((
            (GaugeSignals::GAUGE_STEP, next_step),
            (GaugeSignals::GAUGE_LOAD, next_load),
            (GaugeSignals::GAUGE_SHAPE, next_shape),
        ));
        SseEvents((patch, next_signals))
    }

    pub async fn get(view: View<AppLayout>) -> impl IntoResponse {
        view.page("bluth — Cluster Telemetry & SVG Morphing", Self::page())
    }

    pub async fn sample(Signal(signals): Signal<GaugeSignals>) -> impl IntoResponse {
        Self::sample_reply(signals)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bluth::testing::SseTranscript;

    #[test]
    fn svg_gauge_page_renders_interval_svg_and_view_transition() {
        let html = SvgGauge::page().to_string();
        assert!(html.contains(r#"data-on-interval__duration.2s__viewtransition="$gaugeLive &amp;&amp; @get('/examples/svg-gauge/sample')""#));
        assert!(html.contains(r#"data-on:click__viewtransition="@get('/examples/svg-gauge/sample')""#));
        assert!(html.contains(r#"<svg id="ex-telemetry-svg""#));
        assert!(html.contains("data-style:border-color="));
    }

    #[test]
    fn sample_reply_patches_svg_namespace_and_advances_shape() {
        let transcript: SseTranscript = SvgGauge::sample_reply(GaugeSignals::default())
            .to_string()
            .parse()
            .expect("transcript");
        assert_eq!(transcript.signal(GaugeSignals::GAUGE_STEP).expect("step"), 2);
        assert_eq!(transcript.signal(GaugeSignals::GAUGE_SHAPE).expect("shape"), 1);
        let patch = transcript.patches()[0];
        assert_eq!(patch.selector.as_deref(), Some("#ex-telemetry-svg"));
        assert_eq!(patch.namespace, Some(PatchNamespace::Svg));
        assert!(patch.view_transition);
        assert_eq!(patch.view_transition_selector.as_deref(), Some("#ex-telemetry-svg"));
        assert!(patch.elements.contains("<rect "));
    }
}
