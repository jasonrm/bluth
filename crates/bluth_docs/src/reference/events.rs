use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::response::IntoResponse;
use bluth::datastar::{
    Event, Init, On, OnIntersect, OnInterval, OnSignalPatch, OnSignalPatchFilter, PatchElements,
    PatchMode, SignalFilter, Target, effect, text,
};
use bluth::{Assign, Element, RawExpr, Route, Signals};

use super::ExampleCard;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/reference/heartbeat")]
pub struct HeartbeatUrl;

pub const HEARTBEAT_TARGET: Target = Target::new("ref-heartbeat");

#[derive(Debug, Default, Signals)]
pub struct EventsSignals {
    pub ev_init_ready: bool,
    pub ev_clicks: i32,
    pub ev_patch_count: i32,
    pub ev_effect_summary: String,
    pub ev_seen_in_view: bool,
    pub ev_last_fetch: String,
}

#[derive(Element)]
#[el(
    div,
    class = "space-y-3",
    Init {
        delay: Some(Duration::from_millis(200)),
        ..Init::new(Assign(EventsSignals::EV_INIT_READY, true))
    },
    OnSignalPatchFilter::new(SignalFilter {
        include: Some("^evClicks$"),
        exclude: None,
    }),
    OnSignalPatch {
        debounce: Some(Duration::from_millis(100)),
        ..OnSignalPatch::new(RawExpr("$evPatchCount++"))
    },
    effect(RawExpr("$evEffectSummary = 'clicks=' + $evClicks + ', patches=' + $evPatchCount")),
    On::new(
        Event::DatastarFetch,
        RawExpr("$evLastFetch = evt.detail.type")
    )
)]
pub struct EventsPlayground {
    #[attr(signals)]
    #[default(EventsSignals::default())]
    signals: EventsSignals,
    #[el(div, class = "flex flex-wrap gap-2 items-center")]
    #[default(EventsButtons::new())]
    buttons: EventsButtons,
    #[el(div, class = "grid sm:grid-cols-2 gap-2 text-sm text-gray-300")]
    #[default(EventsStatus::new())]
    status: EventsStatus,
    #[el(
        div,
        class = "rounded bg-gray-800/70 p-2 text-xs text-emerald-300",
        OnIntersect {
            once: true,
            threshold: Some(50),
            ..OnIntersect::new(Assign(EventsSignals::EV_SEEN_IN_VIEW, true))
        }
    )]
    #[el(span, text(RawExpr("$evSeenInView ? 'Intersected viewport (50%+)' : 'Scroll into view…'")))]
    intersect_box: (),
}

#[derive(Element)]
struct EventsButtons {
    #[el(
        button,
        type = "button",
        class = "rounded bg-green-700 px-3 py-1.5 text-white text-sm",
        On {
            throttle: Some(Duration::from_millis(250)),
            throttle_trailing: true,
            ..On::new(Event::Click, RawExpr("$evClicks++"))
        }
    )]
    #[default("Click (throttled 250ms)")]
    click_btn: &'static str,
    #[el(
        button,
        type = "button",
        class = "rounded bg-gray-700 px-3 py-1.5 text-white text-sm",
        On {
            once: true,
            ..On::new(Event::Click, RawExpr("$evClicks += 10"))
        }
    )]
    #[default("+10 (once)")]
    once_btn: &'static str,
}

#[derive(Element)]
struct EventsStatus {
    #[el(p, class = "rounded bg-gray-800/70 p-2")]
    #[el(span, text(RawExpr("'init ready: ' + $evInitReady")))]
    init_status: (),
    #[el(p, class = "rounded bg-gray-800/70 p-2")]
    #[el(span, text(EventsSignals::EV_EFFECT_SUMMARY))]
    effect_status: (),
    #[el(
        p,
        class = "rounded bg-gray-800/70 p-2",
        HEARTBEAT_TARGET,
        OnInterval {
            leading: true,
            ..OnInterval::new(Duration::from_secs(3), HeartbeatUrl)
        }
    )]
    #[default("heartbeat…")]
    heartbeat: &'static str,
    #[el(p, class = "rounded bg-gray-800/70 p-2")]
    #[el(span, text(RawExpr("'last fetch event: ' + ($evLastFetch || 'none')")))]
    fetch_status: (),
}

const EVENTS_SOURCE: &str = r#"Init { delay: Some(Duration::from_millis(200)), ..Init::new(Assign(EventsSignals::EV_INIT_READY, true)) }
On { throttle: Some(Duration::from_millis(250)), throttle_trailing: true, ..On::new(Event::Click, RawExpr("$evClicks++")) }
On::new(Event::DatastarFetch, RawExpr("$evLastFetch = evt.detail.type"))
OnInterval { leading: true, ..OnInterval::new(Duration::from_secs(3), HeartbeatUrl) }
OnIntersect { once: true, threshold: Some(50), ..OnIntersect::new(Assign(EventsSignals::EV_SEEN_IN_VIEW, true)) }
OnSignalPatchFilter::new(SignalFilter { include: Some("^evClicks$"), exclude: None })
OnSignalPatch { debounce: Some(Duration::from_millis(100)), ..OnSignalPatch::new(RawExpr("$evPatchCount++")) }
effect(RawExpr("$evEffectSummary = ..."))"#;

#[derive(Element)]
#[el(section, id = "events", class = "mb-10 space-y-4")]
pub struct EventsGroup {
    #[el(h2, class = "text-2xl font-semibold text-white")]
    #[default("Events, Lifecycle & Reactive Watchers")]
    pub heading: &'static str,
    #[el]
    #[default(ExampleCard::new(
        "data-on, data-init, data-on-interval, data-on-intersect, data-on-signal-patch(-filter), data-effect",
        EventsPlayground::new(),
        EVENTS_SOURCE,
    ))]
    pub card: ExampleCard<EventsPlayground>,
}

pub struct EventsDemo;

impl EventsDemo {
    pub fn heartbeat_patch() -> PatchElements<String> {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        PatchElements {
            selector: Some(HEARTBEAT_TARGET.selector()),
            mode: PatchMode::Inner,
            ..PatchElements::new(format!("server heartbeat {secs}"))
        }
    }

    pub async fn heartbeat() -> impl IntoResponse {
        Self::heartbeat_patch()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_group_renders_all_event_and_watcher_attributes() {
        let html = EventsGroup::new().to_string();
        assert!(html.contains(r#"data-init__delay.200ms="$evInitReady = true""#));
        assert!(html.contains(r#"data-on-signal-patch-filter="{include: /^evClicks$/}""#));
        assert!(html.contains(r#"data-on-signal-patch__debounce.100ms="$evPatchCount++""#));
        assert!(html.contains("data-effect="));
        assert!(html.contains(r#"data-on:datastar-fetch="$evLastFetch = evt.detail.type""#));
        assert!(html.contains(r#"data-on:click__throttle.250ms.trailing="$evClicks++""#));
        assert!(html.contains(r#"data-on:click__once="$evClicks += 10""#));
        assert!(html.contains(r#"data-on-interval__duration.3s.leading="@get('/reference/heartbeat')""#));
        assert!(html.contains(r#"data-on-intersect__once__threshold.50="$evSeenInView = true""#));
    }
}
