use std::time::Duration;

use axum::response::IntoResponse;
use bluth::datastar::{
    Event, On, PatchSignals, class_when, ref_, show, text,
};
use bluth::{Assign, Element, RawExpr, Route, Signals, View};

use crate::layout::AppLayout;

use super::ExamplePage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/event-lab")]
pub struct EventLabPageUrl;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/event-lab/ping")]
pub struct EventLabPingUrl;

#[derive(Debug, Clone, PartialEq, Eq, Signals)]
pub struct EventLabSignals {
    pub menu_open: bool,
    pub selected_card: String,
    pub starred: bool,
    pub claimed_once: bool,
    pub throttled_hits: u32,
    pub custom_payload: String,
    pub last_fetch_phase: String,
}

impl Default for EventLabSignals {
    fn default() -> Self {
        Self {
            menu_open: false,
            selected_card: "None".to_owned(),
            starred: false,
            claimed_once: false,
            throttled_hits: 0,
            custom_payload: "No custom event dispatched yet.".to_owned(),
            last_fetch_phase: "idle".to_owned(),
        }
    }
}

#[derive(Element)]
#[el(
    div,
    class = "space-y-5",
    On {
        window: true,
        ..On::new(Event::Keydown, RawExpr("evt.key === 'Escape' && ($menuOpen = false)"))
    },
    On::new(Event::DatastarFetch, RawExpr("$lastFetchPhase = evt.detail.type"))
)]
pub struct EventLabPlayground {
    #[attr(signals)]
    #[default(EventLabSignals::default())]
    pub signals: EventLabSignals,
    #[el(div, class = "grid sm:grid-cols-2 gap-4")]
    #[default(EventLabTopRow::new())]
    pub top: EventLabTopRow,
    #[el(div, class = "grid sm:grid-cols-2 gap-4")]
    #[default(EventLabBottomRow::new())]
    pub bottom: EventLabBottomRow,
}

#[derive(Element)]
pub struct EventLabTopRow {
    #[el(div, class = "min-h-36 rounded border border-gray-800 bg-gray-950/60 p-4 space-y-3")]
    #[default(PopoverSection::new())]
    pub popover: PopoverSection,
    #[el(div, class = "min-h-36 rounded border border-gray-800 bg-gray-950/60 p-4 space-y-3")]
    #[default(BubblingSection::new())]
    pub bubbling: BubblingSection,
}

#[derive(Element)]
pub struct PopoverSection {
    #[el(h3, class = "text-sm font-semibold text-white")]
    #[default("Outside Click & Window Esc (__outside, __window)")]
    pub title: &'static str,
    #[el(
        div,
        class = "relative inline-block",
        On {
            outside: true,
            ..On::new(Event::Click, Assign(EventLabSignals::MENU_OPEN, false))
        }
    )]
    #[default(PopoverMenu::new())]
    pub menu: PopoverMenu,
}

#[derive(Element)]
pub struct PopoverMenu {
    #[el(
        button,
        type = "button",
        class = "rounded bg-green-700 hover:bg-green-600 px-3 py-1.5 text-xs text-white",
        On::new(Event::Click, RawExpr("$menuOpen = !$menuOpen"))
    )]
    #[default("Toggle Quick Menu")]
    pub trigger: &'static str,
    #[el(
        div,
        class = "absolute left-0 top-full mt-2 z-20 w-64 shadow-xl rounded border border-gray-700 bg-gray-900 p-3 text-xs text-gray-300 space-y-1",
        show(EventLabSignals::MENU_OPEN)
    )]
    #[default(PopoverContent::new())]
    pub panel: PopoverContent,
}

#[derive(Element)]
pub struct PopoverContent {
    #[el(p, class = "text-white font-medium")]
    #[default("Command Menu Open")]
    pub heading: &'static str,
    #[el(p, class = "text-gray-400")]
    #[default("Click anywhere outside this box or press Escape to dismiss.")]
    pub body: &'static str,
}

#[derive(Element)]
pub struct BubblingSection {
    #[el(h3, class = "text-sm font-semibold text-white")]
    #[default("Event Delegation & __stop")]
    pub title: &'static str,
    #[el(
        div,
        class = "flex items-center justify-between rounded border border-gray-700 bg-gray-900 p-3 cursor-pointer",
        On::new(Event::Click, Assign(EventLabSignals::SELECTED_CARD, "Release #42"))
    )]
    #[default(SelectableCard::new())]
    pub card: SelectableCard,
    #[el(
        p,
        class = "text-xs text-gray-400",
        text(RawExpr("'Selected: ' + $selectedCard + ' | Starred: ' + $starred"))
    )]
    pub status: (),
}

#[derive(Element)]
pub struct SelectableCard {
    #[el(span, class = "text-sm text-gray-200")]
    #[default("Release #42 (click card to select)")]
    pub label: &'static str,
    #[el(
        button,
        type = "button",
        class = "rounded border border-gray-600 px-2.5 py-1 text-xs",
        class_when("bg-amber-600", EventLabSignals::STARRED),
        class_when("text-white", EventLabSignals::STARRED),
        On {
            stop: true,
            ..On::new(Event::Click, RawExpr("$starred = !$starred"))
        }
    )]
    #[default("Star (__stop)")]
    pub star: &'static str,
}

#[derive(Element)]
pub struct EventLabBottomRow {
    #[el(div, class = "rounded border border-gray-800 bg-gray-950/60 p-4 space-y-3")]
    #[default(CustomEventSection::new())]
    pub custom_event: CustomEventSection,
    #[el(div, class = "rounded border border-gray-800 bg-gray-950/60 p-4 space-y-3")]
    #[default(RateLimitSection::new())]
    pub rate_limit: RateLimitSection,
}

#[derive(Element)]
pub struct CustomEventSection {
    #[el(h3, class = "text-sm font-semibold text-white")]
    #[default("CustomEvent + data-ref + DatastarFetch")]
    pub title: &'static str,
    #[el(
        div,
        class = "space-y-2",
        ref_("eventBus"),
        On::new(
            Event::Custom("bluth-notify"),
            RawExpr("$customPayload = 'Received: ' + evt.detail.topic")
        )
    )]
    #[default(CustomEventControls::new())]
    pub bus: CustomEventControls,
    #[el(p, class = "min-h-9 text-xs font-mono text-cyan-300", text(EventLabSignals::CUSTOM_PAYLOAD))]
    pub payload: (),
    #[el(
        p,
        class = "text-xs font-mono text-gray-400",
        text(RawExpr("'Last datastar-fetch lifecycle: ' + $lastFetchPhase"))
    )]
    pub fetch_phase: (),
}

#[derive(Element)]
pub struct CustomEventControls {
    #[el(div, class = "flex flex-wrap gap-2")]
    #[default(CustomEventButtons::new())]
    pub buttons: CustomEventButtons,
}

#[derive(Element)]
pub struct CustomEventButtons {
    #[el(
        button,
        type = "button",
        class = "rounded bg-indigo-700 hover:bg-indigo-600 px-2.5 py-1 text-xs text-white",
        On::new(
            Event::Click,
            RawExpr("$eventBus.dispatchEvent(new CustomEvent('bluth-notify', { detail: { topic: 'deploy.ready' } }))")
        )
    )]
    #[default("Dispatch CustomEvent")]
    pub dispatch: &'static str,
    #[el(
        button,
        type = "button",
        class = "rounded bg-gray-700 hover:bg-gray-600 px-2.5 py-1 text-xs text-white",
        On::new(Event::Click, EventLabPingUrl)
    )]
    #[default("Trigger SSE Fetch")]
    pub ping: &'static str,
}

#[derive(Element)]
pub struct RateLimitSection {
    #[el(h3, class = "text-sm font-semibold text-white")]
    #[default("Throttle & Once (__throttle, __once)")]
    pub title: &'static str,
    #[el(div, class = "flex flex-wrap gap-2")]
    #[default(RateLimitButtons::new())]
    pub buttons: RateLimitButtons,
    #[el(
        p,
        class = "text-xs font-mono text-gray-300",
        text(RawExpr("'Throttled hits: ' + $throttledHits + ' | One-shot claimed: ' + $claimedOnce"))
    )]
    pub status: (),
}

#[derive(Element)]
pub struct RateLimitButtons {
    #[el(
        button,
        type = "button",
        class = "rounded bg-green-700 hover:bg-green-600 px-2.5 py-1 text-xs text-white",
        On {
            throttle: Some(Duration::from_millis(400)),
            throttle_trailing: true,
            ..On::new(Event::Click, RawExpr("$throttledHits++"))
        }
    )]
    #[default("Click Rapidly (400ms throttle)")]
    pub throttle_btn: &'static str,
    #[el(
        button,
        type = "button",
        class = "rounded bg-amber-700 hover:bg-amber-600 px-2.5 py-1 text-xs text-white",
        On {
            once: true,
            ..On::new(Event::Click, Assign(EventLabSignals::CLAIMED_ONCE, true))
        }
    )]
    #[default("Claim Once (__once)")]
    pub once_btn: &'static str,
}

const SOURCE: &str = r#"// Dismiss popover on outside click or window Escape key:
On { outside: true, ..On::new(Event::Click, Assign(EventLabSignals::MENU_OPEN, false)) }
On { window: true, ..On::new(Event::Keydown, RawExpr("evt.key === 'Escape' && ($menuOpen = false)")) }

// Stop propagation on nested button, listen to CustomEvent & DatastarFetch:
On { stop: true, ..On::new(Event::Click, RawExpr("$starred = !$starred")) }
On::new(Event::Custom("bluth-notify"), RawExpr("$customPayload = 'Received: ' + evt.detail.topic"))
On::new(Event::DatastarFetch, RawExpr("$lastFetchPhase = evt.detail.type"))"#;

pub const ATTRIBUTES: &[&str] = &[
    "data-signals",
    "data-on",
    "data-ref",
    "data-show",
    "data-class",
    "data-text",
];

pub struct EventLab;

impl EventLab {
    pub fn page() -> ExamplePage<EventLabPlayground> {
        ExamplePage::new(
            "Command Menu & Event Bus",
            "Combines Event Bubbling, Custom Events, and event modifiers in one interactive lab: __outside & __window popover dismissal, __stop isolation, __once, __throttle.trailing, CustomEvent via data-ref, and datastar-fetch monitoring.",
            ATTRIBUTES,
            EventLabPlayground::new(),
            SOURCE,
            Some((
                super::signal_audit::SignalAuditPageUrl.path(),
                "Plan Configurator & Signal Audit",
            )),
            Some((
                super::morph_islands::MorphIslandsPageUrl.path(),
                "Morph Preservation & Islands",
            )),
        )
    }

    pub fn ping_reply() -> PatchSignals<(bluth::SignalKey<String>, &'static str)> {
        PatchSignals::new((
            EventLabSignals::CUSTOM_PAYLOAD,
            "Server SSE ping completed (check datastar-fetch lifecycle below).",
        ))
    }

    pub async fn get(view: View<AppLayout>) -> impl IntoResponse {
        view.page("bluth — Command Menu & Event Bus", Self::page())
    }

    pub async fn ping() -> impl IntoResponse {
        Self::ping_reply()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_lab_renders_modifiers_custom_event_and_ref() {
        let html = EventLab::page().to_string();
        assert!(html.contains(r#"data-on:keydown__window="#));
        assert!(html.contains(r#"data-on:click__outside="$menuOpen = false""#));
        assert!(html.contains(r#"data-on:click__stop="$starred = !$starred""#));
        assert!(html.contains(r#"data-on:click__once="$claimedOnce = true""#));
        assert!(html.contains(r#"data-on:click__throttle.400ms.trailing="$throttledHits++""#));
        assert!(html.contains(r#"data-ref="eventBus""#));
        assert!(html.contains(r#"data-on:bluth-notify="#));
        assert!(html.contains(r#"data-on:datastar-fetch="$lastFetchPhase = evt.detail.type""#));
    }
}
